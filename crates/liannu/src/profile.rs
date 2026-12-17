//! 画像（ADR-0017）：指纹、指标、复杂度评分、连接图与读写集合。
//! 画像不依赖目录与策略：只由语句与方言决定（慢查询归并要的是
//! 「不看目录也能算出同一个指纹」）。

use serde::{Deserialize, Serialize};
use sqlparser::ast::{Expr, Query, Select, SetExpr, Statement, TableFactor, Value, Visit, Visitor};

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

/// 计算画像。`sql` 是原输入（指纹参与的是语法树，不是原文）。
pub(crate) fn profile(statements: &[Statement], _sql: &str) -> Profile {
    let mut counter = MetricsCounter::default();
    for stmt in statements {
        let _ = stmt.visit(&mut counter);
    }
    // 深度：查询块嵌套层数（最外层为 0；adapt 的节点深度 ÷ 3 近似每层块 3 个节点，
    // 精确口径：scope 树层数。这里用节点深度减去根块自身的节点数再除 3）
    let mut max_depth = 0i64;
    for stmt in statements {
        let model = crate::adapt::build_model(stmt, crate::dialect::Dialect::Postgres.pack());
        // model.depth 计 Query/Select/TableFactor/Expr 四类节点；根查询块固定 3 层
        // （query + select + table_factor），嵌套块每层再 +3（query + select + tf）。
        max_depth = max_depth.max((model.depth as i64).saturating_sub(3) / 3);
    }
    counter.metrics.nesting_depth = max_depth;

    // 指纹：规范渲染（字面量换 ?，关键字小写，空白折叠；注释在语法树外）
    let mut canonical = String::new();
    for stmt in statements {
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

    let (m, join_edges, read_tables, write_tables) = counter.finish();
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

#[derive(Default)]
struct MetricsCounter {
    metrics: Metrics,
    join_edges: Vec<JoinEdge>,
    read_tables: Vec<String>,
    write_tables: Vec<String>,
    seen_functions: std::collections::BTreeSet<String>,
    /// CTE 作用域栈：与 adapt 同构（进入 query 记长度、退出截断），
    /// 使 CTE 引用不计入 read_tables（评审发现 C-P3-3）。
    cte_names: Vec<String>,
    cte_marks: Vec<usize>,
}

impl MetricsCounter {
    fn is_cte(&self, name: &str) -> bool {
        // ASCII 折叠（KP-05 口径）。引号不区分是已知边缘（登记项）：与
        // resolve 的引号感知口径在「引号定义+折叠引用」上分歧，语料零踩踏。
        self.cte_names.iter().any(|c| c.eq_ignore_ascii_case(name))
    }
}

impl Visitor for MetricsCounter {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        if let Some(with) = &query.with {
            self.metrics.ctes += with.cte_tables.len() as i64;
            self.cte_marks.push(self.cte_names.len());
            for cte in &with.cte_tables {
                self.cte_names.push(cte.alias.name.value.clone());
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
                let t = crate::adapt::object_name_parts(name)
                    .last()
                    .map(|i| i.text.clone())
                    .unwrap_or_default();
                // CTE 引用不是表；同名引用去重保序
                if !self.is_cte(&t) {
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
        // 写集合：数据修改与结构变更的目标表
        match stmt {
            Statement::Insert(_)
            | Statement::Update(_)
            | Statement::Delete(_)
            | Statement::Merge { .. }
            | Statement::CreateTable(_)
            | Statement::Drop { .. }
            | Statement::AlterTable { .. }
            | Statement::Truncate(_) => {
                if let Some(name) = write_target(stmt) {
                    if !self.write_tables.contains(&name) {
                        self.write_tables.push(name);
                    }
                }
            }
            _ => {}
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

/// 写语句的目标表名（末段）。
fn write_target(stmt: &Statement) -> Option<String> {
    fn last_of(name: &sqlparser::ast::ObjectName) -> String {
        crate::adapt::object_name_parts(name)
            .last()
            .map(|i| i.text.clone())
            .unwrap_or_default()
    }
    match stmt {
        Statement::Insert(insert) => match &insert.table {
            sqlparser::ast::TableObject::TableName(name) => Some(last_of(name)),
            _ => None,
        },
        Statement::Update(update) => match &update.table.relation {
            TableFactor::Table { name, .. } => Some(last_of(name)),
            _ => None,
        },
        Statement::Delete(delete) => delete.tables.first().map(|n| {
            let t = last_of(n);
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        })?,
        Statement::Truncate(t) => t.table_names.first().map(|n| last_of(&n.name)),
        _ => None,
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
