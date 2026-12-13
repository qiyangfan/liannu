//! 解析适配层：解析器语法树 → 结构模型（ADR-0009）。
//!
//! 穷尽匹配，且不做兜底分支：查询体归入「只读三类」之外的全部归为写节点并写明节点
//! 类型名；根语句类型剥掉括号再定，括号内的查询体逐项归类。遍历交给解析器的通用
//! 遍历器，钩子里只做分类或记录，不手工下钻（D12）。
//!
//! 例外（design.md 3.2 第 4 条）：根语句类型与主表直接看语法树，不硬塞进摊平的列表。

use sqlparser::ast::{
    Expr, Function, Ident as PIdent, LockType, ObjectName, ObjectNamePart, Query, Select, SetExpr,
    Statement, TableFactor, Visit, Visitor,
};

use crate::model::{
    BodyKind, FuncCall, Ident, LockStrength, QueryNode, StatementModel, StmtKind, TableKind,
    TableRef, WriteKind,
};

// ── 查询体分类 ──────────────────────────────────────────────

/// 查询体分类。穷尽匹配，没有通配分支——解析器新增查询体种类时编译失败。
fn body_kind(body: &SetExpr) -> BodyKind {
    match body {
        SetExpr::Select(_) => BodyKind::Select,
        SetExpr::Table(_) => BodyKind::Table,
        SetExpr::SetOperation { .. } => BodyKind::SetOperation,
        SetExpr::Query(_) => BodyKind::Subquery,
        SetExpr::Values(_) => BodyKind::Values,
        SetExpr::Insert(_) => BodyKind::Write(WriteKind::Insert),
        SetExpr::Update(_) => BodyKind::Write(WriteKind::Update),
        SetExpr::Delete(_) => BodyKind::Write(WriteKind::Delete),
        SetExpr::Merge(_) => BodyKind::Write(WriteKind::Merge),
    }
}

/// 集合运算分支的集合（不含 Query 分支——它由遍历器照常走到，不重复记）。
/// 解析器把 `A UNION B UNION C` 组成嵌套的 SetOperation，这里递归展开取叶子分支。
fn set_op_leaves(body: &SetExpr) -> Vec<&SetExpr> {
    match body {
        SetExpr::SetOperation { left, right, .. } => {
            let mut out = set_op_leaves(left);
            out.extend(set_op_leaves(right));
            out
        }
        _ => vec![body],
    }
}

/// 根语句类型。括号包裹的语句不能只看最外层：(DELETE … RETURNING …)、(VALUES …)、
/// (TABLE t) 都是解析器接受的写法（0.64.0 实测），按最外层记会全算成只读的子查询。
/// 做法是剥掉括号后按括号内的查询体定类型：没有通配分支，每条路径都点名。
fn root_kind(query: &Query) -> StmtKind {
    match &*query.body {
        SetExpr::Select(_) | SetExpr::Table(_) => StmtKind::Query,
        SetExpr::SetOperation { .. } => StmtKind::SetOperation,
        SetExpr::Values(_) => StmtKind::Values,
        SetExpr::Query(inner) => match root_kind(inner) {
            // 括号里的 SELECT 或 TABLE 简写：只读，对外按子查询计
            StmtKind::Query => StmtKind::Subquery,
            // 括号里的集合运算、VALUES、写语句：类型照实传出去
            other => other,
        },
        // 不带括号的写语句不会以「查询」的形式出现；穷尽起见照实归类
        SetExpr::Insert(_) => StmtKind::Insert,
        SetExpr::Update(_) => StmtKind::Update,
        SetExpr::Delete(_) => StmtKind::Delete,
        SetExpr::Merge(_) => StmtKind::Merge,
    }
}

