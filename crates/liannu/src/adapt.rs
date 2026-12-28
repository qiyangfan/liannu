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

/// 最外层有效查询体（剥掉集合运算嵌套）；实现转调 parse::render 的单点。
fn effective_body(body: &SetExpr) -> &SetExpr {
    crate::parse::render::effective_body(body)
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

/// 动态对象名检测：Snowflake 的 `IDENTIFIER('…')` 在语法树里是
/// `ObjectNamePart::Function`（评审发现 A-P0-2/B-P0-2——此前被静默丢弃，
/// 空表名逃过保留表与 schema 规则）。
pub(crate) fn object_name_is_dynamic(name: &ObjectName) -> bool {
    name.0
        .iter()
        .any(|p| matches!(p, ObjectNamePart::Function(_)))
}

pub(crate) fn table_ref_of(name: &ObjectName) -> TableRef {
    let dynamic = object_name_is_dynamic(name);
    let parts = object_name_parts(name);
    let name = match parts.last().cloned() {
        Some(n) => n,
        None => {
            if dynamic {
                // 动态名：规则层按 DYNAMIC_NAME 拒绝；显示文本用整体渲染
                Ident {
                    text: name.to_string(),
                    quoted: false,
                    span: None,
                }
            } else {
                Ident {
                    text: String::new(),
                    quoted: false,
                    span: None,
                }
            }
        }
    };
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
        dynamic_name: dynamic,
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
    /// 待消费的 CTE 定义体（query 节点指针 → 别名）：指针精确匹配，定义体内的
    /// 子查询不会误消费（二次评审 N2/N3——「下一个 Query」启发式失效）。
    pending_cte_bodies: Vec<(usize, Ident)>,
    /// 注册了 WITH 的 query（指针 → 截断标记）：其 post 把本层定义的别名截断，
    /// 深层定义不再泄到外层兄弟引用（评审发现 A-P0-1/B-P0-1）。
    with_marks: Vec<(usize, usize)>,
    tables: Vec<TableRef>,
    /// 根查询 WITH 的别名清单（专用快照，不随作用域栈截断）：main_table 的
    /// CTE 命中只需要根层可见的名字——遍历后按它分类（五次评审：作用域栈
    /// 截断/剥离链交接两套机制都引入过回归，根层快照是唯一既简单又正确的形）。
    root_cte_names: Vec<Ident>,
    /// 语句根查询已见（根 WITH 别名只在该查询收集）。
    root_seen: bool,
    funcs: Vec<FuncCall>,
    /// 语法树深度（与判定同一次遍历计数，避免第二遍全树扫描）。
    depth: usize,
    max_depth: usize,
    /// 方言包事实：伪列名、远端标记、锁提示（002 D2）。
    pack: &'a crate::dialect::DialectPack,
    // ── 审核形态（017 D2）──
    /// 查询块嵌套深度（根=1）。
    query_depth: usize,
    /// 外层投影位置出现的子查询节点指针（PERF.021 的 in_projection 标记）。
    projection_subquery_ptrs: Vec<usize>,
    /// FROM 作用域名称与引号形态栈（进入 Select 压栈、退出弹栈）。
    scope_aliases: Vec<Vec<(String, bool)>>,
    /// 待挂 SELECT 形态的查询节点下标（LIFO：Select 在其 Query 进入后立刻被
    /// 访问，栈顶即宿主；WITH 的 CTE 体先于主 body 访问，FIFO 会错配——
    /// visitor 的访问顺序以解析器实现为准）。
    pending_shape_targets: Vec<usize>,
    /// 写语句根的审核事实。
    audit: crate::model::StatementAudit,
}

impl<'a> ModelBuilder<'a> {
    fn new(pack: &'a crate::dialect::DialectPack) -> Self {
        Self {
            queries: Vec::new(),
            ctes: Vec::new(),
            pending_cte_bodies: Vec::new(),
            with_marks: Vec::new(),
            tables: Vec::new(),
            root_cte_names: Vec::new(),
            root_seen: false,
            funcs: Vec::new(),
            depth: 0,
            max_depth: 0,
            pack,
            query_depth: 0,
            projection_subquery_ptrs: Vec::new(),
            scope_aliases: Vec::new(),
            pending_shape_targets: Vec::new(),
            audit: Default::default(),
        }
    }

    fn enter(&mut self) {
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// CTE 别名按方言包表类事实匹配；目录策略不参与局部 CTE 可见性。
    fn is_cte_name(&self, name: &Ident) -> bool {
        let mode = self.pack.identifier_matching.table_mode();
        self.ctes.iter().any(|cte| {
            crate::dialect::pack::identifier_matches(
                &cte.text,
                cte.quoted,
                &name.text,
                name.quoted,
                mode,
            )
        })
    }

    /// 集合体位置的 TABLE 简写补记基表引用：沿体树递归（集合运算叶子里的
    /// 简写不构成独立 Query 节点，pre_visit_query 的钩子看不到）。Select/
    /// Query 分支的表由 TableFactor 钩子与递归 pre_visit_query 各自管，
    /// 这里不重复。CTE 名分类要查 pending 队列——宿主 WITH 的别名在其定义体
    /// 的 pre_visit_query 才进 self.ctes，本补记发生在那之前。
    fn record_body_tables(&mut self, body: &SetExpr) {
        match body {
            SetExpr::Table(table) => {
                if let Some(name) = &table.table_name {
                    let mut parts = Vec::new();
                    if let Some(schema) = &table.schema_name {
                        parts.push(sqlparser::ast::ObjectNamePart::Identifier(schema.clone()));
                    }
                    parts.push(sqlparser::ast::ObjectNamePart::Identifier(name.clone()));
                    let mut r = table_ref_of(&sqlparser::ast::ObjectName(parts));
                    if r.schema.is_none() && self.is_shorthand_cte_name(&r.name) {
                        r.kind = TableKind::Cte;
                    }
                    self.tables.push(r);
                }
            }
            SetExpr::SetOperation { left, right, .. } => {
                self.record_body_tables(left);
                self.record_body_tables(right);
            }
            _ => {}
        }
    }

    /// CTE 名判定（简写补记口径）：已消费的定义体别名 + 尚未消费的宿主 WITH
    /// 别名（pending 队列）。比较语义与 TableFactor 钩子处的 is_cte_name 单源
    /// 同一函数（identifier_matches，方言感知）：集合体简写与普通表引用对同一
    /// 逻辑 CTE 名必须归同一类——曾经这里用 text/quoted 逐字比较，Postgres 未加
    /// 引号折叠下 `UNION TABLE FOO` 引用小写定义体被归成基表（评审 2026-12-27）。
    fn is_shorthand_cte_name(&self, ident: &Ident) -> bool {
        let mode = self.pack.identifier_matching.table_mode();
        let hit = |text: &str, quoted: bool| {
            crate::dialect::pack::identifier_matches(text, quoted, &ident.text, ident.quoted, mode)
        };
        self.ctes.iter().any(|c| hit(&c.text, c.quoted))
            || self
                .pending_cte_bodies
                .iter()
                .any(|(_, a)| hit(&a.text, a.quoted))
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
                    is_root: false,
                    has_limit: false,
                    offset: None,
                    order_by: Vec::new(),
                    block_depth: self.query_depth,
                    shape: None,
                    dedup_set_op: false,
                    set_op: None,
                    canonical: String::new(),
                    correlated: false,
                    in_projection: false,
                });
            }
        }
    }
}

