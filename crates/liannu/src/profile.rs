//! 画像（ADR-0017）：指纹、指标、复杂度评分、连接图与读写集合。
//! 指纹只由语句与方言决定（慢查询归并要的是「不看目录也能算出同一个指纹」）；
//! CTE 归类使用引擎传入的表类匹配口径。

use serde::{Deserialize, Serialize};
use sqlparser::ast::{Expr, Query, Select, SetExpr, Statement, TableFactor, Value, Visit, Visitor};

use crate::dialect::pack::MatchMode;

/// 指纹（BLAKE3，算法版本号在输出里）。语法树规范渲染：字面量换 `?`、注释丢掉、
/// 关键字小写、标识符按方言语义归一；MySQL 可执行注释在语法树里本来就是代码，
/// 自然参与指纹（版本号被解析器丢弃）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Fingerprint {
    /// 算法版本（规范渲染规则变化时递增）。
    pub algorithm: &'static str,
    /// BLAKE3 哈希（十六进制）。
    pub hash: String,
}

/// 复杂度档位。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComplexityBand {
    Low,
    Medium,
    High,
}

/// 连接图的边（等值连接带列对；笛卡尔积单独标出）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct JoinEdge {
    pub left: String,
    pub right: String,
    /// INNER / LEFT / RIGHT / FULL / CROSS / COMMA。
    pub kind: String,
    /// 等值连接的列对（left 列，right 列）。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub equijoin_pairs: Vec<(String, String)>,
    /// 笛卡尔积（没有连接条件的边）。
    pub cartesian: bool,
}

/// 全部指标（整数；口径见 design.md D5）。
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
pub struct Metrics {
    pub tables: i64,
    pub joins: i64,
    pub subqueries: i64,
    pub derived_tables: i64,
    pub ctes: i64,
    pub set_operation_branches: i64,
    pub nesting_depth: i64,
    pub function_calls: i64,
    pub distinct_functions: i64,
    pub max_in_list_length: i64,
    pub literals: i64,
    pub predicates: i64,
    pub or_count: i64,
    pub case_count: i64,
    pub window_functions: i64,
    pub aggregate_functions: i64,
    pub select_items: i64,
    pub wildcards: i64,
}

/// 画像输出（契约独立版本号：profile/1）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Profile {
    pub contract_version: &'static str,
    pub fingerprint: Fingerprint,
    pub metrics: Metrics,
    /// 公开公式：1 + 连接数 + 2×子查询数 + CTE + 派生表 + 集合分支 + 窗口
    /// + 深度÷2 + 最大 IN÷100（均向下取整）。
    pub complexity_score: i64,
    pub complexity_band: ComplexityBand,
    pub join_graph: Vec<JoinEdge>,
    /// 读到的表（不含 CTE 引用；同名去重保序）。
    pub read_tables: Vec<String>,
    /// 写到的表（数据修改与结构变更）。
    pub write_tables: Vec<String>,
}

pub(crate) const AGGREGATES: &[&str] = &[
    "count",
    "sum",
    "avg",
    "min",
    "max",
    "total",
    "array_agg",
    "string_agg",
    "listagg",
    "group_concat",
    "json_agg",
    "bool_and",
    "bool_or",
    "collect_list",
    "collect_set",
    "uniq",
    "uniqexact",
    "median",
    "quantile",
];