/// 语句根类型：根语句是查询走 `root_kind`，其余按语句种类归类。
/// 上百个语句变体保留通配分支，但通配分支本身就是拒绝（`StmtKind::Other`）——
/// 安全上要紧的不是「穷尽」这个形式，而是「兜底的方向是拒绝」（code-design 3.2）。
fn stmt_kind(stmt: &Statement) -> StmtKind {
    match stmt {
        Statement::Query(query) => root_kind(query),
        Statement::Insert(_) => StmtKind::Insert,
        Statement::Update { .. } => StmtKind::Update,
        Statement::Delete(_) => StmtKind::Delete,
        Statement::Merge { .. } => StmtKind::Merge,
        // DDL：建、删、改结构（穷举解析器的 Create*/Alter*/Drop* 与 Truncate）
        Statement::CreateTable(_)
        | Statement::CreateVirtualTable { .. }
        | Statement::CreateView { .. }
        | Statement::CreateIndex(_)
        | Statement::CreateSchema { .. }
        | Statement::CreateDatabase { .. }
        | Statement::CreateRole { .. }
        | Statement::CreateSequence { .. }
        | Statement::CreateFunction(_)
        | Statement::CreateProcedure { .. }
        | Statement::CreateTrigger { .. }
        | Statement::CreatePolicy { .. }
        | Statement::CreateType { .. }
        | Statement::CreateDomain { .. }
        | Statement::CreateCollation { .. }
        | Statement::CreateExtension { .. }
        | Statement::CreateMacro { .. }
        | Statement::CreateStage { .. }
        | Statement::CreateServer { .. }
        | Statement::CreateForeignTable { .. }
        | Statement::CreateForeignDataWrapper { .. }
        | Statement::CreateUserMapping { .. }
        | Statement::CreateConnector { .. }
        | Statement::CreateRule { .. }
        | Statement::CreateOperator(_)
        | Statement::CreateOperatorFamily(_)
        | Statement::CreateOperatorClass(_)
        | Statement::CreateTextSearch(_)
        | Statement::CreateAggregate(_)
        | Statement::CreateSecret { .. }
        | Statement::CreateFileFormat { .. }
        | Statement::CreateWarehouse(_)
        | Statement::AlterTable { .. }
        | Statement::AlterSchema { .. }
        | Statement::AlterIndex { .. }
        | Statement::AlterView { .. }
        | Statement::AlterFunction { .. }
        | Statement::AlterType { .. }
        | Statement::AlterCollation { .. }
        | Statement::AlterOperator(_)
        | Statement::AlterOperatorFamily(_)
        | Statement::AlterOperatorClass(_)
        | Statement::AlterTextSearch(_)
        | Statement::AlterRole { .. }
        | Statement::AlterPolicy { .. }
        | Statement::AlterTrigger { .. }
        | Statement::AlterConnector { .. }
        | Statement::AlterSession { .. }
        | Statement::Drop { .. }
        | Statement::DropFunction(_)
        | Statement::DropDomain(_)
        | Statement::DropProcedure { .. }
        | Statement::DropSecret { .. }
        | Statement::DropPolicy { .. }
        | Statement::DropRule { .. }
        | Statement::DropConnector { .. }
        | Statement::DropExtension { .. }
        | Statement::DropOperator(_)
        | Statement::DropOperatorFamily(_)
        | Statement::DropOperatorClass(_)
        | Statement::DropTrigger { .. }
        | Statement::Truncate(_) => StmtKind::Ddl,
        // 事务、授权、复制、管理命令等其余一切：拒绝方向不变，类型词为 other
        _ => StmtKind::Other,
    }
}

/// 剥掉括号后的查询体。
fn effective_body(body: &SetExpr) -> &SetExpr {
    match body {
        SetExpr::Query(inner) => effective_body(&inner.body),
        other => other,
    }
}

/// 最外层有效查询（剥掉括号后）FROM 的首项因子；集合运算与 VALUES 没有主表。
/// 派生表等因子返回 None（guard 的拒绝路径靠它区分）。
fn first_from_factor(query: &Query) -> Option<&TableFactor> {
    let SetExpr::Select(select) = effective_body(&query.body) else {
        return None;
    };
    select.from.first().map(|twj| &twj.relation)
}

// ── 语法树辅助 ──────────────────────────────────────────────

pub(crate) fn ident_of(pi: &PIdent) -> Ident {
    Ident {
        text: pi.value.clone(),
        quoted: pi.quote_style.is_some(),
        span: span_of(pi.span),
    }
}

/// 解析器的 Location 只有 line 与 column（均从 1 计、按字符计），
/// 字节偏移在 engine 侧由字符表换算。line 0 表示空 span，视为取不到。
fn span_of(span: sqlparser::tokenizer::Span) -> Option<(u64, u64, u64, u64)> {
    if span.start.line == 0 || span.end.line == 0 {
        return None;
    }
    Some((
        span.start.line,
        span.start.column,
        span.end.line,
        span.end.column,
    ))
}