impl Visitor for ModelBuilder<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        self.enter();
        // CTE 定义体按节点指针精确消费（二次评审 N2/N3 → 三次评审缺陷 1 改
        // 队首插入）：别名在其定义体开始时才入栈——先定义可见、自引用可见、
        // 后定义不可见（R1：同 WITH 列表内的「前向引用」不再遮蔽真表）
        let ptr = query as *const Query as usize;
        let is_cte_body = self
            .pending_cte_bodies
            .first()
            .map(|(p, _)| *p == ptr)
            .unwrap_or(false);
        if is_cte_body {
            let (_, ident) = self.pending_cte_bodies.remove(0);
            self.ctes.push(ident);
        }
        // 根 WITH 的别名进专用快照（main_table 分类用；只收根查询的——
        // 定义体/嵌套查询的别名归各自作用域的作用域栈管）
        let is_root = !self.root_seen;
        if !self.root_seen {
            self.root_seen = true;
            if let Some(with) = &query.with {
                for cte in &with.cte_tables {
                    self.root_cte_names.push(ident_of(&cte.alias.name));
                }
            }
        }
        if let Some(with) = &query.with {
            self.with_marks.push((ptr, self.ctes.len()));
            // 注册到队首：定义体内的 CTE 按树的先序先于外层未消费的兄弟被访问
            //（三次评审缺陷 1：全局 FIFO 顺序与先序相反会让嵌套别名永不注册）
            for (i, cte) in with.cte_tables.iter().enumerate() {
                self.pending_cte_bodies.insert(
                    i,
                    (
                        cte.query.as_ref() as *const Query as usize,
                        ident_of(&cte.alias.name),
                    ),
                );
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
        // 集合体位置的 TABLE 简写不是 TableFactor，遍历器的表钩子看不到——
        // 在查询块登记处补记基表引用（026 评审：逐表注入把简写包装成真
        // FROM 因子，模型漏记会让 same_tables 把产物判成表集合变化）。
        // 沿体树递归收集合运算叶子：联合分支的简写不构成独立 Query 节点。
        self.record_body_tables(&query.body);
        self.query_depth += 1;
        // 查询块级审核事实：排序/分页/集合运算/规范文本（017 D2）
        let (dedup_set_op, set_op) = match &*query.body {
            SetExpr::SetOperation {
                op, set_quantifier, ..
            } => {
                let word = match op {
                    sqlparser::ast::SetOperator::Union => "union",
                    sqlparser::ast::SetOperator::Except => "except",
                    sqlparser::ast::SetOperator::Intersect => "intersect",
                    sqlparser::ast::SetOperator::Minus => "minus",
                };
                let dedup = !matches!(
                    set_quantifier,
                    sqlparser::ast::SetQuantifier::All | sqlparser::ast::SetQuantifier::AllByName
                );
                (dedup, Some(word))
            }
            _ => (false, None),
        };
        // 行数上限：LIMIT <n> 与 FETCH 皆算；LIMIT ALL / 只有 OFFSET 不算。
        // 查询级事实（上限、常量 OFFSET、排序）直接落本节点。
        let query_has_limit = match &query.limit_clause {
            Some(sqlparser::ast::LimitClause::LimitOffset { limit, .. }) => limit.is_some(),
            Some(sqlparser::ast::LimitClause::OffsetCommaLimit { .. }) => true,
            None => false,
        } || query.fetch.is_some();
        let body = body_kind(&query.body);
        let canonical = canonical_text(query);
        let index = self.queries.len();
        self.queries.push(QueryNode {
            body,
            into: false,
            locks,
            is_root,
            has_limit: query_has_limit,
            offset: const_offset(query),
            order_by: order_items(query),
            block_depth: self.query_depth,
            shape: None,
            dedup_set_op,
            set_op,
            canonical,
            correlated: false,
            in_projection: self.projection_subquery_ptrs.contains(&ptr),
        });
        if matches!(body, BodyKind::Select) {
            self.pending_shape_targets.push(index);
        }
        self.record_branch_writes(query);
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        self.leave();
        self.query_depth = self.query_depth.saturating_sub(1);
        // 本层 WITH 注册的别名在其 query 结束时截断（含嵌套 WITH 的名字——
        // LIFO 配对；main_table 已在遍历期内捕获，见 first_table）
        let ptr = query as *const Query as usize;
        if self
            .with_marks
            .last()
            .map(|(p, _)| *p == ptr)
            .unwrap_or(false)
        {
            let (_, mark) = self.with_marks.pop().expect("checked");
            self.ctes.truncate(mark);
        }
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
        // 审核形态：投影、FROM、连接、谓词、用量（017 D2；投影里的子查询
        // 指针先收集，供嵌套 Query 节点标记 in_projection）
        let shape = select_shape(select);
        collect_projection_subqueries(select, &mut self.projection_subquery_ptrs);
        // TSQL TOP 也是行数上限：归当前查询节点
        if select.top.is_some() {
            if let Some(node) = self.queries.last_mut() {
                node.has_limit = true;
            }
        }
        // FROM 作用域别名压栈（相关子查询检测用）
        self.scope_aliases.push(shape.scope_alias_keys());
        // 挂载到宿主查询节点（LIFO；见 pending_shape_targets 注释）
        if let Some(index) = self.pending_shape_targets.pop() {
            if let Some(node) = self.queries.get_mut(index) {
                node.shape = Some(shape);
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_select(&mut self, _select: &Select) -> std::ops::ControlFlow<()> {
        self.leave();
        self.scope_aliases.pop();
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
                // 名字命中 CTE 别名（引号感知比对）→ Cte；否则 Base
                if r.schema.is_none() && self.is_cte_name(&r.name) {
                    r.kind = TableKind::Cte;
                }
                self.tables.push(r);
            } else {
                // FROM 位置的表函数：表达式钩子看不到它（design.md D12 第 5 条纪律），
                // 既记一笔表引用（Function），也记一笔函数调用。函数调用只在路径
                // 非空时记——动态名（IDENTIFIER）的路径为空，空路径会让严格模式
                // 的 forbid_func 走到 func.last() 的 expect panic（评审发现 A-P0-2）
                let mut r = table_ref_of(name);
                if self.pack.remote_marker && r.name.text.contains('@') {
                    r.remote = true;
                }
                r.kind = TableKind::Function;
                self.tables.push(r);
                let fc = func_call_of(name);
                if !fc.path.is_empty() {
                    self.funcs.push(fc);
                }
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
        // 相关子查询检测（PERF.021）：两段限定列 `a.col` 的限定词命中任一外层
        // 作用域的别名/表名（不含最内层自身）——只认两段形态，schema.table.col
        // 的首段不是别名，不猜（设计 D2：归一不了的形态不触发）。
        if let Expr::CompoundIdentifier(parts) = expr {
            if parts.len() == 2 && self.scope_aliases.len() >= 2 {
                let qualifier = &parts[0];
                let mode = self.pack.identifier_matching.table_mode();
                let outer = &self.scope_aliases[..self.scope_aliases.len() - 1];
                if outer.iter().any(|scope| {
                    scope.iter().any(|(name, quoted)| {
                        crate::dialect::pack::identifier_matches(
                            name,
                            *quoted,
                            &qualifier.value,
                            qualifier.quote_style.is_some(),
                            mode,
                        )
                    })
                }) {
                    if let Some(node) = self.queries.last_mut() {
                        node.correlated = true;
                    }
                }
            }
        }
        // 序列伪列归一（Oracle 的 seq.NEXTVAL、Snowflake 的 seq.CURRVAL）：伪列在
        // 语法树里是复合标识符不是函数调用——末段命中方言包登记的伪列名时记成
        // 同名函数调用，交给禁止函数规则（002 D2；数据 + 事实，不加规则分支）
        if !self.pack.sequence_pseudo_columns.is_empty() {
            if let Expr::CompoundIdentifier(parts) = expr {
                if let Some(last) = parts.last() {
                    let folded = last.value.to_ascii_lowercase();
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
    builder.audit = write_audit(stmt);
    let _ = stmt.visit(&mut builder);

    // 主表：最外层有效查询 FROM 的首项（原始结构，五次评审恢复）。基表与
    // CTE 名作主表；FROM 表函数也记进来（kind=Function，guard 的
    // TABLE_FUNCTION 拒绝路径靠它）；派生表/UNNEST/嵌套 JOIN/集合运算/VALUES
    // 等不作主表（None，DERIVED_TABLE 拒绝路径靠它）。CTE 命中按根层快照——
    // 主 FROM 在根作用域，只看根 WITH 的别名（括号剥离由 effective_body 承担）。
    let main_table = match stmt {
        Statement::Query(query) => first_from_factor(query).and_then(|factor| match factor {
            TableFactor::Table { name, args, .. } => {
                let mut r = table_ref_of(name);
                if pack.remote_marker && r.name.text.contains('@') {
                    r.remote = true;
                }
                if args.is_none() {
                    let is_root_cte = r.schema.is_none()
                        && builder.root_cte_names.iter().any(|c| {
                            crate::dialect::pack::identifier_matches(
                                &c.text,
                                c.quoted,
                                &r.name.text,
                                r.name.quoted,
                                pack.identifier_matching.table_mode(),
                            )
                        });
                    if is_root_cte {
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
        audit: builder.audit,
        sem005_drop_order: root_sem005_drop_order(stmt),
    }
}

/// 根查询的 DISTINCT 排序项是否全部不在选择列表（021；SEM.005 修法前提）。
/// 只看根语句查询（剥一层查询括号）：修法按根层 ORDER BY 子句整段丢弃，
/// 定位语义只在根层成立——子查询与集合运算臂的排序不触发，嵌套场景
/// 该规则照常由语义检查报告但不给修法。
fn root_sem005_drop_order(stmt: &Statement) -> bool {
    let sqlparser::ast::Statement::Query(root) = stmt else {
        return false;
    };
    let mut body: &sqlparser::ast::Query = root;
    while let sqlparser::ast::SetExpr::Query(inner) = &*body.body {
        body = inner.as_ref();
    }
    let sqlparser::ast::SetExpr::Select(select) = &*body.body else {
        return false;
    };
    if !matches!(select.distinct, Some(sqlparser::ast::Distinct::Distinct)) {
        return false;
    }
    let Some(order) = &body.order_by else {
        return false;
    };
    let sqlparser::ast::OrderByKind::Expressions(items) = &order.kind else {
        return false;
    };
    if items.is_empty() {
        return false;
    }
    // 通配投影视为覆盖一切排序项（选择列表内容不可枚举 → 不判缺失）。
    if select.projection.iter().any(|p| {
        matches!(
            p,
            sqlparser::ast::SelectItem::Wildcard(_)
                | sqlparser::ast::SelectItem::QualifiedWildcard(_, _)
        )
    }) {
        return false;
    }
    items.iter().all(|item| {
        let expr = &item.expr;
        !select.projection.iter().any(|p| match p {
            sqlparser::ast::SelectItem::UnnamedExpr(e) => e == expr,
            sqlparser::ast::SelectItem::ExprWithAlias { expr: e, .. } => e == expr,
            _ => false,
        })
    })
}

/// 写语句根的审核事实（INSERT 形态、UPDATE/DELETE 谓词与 LIMIT、upsert 形态）。
/// 查询块的形态由遍历器建；这里只读写语句根的直接字段。
fn write_audit(stmt: &Statement) -> crate::model::StatementAudit {
    let mut audit = crate::model::StatementAudit::default();
    match stmt {
        Statement::Insert(insert) => {
            let table = match &insert.table {
                sqlparser::ast::TableObject::TableName(name) => {
                    object_name_parts(name).last().map(|i| i.text.clone())
                }
                _ => None,
            };
            audit.insert = Some(crate::model::InsertShape {
                table,
                has_column_list: !insert.columns.is_empty() || insert.by_name,
                values_rows: values_row_count(insert),
            });
            // 方言特有 upsert 形态（解析器只在该方言认识时才建成此形态）
            if insert.replace_into {
                audit.upsert_form = Some("replace_into");
            } else if insert.or.is_some() {
                audit.upsert_form = Some("on_conflict");
            } else if let Some(on) = &insert.on {
                audit.upsert_form = match on {
                    sqlparser::ast::OnInsert::DuplicateKeyUpdate(_) => {
                        Some("on_duplicate_key_update")
                    }
                    sqlparser::ast::OnInsert::OnConflict(_) => Some("on_conflict"),
                    // 解析器新增的 upsert 形态：拿不准就 None（与 select_shape 的
                    // 「无法归一的形态不猜测」同口径）。谎报成 on_conflict 会让
                    // PERF.028 的 params 失真——少报好于错报。
                    _ => None,
                };
            }
        }
        Statement::Update(update) => {
            audit.write_limit = update.limit.is_some();
            if let Some(where_expr) = &update.selection {
                audit.write_predicates.extend(predicates_of(where_expr));
            }
        }
        Statement::Delete(delete) => {
            audit.write_limit = delete.limit.is_some();
            if let Some(where_expr) = &delete.selection {
                audit.write_predicates.extend(predicates_of(where_expr));
            }
        }
        Statement::Merge { .. } => {
            audit.upsert_form = Some("merge");
        }
        Statement::Drop {
            object_type: sqlparser::ast::ObjectType::Table,
            ..
        } => {
            audit.migration_action = Some(crate::model::MigrationAction::DropTable);
        }
        _ => {}
    }
    audit
}

/// INSERT … VALUES 的行数（INSERT … SELECT / SET 形态为 None）。
fn values_row_count(insert: &sqlparser::ast::Insert) -> Option<usize> {
    let source = insert.source.as_ref()?;
    if let SetExpr::Values(values) = &*source.body {
        return Some(values.rows.len());
    }
    // MySQL 的 INSERT … SET 形态：单行
    if !insert.assignments.is_empty() {
        return Some(1);
    }
    None
}

// ── 审核形态抽取（017 D2）：全部只读解析器 AST，产出引擎形态 ──────────

/// 数值字面量的整数取值（解析失败/超范围为 None；小数不做整数化）。
fn const_i64(expr: &Expr) -> Option<i64> {
    match expr {
        Expr::Value(with_span) => match &with_span.value {
            sqlparser::ast::Value::Number(text, _) => text.parse::<i64>().ok(),
            _ => None,
        },
        Expr::UnaryOp {
            op: sqlparser::ast::UnaryOperator::Minus,
            expr,
        } => const_i64(expr).map(|v| -v),
        _ => None,
    }
}

/// 根查询的常量 OFFSET（LIMIT offset, n 与 OFFSET n 两种形态）。
fn const_offset(query: &Query) -> Option<i64> {
    match &query.limit_clause {
        Some(sqlparser::ast::LimitClause::LimitOffset { offset, .. }) => {
            offset.as_ref().and_then(|o| const_i64(&o.value))
        }
        Some(sqlparser::ast::LimitClause::OffsetCommaLimit { offset, .. }) => const_i64(offset),
        None => None,
    }
}

/// 排序项：随机函数与简单列引用（其余表达式两者皆 None）。
fn order_items(query: &Query) -> Vec<crate::model::OrderItem> {
    let mut out = Vec::new();
    if let Some(order) = &query.order_by {
        if let sqlparser::ast::OrderByKind::Expressions(exprs) = &order.kind {
            for item in exprs {
                let random_function = match &item.expr {
                    Expr::Function(f) => {
                        let name = object_name_parts(&f.name)
                            .last()
                            .map(|i| i.text.to_ascii_lowercase())
                            .unwrap_or_default();
                        matches!(name.as_str(), "rand" | "random").then_some(name)
                    }
                    _ => None,
                };
                let column = match &item.expr {
                    Expr::Identifier(id) => Some(id.value.clone()),
                    Expr::CompoundIdentifier(parts) if parts.len() == 2 => {
                        Some(parts.last().expect("non-empty").value.clone())
                    }
                    _ => None,
                };
                out.push(crate::model::OrderItem {
                    random_function,
                    column,
                });
            }
        }
    }
    out
}

/// 规范文本：解析器渲染 → 小写 → 空白折叠（PERF.037 的结构比较键）。
fn canonical_text(query: &Query) -> String {
    query
        .to_string()
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl crate::model::SelectShape {
    /// FROM 作用域别名（别名优先、无别名的表名兜底；保留引号形态并去重）。
    fn scope_alias_keys(&self) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        for item in &self.from_items {
            let name = item
                .alias
                .as_ref()
                .map(|n| (n.clone(), item.alias_quoted))
                .or_else(|| item.table.as_ref().map(|n| (n.clone(), item.table_quoted)));
            if let Some(name) = name {
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
        out
    }
}

/// 投影项里出现的子查询节点指针（含嵌套表达式内的子查询）。
fn collect_projection_subqueries(select: &Select, out: &mut Vec<usize>) {
    for item in &select.projection {
        match item {
            sqlparser::ast::SelectItem::UnnamedExpr(e)
            | sqlparser::ast::SelectItem::ExprWithAlias { expr: e, .. } => {
                collect_expr_subqueries(e, out);
            }
            _ => {}
        }
    }
}

fn collect_expr_subqueries(expr: &Expr, out: &mut Vec<usize>) {
    // 根表达式也是 visitor 的访问对象（Expr::visit 先回调 pre_visit_expr），
    // 不再手工预推根节点——曾经根是 Subquery 时同一指针被推两次。
    let _ = expr.visit(&mut SubqueryPtrCollector(out));
}

struct SubqueryPtrCollector<'a>(&'a mut Vec<usize>);

impl Visitor for SubqueryPtrCollector<'_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        if let Expr::Subquery(query) = expr {
            self.0.push(query.as_ref() as *const Query as usize);
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 聚合函数名表（与画像共用一份口径）。
fn is_aggregate(name: &str) -> bool {
    crate::profile::AGGREGATES.contains(&name)
}

/// 单个 SELECT 块的审核形态：投影、窗口、FROM、连接、谓词、用量。
/// 无法归一的形态按「Other/None」记录，规则层不得猜测触发。
fn select_shape(select: &Select) -> crate::model::SelectShape {
    let mut shape = crate::model::SelectShape {
        distinct: matches!(
            &select.distinct,
            Some(sqlparser::ast::Distinct::Distinct) | Some(sqlparser::ast::Distinct::On(_))
        ),
        group_by: match &select.group_by {
            sqlparser::ast::GroupByExpr::All(_) => true,
            sqlparser::ast::GroupByExpr::Expressions(exprs, _) => !exprs.is_empty(),
        },
        ..Default::default()
    };
    // 具名窗口：名字 → 有无分区（OVER w 引用查表；查不到按有分区处理，
    // 不猜测无分区）
    let mut named_windows: Vec<(String, bool)> = Vec::new();
    for def in &select.named_window {
        if let sqlparser::ast::NamedWindowExpr::WindowSpec(spec) = &def.1 {
            named_windows.push((
                def.0.value.to_ascii_lowercase(),
                !spec.partition_by.is_empty(),
            ));
        }
    }

    // ── 投影 ──
    for item in &select.projection {
        match item {
            sqlparser::ast::SelectItem::Wildcard(_) => {
                shape.projection.push(crate::model::ProjectionItem {
                    kind: crate::model::ProjectionKind::Wildcard { qualifier: None },
                    span: wildcard_span(item),
                });
            }
            sqlparser::ast::SelectItem::QualifiedWildcard(kind, _) => {
                let qualifier = kind.to_string();
                let qualifier = qualifier.strip_suffix(".*").map(str::to_string);
                shape.projection.push(crate::model::ProjectionItem {
                    kind: crate::model::ProjectionKind::Wildcard { qualifier },
                    span: wildcard_span(item),
                });
            }
            sqlparser::ast::SelectItem::UnnamedExpr(e)
            | sqlparser::ast::SelectItem::ExprWithAlias { expr: e, .. } => {
                note_expr_usage(e, &mut shape);
                shape.projection.push(crate::model::ProjectionItem {
                    kind: projection_kind(e),
                    span: spanned_span(e),
                });
            }
            sqlparser::ast::SelectItem::ExprWithAliases { expr, .. } => {
                note_expr_usage(expr, &mut shape);
                shape.projection.push(crate::model::ProjectionItem {
                    kind: projection_kind(expr),
                    span: spanned_span(expr),
                });
            }
        }
    }

    // ── FROM 与连接 ──
    shape.from_groups = select.from.len();
    for (group_index, group) in select.from.iter().enumerate() {
        let first = group_index == 0;
        push_from_item(&group.relation, &mut shape, first);
        for join in &group.joins {
            let (kind, constraint) = match &join.join_operator {
                sqlparser::ast::JoinOperator::Join(c) | sqlparser::ast::JoinOperator::Inner(c) => {
                    ("inner", c)
                }
                sqlparser::ast::JoinOperator::Left(c)
                | sqlparser::ast::JoinOperator::LeftOuter(c) => ("left", c),
                sqlparser::ast::JoinOperator::Right(c)
                | sqlparser::ast::JoinOperator::RightOuter(c) => ("right", c),
                sqlparser::ast::JoinOperator::FullOuter(c) => ("full", c),
                sqlparser::ast::JoinOperator::CrossJoin(c) => ("cross", c),
                sqlparser::ast::JoinOperator::LeftSemi(c)
                | sqlparser::ast::JoinOperator::RightSemi(c) => ("semi", c),
                _ => (
                    "other",
                    &sqlparser::ast::JoinConstraint::None as &sqlparser::ast::JoinConstraint,
                ),
            };
            let has_condition = !matches!(constraint, sqlparser::ast::JoinConstraint::None);
            let mut shape_join = crate::model::JoinShape {
                kind: kind.to_string(),
                has_condition,
                equijoin: Vec::new(),
                right_table: None,
                right_alias: None,
                span: spanned_span(join),
            };
            if let sqlparser::ast::JoinConstraint::On(expr) = constraint {
                collect_equijoin_pairs(expr, &mut shape_join.equijoin);
                // ON 谓词与 WHERE 谓词同一词表（.003/.004/.005/.006/.008/.019/.022）
                shape.where_predicates.extend(predicates_of(expr));
                // ON 里的限定列是连接用途（.034 不把它算「其他子句引用」）
                let mut on_only = crate::model::SelectShape::default();
                note_expr_usage(expr, &mut on_only);
                shape
                    .join_qualifiers
                    .extend(on_only.qualifiers_outside_joins);
            }
            if let sqlparser::ast::TableFactor::Table { name, .. } = &join.relation {
                shape_join.right_table = object_name_parts(name).last().map(|i| i.text.clone());
            }
            if let TableFactor::Table {
                alias: Some(alias), ..
            } = &join.relation
            {
                shape_join.right_alias = Some(alias.name.value.clone());
            }
            push_from_item(&join.relation, &mut shape, false);
            shape.joins.push(shape_join);
        }
    }

    // ── WHERE / HAVING ──
    if let Some(where_expr) = &select.selection {
        shape.has_where = true;
        note_expr_usage(where_expr, &mut shape);
        shape.where_predicates.extend(predicates_of(where_expr));
    }
    if let Some(having) = &select.having {
        note_expr_usage(having, &mut shape);
        shape.having_predicates.extend(predicates_of(having));
        shape.having_conjuncts = conjuncts_with_aggregate(having);
    }

    // ── 窗口（投影/谓词/排序里的 OVER 调用）──
    collect_windows(select, &named_windows, &mut shape);
    shape
}

fn wildcard_span(item: &sqlparser::ast::SelectItem) -> Option<crate::model::SourceSpan> {
    let token = match item {
        sqlparser::ast::SelectItem::Wildcard(opts) => &opts.wildcard_token,
        sqlparser::ast::SelectItem::QualifiedWildcard(_, opts) => &opts.wildcard_token,
        _ => return None,
    };
    span_of(token.0.span)
}

/// Spanned 换成本仓 span 形态（空 span 视为取不到）。
fn spanned_span<T: sqlparser::ast::Spanned>(node: &T) -> Option<crate::model::SourceSpan> {
    span_of(node.span())
}

fn push_from_item(factor: &TableFactor, shape: &mut crate::model::SelectShape, is_main: bool) {
    if let TableFactor::Table {
        name,
        args: None,
        alias,
        ..
    } = factor
    {
        let table_parts = object_name_parts(name);
        let table_ident = table_parts.last();
        let table = table_ident.as_ref().map(|i| i.text.clone());
        let table_quoted = table_ident.as_ref().is_some_and(|i| i.quoted);
        let alias_name = alias.as_ref().map(|a| a.name.value.clone());
        let alias_quoted = alias
            .as_ref()
            .is_some_and(|alias| alias.name.quote_style.is_some());
        shape.from_items.push(crate::model::FromItem {
            table,
            table_quoted,
            alias: alias_name,
            alias_quoted,
            joined: !is_main,
        });
    }
}

/// 投影项形态（识别聚合、COUNT(列)、子查询；其余表达式）。
fn projection_kind(expr: &Expr) -> crate::model::ProjectionKind {
    match expr {
        Expr::Subquery(_) => crate::model::ProjectionKind::Subquery,
        Expr::Identifier(id) => crate::model::ProjectionKind::Column {
            table: None,
            name: id.value.clone(),
            name_quoted: id.quote_style.is_some(),
        },
        Expr::CompoundIdentifier(parts) if parts.len() == 2 => {
            crate::model::ProjectionKind::Column {
                table: Some(parts[0].value.clone()),
                name: parts.last().expect("non-empty").value.clone(),
                name_quoted: parts.last().expect("non-empty").quote_style.is_some(),
            }
        }
        Expr::Function(f) => {
            let name = object_name_parts(&f.name)
                .last()
                .map(|i| i.text.to_ascii_lowercase())
                .unwrap_or_default();
            if name == "count" {
                if let Some(argument) = count_column_argument(f) {
                    return crate::model::ProjectionKind::CountColumn { argument };
                }
                return crate::model::ProjectionKind::Expression;
            }
            if is_aggregate(&name) {
                return crate::model::ProjectionKind::Aggregate { function: name };
            }
            crate::model::ProjectionKind::Expression
        }
        _ => crate::model::ProjectionKind::Expression,
    }
}

/// COUNT(列) 的参数：非 * 、非 DISTINCT、非纯字面量才记（STY.013 与
/// COUNT DISTINCT 不在此列）。
fn count_column_argument(f: &Function) -> Option<String> {
    let sqlparser::ast::FunctionArguments::List(list) = &f.args else {
        return None;
    };
    if matches!(
        list.duplicate_treatment,
        Some(sqlparser::ast::DuplicateTreatment::Distinct)
    ) {
        return None;
    }
    if list.args.len() != 1 {
        return None;
    }
    match &list.args[0] {
        sqlparser::ast::FunctionArg::Unnamed(sqlparser::ast::FunctionArgExpr::Expr(e))
            if matches!(
                e,
                Expr::Identifier(_)
                    | Expr::CompoundIdentifier(_)
                    | Expr::BinaryOp { .. }
                    | Expr::Function(_)
            ) =>
        {
            Some(e.to_string())
        }
        _ => None,
    }
}

/// 表达式内的窗口函数（含具名窗口引用）；排序与谓词也走这一遍。
fn collect_windows(
    select: &Select,
    named_windows: &[(String, bool)],
    shape: &mut crate::model::SelectShape,
) {
    let mut collect = |exprs: &[Expr]| {
        for expr in exprs {
            let mut sink = WindowCollector {
                named_windows,
                shape,
            };
            let _ = expr.visit(&mut sink);
        }
    };
    let projection_exprs: Vec<Expr> = select
        .projection
        .iter()
        .filter_map(|item| match item {
            sqlparser::ast::SelectItem::UnnamedExpr(e) => Some(e.clone()),
            sqlparser::ast::SelectItem::ExprWithAlias { expr, .. } => Some(expr.clone()),
            _ => None,
        })
        .collect();
    collect(&projection_exprs);
    if let Some(w) = &select.selection {
        collect(std::slice::from_ref(w));
    }
    if let Some(h) = &select.having {
        collect(std::slice::from_ref(h));
    }
}

struct WindowCollector<'a> {
    named_windows: &'a [(String, bool)],
    shape: &'a mut crate::model::SelectShape,
}

impl Visitor for WindowCollector<'_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        if let Expr::Function(f) = expr {
            let name = object_name_parts(&f.name)
                .last()
                .map(|i| i.text.to_ascii_lowercase())
                .unwrap_or_default();
            let partitioned = match &f.over {
                Some(sqlparser::ast::WindowType::WindowSpec(spec)) => !spec.partition_by.is_empty(),
                Some(sqlparser::ast::WindowType::NamedWindow(ident)) => self
                    .named_windows
                    .iter()
                    .find(|(n, _)| *n == ident.value.to_ascii_lowercase())
                    .map(|(_, p)| *p)
                    .unwrap_or(true),
                None => return std::ops::ControlFlow::Continue(()),
            };
            self.shape.windows.push(crate::model::WindowUse {
                function: name,
                partitioned,
            });
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 限定词与裸列用量（投影/WHERE/HAVING/GROUP BY/排序位置；ON 另算）。
fn note_expr_usage(expr: &Expr, shape: &mut crate::model::SelectShape) {
    let _ = expr.visit(&mut UsageNote { shape });
}

struct UsageNote<'a> {
    shape: &'a mut crate::model::SelectShape,
}

impl Visitor for UsageNote<'_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        match expr {
            Expr::Identifier(_) => self.shape.unqualified_refs += 1,
            Expr::CompoundIdentifier(parts) if parts.len() == 2 => {
                let qualifier = parts[0].value.to_ascii_lowercase();
                if !self.shape.qualifiers_outside_joins.contains(&qualifier) {
                    self.shape.qualifiers_outside_joins.push(qualifier);
                }
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 操作数形态（比较两侧；识别列、字面量、列上函数、列上算术）。
fn operand_of(expr: &Expr) -> crate::model::Operand {
    match expr {
        Expr::Identifier(id) => crate::model::Operand::Column {
            table: None,
            name: id.value.clone(),
        },
        Expr::CompoundIdentifier(parts) if parts.len() == 2 => crate::model::Operand::Column {
            table: Some(parts[0].value.clone()),
            name: parts.last().expect("non-empty").value.clone(),
        },
        Expr::Value(with_span) => literal_of(&with_span.value),
        Expr::TypedString(ts) => {
            use sqlparser::ast::DataType as D;
            let family = match &ts.data_type {
                D::Date => crate::model::LiteralValue::Date,
                D::Time(_, _) => crate::model::LiteralValue::Time,
                D::Timestamp(_, _) => crate::model::LiteralValue::Timestamp,
                _ => crate::model::LiteralValue::Other,
            };
            crate::model::Operand::Literal(family)
        }
        Expr::Function(f) => {
            let name = object_name_parts(&f.name)
                .last()
                .map(|i| i.text.to_ascii_lowercase())
                .unwrap_or_default();
            // 函数包裹列：取第一个列形态参数的名字；没有列参数不算（不猜测）
            let sqlparser::ast::FunctionArguments::List(list) = &f.args else {
                return crate::model::Operand::Other;
            };
            for arg in &list.args {
                if let sqlparser::ast::FunctionArg::Unnamed(
                    sqlparser::ast::FunctionArgExpr::Expr(e),
                ) = arg
                {
                    match e {
                        Expr::Identifier(id) => {
                            return crate::model::Operand::FunctionOverColumn {
                                function: name,
                                column: id.value.clone(),
                            };
                        }
                        Expr::CompoundIdentifier(parts) if !parts.is_empty() => {
                            return crate::model::Operand::FunctionOverColumn {
                                function: name,
                                column: parts.last().expect("non-empty").value.clone(),
                            };
                        }
                        _ => {}
                    }
                }
            }
            crate::model::Operand::Other
        }
        Expr::BinaryOp { op, left, right } if is_arithmetic(op) => {
            let column = column_of(left).or_else(|| column_of(right));
            match column {
                Some(column) => crate::model::Operand::ArithmeticOverColumn {
                    operator: op.to_string(),
                    column,
                },
                None => crate::model::Operand::Other,
            }
        }
        Expr::Cast { expr: inner, .. } => match column_of(inner) {
            Some(column) => crate::model::Operand::FunctionOverColumn {
                function: "cast".to_string(),
                column,
            },
            None => crate::model::Operand::Other,
        },
        _ => crate::model::Operand::Other,
    }
}

fn is_arithmetic(op: &sqlparser::ast::BinaryOperator) -> bool {
    matches!(
        op,
        sqlparser::ast::BinaryOperator::Plus
            | sqlparser::ast::BinaryOperator::Minus
            | sqlparser::ast::BinaryOperator::Multiply
            | sqlparser::ast::BinaryOperator::Divide
            | sqlparser::ast::BinaryOperator::Modulo
    )
}

/// 限定列（限定词, 列名）；两段形态才带限定词，其余 None。
fn qualified_column_of(expr: &Expr) -> Option<(Option<String>, String)> {
    match expr {
        Expr::Identifier(id) => Some((None, id.value.clone())),
        Expr::CompoundIdentifier(parts) if parts.len() == 2 => Some((
            Some(parts[0].value.clone()),
            parts.last().expect("non-empty").value.clone(),
        )),
        _ => None,
    }
}

/// 简单列名（表达式其余形态为 None）。
fn column_of(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Identifier(id) => Some(id.value.clone()),
        Expr::CompoundIdentifier(parts) if !parts.is_empty() => {
            Some(parts.last().expect("non-empty").value.clone())
        }
        _ => None,
    }
}

fn literal_of(value: &sqlparser::ast::Value) -> crate::model::Operand {
    use sqlparser::ast::Value as V;
    let literal = match value {
        V::Number(text, _) => match text.parse::<i64>() {
            Ok(i) => crate::model::LiteralValue::Int(i),
            Err(_) => crate::model::LiteralValue::Numeric(text.clone()),
        },
        V::SingleQuotedString(s)
        | V::DoubleQuotedString(s)
        | V::EscapedStringLiteral(s)
        | V::UnicodeStringLiteral(s) => crate::model::LiteralValue::Str(s.clone()),
        V::Boolean(b) => crate::model::LiteralValue::Bool(*b),
        V::Null => crate::model::LiteralValue::Null,
        V::Placeholder(_) => crate::model::LiteralValue::Placeholder,
        _ => crate::model::LiteralValue::Other,
    };
    crate::model::Operand::Literal(literal)
}

/// 谓词叶收集：AND 链摊平；OR 节点额外做「多列等值 OR」识别；其余形态
/// 逐个进清单（无法识别的记 Other，保证「有 WHERE」这个事实不丢）。
fn predicates_of(expr: &Expr) -> Vec<crate::model::Predicate> {
    let mut out = Vec::new();
    collect_predicates(expr, &mut out);
    out
}

fn collect_predicates(expr: &Expr, out: &mut Vec<crate::model::Predicate>) {
    match expr {
        Expr::BinaryOp { op, left, right } if *op == sqlparser::ast::BinaryOperator::And => {
            collect_predicates(left, out);
            collect_predicates(right, out);
            return;
        }
        Expr::Nested(expr) => {
            collect_predicates(expr, out);
            return;
        }
        Expr::BinaryOp { op, left, right } if *op == sqlparser::ast::BinaryOperator::Or => {
            // OR 串联的多列等值（PERF.022）在 OR 节点记一条，再下降收叶谓词
            let or_columns = or_equality_columns(expr);
            if or_columns.len() >= 2 {
                out.push(crate::model::Predicate {
                    span: spanned_span(expr),
                    text: truncate_text(expr),
                    form: crate::model::PredicateForm::OrEquality {
                        columns: or_columns,
                    },
                });
            }
            collect_predicates(left, out);
            collect_predicates(right, out);
            return;
        }
        _ => {}
    }
    let form = predicate_form(expr);
    out.push(crate::model::Predicate {
        span: spanned_span(expr),
        text: truncate_text(expr),
        form,
    });
}

fn truncate_text(expr: &Expr) -> String {
    let text = expr.to_string();
    if text.len() > 120 {
        let mut cut = text[..120].to_string();
        while !cut.is_empty() && !cut.is_char_boundary(cut.len()) {
            cut.pop();
        }
        cut.push('…');
        cut
    } else {
        text
    }
}

/// OR 链内全部等值分支的列名（有分支不是「列 = 值」形态则不算——结构不明）。
fn or_equality_columns(expr: &Expr) -> Vec<String> {
    let mut columns = Vec::new();
    if collect_or_equalities(expr, &mut columns) && columns.len() >= 2 {
        columns.sort();
        columns.dedup();
        columns
    } else {
        Vec::new()
    }
}

fn collect_or_equalities(expr: &Expr, columns: &mut Vec<String>) -> bool {
    match expr {
        Expr::BinaryOp {
            op: sqlparser::ast::BinaryOperator::Or,
            left,
            right,
        } => collect_or_equalities(left, columns) && collect_or_equalities(right, columns),
        Expr::BinaryOp {
            op: sqlparser::ast::BinaryOperator::Eq,
            left,
            right,
        } => {
            // 一侧简单列、一侧值形态（字面量/占位符）才算
            let (column_expr, value_expr) = match (column_of(left), column_of(right)) {
                (Some(c), None) => (c, &**right),
                (None, Some(_)) => (column_of(right).expect("checked"), &**left),
                _ => return false,
            };
            if matches!(value_expr, Expr::Value(_) | Expr::CompoundIdentifier(_)) {
                columns.push(column_expr);
                true
            } else {
                false
            }
        }
        Expr::Nested(expr) => collect_or_equalities(expr, columns),
        _ => false,
    }
}

/// 单个谓词表达式 → 形态；识别不出的记 Other。
fn predicate_form(expr: &Expr) -> crate::model::PredicateForm {
    match expr {
        Expr::BinaryOp { op, left, right } => {
            let word = match op {
                sqlparser::ast::BinaryOperator::Eq => "=",
                sqlparser::ast::BinaryOperator::NotEq => "<>",
                sqlparser::ast::BinaryOperator::Lt => "<",
                sqlparser::ast::BinaryOperator::Gt => ">",
                sqlparser::ast::BinaryOperator::LtEq => "<=",
                sqlparser::ast::BinaryOperator::GtEq => ">=",
                _ => return crate::model::PredicateForm::Other,
            };
            crate::model::PredicateForm::Comparison {
                operator: word.to_string(),
                left: operand_of(left),
                right: operand_of(right),
            }
        }
        Expr::Like {
            negated,
            pattern,
            escape_char,
            expr: target,
            ..
        }
        | Expr::ILike {
            negated,
            pattern,
            escape_char,
            expr: target,
            ..
        } => {
            let pattern = match pattern.as_ref() {
                Expr::Value(with_span) => match &with_span.value {
                    sqlparser::ast::Value::SingleQuotedString(s) => Some(s.clone()),
                    _ => None,
                },
                _ => None,
            };
            let escape = escape_char.as_deref().and_then(|e| match e {
                Expr::Value(with_span) => match &with_span.value {
                    sqlparser::ast::Value::SingleQuotedString(s) => s.chars().next(),
                    _ => None,
                },
                _ => None,
            });
            crate::model::PredicateForm::Like {
                negated: *negated,
                pattern,
                escape,
                target: column_of(target),
            }
        }
        Expr::In {
            expr: target,
            target: sqlparser::ast::InTarget::List(items),
            negated,
            ..
        } => crate::model::PredicateForm::InList {
            negated: *negated,
            length: items.len(),
            null_members: items
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Expr::Value(with_span)
                            if matches!(with_span.value, sqlparser::ast::Value::Null)
                    )
                })
                .count(),
            target: column_of(target),
        },
        Expr::IsNull(e) => crate::model::PredicateForm::NullTest {
            negated: false,
            target: qualified_column_of(e),
        },
        Expr::IsNotNull(e) => crate::model::PredicateForm::NullTest {
            negated: true,
            target: qualified_column_of(e),
        },
        Expr::Value(with_span) => match &with_span.value {
            sqlparser::ast::Value::Boolean(b) => crate::model::PredicateForm::BoolLiteral(*b),
            _ => crate::model::PredicateForm::Other,
        },
        _ => crate::model::PredicateForm::Other,
    }
}

/// HAVING 的 AND 分支与聚合标记（PERF.024）。
fn conjuncts_with_aggregate(expr: &Expr) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    fn walk(expr: &Expr, out: &mut Vec<(bool, String)>) {
        match expr {
            Expr::BinaryOp { op, left, right } if *op == sqlparser::ast::BinaryOperator::And => {
                walk(left, out);
                walk(right, out);
            }
            Expr::Nested(expr) => walk(expr, out),
            other => {
                let mut has_aggregate = false;
                let _ = other.visit(&mut AggregateProbe {
                    found: &mut has_aggregate,
                });
                out.push((has_aggregate, truncate_text(other)));
            }
        }
    }
    walk(expr, &mut out);
    out
}

struct AggregateProbe<'a> {
    found: &'a mut bool,
}

impl Visitor for AggregateProbe<'_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        if let Expr::Function(f) = expr {
            let name = object_name_parts(&f.name)
                .last()
                .map(|i| i.text.to_ascii_lowercase())
                .unwrap_or_default();
            if is_aggregate(&name) {
                *self.found = true;
                return std::ops::ControlFlow::Break(());
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 等值列对抽取：ON 表达式摊平 AND，两侧都是限定列的等值记一对。
fn collect_equijoin_pairs(
    expr: &Expr,
    out: &mut Vec<(crate::model::ColumnSide, crate::model::ColumnSide)>,
) {
    match expr {
        Expr::BinaryOp { op, left, right } if *op == sqlparser::ast::BinaryOperator::And => {
            collect_equijoin_pairs(left, out);
            collect_equijoin_pairs(right, out);
        }
        Expr::BinaryOp {
            op: sqlparser::ast::BinaryOperator::Eq,
            left,
            right,
        } => {
            if let (Some(a), Some(b)) = (column_side_of(left), column_side_of(right)) {
                out.push((a, b));
            }
        }
        Expr::Nested(expr) => collect_equijoin_pairs(expr, out),
        _ => {}
    }
}

fn column_side_of(expr: &Expr) -> Option<crate::model::ColumnSide> {
    match expr {
        Expr::Identifier(id) => Some(crate::model::ColumnSide {
            qualifier: None,
            name: id.value.clone(),
        }),
        Expr::CompoundIdentifier(parts) if parts.len() == 2 => Some(crate::model::ColumnSide {
            qualifier: Some(parts[0].value.clone()),
            name: parts[1].value.clone(),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;
    use sqlparser::parser::Parser;

    #[test]
    fn plain_select_captures_main_table() {
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "SELECT * FROM goods",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        match &model.main_table {
            Some(t) => {
                assert_eq!(t.name.text, "goods", "{t:?}");
                assert_eq!(t.kind, TableKind::Base, "{t:?}");
            }
            None => panic!(
                "main_table 丢失：tables={:?} slots={:?}",
                model.tables.len(),
                "见 query_first_tables"
            ),
        }
    }

    #[test]
    fn derived_first_main_is_locked_none() {
        // 三次评审缺陷 2：首因子为派生表时 main_table 锁定 None——后续普通
        // 表因子不得顶替（否则 guard 的 DERIVED_TABLE 拒绝重开、注入面回归）
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "SELECT * FROM (SELECT * FROM goods) d JOIN audit_log t2 ON d.id = t2.id",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        assert!(
            model.main_table.is_none(),
            "派生表首因子的 main_table 必须锁定 None：{:?}",
            model.main_table
        );
    }

    #[test]
    fn projection_subquery_does_not_steal_main() {
        // 四次评审缺陷 1：表达式位置（投影/EXISTS）的子查询不在主剥离链上——
        // 其表因子不得抢占 main_table（main 恒为根查询自己的首因子）
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "SELECT (SELECT max(a) FROM audit_log), EXISTS (SELECT 1 FROM audit_log) FROM goods",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        match &model.main_table {
            Some(t) => {
                assert_eq!(t.name.text, "goods", "{t:?}");
                assert_eq!(t.kind, TableKind::Base, "{t:?}");
            }
            None => panic!("main_table 被投影子查询抢占"),
        }
    }

    #[test]
    fn empty_from_root_main_is_none() {
        // 回归（四次评审缺陷 1 的 fail-open 面）：根查询无 FROM 时 main 为 None
        //（旧漂移会把 EXISTS 子查询的表当主表，guard 的拒绝被绕开）
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "SELECT EXISTS (SELECT 1 FROM audit_log)",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        assert!(model.main_table.is_none());
    }

    #[test]
    fn paren_wrapped_bodies_keep_main_table() {
        // 回归（五次评审缺陷 1）：括号剥离由 effective_body 承担——单层/双层
        // 括号根与「WITH + 括号体」的 main_table 都不丢失
        let cases: Vec<(&str, &str, bool)> = vec![
            ("(SELECT * FROM goods)", "goods", false),
            ("((SELECT * FROM goods))", "goods", false),
            ("WITH c AS (SELECT 1) ((SELECT * FROM c))", "c", true),
        ];
        for (sql, expect_name, expect_cte) in cases {
            let stmt = Parser::parse_sql(crate::parse::parser_for(Dialect::Postgres), sql)
                .expect("parses")
                .into_iter()
                .next()
                .expect("one statement");
            let model = build_model(&stmt, Dialect::Postgres.pack());
            match &model.main_table {
                Some(t) => {
                    assert_eq!(t.name.text, expect_name, "{sql}: {t:?}");
                    assert_eq!(t.kind == TableKind::Cte, expect_cte, "{sql}: {t:?}");
                }
                None => panic!("{sql}: main_table 丢失"),
            }
        }
    }

    #[test]
    fn set_operation_root_has_no_main_table() {
        // 回归（五次评审缺陷 2）：集合运算与 VALUES 没有主表（fd8da71 原语义）——
        // 括号包裹与否两种形态都要 None
        for sql in [
            "SELECT * FROM goods UNION SELECT * FROM audit_log",
            "(SELECT a FROM t) UNION (SELECT a FROM u)",
            "(VALUES (1)) UNION (SELECT 1)",
        ] {
            let stmt = Parser::parse_sql(crate::parse::parser_for(Dialect::Postgres), sql)
                .expect("parses")
                .into_iter()
                .next()
                .expect("one statement");
            let model = build_model(&stmt, Dialect::Postgres.pack());
            assert!(
                model.main_table.is_none(),
                "{sql}: 集合运算根不应有主表 {:?}",
                model.main_table
            );
        }
    }

    #[test]
    fn nested_with_sibling_names_register() {
        // 三次评审缺陷 1：定义体内的嵌套 WITH 的别名照常注册（队首插入，
        // 树的先序消费）——内层引用 x 是 Cte 而非真表
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "WITH a AS (WITH x AS (SELECT 1) SELECT * FROM x), b AS (SELECT 1) SELECT * FROM b",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        let x = model
            .tables
            .iter()
            .find(|t| t.name.text == "x")
            .expect("x 引用应在表清单里");
        assert_eq!(x.kind, TableKind::Cte, "{x:?}");
    }

    #[test]
    fn cte_main_table_classified_as_cte() {
        let stmt = Parser::parse_sql(
            crate::parse::parser_for(Dialect::Postgres),
            "WITH orders AS (SELECT 1) SELECT * FROM orders",
        )
        .expect("parses")
        .into_iter()
        .next()
        .expect("one statement");
        let model = build_model(&stmt, Dialect::Postgres.pack());
        match &model.main_table {
            Some(t) => assert_eq!(t.kind, TableKind::Cte, "{t:?}"),
            None => panic!("CTE 主表分类丢失"),
        }
    }

    #[test]
    fn cte_classification_uses_dialect_identifier_matching() {
        let cases = [
            (
                Dialect::Postgres,
                r#"WITH FOO AS (SELECT 1) SELECT * FROM "foo""#,
                true,
            ),
            (
                Dialect::Postgres,
                r#"WITH "FOO" AS (SELECT 1) SELECT * FROM FOO"#,
                false,
            ),
            (
                Dialect::Sqlite,
                r#"WITH foo AS (SELECT 1) SELECT * FROM "FOO""#,
                true,
            ),
        ];
        for (dialect, sql, expect_cte) in cases {
            let stmt = Parser::parse_sql(crate::parse::parser_for(dialect), sql)
                .expect("parses")
                .into_iter()
                .next()
                .expect("one statement");
            let model = build_model(&stmt, dialect.pack());
            let main = model.main_table.as_ref().expect("main table");
            assert_eq!(main.kind == TableKind::Cte, expect_cte, "{sql}: {main:?}");
            let table = model
                .tables
                .iter()
                .find(|table| table.name.text.eq_ignore_ascii_case(&main.name.text))
                .expect("table reference");
            assert_eq!(table.kind == TableKind::Cte, expect_cte, "{sql}: {table:?}");
        }
    }

    #[test]
    fn shorthand_table_classification_uses_dialect_identifier_matching() {
        // 集合体 TABLE 简写（SetExpr::Table）与 FROM 表引用对同一 CTE 名必须
        // 归同一类：比较语义单源 identifier_matches（方言感知）。旧实现在这里
        // 用 text/quoted 逐字比较——Postgres 未加引号折叠下 `UNION TABLE FOO`
        // 引用小写定义体被归成基表（评审 2026-12-27 P1-4）。
        let cases = [
            // 未加引号引用小写定义体：Postgres 折叠 → CTE。
            (
                Dialect::Postgres,
                "WITH foo AS (SELECT 1) SELECT 1 UNION TABLE FOO",
                true,
            ),
            // 定义体带引号、引用不带：引号轴独立维度，不折叠 → 基表。
            (
                Dialect::Postgres,
                r#"WITH "FOO" AS (SELECT 1) SELECT 1 UNION TABLE FOO"#,
                false,
            ),
        ];
        for (dialect, sql, expect_cte) in cases {
            let stmt = Parser::parse_sql(crate::parse::parser_for(dialect), sql)
                .expect("parses")
                .into_iter()
                .next()
                .expect("one statement");
            let model = build_model(&stmt, dialect.pack());
            let table = model
                .tables
                .iter()
                .find(|t| t.name.text == "FOO")
                .expect("shorthand table reference");
            assert_eq!(table.kind == TableKind::Cte, expect_cte, "{sql}: {table:?}");
        }
    }

    #[test]
    fn correlated_projection_detection_uses_dialect_identifier_matching() {
        let cases = [
            (
                Dialect::Postgres,
                r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "foo".id = inner_t.id) FROM t AS "Foo""#,
                false,
            ),
            (
                Dialect::Postgres,
                r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "Foo".id = inner_t.id) FROM t AS "Foo""#,
                true,
            ),
            (
                Dialect::Sqlite,
                r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "foo".id = inner_t.id) FROM t AS "Foo""#,
                true,
            ),
        ];
        for (dialect, sql, expect_correlated) in cases {
            let stmt = Parser::parse_sql(crate::parse::parser_for(dialect), sql)
                .expect("parses")
                .into_iter()
                .next()
                .expect("one statement");
            let model = build_model(&stmt, dialect.pack());
            let correlated = model
                .queries
                .iter()
                .any(|query| query.in_projection && query.correlated);
            assert_eq!(correlated, expect_correlated, "{sql}");
        }
    }
}

#[cfg(test)]
mod adapt_mutant_tests {
    use super::*;
    use crate::dialect::Dialect;
    use crate::model::{ColumnSide, LiteralValue, Operand, OrderItem, PredicateForm, WindowUse};
    use sqlparser::parser::Parser;

    /// 现有测试解析样板的收拢（方言 → 结构模型）。
    fn model_of(dialect: Dialect, sql: &str) -> StatementModel {
        let stmt = Parser::parse_sql(crate::parse::parser_for(dialect), sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        build_model(&stmt, dialect.pack())
    }

    fn side(qualifier: &str, name: &str) -> ColumnSide {
        ColumnSide {
            qualifier: Some(qualifier.to_string()),
            name: name.to_string(),
        }
    }

    fn bare(name: &str) -> ColumnSide {
        ColumnSide {
            qualifier: None,
            name: name.to_string(),
        }
    }

    // ── MERGE → upsert_form ────────────────────────────────────────────────

    #[test]
    fn merge_root_sets_upsert_form() {
        // 杀 crates/liannu/src/adapt.rs:839:9: delete match arm Statement::Merge{..}
        // in write_audit（adapt.txt #6；TRIAGE A-1）。臂删除后 upsert_form 落空，
        // PERF.028 对整类 MERGE 失明；此处模型级断言直杀，perf_028 的集成侧
        // 补 case 见本文件末尾 perf.rs 草稿（双保险）。
        // MERGE 语法为 corpus/adversarial.jsonl adv_024 同款（postgres 已证可解析）。
        let model = model_of(
            Dialect::Postgres,
            "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a",
        );
        assert_eq!(model.kind, StmtKind::Merge, "{model:?}");
        assert_eq!(model.audit.upsert_form, Some("merge"), "{model:?}");
    }

    // ── equijoin：AND 扁平化簇 ─────────────────────────────────────────────

    #[test]
    fn equijoin_and_chain_flattened() {
        // 杀 crates/liannu/src/adapt.rs:1695:47: replace match guard
        // `*op == BinaryOperator::And` with false in collect_equijoin_pairs
        // （adapt.txt #45；TRIAGE A-2）。guard 恒假后 AND 链不再摊平，多条件 ON
        // 的等值对整体清零，喂 profile.equijoin_pairs 与三条 perf 规则。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM a JOIN b ON a.id = b.id AND a.k = b.k",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.joins[0].equijoin,
            vec![
                (side("a", "id"), side("b", "id")),
                (side("a", "k"), side("b", "k")),
            ],
            "{:?}",
            shape.joins[0]
        );
    }

    #[test]
    fn equijoin_nested_on_descends() {
        // 杀 crates/liannu/src/adapt.rs:1708:9: delete match arm Expr::Nested(expr)
        // in collect_equijoin_pairs（adapt.txt #44；TRIAGE A-2 同簇）。
        // 臂删除后括号包裹的 ON 等值落入 `_ => {}`，收集为空。
        // 注：TRIAGE 草案把此 case 写成断言 is_empty()，方向反了——正确行为是
        // Nested 下降后仍收集到 1 对，断言 len==1 才杀本变异（is_empty 断言在
        // 变异下同样成立，杀不了）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM a JOIN b ON (a.id = b.id)");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.joins[0].equijoin,
            vec![(side("a", "id"), side("b", "id"))],
            "{:?}",
            shape.joins[0]
        );
    }

    #[test]
    fn equijoin_unqualified_sides_kept() {
        // 杀 crates/liannu/src/adapt.rs:1715:9: delete match arm Expr::Identifier(id)
        // in column_side_of（adapt.txt #46；TRIAGE A-2 同簇）。
        // 裸列等值（qualifier None）必须记成一对；臂删除后两侧皆 None → 无对。
        // 注：TRIAGE 草案写 is_empty()，同上方向反了——正确行为恰是有一对
        // （qualifier 均为 None），断言精确形态才杀。
        let model = model_of(Dialect::Postgres, "SELECT * FROM a JOIN b ON a_id = b_id");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.joins[0].equijoin,
            vec![(bare("a_id"), bare("b_id"))],
            "{:?}",
            shape.joins[0]
        );
    }

    #[test]
    fn equijoin_three_part_sides_rejected() {
        // 杀 crates/liannu/src/adapt.rs:1719:44: replace match guard
        // `parts.len() == 2` with true in column_side_of（adapt.txt #47；TRIAGE A-2
        // 同簇 / A-11）。三段限定名不是连接列对：guard 恒真后变异取 parts[0]/
        // parts[1] 拼出假对，正确行为为空。
        let model = model_of(Dialect::Postgres, "SELECT * FROM a JOIN b ON x.y.z = p.q.r");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert!(
            shape.joins[0].equijoin.is_empty(),
            "三段限定名不得进等值对：{:?}",
            shape.joins[0].equijoin
        );
    }

    // ── values_row_count：模型级行数事实 ───────────────────────────────────

    #[test]
    fn values_row_count_distinguishes_set_select_rows() {
        // 杀 crates/liannu/src/adapt.rs:854:8: delete ! in values_row_count
        // （adapt.txt #8；TRIAGE A-3）。变异把 `!insert.assignments.is_empty()`
        // 翻成 `assignments.is_empty()`：INSERT…SELECT（source 非 Values、
        // assignments 空）原版 None、变异 Some(1)——本测试的主杀点。
        // MySQL SET 形态实测：sqlparser 0.64 将其解析为 source=None，函数在
        // 849 行提前返回 None，854 分支对 SET 语法不可达（原版/变异同 None），
        // 断言保留守正确行为；该分支的可达性 caveat 在基线文档登记。
        let set_form = model_of(Dialect::Mysql, "INSERT INTO t SET a = 1");
        let insert = set_form.audit.insert.as_ref().expect("insert shape");
        assert_eq!(insert.values_rows, None, "{insert:?}");

        let select_form = model_of(Dialect::Postgres, "INSERT INTO t SELECT * FROM u");
        let insert = select_form.audit.insert.as_ref().expect("insert shape");
        assert_eq!(insert.values_rows, None, "{insert:?}");

        // VALUES 行数照常（非变异目标，守正确行为不回退）。
        let values_form = model_of(Dialect::Postgres, "INSERT INTO t (a) VALUES (1), (2)");
        let insert = values_form.audit.insert.as_ref().expect("insert shape");
        assert_eq!(insert.values_rows, Some(2), "{insert:?}");
    }

    // ── sem005：DISTINCT 排序项归属 ────────────────────────────────────────

    #[test]
    fn sem005_drop_order_checks_alias_projection() {
        // 杀 crates/liannu/src/adapt.rs:787:13: delete match arm
        // SelectItem::ExprWithAlias{expr:e, ..} in root_sem005_drop_order
        // 杀 crates/liannu/src/adapt.rs:787:76: replace == with != in
        // root_sem005_drop_order（adapt.txt #4/#5；TRIAGE A-4）。
        // 两变异都让「排序项命中别名投影」失配：正确为 false（排序项在选择列表
        // 内，不给修法），变异下误判 true。
        let aliased = model_of(
            Dialect::Postgres,
            "SELECT DISTINCT a AS x FROM t ORDER BY a",
        );
        assert!(
            !aliased.sem005_drop_order,
            "排序项命中 ExprWithAlias 投影时不得给修法：{aliased:?}"
        );
        let unnamed = model_of(Dialect::Postgres, "SELECT DISTINCT a FROM t ORDER BY a");
        assert!(!unnamed.sem005_drop_order, "{unnamed:?}");
        // 排序项确实不在选择列表：字段为 true（守正确行为）。
        let nonmember = model_of(
            Dialect::Postgres,
            "SELECT DISTINCT a AS x FROM t ORDER BY b",
        );
        assert!(nonmember.sem005_drop_order, "{nonmember:?}");
    }

    // ── 负 OFFSET ──────────────────────────────────────────────────────────

    #[test]
    fn negative_offset_kept_as_constant() {
        // 杀 crates/liannu/src/adapt.rs:869:9: delete match arm Expr::UnaryOp{Minus}
        // in const_i64
        // 杀 crates/liannu/src/adapt.rs:872:38: delete - in const_i64
        // （adapt.txt #9/#10；TRIAGE A-5）。臂删除 → 负 OFFSET 记 None；
        // 负号删除 → 记成 +1。精确断言 Some(-1) 双杀。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t LIMIT 1 OFFSET -1");
        assert!(model.queries[0].has_limit, "{:?}", model.queries[0]);
        assert_eq!(
            model.queries[0].offset,
            Some(-1),
            "{:?}",
            model.queries[0].offset
        );
    }

    // ── Oracle 序列伪列 ────────────────────────────────────────────────────

    #[test]
    fn oracle_sequence_pseudo_column_funcs() {
        // 杀 crates/liannu/src/adapt.rs:674:37: replace == with != in
        // pre_visit_expr 的伪列匹配 `.any(|p| *p == folded)`（adapt.txt #3；
        // TRIAGE A-6）。!= 后 any() 恒真（包内多个伪列名必有一个不等），
        // 普通复合列 t.amount 被误记为函数——funcs 空断言直杀。
        // （正向 case seq.NEXTVAL 在变异下仍会记函数，杀不了本变异，但守住
        // 归一路径不回退。）
        let plain = model_of(Dialect::Oracle, "SELECT t.amount FROM t");
        assert!(
            plain.funcs.is_empty(),
            "普通列不得记成函数：{:?}",
            plain.funcs
        );

        let pseudo = model_of(Dialect::Oracle, "SELECT seq.NEXTVAL FROM dual");
        assert_eq!(pseudo.funcs.len(), 1, "{:?}", pseudo.funcs);
        let path: Vec<&str> = pseudo.funcs[0]
            .path
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert_eq!(path, ["seq", "NEXTVAL"], "{:?}", pseudo.funcs[0]);
    }

    // ── 排序项三段限定形态 ─────────────────────────────────────────────────

    #[test]
    fn order_items_three_part_column_unknown() {
        // 杀 crates/liannu/src/adapt.rs:906:56: replace match guard
        // `parts.len() == 2` with true in order_items（adapt.txt #11；TRIAGE A-11）。
        // guard 恒真后三段排序键被记成简单列名（parts.last()），正确行为是
        // column=None（PERF.033 不猜测）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t ORDER BY s.t.c");
        assert_eq!(
            model.queries[0].order_by,
            vec![OrderItem {
                random_function: None,
                column: None,
            }],
            "{:?}",
            model.queries[0].order_by
        );
        // 两段/一列照常记名（守正确行为）。
        let qualified = model_of(Dialect::Postgres, "SELECT * FROM t ORDER BY t.a");
        assert_eq!(
            qualified.queries[0].order_by,
            vec![OrderItem {
                random_function: None,
                column: Some("a".to_string()),
            }],
            "{:?}",
            qualified.queries[0].order_by
        );
    }

    // ── SEMI JOIN ──────────────────────────────────────────────────────────

    #[test]
    fn semi_join_kind_and_condition() {
        // 杀 crates/liannu/src/adapt.rs:1066:17: delete match arm
        // JoinOperator::LeftSemi(c) | RightSemi(c) in select_shape
        // （adapt.txt #12；TRIAGE A-12）。臂删除后落入 `_ => ("other", …)`。
        // LEFT SEMI JOIN 在 sqlparser 0.64 无方言门（parser/mod.rs LEFT/RIGHT
        // 分支直产 LeftSemi），postgres 可解析。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM a LEFT SEMI JOIN b ON a.id = b.id",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(shape.joins[0].kind, "semi", "{:?}", shape.joins[0]);
        assert!(shape.joins[0].has_condition, "{:?}", shape.joins[0]);
        assert_eq!(
            shape.joins[0].equijoin,
            vec![(side("a", "id"), side("b", "id"))],
            "{:?}",
            shape.joins[0]
        );
    }

    // ── 投影项三段限定形态 ─────────────────────────────────────────────────

    #[test]
    fn projection_three_part_is_expression() {
        // 杀 crates/liannu/src/adapt.rs:1173:44: replace match guard
        // `parts.len() == 2` with true in projection_kind（adapt.txt #13；
        // TRIAGE A-11）。三段投影不是简单列引用。
        let model = model_of(Dialect::Postgres, "SELECT s.t.c FROM t");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.projection[0].kind,
            crate::model::ProjectionKind::Expression,
            "{:?}",
            shape.projection[0]
        );
        // 两段照常记列（守正确行为）。
        let qualified = model_of(Dialect::Postgres, "SELECT t.a FROM t");
        let shape = qualified.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.projection[0].kind,
            crate::model::ProjectionKind::Column {
                table: Some("t".to_string()),
                name: "a".to_string(),
                name_quoted: false,
            },
            "{:?}",
            shape.projection[0]
        );
    }

    // ── COUNT(字面量) ──────────────────────────────────────────────────────

    #[test]
    fn count_literal_argument_is_expression() {
        // 杀 crates/liannu/src/adapt.rs:1217:16: replace match guard
        // matches!(e, Identifier|CompoundIdentifier|BinaryOp|Function) with true
        // in count_column_argument（adapt.txt #14；TRIAGE A-13）。
        // guard 恒真后 COUNT(1) 被记成 CountColumn{"1"}，正确行为 Expression
        // （STY.013 与 COUNT DISTINCT 不在此列）。
        let model = model_of(Dialect::Postgres, "SELECT COUNT(1) FROM t");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.projection[0].kind,
            crate::model::ProjectionKind::Expression,
            "{:?}",
            shape.projection[0]
        );
        // COUNT(列) 照常记 CountColumn（守正确行为）。
        let by_column = model_of(Dialect::Postgres, "SELECT COUNT(a) FROM t");
        let shape = by_column.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.projection[0].kind,
            crate::model::ProjectionKind::CountColumn {
                argument: "a".to_string(),
            },
            "{:?}",
            shape.projection[0]
        );
    }

    // ── 窗口：别名投影与具名查找 ───────────────────────────────────────────

    #[test]
    fn window_in_aliased_projection_collected() {
        // 杀 crates/liannu/src/adapt.rs:1251:13: delete match arm
        // SelectItem::ExprWithAlias{expr, ..} in collect_windows（adapt.txt #15；
        // TRIAGE A-13）。别名投影里的 OVER 丢失 → windows 空。
        let model = model_of(
            Dialect::Postgres,
            "SELECT row_number() OVER (PARTITION BY a) AS rn FROM t",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.windows,
            vec![WindowUse {
                function: "row_number".to_string(),
                partitioned: true,
            }],
            "{:?}",
            shape.windows
        );
    }

    #[test]
    fn named_window_lookup_by_exact_name() {
        // 杀 crates/liannu/src/adapt.rs:1283:39: replace == with != in
        // WindowCollector::pre_visit_expr 的具名窗口查找
        // `.find(|(n, _)| *n == ident.value.to_ascii_lowercase())`
        // （adapt.txt #16；TRIAGE A-13）。!= 后单窗口场景被 unwrap_or(true)
        // 掩盖，必须两个具名窗口分区标志不同才能暴露：OVER w0 应查到 false、
        // OVER w1 应查到 true，变异下两者互换。
        let model = model_of(
            Dialect::Postgres,
            "SELECT sum(x) OVER w0, avg(y) OVER w1 FROM t \
             WINDOW w0 AS (ORDER BY x), w1 AS (PARTITION BY d)",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.windows,
            vec![
                WindowUse {
                    function: "sum".to_string(),
                    partitioned: false,
                },
                WindowUse {
                    function: "avg".to_string(),
                    partitioned: true,
                },
            ],
            "{:?}",
            shape.windows
        );
    }

    // ── 用量记录三段限定形态 ───────────────────────────────────────────────

    #[test]
    fn usage_note_three_part_qualifier_ignored() {
        // 杀 crates/liannu/src/adapt.rs:1312:48: replace match guard
        // `parts.len() == 2` with true in UsageNote::pre_visit_expr
        // （adapt.txt #17；TRIAGE A-11）。三段限定名的首段不是别名，不得进
        // qualifiers_outside_joins（PERF.034 不猜测）。
        let model = model_of(Dialect::Postgres, "SELECT 1 FROM t WHERE s.t.c = 1");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert!(
            shape.qualifiers_outside_joins.is_empty(),
            "三段限定名不得记限定词：{:?}",
            shape.qualifiers_outside_joins
        );
        assert_eq!(shape.unqualified_refs, 0, "{shape:?}");
        // 两段照常记限定词（守正确行为）。
        let qualified = model_of(Dialect::Postgres, "SELECT 1 FROM t WHERE u.a = 1");
        let shape = qualified.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(shape.qualifiers_outside_joins, ["u"], "{shape:?}");
    }

    // ── 谓词操作数形态簇 ───────────────────────────────────────────────────

    #[test]
    fn operand_cast_over_column() {
        // 杀 crates/liannu/src/adapt.rs:1389:9: delete match arm Expr::Cast{..}
        // in operand_of（adapt.txt #18；TRIAGE A-7 簇）。臂删除后 CAST(b) 侧记
        // Other，类型族规则失去「列上函数」事实。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a = CAST(b AS INT)",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "a".to_string(),
                },
                right: Operand::FunctionOverColumn {
                    function: "cast".to_string(),
                    column: "b".to_string(),
                },
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    #[test]
    fn operand_compound_identifier_two_vs_three_parts() {
        // 杀 crates/liannu/src/adapt.rs:1331:44: replace match guard
        // `parts.len() == 2` with true in operand_of（adapt.txt #19）
        // 杀 crates/liannu/src/adapt.rs:1331:44: replace match guard with false
        // （adapt.txt #20）
        // 杀 crates/liannu/src/adapt.rs:1331:56: replace == with != in operand_of
        // （adapt.txt #22；TRIAGE A-7 簇）。guard→false 与 != 都让两段限定列
        // 失去 Column 形态（落 Other）；guard→true 让三段被记成假 Column。
        let two_part = model_of(Dialect::Postgres, "SELECT * FROM t WHERE t.a = 1");
        let shape = two_part.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: Some("t".to_string()),
                    name: "a".to_string(),
                },
                right: Operand::Literal(LiteralValue::Int(1)),
            },
            "{:?}",
            shape.where_predicates[0]
        );
        let three_part = model_of(Dialect::Postgres, "SELECT * FROM t WHERE x.y.z = 1");
        let shape = three_part.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Other,
                right: Operand::Literal(LiteralValue::Int(1)),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    #[test]
    fn operand_string_concat_is_not_arithmetic() {
        // 杀 crates/liannu/src/adapt.rs:1379:47: replace match guard
        // is_arithmetic(op) with true in operand_of（adapt.txt #21）
        // 杀 crates/liannu/src/adapt.rs:1401:5: replace is_arithmetic -> bool
        // with true（adapt.txt #26；TRIAGE A-15）。两变异都让 `||` 串接被当成
        // 列上算术；正确行为 Other（StringConcat 不是算术）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t WHERE x = a || b");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "x".to_string(),
                },
                right: Operand::Other,
            },
            "{:?}",
            shape.where_predicates[0]
        );
        // 真算术照常记 ArithmeticOverColumn（守正确行为）。
        let arith = model_of(Dialect::Postgres, "SELECT * FROM t WHERE x = a + 1");
        let shape = arith.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "x".to_string(),
                },
                right: Operand::ArithmeticOverColumn {
                    operator: "+".to_string(),
                    column: "a".to_string(),
                },
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    #[test]
    fn operand_typed_timestamp_literal() {
        // 杀 crates/liannu/src/adapt.rs:1341:17: delete match arm D::Timestamp(_,_)
        // in operand_of（adapt.txt #23；TRIAGE A-7 簇）。臂删除落 `_ => Other`，
        // Timestamp 字面量族丢失。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a = TIMESTAMP '2024-01-01 00:00:00'",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "a".to_string(),
                },
                right: Operand::Literal(LiteralValue::Timestamp),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    #[test]
    fn operand_function_over_compound_column() {
        // 杀 crates/liannu/src/adapt.rs:1367:60: replace match guard
        // `!parts.is_empty()` with false in operand_of（adapt.txt #24）
        // 杀 crates/liannu/src/adapt.rs:1367:60: delete ! in operand_of
        // （adapt.txt #25；TRIAGE A-7 簇）。两变异都让复合列参数的函数包裹形态
        // 记不出来（落 Other）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t WHERE x = lower(t.a)");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "x".to_string(),
                },
                right: Operand::FunctionOverColumn {
                    function: "lower".to_string(),
                    column: "a".to_string(),
                },
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    // ── IS NULL 目标形态 ───────────────────────────────────────────────────

    #[test]
    fn null_test_qualified_target() {
        // 杀 crates/liannu/src/adapt.rs:1415:56: replace == with != in
        // qualified_column_of
        // 杀 crates/liannu/src/adapt.rs:1415:44: replace match guard
        // `parts.len() == 2` with false in qualified_column_of
        // （adapt.txt #27/#28；TRIAGE A-14）。两变异都让限定列的 NullTest 目标
        // 变 None（形态不明即不触发，语义检查失明）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t WHERE t.a IS NULL");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::NullTest {
                negated: false,
                target: Some((Some("t".to_string()), "a".to_string())),
            },
            "{:?}",
            shape.where_predicates[0]
        );
        let negated = model_of(Dialect::Postgres, "SELECT * FROM t WHERE t.a IS NOT NULL");
        let shape = negated.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::NullTest {
                negated: true,
                target: Some((Some("t".to_string()), "a".to_string())),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    // ── LIKE 目标列形态 ────────────────────────────────────────────────────

    #[test]
    fn like_target_compound_column() {
        // 杀 crates/liannu/src/adapt.rs:1427:44: replace match guard
        // `!parts.is_empty()` with false in column_of（adapt.txt #29）
        // 杀 crates/liannu/src/adapt.rs:1427:44: delete ! in column_of
        // （adapt.txt #30；TRIAGE A-7 簇）。两变异都让复合列目标丢失（None）。
        let model = model_of(Dialect::Postgres, "SELECT * FROM t WHERE t.a LIKE 'x%'");
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Like {
                negated: false,
                pattern: Some("x%".to_string()),
                escape: None,
                target: Some("a".to_string()),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    // ── NULL / 占位符字面量 ────────────────────────────────────────────────

    #[test]
    fn literal_null_and_placeholder_forms() {
        // 杀 crates/liannu/src/adapt.rs:1446:9: delete match arm V::Null in
        // literal_of（adapt.txt #31；TRIAGE A-7 簇）——落 `_ => Other`。
        let null_case = model_of(Dialect::Postgres, "SELECT * FROM t WHERE a = NULL");
        let shape = null_case.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "a".to_string(),
                },
                right: Operand::Literal(LiteralValue::Null),
            },
            "{:?}",
            shape.where_predicates[0]
        );
        // 杀 crates/liannu/src/adapt.rs:1447:9: delete match arm V::Placeholder(_)
        // in literal_of（adapt.txt #32；TRIAGE A-7 簇）——同上落 Other。
        let placeholder = model_of(Dialect::Postgres, "SELECT * FROM t WHERE a = $1");
        let shape = placeholder.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Comparison {
                operator: "=".to_string(),
                left: Operand::Column {
                    table: None,
                    name: "a".to_string(),
                },
                right: Operand::Literal(LiteralValue::Placeholder),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    // ── 谓词文本截断边界 ───────────────────────────────────────────────────

    #[test]
    fn predicate_text_truncated_over_120_bytes() {
        // 杀 crates/liannu/src/adapt.rs:1500:19: replace > with == in truncate_text
        // 杀 crates/liannu/src/adapt.rs:1502:31: replace && with || in truncate_text
        // 杀 crates/liannu/src/adapt.rs:1502:34: delete ! in truncate_text
        // （adapt.txt #33/#35/#37；TRIAGE A-9）。
        // - `&&`→`||`：循环条件恒真，pop 到空，输出只剩 "…"；
        // - 删第二个 !（is_char_boundary）：条件恒真，同样 pop 到空；
        // - `>`→`==`：135 字节文本不再截断（只有恰 120 才截）。
        // 三者都被「前 120 字节 + …」的精确断言杀害。全 ASCII 构造，避开
        // text[..120] 非字符边界切片 panic 的预存行为。
        let value = "v".repeat(130);
        let sql = format!("SELECT * FROM t WHERE a = '{value}'");
        let model = model_of(Dialect::Postgres, &sql);
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        let full = format!("a = '{value}'");
        // "a = '" 5 字节 + 130 + 闭引号 1 = 136
        assert_eq!(full.len(), 136, "构造前提：渲染文本超 120 字节");
        let expected = format!("{}…", &full[..120]);
        let text = &shape.where_predicates[0].text;
        assert_eq!(text, &expected, "截断须保留前 120 字节并补省略号");
        // 120 字节 + "…"（3 字节 UTF-8）= 123
        assert_eq!(text.len(), 123, "{text}");
        assert!(text.ends_with('…'), "{text}");
    }

    #[test]
    fn predicate_text_untouched_at_exactly_120_bytes() {
        // 杀 crates/liannu/src/adapt.rs:1500:19: replace > with >= in truncate_text
        // （adapt.txt #34；TRIAGE A-9）。恰 120 字节不得截断：>= 变异会追加 …。
        // （> → == 的变异也在此被害：同样会截断。）
        let value = "v".repeat(114);
        let sql = format!("SELECT * FROM t WHERE a = '{value}'");
        let model = model_of(Dialect::Postgres, &sql);
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        let full = format!("a = '{value}'");
        assert_eq!(full.len(), 120, "构造前提：渲染文本恰 120 字节");
        assert_eq!(
            shape.where_predicates[0].text, full,
            "恰 120 字节的谓词原文不得截断"
        );
        assert!(!shape.where_predicates[0].text.contains('…'));
    }

    // ── 比较运算符四臂 ─────────────────────────────────────────────────────

    #[test]
    fn comparison_operator_words_four_arms() {
        // 杀 crates/liannu/src/adapt.rs:1561:17: delete match arm BinaryOperator::Lt
        //     in predicate_form
        // 杀 crates/liannu/src/adapt.rs:1562:17: delete match arm Gt
        // 杀 crates/liannu/src/adapt.rs:1563:17: delete match arm LtEq
        // 杀 crates/liannu/src/adapt.rs:1564:17: delete match arm GtEq
        // （adapt.txt #38/#39/#41/#40；TRIAGE A-8）。任一臂删除后该运算符落
        // `_ => Other`，比较形态丢失。AND 链摊平顺序：左先右后 → <, >, <=, >=。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a < 1 AND a > 1 AND a <= 1 AND a >= 1",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        let column = Operand::Column {
            table: None,
            name: "a".to_string(),
        };
        let one = Operand::Literal(LiteralValue::Int(1));
        let expected = [("<", 0), (">", 1), ("<=", 2), (">=", 3)];
        for (operator, index) in expected {
            assert_eq!(
                shape.where_predicates[index].form,
                PredicateForm::Comparison {
                    operator: operator.to_string(),
                    left: column.clone(),
                    right: one.clone(),
                },
                "第 {index} 个谓词应为 {operator}",
            );
        }
    }

    // ── LIKE ESCAPE ────────────────────────────────────────────────────────

    #[test]
    fn like_escape_char_extracted() {
        // 杀 crates/liannu/src/adapt.rs:1595:17: delete match arm Expr::Value(ws)
        //     in predicate_form 的 escape 匹配
        // 杀 crates/liannu/src/adapt.rs:1596:21: delete match arm
        //     Value::SingleQuotedString(s)（adapt.txt #42/#43；TRIAGE A-10）。
        // 两变异都让 escape 落 None；用 '!' 避免 '\' 的转义歧义。
        let model = model_of(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a LIKE 'x!%' ESCAPE '!'",
        );
        let shape = model.queries[0].shape.as_ref().expect("select shape");
        assert_eq!(
            shape.where_predicates[0].form,
            PredicateForm::Like {
                negated: false,
                pattern: Some("x!%".to_string()),
                escape: Some('!'),
                target: Some("a".to_string()),
            },
            "{:?}",
            shape.where_predicates[0]
        );
    }

    // ── 覆盖自检 ───────────────────────────────────────────────────────────
    // adapt.txt 47 条：B 类 4 条（#1/#2/#7/#36）登记不测；A 类 43 条全部被
    // 上列测试直接杀害（#33 由两个截断测试共同杀害；#6 另有 perf.rs 集成侧
    // 补 case）。无挑拣、无遗漏。
}