/// 计算画像。`table_mode` 是方言表类事实；CTE 判定走共享入口
/// `identifier_matches`，与名称解析同口径且不读取目录策略。
pub(crate) fn profile(
    statements: &[(Statement, crate::model::StatementModel)],
    table_mode: MatchMode,
) -> Profile {
    let mut counter = MetricsCounter::new(table_mode);
    for (stmt, _) in statements {
        let _ = stmt.visit(&mut counter);
    }
    // 深度：查询块嵌套层数（最外层为 0；adapt 的节点深度 ÷ 3 近似每层块 3 个节点，
    // 精确口径：scope 树层数。这里用节点深度减去根块自身的节点数再除 3）
    let mut max_depth = 0i64;
    for (_, model) in statements {
        // model.depth 计 Query/Select/TableFactor/Expr 四类节点；根查询块固定 3 层
        // （query + select + table_factor），嵌套块每层再 +3（query + select + tf）。
        max_depth = max_depth.max((model.depth as i64).saturating_sub(3) / 3);
    }
    counter.metrics.nesting_depth = max_depth;

    // 指纹：规范渲染（字面量换 ?，关键字小写，空白折叠；注释在语法树外）
    let mut canonical = String::new();
    for (stmt, _) in statements {
        let mut clone = stmt.clone();
        let _ = <Statement as sqlparser::ast::VisitMut>::visit(&mut clone, &mut LiteralNeutralizer);
        canonical.push_str(&clone.to_string().to_lowercase());
        canonical.push(';');
    }
    // 折叠空白
    let canonical = canonical.split_whitespace().collect::<Vec<_>>().join(" ");
    let hash = blake3::hash(canonical.as_bytes()).to_hex().to_string();
    let fingerprint = Fingerprint {
        algorithm: "liannu-fingerprint/1",
        hash,
    };

    let (mut m, counter_edges, read_tables, write_tables) = counter.finish();
    // 连接边以模型为准（AST 计数器不产边）；joins 指标同步落位
    let join_edges = join_edges_from_models(statements);
    m.joins = join_edges.len() as i64;
    let _ = counter_edges;
    let score = 1
        + m.joins
        + 2 * m.subqueries
        + m.ctes
        + m.derived_tables
        + m.set_operation_branches
        + m.window_functions
        + m.nesting_depth / 2
        + m.max_in_list_length / 100;
    let band = if score < 5 {
        ComplexityBand::Low
    } else if score < 15 {
        ComplexityBand::Medium
    } else {
        ComplexityBand::High
    };

    Profile {
        contract_version: "profile/1",
        fingerprint,
        metrics: m,
        complexity_score: score,
        complexity_band: band,
        join_graph: join_edges,
        read_tables,
        write_tables,
    }
}

/// 从语句模型的 JOIN 形态构建连接边（003 任务 5.4 的数据落位：
/// `QueryNode.joins` 带 kind / 等值列对 / 右侧因子；左侧沿 JOIN 链回溯）。
fn join_edges_from_models(
    statements: &[(Statement, crate::model::StatementModel)],
) -> Vec<JoinEdge> {
    let mut edges = Vec::new();
    for (_, model) in statements {
        for q in &model.queries {
            // JOIN 清单挂在 SELECT 块形态上（body=Select 时非 None）
            let Some(shape) = &q.shape else {
                continue;
            };
            let mut prev = shape
                .from_items
                .first()
                .and_then(|f| f.alias.clone().or_else(|| f.table.clone()));
            for j in &shape.joins {
                let right = j.right_alias.clone().or_else(|| j.right_table.clone());
                edges.push(JoinEdge {
                    left: prev.clone().unwrap_or_default(),
                    right: right.clone().unwrap_or_default(),
                    kind: j.kind.clone(),
                    equijoin_pairs: j
                        .equijoin
                        .iter()
                        .map(|(a, b)| (a.name.clone(), b.name.clone()))
                        .collect(),
                    cartesian: !j.has_condition,
                });
                prev = right.or(prev);
            }
        }
    }
    edges
}

/// 字面量归一：规范渲染把字面量换成 `?`（design.md D5）。
struct LiteralNeutralizer;

impl sqlparser::ast::VisitorMut for LiteralNeutralizer {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &mut Expr) -> std::ops::ControlFlow<()> {
        if matches!(expr, Expr::Value(_)) {
            *expr = Expr::Value(Value::Placeholder("?".to_string()).into());
        }
        std::ops::ControlFlow::Continue(())
    }
}

struct MetricsCounter {
    metrics: Metrics,
    join_edges: Vec<JoinEdge>,
    read_tables: Vec<String>,
    write_tables: Vec<String>,
    seen_functions: std::collections::BTreeSet<String>,
    /// CTE 作用域栈：与 adapt 同构（进入 query 记长度、退出截断），
    /// 使 CTE 引用不计入 read_tables（评审发现 C-P3-3）。定义名带引号标记：
    /// 判定口径与 resolve 同源（023 D3）。
    cte_names: Vec<(String, bool)>,
    cte_marks: Vec<usize>,
    /// 表类匹配口径（方言事实 + 目录策略合成后的结果，引擎传入）。
    table_mode: MatchMode,
}

impl MetricsCounter {
    fn new(table_mode: MatchMode) -> Self {
        Self {
            metrics: Metrics::default(),
            join_edges: Vec::new(),
            read_tables: Vec::new(),
            write_tables: Vec::new(),
            seen_functions: std::collections::BTreeSet::new(),
            cte_names: Vec::new(),
            cte_marks: Vec::new(),
            table_mode,
        }
    }

    fn is_cte(&self, name: &str, quoted: bool) -> bool {
        self.cte_names.iter().any(|(c, q)| {
            crate::dialect::pack::identifier_matches(c, *q, name, quoted, self.table_mode)
        })
    }
}