pub(crate) fn object_name_parts(name: &ObjectName) -> Vec<Ident> {
    name.0
        .iter()
        .filter_map(|part| match part {
            ObjectNamePart::Identifier(id) => Some(ident_of(id)),
            _ => None,
        })
        .collect()
}

pub(crate) fn table_ref_of(name: &ObjectName) -> TableRef {
    let parts = object_name_parts(name);
    let name = parts.last().cloned().unwrap_or(Ident {
        text: String::new(),
        quoted: false,
        span: None,
    });
    // schema 段取倒数第二段；三段式的 catalog 段单记（schema 作用域对全部限定段从严）
    let schema = if parts.len() >= 2 {
        parts.get(parts.len() - 2).cloned()
    } else {
        None
    };
    let catalog = if parts.len() >= 3 {
        parts.first().cloned()
    } else {
        None
    };
    TableRef {
        catalog,
        schema,
        name,
        kind: TableKind::Base,
        remote: false,
    }
}

fn parts_to_object_name(parts: &[PIdent]) -> ObjectName {
    ObjectName(
        parts
            .iter()
            .map(|i| ObjectNamePart::Identifier(PIdent::new(i.value.clone())))
            .collect(),
    )
}

fn func_call_of(name: &ObjectName) -> FuncCall {
    FuncCall {
        path: object_name_parts(name),
    }
}

// ── 模型构建器 ──────────────────────────────────────────────

struct ModelBuilder<'a> {
    queries: Vec<QueryNode>,
    ctes: Vec<Ident>,
    tables: Vec<TableRef>,
    funcs: Vec<FuncCall>,
    /// 语法树深度（与判定同一次遍历计数，避免第二遍全树扫描）。
    depth: usize,
    max_depth: usize,
    /// 方言包事实：伪列名、远端标记、锁提示（002 D2）。
    pack: &'a crate::dialect::DialectPack,
}

impl<'a> ModelBuilder<'a> {
    fn new(pack: &'a crate::dialect::DialectPack) -> Self {
        Self {
            queries: Vec::new(),
            ctes: Vec::new(),
            tables: Vec::new(),
            funcs: Vec::new(),
            depth: 0,
            max_depth: 0,
            pack,
        }
    }

    fn enter(&mut self) {
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn is_cte_name(&self, name: &str) -> bool {
        let folded = name.to_lowercase();
        self.ctes.iter().any(|c| c.text.to_lowercase() == folded)
    }

    /// 集合运算分支里的写节点：分支不走 pre_visit_query（只有 Query 才走），
    /// 在语句级显式补一遍。这是容器展开，不是下钻：分支里的 Query 仍由遍历器照常
    /// 走到，写体内部的语句还会经 `visit` 全树覆盖。
    fn record_branch_writes(&mut self, query: &Query) {
        if !matches!(&*query.body, SetExpr::SetOperation { .. }) {
            return;
        }
        for branch in set_op_leaves(&query.body) {
            if let BodyKind::Write(kind) = body_kind(branch) {
                self.queries.push(QueryNode {
                    body: BodyKind::Write(kind),
                    into: false,
                    locks: Vec::new(),
                });
            }
        }
    }
}

impl Visitor for ModelBuilder<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        self.enter();
        // CTE 别名（含任意嵌套位置）；先于 body 记录，FROM 里的引用才能命中 Cte
        if let Some(with) = &query.with {
            for cte in &with.cte_tables {
                self.ctes.push(ident_of(&cte.alias.name));
            }
        }
        // 行锁子句在独立字段里，识别它不需要猜写法（design.md D11）
        let locks: Vec<LockStrength> = query
            .locks
            .iter()
            .map(|clause| match clause.lock_type {
                LockType::Update => LockStrength::Update,
                LockType::Share => LockStrength::Share,
            })
            .collect();
        self.queries.push(QueryNode {
            body: body_kind(&query.body),
            into: false,
            locks,
        });
        self.record_branch_writes(query);
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _query: &Query) -> std::ops::ControlFlow<()> {
        self.leave();
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> std::ops::ControlFlow<()> {
        self.enter();
        // INTO 归属当前（最内层）查询节点：先序遍历里最后推入的 Query
        if select.into.is_some() {
            if let Some(node) = self.queries.last_mut() {
                node.into = true;
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_select(&mut self, _select: &Select) -> std::ops::ControlFlow<()> {
        self.leave();
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> std::ops::ControlFlow<()> {
        self.enter();
        if let TableFactor::Table {
            name,
            args,
            with_hints,
            ..
        } = factor
        {
            // SQL Server 的表提示是锁提示（WITH (UPDLOCK)）：记入当前查询节点的
            // 锁清单，由行锁规则拒绝（002 D2；不加规则分支，走数据 + 事实）
            if self.pack.lock_hints && !with_hints.is_empty() {
                if let Some(node) = self.queries.last_mut() {
                    node.locks.push(LockStrength::Update);
                }
            }
            if args.is_none() {
                let mut r = table_ref_of(name);
                // 远端引用标记（Oracle 的 t@dblink：表名含 @ 访问远端库）
                if self.pack.remote_marker && r.name.text.contains('@') {
                    r.remote = true;
                }
                // 名字命中 CTE 别名（折叠比对，带引号也折叠）→ Cte；否则 Base
                if r.schema.is_none() && self.is_cte_name(&r.name.text) {
                    r.kind = TableKind::Cte;
                }
                self.tables.push(r);
            } else {
                // FROM 位置的表函数：表达式钩子看不到它（design.md D12 第 5 条纪律），
                // 既记一笔表引用（Function），也记一笔函数调用
                let mut r = table_ref_of(name);
                if self.pack.remote_marker && r.name.text.contains('@') {
                    r.remote = true;
                }
                r.kind = TableKind::Function;
                self.tables.push(r);
                self.funcs.push(func_call_of(name));
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_table_factor(&mut self, _factor: &TableFactor) -> std::ops::ControlFlow<()> {
        self.leave();
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        self.enter();
        if let Expr::Function(Function { name, .. }) = expr {
            self.funcs.push(func_call_of(name));
        }
        // 序列伪列归一（Oracle 的 seq.NEXTVAL、Snowflake 的 seq.CURRVAL）：伪列在
        // 语法树里是复合标识符不是函数调用——末段命中方言包登记的伪列名时记成
        // 同名函数调用，交给禁止函数规则（002 D2；数据 + 事实，不加规则分支）
        if !self.pack.sequence_pseudo_columns.is_empty() {
            if let Expr::CompoundIdentifier(parts) = expr {
                if let Some(last) = parts.last() {
                    let folded = last.value.to_lowercase();
                    if self
                        .pack
                        .sequence_pseudo_columns
                        .iter()
                        .any(|p| *p == folded)
                    {
                        self.funcs.push(func_call_of(&parts_to_object_name(parts)));
                    }
                }
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_expr(&mut self, _expr: &Expr) -> std::ops::ControlFlow<()> {
        self.leave();
        std::ops::ControlFlow::Continue(())
    }
}

/// 一次遍历建出语句的结构模型（方言包的伪列 / 远端标记 / 锁提示事实在这里用）。
pub(crate) fn build_model(stmt: &Statement, pack: &crate::dialect::DialectPack) -> StatementModel {
    let kind = stmt_kind(stmt);
    let mut builder = ModelBuilder::new(pack);
    let _ = stmt.visit(&mut builder);

    // 主表：最外层有效查询 FROM 的首项。基表与 CTE 名作主表；FROM 表函数
    // 也记进来（kind=Function，guard 的 TABLE_FUNCTION 拒绝路径靠它）；
    // 派生表等其余因子不作主表（None，DERIVED_TABLE 拒绝路径靠它）。
    let main_table = match stmt {
        Statement::Query(query) => first_from_factor(query).and_then(|factor| match factor {
            TableFactor::Table { name, args, .. } => {
                let mut r = table_ref_of(name);
                if pack.remote_marker && r.name.text.contains('@') {
                    r.remote = true;
                }
                if args.is_none() {
                    if r.schema.is_none()
                        && builder
                            .ctes
                            .iter()
                            .any(|c| c.text.to_lowercase() == r.name.text.to_lowercase())
                    {
                        r.kind = TableKind::Cte;
                    }
                    Some(r)
                } else {
                    r.kind = TableKind::Function;
                    Some(r)
                }
            }
            _ => None,
        }),
        _ => None,
    };

    StatementModel {
        kind,
        queries: builder.queries,
        tables: builder.tables,
        funcs: builder.funcs,
        main_table,
        depth: builder.max_depth,
    }
}