impl Visitor for MetricsCounter {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        if let Some(with) = &query.with {
            self.metrics.ctes += with.cte_tables.len() as i64;
            self.cte_marks.push(self.cte_names.len());
            for cte in &with.cte_tables {
                self.cte_names.push((
                    cte.alias.name.value.clone(),
                    cte.alias.name.quote_style.is_some(),
                ));
            }
        } else {
            self.cte_marks.push(self.cte_names.len());
        }
        if let SetExpr::SetOperation { .. } = &*query.body {
            self.metrics.set_operation_branches += 2;
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _query: &Query) -> std::ops::ControlFlow<()> {
        if let Some(mark) = self.cte_marks.pop() {
            self.cte_names.truncate(mark);
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> std::ops::ControlFlow<()> {
        self.metrics.select_items += select.projection.len() as i64;
        for item in &select.projection {
            if matches!(
                item,
                sqlparser::ast::SelectItem::Wildcard(_)
                    | sqlparser::ast::SelectItem::QualifiedWildcard(_, _)
            ) {
                self.metrics.wildcards += 1;
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> std::ops::ControlFlow<()> {
        match factor {
            TableFactor::Derived { .. } => self.metrics.derived_tables += 1,
            TableFactor::Table {
                name, args: None, ..
            } => {
                let parts = crate::adapt::object_name_parts(name);
                let Some(ident) = parts.last() else {
                    return std::ops::ControlFlow::Continue(());
                };
                let t = ident.text.clone();
                // CTE 引用不是表；判定与血缘同口径（引号感知，023）；同名引用去重保序
                if !self.is_cte(&t, ident.quoted) {
                    self.metrics.tables += 1;
                    if !self.read_tables.contains(&t) {
                        self.read_tables.push(t);
                    }
                }
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        match expr {
            Expr::Value(_) => self.metrics.literals += 1,
            Expr::Function(f) => {
                let name = crate::adapt::object_name_parts(&f.name)
                    .last()
                    .map(|i| i.text.to_lowercase())
                    .unwrap_or_default();
                self.metrics.function_calls += 1;
                self.seen_functions.insert(name.clone());
                if AGGREGATES.contains(&name.as_str()) {
                    self.metrics.aggregate_functions += 1;
                }
                // 窗口调用计入 window_functions：评分公式与 profile/1 契约承诺该项
                // （落位同 003「joins」先例）；内联与命名窗口引用同口径
                if f.over.is_some() {
                    self.metrics.window_functions += 1;
                }
            }
            Expr::In { target, .. } => {
                // IN 列表长度；IN (SELECT …) 计子查询
                match target {
                    sqlparser::ast::InTarget::List(items) => {
                        self.metrics.max_in_list_length =
                            self.metrics.max_in_list_length.max(items.len() as i64);
                    }
                    sqlparser::ast::InTarget::Subquery(_) => {
                        self.metrics.subqueries += 1;
                    }
                    _ => {}
                }
                self.metrics.predicates += 1;
            }
            Expr::BinaryOp { op, .. } => {
                if *op == sqlparser::ast::BinaryOperator::Or {
                    self.metrics.or_count += 1;
                }
            }
            Expr::Subquery(_) => {
                // 表达式位置与条件子句里的子查询（design.md D5 口径）
                self.metrics.subqueries += 1;
            }
            Expr::Case { .. } => self.metrics.case_count += 1,
            Expr::IsTrue(_)
            | Expr::IsNotTrue(_)
            | Expr::IsFalse(_)
            | Expr::IsNotFalse(_)
            | Expr::IsNull(_)
            | Expr::IsNotNull(_)
            | Expr::Like { .. }
            | Expr::SimilarTo { .. } => {
                self.metrics.predicates += 1;
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_statement(&mut self, stmt: &Statement) -> std::ops::ControlFlow<()> {
        // 写集合：数据修改与结构变更的目标表（多表形态全量收集）
        for name in write_targets(stmt) {
            if !name.is_empty() && !self.write_tables.contains(&name) {
                self.write_tables.push(name);
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

impl MetricsCounter {
    fn finish(mut self) -> (Metrics, Vec<JoinEdge>, Vec<String>, Vec<String>) {
        self.metrics.distinct_functions = self.seen_functions.len() as i64;
        self.metrics.joins = self.join_edges.len() as i64;
        (
            self.metrics,
            std::mem::take(&mut self.join_edges),
            std::mem::take(&mut self.read_tables),
            std::mem::take(&mut self.write_tables),
        )
    }
}

/// 写语句的目标表名列表（末段；多表形态全量收集，非写语句返回空集）。
fn write_targets(stmt: &Statement) -> Vec<String> {
    fn last_of(name: &sqlparser::ast::ObjectName) -> String {
        crate::adapt::object_name_parts(name)
            .last()
            .map(|i| i.text.clone())
            .unwrap_or_default()
    }
    fn factor_name(factor: &TableFactor) -> Option<String> {
        // 与读侧同口径：表值函数不是可静态归属的基表
        match factor {
            TableFactor::Table {
                name, args: None, ..
            } => Some(last_of(name)),
            _ => None,
        }
    }
    match stmt {
        Statement::Insert(insert) => match &insert.table {
            sqlparser::ast::TableObject::TableName(name) => vec![last_of(name)],
            _ => Vec::new(),
        },
        Statement::Update(update) => {
            // 目标因子 + MySQL 多表更新的 JOIN 链（t1 JOIN t2 SET 两表皆可写）
            let mut targets = Vec::new();
            if let Some(t) = factor_name(&update.table.relation) {
                targets.push(t);
            }
            targets.extend(
                update
                    .table
                    .joins
                    .iter()
                    .filter_map(|j| factor_name(&j.relation)),
            );
            targets
        }
        Statement::Delete(delete) => {
            // 目标定位：MySQL `DELETE t1, t2 FROM src` 形态在 `tables`（此时
            // from 全是源）；其余形态目标在 `from` 各因子——`DELETE FROM t1,
            // t2 USING c` 的逗号多目标同样全量收集
            if !delete.tables.is_empty() {
                delete.tables.iter().map(last_of).collect()
            } else {
                let from = match &delete.from {
                    sqlparser::ast::FromTable::WithFromKeyword(v) => v,
                    sqlparser::ast::FromTable::WithoutKeyword(v) => v,
                };
                from.iter()
                    .filter_map(|twj| factor_name(&twj.relation))
                    .collect()
            }
        }
        Statement::Merge(m) => factor_name(&m.table).into_iter().collect(),
        Statement::CreateTable(ct) => vec![last_of(&ct.name)],
        Statement::Drop {
            object_type: sqlparser::ast::ObjectType::Table,
            names,
            ..
        }
        | Statement::Drop {
            object_type: sqlparser::ast::ObjectType::ForeignTable,
            names,
            ..
        } => {
            // 仅表类对象是「结构变更」的写目标；DROP SCHEMA/SEQUENCE/VIEW/
            // INDEX 等不是表（DROP FUNCTION 是独立语句变体，不经此臂），
            // 落到文末 `_` 通配臂返回空集
            names.iter().map(last_of).collect()
        }
        Statement::AlterTable(at) => vec![last_of(&at.name)],
        Statement::Truncate(t) => t.table_names.iter().map(|n| last_of(&n.name)).collect(),
        // COPY 数据装载：Postgres `COPY <table> FROM …`（to=false 是导入）的
        // 目标表在 source；`COPY <table> TO …`（导出）与查询体导出是读，
        // 不经此臂落到 `_` 返回空集
        Statement::Copy {
            source: sqlparser::ast::CopySource::Table { table_name, .. },
            to: false,
            ..
        } => vec![last_of(table_name)],
        // Snowflake `COPY INTO <table> FROM …` 是数据装载（写目标在 into）；
        // `COPY INTO @stage`（Location 卸载）目标不是表，按非表对象口径不收
        Statement::CopyIntoSnowflake {
            kind: sqlparser::ast::CopyIntoSnowflakeKind::Table,
            into,
            ..
        } => vec![last_of(into)],
        _ => Vec::new(),
    }
}

impl std::fmt::Display for ComplexityBand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComplexityBand::Low => f.write_str("low"),
            ComplexityBand::Medium => f.write_str("medium"),
            ComplexityBand::High => f.write_str("high"),
        }
    }
}

/// 仅指标与评分（006 任务 4.4 的限额检查用）：不算指纹与连接图——
/// guard 预算是判定的 3 倍，不把 BLAKE3 与血缘开销带进放行通道。
pub(crate) fn complexity_metrics(
    statements: &[(Statement, crate::model::StatementModel)],
    table_mode: MatchMode,
) -> (i64, i64) {
    let mut counter = MetricsCounter::new(table_mode);
    for (stmt, _) in statements {
        let _ = stmt.visit(&mut counter);
    }
    let mut max_depth = 0i64;
    for (_, model) in statements {
        max_depth = max_depth.max((model.depth as i64).saturating_sub(3) / 3);
    }
    counter.metrics.nesting_depth = max_depth;
    let (mut m, _, _, _) = counter.finish();
    let edges = join_edges_from_models(statements);
    m.joins = edges.len() as i64;
    let score = 1
        + m.joins
        + 2 * m.subqueries
        + m.ctes
        + m.derived_tables
        + m.set_operation_branches
        + m.window_functions
        + m.nesting_depth / 2
        + m.max_in_list_length / 100;
    (score, m.max_in_list_length)
}
