//! 行级注入的作用域枚举与改写（026）：逐查询块枚举基表引用（连接两侧、派生表、
//! CTE 体、表达式子查询、集合运算分支、写语句里的查询），非空侧条件 AND 并进
//! 所在块 WHERE、可空侧包装成派生表。
//!
//! 两条不变量：枚举与改写共用同一套先序遍历（站点 order 对齐，注入参数按
//! order 编号）；「漏了就放行」的表达式位置交给解析器 visitor 兜底（derive
//! 按 AST 变体穷尽生成，新增表达式形态自动被扫到），块结构（FROM/连接）由
//! 本模块手写——可空性与包装需要连接树上下文，visitor 钩子给不出。手写遍历
//! 与兜底扫描以查询节点地址去重，互不重复处理。
//!
//! 认识解析器类型是本模块（parse/ 层）的职责边界（AGENTS.md 架构红线）。

use std::collections::HashSet;
use std::ops::ControlFlow;

use sqlparser::ast::{
    Delete, Expr, Ident as PIdent, InTarget, Insert, ObjectName, ObjectNamePart, Query, Select,
    SetExpr, Statement, TableFactor, TableWithJoins, Update, VisitMut, VisitorMut,
};

use crate::authorization::RowPredicate;
use crate::model::Ident;

/// 站点：语句里一处基表引用（枚举产物，规则匹配与注入计划共用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RowSite {
    /// 先序序号：注入参数按此编号；枚举与改写两次遍历取同一值。
    pub order: usize,
    /// 所在查询块序号（先序；根块为 0）。
    pub block: usize,
    /// 限定名各段（catalog / schema / name，保引号形态与原文）。
    pub segments: Vec<Ident>,
    /// 别名（无别名 None；引号形态保留）。
    pub alias: Option<Ident>,
    /// 本块内落在可空侧（左连接右侧、右连接左侧、全连接两侧、SEMI/ANTI 右侧、
    /// 嵌套上下文）。注入位置由此决定：可空侧包装、非空侧并 WHERE。
    pub nullable: bool,
    /// 不可包装形态词（ONLY / TABLESAMPLE / PIVOT / UNPIVOT / IN_TABLE）。
    /// 命中规则的不可包装站点由调用方按 UNSUPPORTED_TABLE_FORM 拒绝。
    pub unwrappable: Option<&'static str>,
    /// 表函数或动态对象名形态：不是基表，规则不匹配。
    pub table_function: bool,
}

/// 注入动作：并进所在块的 WHERE（非空侧）或包装成派生表（可空侧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InjectAction {
    Where,
    Wrap,
}

/// 注入计划项：站点 order → 动作与谓词表达式（占位符已按全局序编好）。
#[derive(Debug, Clone)]
pub(crate) struct InjectItem {
    pub order: usize,
    pub action: InjectAction,
    pub expr: Expr,
}

// ── 对外接口 ────────────────────────────────────────────────────

/// 枚举语句里全部基表引用站点（先序）。
pub(crate) fn enumerate(stmt: &Statement) -> Vec<RowSite> {
    let mut walk = Walk::new(None);
    let mut clone = stmt.clone();
    walk.statement(&mut clone);
    walk.sites
}

/// 按计划改写：计划项按站点 order 对齐（枚举与改写同一遍历）。
pub(crate) fn rewrite(stmt: &Statement, plan: &[InjectItem]) -> Statement {
    let mut walk = Walk::new(Some(plan));
    let mut clone = stmt.clone();
    walk.statement(&mut clone);
    // 一致性由产物自检兜底（表引用集合 + 字面量 + 占位符个数）：计划与站点
    // 失配会在自检处显形，不在此另设一份并行状态。
    clone
}

// ── 遍历状态 ────────────────────────────────────────────────────

/// 手写遍历的状态。plan 为 Some 时就地改写；None 时只枚举。
struct Walk<'p> {
    /// 改写计划（按 order 对齐）；枚举模式为 None。
    plan: Option<&'p [InjectItem]>,
    next_order: usize,
    next_block: usize,
    /// 当前查询块号（query() 进入时刷新）。
    cur_block: usize,
    sites: Vec<RowSite>,
    /// 已处理过的查询节点与不可包装登记地址（手写遍历与兜底扫描的防重入闸）。
    seen: HashSet<usize>,
}

impl<'p> Walk<'p> {
    fn new(plan: Option<&'p [InjectItem]>) -> Self {
        Self {
            plan,
            next_order: 0,
            next_block: 0,
            cur_block: 0,
            sites: Vec::new(),
            seen: HashSet::new(),
        }
    }

    fn take_order(&mut self) -> usize {
        let o = self.next_order;
        self.next_order += 1;
        o
    }

    /// 按站点 order 找计划项；未命中规则的站点本就无计划项（None 静默）。
    fn plan_item(&mut self, order: usize) -> Option<(InjectAction, Expr)> {
        let plan = self.plan?;
        plan.iter()
            .find(|item| item.order == order)
            .map(|item| (item.action, item.expr.clone()))
    }
}

// ── 手写块遍历 ──────────────────────────────────────────────────

impl Walk<'_> {
    fn statement(&mut self, stmt: &mut Statement) {
        match stmt {
            Statement::Query(query) => self.query(query),
            Statement::Insert(Insert { source, .. }) => {
                if let Some(query) = source {
                    self.query(query);
                }
                // INSERT 其余表达式位（assignments / returning / on / output）
                // 由兜底扫描覆盖
                self.scan_stmt(stmt);
            }
            Statement::Update(Update {
                table,
                from,
                selection,
                ..
            }) => {
                // UPDATE 目标因子按链处理（MySQL 多表 UPDATE）；FROM 项同
                let mut preds = Vec::new();
                self.chain(table, false, &mut preds);
                if let Some(from) = from {
                    let tables = match from {
                        sqlparser::ast::UpdateTableFromKind::BeforeSet(t)
                        | sqlparser::ast::UpdateTableFromKind::AfterSet(t) => t,
                    };
                    for twj in tables {
                        self.chain(twj, false, &mut preds);
                    }
                }
                // 写目标的 Where 条件并入语句 WHERE：写语句没有查询块可并，
                // selection 是唯一行过滤位（枚举/改写同一遍历，改写模式在此落位；
                // 丢弃即 IsNull 类零占位符谓词静默失效——自检拦不住）
                for pred in preds {
                    *selection = Some(and_into(selection.take(), pred));
                }
                self.scan_stmt(stmt);
            }
            Statement::Delete(Delete {
                from,
                using,
                selection,
                ..
            }) => {
                let mut preds = Vec::new();
                let tables = match from {
                    sqlparser::ast::FromTable::WithFromKeyword(t)
                    | sqlparser::ast::FromTable::WithoutKeyword(t) => t,
                };
                for twj in tables {
                    self.chain(twj, false, &mut preds);
                }
                if let Some(using) = using {
                    for twj in using {
                        self.chain(twj, false, &mut preds);
                    }
                }
                // 与 UPDATE 同口径：Where 条件并入语句 WHERE，不弃
                for pred in preds {
                    *selection = Some(and_into(selection.take(), pred));
                }
                self.scan_stmt(stmt);
            }
            _ => {
                // 其余语句（MERGE / DDL / 事务等）在 guard 通道此前已被判定
                // 拦下；站点枚举只兜底扫表达式位（写语句里的子查询）。
                self.scan_stmt(stmt);
            }
        }
    }

    /// 查询节点：块号先序分配；CTE 体先于主体；以节点地址去重（兜底扫描
    /// 也会走到同一节点，防二次处理）。
    fn query(&mut self, query: &mut Query) {
        if !self.seen.insert(query as *const Query as usize) {
            return;
        }
        let outer_block = self.cur_block;
        self.cur_block = self.next_block;
        self.next_block += 1;
        if let Some(with) = &mut query.with {
            for cte in &mut with.cte_tables {
                self.query(&mut cte.query);
            }
        }
        self.body(&mut query.body);
        // 嵌套块走完后恢复外层块号（外层 FROM 的因子站点要落在自己的块上）
        self.cur_block = outer_block;
        // 查询级兜底扫描：ORDER BY / LIMIT / FETCH / SETTINGS 等块结构之外的
        // 表达式位与子查询穷尽覆盖；手写遍历处理过的节点按地址去重。
        let mut scan = SubqScan { walk: self };
        let _ = query.visit(&mut scan);
    }

    fn body(&mut self, body: &mut Box<SetExpr>) {
        match &mut **body {
            SetExpr::Select(select) => self.select(select),
            SetExpr::Query(query) => self.query(query),
            SetExpr::SetOperation { left, right, .. } => {
                self.body(left);
                self.body(right);
            }
            SetExpr::Insert(stmt)
            | SetExpr::Update(stmt)
            | SetExpr::Delete(stmt)
            | SetExpr::Merge(stmt) => self.statement(stmt),
            SetExpr::Values(_) => {}
            SetExpr::Table(table) => {
                // 集合体/派生表位置的 TABLE 简写（等价 SELECT * FROM t；解析器
                // 在查询体位置无条件解析，语句级裸 TABLE 才被拒）：登记站点并
                // 恒按包装动作注入——该位置没有可并的 WHERE 位，产物把分支
                // 替换为 `(SELECT * FROM t WHERE 条件)`。
                let Some(name) = table.table_name.clone() else {
                    return;
                };
                let mut parts = Vec::new();
                if let Some(schema) = &table.schema_name {
                    parts.push(ObjectNamePart::Identifier(schema.clone()));
                }
                parts.push(ObjectNamePart::Identifier(name));
                let object = ObjectName(parts);
                let order = self.take_order();
                self.sites.push(RowSite {
                    order,
                    block: self.cur_block,
                    segments: object_name_segments(&object),
                    alias: None,
                    // nullable 在此只用作动作选择：集合体位置恒包装
                    nullable: true,
                    unwrappable: None,
                    table_function: false,
                });
                match self.plan_item(order) {
                    Some((InjectAction::Wrap, expr)) => {
                        **body = SetExpr::Query(Box::new(wrap_table_shorthand(object, expr)));
                    }
                    // 该位置没有可并 WHERE 位；Where 动作不会出现在计划里
                    // （站点按可空侧登记），真出现时由占位符增量自检拦下
                    Some((InjectAction::Where, _)) | None => {}
                }
            }
        }
    }

    /// SELECT 块：FROM 链（站点收集/包装改写）→ 块 WHERE 注入。块内表达式位
    /// 的子查询由查询级兜底扫描覆盖（query() 尾部统一扫）。
    fn select(&mut self, select: &mut Select) {
        let mut preds: Vec<Expr> = Vec::new();
        for twj in &mut select.from {
            self.chain(twj, false, &mut preds);
        }
        // 非空侧条件 AND 进本块 WHERE：原条件整体加括号，注入项按站点序排列
        for pred in preds {
            select.selection = Some(and_into(select.selection.take(), pred));
        }
    }

    /// 一条 FROM 链（关系 + 连接列表）。
    /// 可空性按连接算子逐位判定：因子 p 是 op(p-1) 的右侧、op(p) 的左侧——
    /// 右侧看 op(p-1)（左/全连接右侧、SEMI/ANTI 右侧不进外层作用域、OUTER
    /// APPLY 右行可缺），左侧看 p 起往右是否还有空化左侧的算子（右/全连接
    /// 把整条左侧积累链空化——链式右连接里中间因子同样可缺；RIGHT SEMI/ANTI
    /// 输出右行，左行不可见同按可空侧处理）。
    fn chain(&mut self, twj: &mut TableWithJoins, ctx_nullable: bool, preds: &mut Vec<Expr>) {
        use sqlparser::ast::JoinOperator as Op;
        let nullifies_left = |op: &Op| {
            matches!(
                op,
                Op::Right(_)
                    | Op::RightOuter(_)
                    | Op::FullOuter(_)
                    | Op::RightSemi(_)
                    | Op::RightAnti(_)
            )
        };
        let nullifies_right = |op: &Op| {
            matches!(
                op,
                Op::Left(_)
                    | Op::LeftOuter(_)
                    | Op::FullOuter(_)
                    | Op::Semi(_)
                    | Op::LeftSemi(_)
                    | Op::RightSemi(_)
                    | Op::Anti(_)
                    | Op::LeftAnti(_)
                    | Op::RightAnti(_)
                    | Op::OuterApply
            )
        };
        // left_of[p]：位置 p 的因子往右（op_p 起）是否存在空化左侧的算子
        let op_count = twj.joins.len();
        let mut left_of = vec![false; op_count + 1];
        for (i, join) in twj.joins.iter().enumerate().rev() {
            left_of[i] = left_of[i + 1] || nullifies_left(&join.join_operator);
        }
        // relation（位置 0）
        self.factor(&mut twj.relation, ctx_nullable || left_of[0], preds, None);
        // 各连接右侧因子（位置 i+1）
        for (i, join) in twj.joins.iter_mut().enumerate() {
            let nullable_side =
                ctx_nullable || nullifies_right(&join.join_operator) || left_of[i + 1];
            self.factor(&mut join.relation, nullable_side, preds, None);
        }
    }

    /// 表因子：基表登记站点（改写模式下按计划就地并 WHERE 或包装）；派生表/
    /// LATERAL 递归成块；表函数与动态名不命中规则；PIVOT/UNPIVOT 在可空侧登记
    /// 不可包装、内部表因子照常成站点（非空侧注入落在其内部，列形态不变）。
    fn factor(
        &mut self,
        factor: &mut TableFactor,
        nullable: bool,
        preds: &mut Vec<Expr>,
        unwrappable_from: Option<&'static str>,
    ) {
        match factor {
            TableFactor::Table {
                name,
                alias,
                args,
                sample,
                inheritance,
                ..
            } => {
                if args.is_some() || name.0.iter().any(|p| p.as_ident().is_none()) {
                    // 表值函数或动态对象名：不是可静态归属的基表
                    return;
                }
                // 自身形态标记（ONLY / TABLESAMPLE）优先；嵌套上下文继承
                // （PIVOT/UNPIVOT 在可空侧把不可包装性传给内部基表因子）
                let unwrappable = if inheritance.is_some() {
                    Some("ONLY")
                } else if sample.is_some() {
                    Some("TABLESAMPLE")
                } else {
                    unwrappable_from
                };
                let order = self.take_order();
                let alias_ident = alias.as_ref().map(|a| crate::adapt::ident_of(&a.name));
                self.sites.push(RowSite {
                    order,
                    block: self.cur_block,
                    segments: object_name_segments(name),
                    alias: alias_ident,
                    nullable,
                    unwrappable,
                    table_function: false,
                });
                let Some((action, expr)) = self.plan_item(order) else {
                    return;
                };
                match action {
                    InjectAction::Where => preds.push(expr),
                    InjectAction::Wrap => {
                        // 包装成派生表：`(SELECT * FROM 原因子 WHERE 条件) 别名`
                        // 别名保持；无别名时用表名末段（quote 形态随原引用）。
                        // 新派生表登记进去重闸——兜底扫描不得再进（改写模式下
                        // 其内部站点已在计划里，重新枚举会失配）。
                        let alias_name = alias
                            .as_ref()
                            .map(|a| a.name.clone())
                            .unwrap_or_else(|| last_ident(name).clone());
                        let inner = std::mem::replace(factor, dummy_factor());
                        let wrapped = wrap_factor(inner, alias_name, expr);
                        if let TableFactor::Derived { subquery, .. } = &wrapped {
                            self.seen.insert(subquery.as_ref() as *const Query as usize);
                        }
                        *factor = wrapped;
                    }
                }
            }
            TableFactor::Derived { subquery, .. } => {
                self.query(subquery);
            }
            TableFactor::NestedJoin {
                table_with_joins, ..
            } => {
                // 嵌套连接：内部按自己的链算可空性，外部上下文叠加
                self.chain(table_with_joins, nullable, preds);
            }
            TableFactor::Pivot { table, .. } => {
                self.pivot_inner(table, nullable, preds, "PIVOT");
            }
            TableFactor::Unpivot { table, .. } => {
                self.pivot_inner(table, nullable, preds, "UNPIVOT");
            }
            _ => {
                // 表函数 / UNNEST / JSON_TABLE / OPENJSON / 对象 UNPIVOT 等：
                // 无静态基表名，规则不命中；参数表达式由所在块的兜底扫描覆盖。
            }
        }
    }

    /// PIVOT/UNPIVOT 的内部表因子：可空侧登记不可包装站点（列形态被变换，
    /// 包装结果不可注入）；内部因子照常成站点（注入落在其内部）。
    fn pivot_inner(
        &mut self,
        table: &mut Box<TableFactor>,
        nullable: bool,
        preds: &mut Vec<Expr>,
        word: &'static str,
    ) {
        // PIVOT/UNPIVOT 变换列形态：块级 WHERE 引用不到其输出列——内部因子
        // 恒按包装位处理（注入落其内部，列形态不变）。可空侧需要包装时本
        // 形态不可包装：不可包装性传给内部因子（命中规则即拒绝）。
        let inherit = nullable.then_some(word);
        self.factor(table, true, preds, inherit);
    }
}

// ── visitor 兜底：表达式子查询穷尽扫描 ──────────────────────────

/// 表达式位的子查询兜底：手写遍历给不出穷尽性（Expr 变体上百个），交给
/// 解析器 visitor derive——按变体穷尽生成，新增表达式形态自动覆盖。
struct SubqScan<'w, 'p> {
    walk: &'w mut Walk<'p>,
}

impl SubqScan<'_, '_> {
    fn handle_query(&mut self, query: &mut Query) {
        // 去重闸在 Walk::query 入口（手写遍历已处理的查询节点按地址跳过），
        // 这里直接进入——重复到达时由闸拦下。
        self.walk.query(query);
    }
}

impl VisitorMut for SubqScan<'_, '_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &mut Expr) -> ControlFlow<()> {
        match expr {
            Expr::Subquery(query)
            | Expr::Exists {
                subquery: query, ..
            } => {
                self.handle_query(query);
            }
            Expr::In { target, .. } => match target {
                InTarget::Subquery(query) => self.handle_query(query),
                InTarget::Table { name, .. } => {
                    // sqlite `x IN t`：表达式位置的表引用——没有可并的 WHERE 位、
                    // 也无法包装成派生表。按不可包装站点登记（可空侧口径），
                    // 命中规则即 UNSUPPORTED_TABLE_FORM。以节点地址去重防
                    // 多层扫描重复登记。
                    let key = name as *const ObjectName as usize;
                    if self.walk.seen.insert(key) {
                        let order = self.walk.take_order();
                        self.walk.sites.push(RowSite {
                            order,
                            block: self.walk.cur_block,
                            segments: object_name_segments(name),
                            alias: None,
                            nullable: true,
                            unwrappable: Some("IN_TABLE"),
                            table_function: false,
                        });
                    }
                }
                InTarget::List(_) | InTarget::Unnest(_) => {}
            },
            _ => {}
        }
        ControlFlow::Continue(())
    }
}

impl Walk<'_> {
    /// 语句级兜底扫描（写语句与杂类语句的表达式位）。
    fn scan_stmt(&mut self, stmt: &mut Statement) {
        let mut scan = SubqScan { walk: self };
        let _ = stmt.visit(&mut scan);
    }
}

// ── 谓词表达式构造（RowPredicate 树 → AST）─────────────────────

/// 行级谓词构造错误（缺主体属性绑定）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PredicateBuildError {
    pub message: String,
}

/// 把行级谓词树构造成 AST 表达式：限定名保引号形态（引用符取方言标识符
/// 引用符），值全部走 `:ds_N` 占位符（从 `first` 起按先序编号），返回表达式
/// 与消耗的参数名列表。缺绑定属性即错。
pub(crate) fn predicate_expr(
    pred: &RowPredicate,
    qualifier: &Ident,
    quote: char,
    bindings: &crate::authorization::SubjectBindings,
    first: usize,
) -> Result<(Expr, Vec<String>), PredicateBuildError> {
    let mut ctx = PredCtx {
        qualifier: qualifier.clone(),
        quote,
        bindings,
        params: Vec::new(),
        next: first,
    };
    let expr = ctx.node(pred)?;
    Ok((expr, ctx.params))
}

struct PredCtx<'b> {
    qualifier: Ident,
    quote: char,
    bindings: &'b crate::authorization::SubjectBindings,
    params: Vec<String>,
    next: usize,
}

impl PredCtx<'_> {
    fn placeholder(&mut self, _value_text: String) -> Expr {
        // 参数清单统一放参数名（001 / scope-guard 口径）：值由调用方按主体
        // 绑定自行落实，不进计划文本。
        let name = format!("ds_{}", self.next);
        self.next += 1;
        self.params.push(name.clone());
        Expr::Value(sqlparser::ast::Value::Placeholder(format!(":{name}")).into())
    }

    fn column(&self, column: &str) -> Expr {
        // 列名经策略构造校验（纯标识符）；限定名引号形态随原引用，
        // 引用符取方言的标识符引用符
        Expr::CompoundIdentifier(vec![
            PIdent {
                value: self.qualifier.text.clone(),
                quote_style: self.qualifier.quoted.then_some(self.quote),
                span: sqlparser::tokenizer::Span::empty(),
            },
            PIdent {
                value: column.to_string(),
                quote_style: None,
                span: sqlparser::tokenizer::Span::empty(),
            },
        ])
    }

    fn value(
        &mut self,
        value: &crate::authorization::PredicateValue,
    ) -> Result<Expr, PredicateBuildError> {
        use crate::authorization::PredicateValue as V;
        Ok(match value {
            V::Integer(n) => self.placeholder(n.to_string()),
            V::Text(s) => self.placeholder(s.clone()),
            // 值一律走绑定参数（row-predicates 规格：产物不含值的字面形式——
            // 内联字面量会被产物自检的字面量清单判为差异）；十进制文本同过
            // 校验（注入面与策略侧同口径）
            V::Decimal { text } => {
                if !crate::authorization::validate_decimal_text(text) {
                    return Err(PredicateBuildError {
                        message: format!("decimal value \"{text}\" is not a plain decimal literal"),
                    });
                }
                self.placeholder(text.clone())
            }
            V::Boolean(b) => self.placeholder(b.to_string()),
            V::Null => self.placeholder(String::new()),
            V::Subject { name } => {
                let bound = self
                    .bindings
                    .values
                    .get(name)
                    .ok_or_else(|| PredicateBuildError {
                        message: format!("subject attribute \"{name}\" is not bound"),
                    })?;
                match bound {
                    V::Integer(n) => self.placeholder(n.to_string()),
                    V::Text(s) => self.placeholder(s.clone()),
                    // 绑定值同样一律走绑定参数（常量与绑定两侧同口径）：内联
                    // 字面量会被产物的字面量清单自检判为差异
                    V::Boolean(b) => self.placeholder(b.to_string()),
                    V::Null => self.placeholder(String::new()),
                    // 绑定侧的十进制文本同样过校验（注入面与策略侧一致）
                    V::Decimal { text } => {
                        if !crate::authorization::validate_decimal_text(text) {
                            return Err(PredicateBuildError {
                                message: format!(
                                    "bound decimal value \"{text}\" is not a plain decimal literal"
                                ),
                            });
                        }
                        self.placeholder(text.clone())
                    }
                    V::Subject { .. } => {
                        return Err(PredicateBuildError {
                            message: "subject attribute cannot reference another subject attribute"
                                .to_string(),
                        })
                    }
                }
            }
        })
    }

    fn node(&mut self, pred: &RowPredicate) -> Result<Expr, PredicateBuildError> {
        use crate::authorization::CompareOp;
        Ok(match pred {
            RowPredicate::Compare { column, op, value } => {
                let op_word = match op {
                    CompareOp::Eq => sqlparser::ast::BinaryOperator::Eq,
                    CompareOp::NotEq => sqlparser::ast::BinaryOperator::NotEq,
                    CompareOp::Lt => sqlparser::ast::BinaryOperator::Lt,
                    CompareOp::LtEq => sqlparser::ast::BinaryOperator::LtEq,
                    CompareOp::Gt => sqlparser::ast::BinaryOperator::Gt,
                    CompareOp::GtEq => sqlparser::ast::BinaryOperator::GtEq,
                    CompareOp::Like => return self.like(column, value, false),
                };
                Expr::BinaryOp {
                    left: Box::new(self.column(column)),
                    op: op_word,
                    right: Box::new(self.value(value)?),
                }
            }
            RowPredicate::InList { column, values } => {
                let items = values
                    .iter()
                    .map(|v| self.value(v))
                    .collect::<Result<Vec<_>, _>>()?;
                Expr::In {
                    expr: Box::new(self.column(column)),
                    target: InTarget::List(items),
                    negated: false,
                    global: false,
                }
            }
            RowPredicate::IsNull { column, negated } => {
                let target = Box::new(self.column(column));
                if *negated {
                    Expr::IsNotNull(target)
                } else {
                    Expr::IsNull(target)
                }
            }
            RowPredicate::And(children) => {
                let mut parts = children
                    .iter()
                    .map(|c| self.node(c))
                    .collect::<Result<Vec<_>, _>>()?;
                fold_and(&mut parts)
            }
            RowPredicate::Or(children) => {
                let mut parts = children
                    .iter()
                    .map(|c| self.node(c))
                    .collect::<Result<Vec<_>, _>>()?;
                fold_or(&mut parts)
            }
            RowPredicate::Not(child) => Expr::UnaryOp {
                op: sqlparser::ast::UnaryOperator::Not,
                expr: Box::new(Expr::Nested(Box::new(self.node(child)?))),
            },
        })
    }

    /// LIKE 谓词（模式是值面，同样走绑定参数）。
    fn like(
        &mut self,
        column: &str,
        value: &crate::authorization::PredicateValue,
        negated: bool,
    ) -> Result<Expr, PredicateBuildError> {
        Ok(Expr::Like {
            negated,
            any: false,
            expr: Box::new(self.column(column)),
            pattern: Box::new(self.value(value)?),
            escape_char: None,
        })
    }
}

/// AND 串联（两两折成 BinaryOp，括号由嵌套形态保证——本层不化简）。
fn fold_and(parts: &mut Vec<Expr>) -> Expr {
    let mut acc = parts.remove(0);
    for part in parts.drain(..) {
        acc = Expr::BinaryOp {
            left: Box::new(Expr::Nested(Box::new(acc))),
            op: sqlparser::ast::BinaryOperator::And,
            right: Box::new(part),
        };
    }
    acc
}

/// OR 串联（两两折成 BinaryOp）。
fn fold_or(parts: &mut Vec<Expr>) -> Expr {
    let mut acc = parts.remove(0);
    for part in parts.drain(..) {
        acc = Expr::BinaryOp {
            left: Box::new(Expr::Nested(Box::new(acc))),
            op: sqlparser::ast::BinaryOperator::Or,
            right: Box::new(part),
        };
    }
    acc
}

// ── 001 过滤条件的临时规则表达式 ────────────────────────────────

/// 001 口径的过滤条件表达式：裸 `:ds_N` 占位符（值由调用方绑定，不进 SQL
/// 文本）；等于过滤恰一个占位符，属于过滤按值个数展开 IN 列表。
pub(crate) fn filter_expr(
    column: &str,
    arity: usize,
    qualifier: &Ident,
    quote: char,
    first: usize,
) -> (Expr, usize) {
    let qualifier_ident = PIdent {
        value: qualifier.text.clone(),
        quote_style: qualifier.quoted.then_some(quote),
        span: sqlparser::tokenizer::Span::empty(),
    };
    let column_ident = PIdent {
        value: column.to_string(),
        quote_style: None,
        span: sqlparser::tokenizer::Span::empty(),
    };
    let col_expr = Expr::CompoundIdentifier(vec![qualifier_ident, column_ident]);
    let placeholders: Vec<Expr> = (first..first + arity)
        .map(|i| Expr::Value(sqlparser::ast::Value::Placeholder(format!(":ds_{i}")).into()))
        .collect();
    let expr = if arity == 1 {
        Expr::BinaryOp {
            left: Box::new(col_expr),
            op: sqlparser::ast::BinaryOperator::Eq,
            right: Box::new(placeholders.into_iter().next().expect("arity 1")),
        }
    } else {
        Expr::In {
            expr: Box::new(col_expr),
            target: InTarget::List(placeholders),
            negated: false,
            global: false,
        }
    };
    (expr, arity)
}

/// 产物里的 `:ds_N` 占位符个数（AST 口径，字符串字面量里的同名文本不算）。
pub(crate) fn count_param_placeholders(stmt: &Statement) -> usize {
    struct Count(usize);
    impl sqlparser::ast::Visitor for Count {
        type Break = ();
        fn pre_visit_value(&mut self, value: &sqlparser::ast::ValueWithSpan) -> ControlFlow<()> {
            if let sqlparser::ast::Value::Placeholder(name) = &value.value {
                if name.starts_with(":ds_") {
                    self.0 += 1;
                }
            }
            ControlFlow::Continue(())
        }
    }
    let mut counter = Count(0);
    let clone = stmt.clone();
    let _ = sqlparser::ast::Visit::visit(&clone, &mut counter);
    counter.0
}

/// 语句里用户自带的 `:ds_N` 占位符最大序号。注入编号从最大序号 +1 起编——
/// 用户占位符与注入占位符撞名会让调用方的绑定把两处条件绑到同一个值上；
/// 语句没有 `:ds_N` 时返回 None，注入编号从 0 起编。
pub(crate) fn max_ds_placeholder_index(stmt: &Statement) -> Option<usize> {
    struct Max(Option<usize>);
    impl sqlparser::ast::Visitor for Max {
        type Break = ();
        fn pre_visit_value(&mut self, value: &sqlparser::ast::ValueWithSpan) -> ControlFlow<()> {
            if let sqlparser::ast::Value::Placeholder(name) = &value.value {
                if let Some(index) = name.strip_prefix(":ds_") {
                    if let Ok(n) = index.parse::<usize>() {
                        self.0 = Some(self.0.map_or(n, |m: usize| m.max(n)));
                    }
                }
            }
            ControlFlow::Continue(())
        }
    }
    let mut scanner = Max(None);
    let clone = stmt.clone();
    let _ = sqlparser::ast::Visit::visit(&clone, &mut scanner);
    scanner.0
}

// ── 形态辅助 ────────────────────────────────────────────────────

/// 限定名各段转模型 Ident（引号形态保留；函数段不会出现在基表引用上）。
fn object_name_segments(name: &ObjectName) -> Vec<Ident> {
    name.0
        .iter()
        .filter_map(|part| part.as_ident())
        .map(crate::adapt::ident_of)
        .collect()
}

fn last_ident(name: &ObjectName) -> &PIdent {
    name.0
        .last()
        .and_then(|part| part.as_ident())
        .expect("base table reference has at least one identifier segment")
}

/// 原条件整体加括号后 AND 注入条件；无原条件时直接放注入条件。
fn and_into(existing: Option<Expr>, pred: Expr) -> Expr {
    match existing {
        Some(existing) => Expr::BinaryOp {
            left: Box::new(Expr::Nested(Box::new(existing))),
            op: sqlparser::ast::BinaryOperator::And,
            right: Box::new(pred),
        },
        None => pred,
    }
}

/// 占位因子（std::mem::replace 用）。
fn dummy_factor() -> TableFactor {
    TableFactor::Table {
        name: ObjectName(vec![]),
        alias: None,
        args: None,
        with_hints: Vec::new(),
        version: None,
        with_ordinality: false,
        partitions: Vec::new(),
        json_path: None,
        sample: None,
        index_directives: Vec::new(),
        inheritance: None,
    }
}

/// 包装：`(SELECT * FROM 原因子 WHERE 条件) 别名`。SELECT 列取 `*`，
/// 别名显式与否保持原样。
fn wrap_factor(inner: TableFactor, alias: PIdent, pred: Expr) -> TableFactor {
    let query = plain_query(wildcard_select(
        TableWithJoins {
            relation: inner,
            joins: Vec::new(),
        },
        Some(pred),
    ));
    TableFactor::Derived {
        lateral: false,
        subquery: Box::new(query),
        alias: Some(sqlparser::ast::TableAlias {
            explicit: false,
            name: alias,
            columns: Vec::new(),
            at: None,
        }),
        sample: None,
    }
}

/// TABLE 简写的包装产物：`(SELECT * FROM t WHERE 条件)`（集合体位置没有
/// 可并 WHERE 位，整支替换）。
fn wrap_table_shorthand(name: ObjectName, pred: Expr) -> Query {
    plain_query(wildcard_select(
        TableWithJoins {
            relation: plain_table_factor(name),
            joins: Vec::new(),
        },
        Some(pred),
    ))
}

/// `SELECT * FROM <from> [WHERE <selection>]` 的标准 SELECT 节点。
fn wildcard_select(from: TableWithJoins, selection: Option<Expr>) -> Select {
    Select {
        select_token: sqlparser::ast::helpers::attached_token::AttachedToken::empty(),
        optimizer_hints: Vec::new(),
        distinct: None,
        select_modifiers: None,
        top: None,
        top_before_distinct: false,
        projection: vec![sqlparser::ast::SelectItem::Wildcard(
            sqlparser::ast::WildcardAdditionalOptions::default(),
        )],
        exclude: None,
        into: None,
        from: vec![from],
        lateral_views: Vec::new(),
        prewhere: None,
        selection,
        connect_by: Vec::new(),
        group_by: sqlparser::ast::GroupByExpr::Expressions(Vec::new(), Vec::new()),
        cluster_by: Vec::new(),
        distribute_by: Vec::new(),
        sort_by: Vec::new(),
        having: None,
        named_window: Vec::new(),
        qualify: None,
        window_before_qualify: true,
        value_table_mode: None,
        flavor: sqlparser::ast::SelectFlavor::Standard,
    }
}

/// 无修饰的查询节点（包装产物共用）。
fn plain_query(body: Select) -> Query {
    Query {
        with: None,
        body: Box::new(SetExpr::Select(Box::new(body))),
        order_by: None,
        limit_clause: None,
        fetch: None,
        locks: Vec::new(),
        for_clause: None,
        settings: None,
        format_clause: None,
        pipe_operators: Vec::new(),
    }
}

/// 无别名无参数的基表因子（TABLE 简写包装用）。
fn plain_table_factor(name: ObjectName) -> TableFactor {
    TableFactor::Table {
        name,
        alias: None,
        args: None,
        with_hints: Vec::new(),
        version: None,
        with_ordinality: false,
        partitions: Vec::new(),
        json_path: None,
        sample: None,
        index_directives: Vec::new(),
        inheritance: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enumerate_sql(dialect_sql: &str) -> Vec<RowSite> {
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            dialect_sql,
        )
        .expect("parse");
        let stmt = parsed.into_iter().next().expect("one statement");
        enumerate(&stmt)
    }

    fn stmt_of(dialect_sql: &str) -> Statement {
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            dialect_sql,
        )
        .expect("parse");
        parsed.into_iter().next().expect("one statement")
    }

    #[test]
    fn rewrite_folds_where_plan_items_into_write_selection() {
        // 写目标站点的 Where 动作计划项并入语句 WHERE：此前被静默丢弃——产物
        // 自检的字面量/占位符增量均探不到 IsNull 类零占位符谓词的丢弃（评审
        // 2026-12-21）。guard 防火墙拦写根、集成层不可达，fold 行为本层直接钉。
        let pred = || Expr::IsNull(Box::new(Expr::Identifier(sqlparser::ast::Ident::new("a"))));
        // ① UPDATE 有 WHERE：原条件与注入项 AND（枚举模式无副作用，站点序对齐）
        let stmt = stmt_of("UPDATE t SET x = 1 WHERE id = 2");
        let order = enumerate(&stmt)[0].order;
        let out = rewrite(
            &stmt,
            &[InjectItem {
                order,
                action: InjectAction::Where,
                expr: pred(),
            }],
        );
        let Statement::Update(u) = &out else {
            panic!("update");
        };
        let sel = u
            .selection
            .as_ref()
            .expect("selection kept+folded")
            .to_string();
        assert!(sel.contains("id = 2") && sel.contains("a IS NULL"), "{sel}");
        // ② UPDATE 无 WHERE：selection 从无到有（零占位符谓词正中丢弃形态）
        let stmt = stmt_of("UPDATE t SET x = 1");
        let order = enumerate(&stmt)[0].order;
        let out = rewrite(
            &stmt,
            &[InjectItem {
                order,
                action: InjectAction::Where,
                expr: pred(),
            }],
        );
        let Statement::Update(u) = &out else {
            panic!("update");
        };
        assert_eq!(
            u.selection.as_ref().expect("selection created").to_string(),
            "a IS NULL"
        );
        // ③ DELETE 同口径
        let stmt = stmt_of("DELETE FROM t WHERE id = 3");
        let order = enumerate(&stmt)[0].order;
        let out = rewrite(
            &stmt,
            &[InjectItem {
                order,
                action: InjectAction::Where,
                expr: pred(),
            }],
        );
        let Statement::Delete(d) = &out else {
            panic!("delete");
        };
        let sel = d
            .selection
            .as_ref()
            .expect("selection kept+folded")
            .to_string();
        assert!(sel.contains("id = 3") && sel.contains("a IS NULL"), "{sel}");
        // ④ 枚举模式不受 fold 影响（站点序不漂移）
        let stmt = stmt_of("UPDATE a JOIN b SET a.x = 1");
        let sites = enumerate(&stmt);
        assert_eq!(sites.len(), 2, "两目标两站点");
        assert_eq!(sites[0].segments.last().map(|s| s.text.as_str()), Some("a"));
        assert_eq!(sites[1].segments.last().map(|s| s.text.as_str()), Some("b"));
    }

    #[test]
    fn enumerates_expression_subqueries() {
        // 026 任务 1.1：表达式子查询（IN / EXISTS）的基表引用必须进枚举
        let sites = enumerate_sql(
            "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
        );
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert!(
            names.contains(&"goods"),
            "EXISTS 子查询的 goods 未入枚举: {names:?}"
        );
        let sites =
            enumerate_sql("SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert!(
            names.contains(&"goods"),
            "IN 子查询的 goods 未入枚举: {names:?}"
        );
    }

    #[test]
    fn enumerates_queries_inside_write_statements() {
        // 026 任务 1.1：增删改里的查询各算各的块（INSERT 源 / DELETE 的
        // USING 子查询 / UPDATE 条件子查询）
        let sites = enumerate_sql("INSERT INTO archive SELECT * FROM goods");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert_eq!(names, vec!["goods"]);
        let sites = enumerate_sql("DELETE FROM orders WHERE goods_id IN (SELECT id FROM goods)");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert!(
            names.contains(&"goods"),
            "DELETE 条件子查询入枚举: {names:?}"
        );
    }

    #[test]
    fn enumerates_write_statement_targets_as_sites() {
        // 变异测试补漏（027 任务 1.2）：写语句目标表的 DELETE / UPDATE 分支——
        // 删掉任一分支目标表就不再入枚举。
        let sites = enumerate_sql("DELETE FROM orders WHERE goods_id IN (SELECT id FROM goods)");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert!(names.contains(&"orders"), "DELETE 目标表入枚举: {names:?}");
        assert!(names.contains(&"goods"));
        let sites = enumerate_sql("UPDATE goods SET a = 1 WHERE id = 2");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert_eq!(names, vec!["goods"], "UPDATE 目标表入枚举: {names:?}");
    }

    #[test]
    fn block_ids_increase_per_query_node() {
        // 变异测试补漏（027 任务 1.2）：next_block += 1——CTE 体与外层各算
        // 各的块号（外层先入根块 0，CTE 体是后进块）。
        let sites = enumerate_sql("WITH t AS (SELECT * FROM goods) SELECT * FROM t");
        assert_eq!(sites[0].block, 1, "CTE 体在根块之后的块");
        assert_eq!(sites[1].block, 0, "外层引用在根块");
    }

    #[test]
    fn enumerates_nested_join_with_nullability() {
        // 变异测试补漏（027 任务 1.2）：NestedJoin 分支——嵌套连接里的因子
        // 照常成站点，外层连接的可空性叠加。
        let sites = enumerate_sql(
            "SELECT * FROM (goods g JOIN orders o ON o.goods_id = g.id) z LEFT JOIN category c ON c.id = o.goods_id",
        );
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert_eq!(names, vec!["goods", "orders", "category"], "{names:?}");
        let nullability: Vec<bool> = sites.iter().map(|s| s.nullable).collect();
        assert_eq!(
            nullability,
            vec![false, false, true],
            "嵌套内连接非空、左连接右侧可空"
        );
    }

    #[test]
    fn table_with_args_is_not_a_site() {
        // 变异测试补漏（027 任务 1.2）：args.is_some() 与动态名两半各管一个
        // 跳过面——带参数的表形态（`t(a, b)`）不是基表，规则不命中。
        let sites = enumerate_sql("SELECT * FROM goods(a, b)");
        assert!(
            sites
                .iter()
                .all(|s| s.segments.last().map(|i| i.text.as_str()) != Some("goods")),
            "带参表形态不入站点: {sites:?}"
        );
    }

    #[test]
    fn inlist_placeholders_numbered_in_order() {
        // 变异测试补漏（027 任务 1.2）：next += 1——属于列表的多个占位符
        // 依次编号（把 += 改成 *= 会全部撞成同一个名字）。
        let pred = RowPredicate::InList {
            column: "dept_id".to_string(),
            values: vec![
                crate::authorization::PredicateValue::Integer(1),
                crate::authorization::PredicateValue::Integer(2),
                crate::authorization::PredicateValue::Integer(3),
            ],
        };
        let qualifier = Ident {
            text: "goods".to_string(),
            quoted: false,
            span: None,
        };
        let (expr, params) =
            predicate_expr(&pred, &qualifier, '"', &Default::default(), 0).expect("render");
        assert_eq!(params, vec!["ds_0", "ds_1", "ds_2"]);
        let text = expr.to_string();
        assert!(text.contains("IN (:ds_0, :ds_1, :ds_2)"), "{text}");
    }

    #[test]
    fn bound_decimal_validated_at_injection_site() {
        // 变异测试补漏（027 任务 1.2）：绑定侧十进制校验的取反位——合法
        // 十进制放行、非法十进制在注入面被拒（注入面与策略侧同口径）。
        let qualifier = Ident {
            text: "goods".to_string(),
            quoted: false,
            span: None,
        };
        let mut bindings = crate::authorization::SubjectBindings::default();
        bindings.values.insert(
            "price".to_string(),
            crate::authorization::PredicateValue::Decimal {
                text: "0.10".to_string(),
            },
        );
        let pred = RowPredicate::Compare {
            column: "amount".to_string(),
            op: crate::authorization::CompareOp::Gt,
            value: crate::authorization::PredicateValue::Subject {
                name: "price".to_string(),
            },
        };
        let (expr, _) =
            predicate_expr(&pred, &qualifier, '"', &bindings, 0).expect("valid decimal");
        // 绑定值与常量同口径走绑定参数（二轮评审：内联字面量会被产物的字面量
        // 清单自检判死）——合法十进制渲染成占位符
        assert!(expr.to_string().contains(":ds_0"), "{}", expr);
        bindings.values.insert(
            "price".to_string(),
            crate::authorization::PredicateValue::Decimal {
                text: "0.1.2".to_string(),
            },
        );
        let err =
            predicate_expr(&pred, &qualifier, '"', &bindings, 0).expect_err("invalid decimal");
        assert!(err.message.contains("plain decimal"), "{}", err.message);
    }

    #[test]
    fn filter_expr_eq_and_in_forms() {
        // 变异测试补漏（027 任务 1.2）：filter_expr 的 arity == 1 分支——
        // 等于过滤出比较形态，属于过滤出 IN 形态。
        let qualifier = Ident {
            text: "goods".to_string(),
            quoted: false,
            span: None,
        };
        let (eq, n) = filter_expr("a", 1, &qualifier, '"', 0);
        assert_eq!(n, 1);
        assert!(eq.to_string().contains("goods.a = :ds_0"), "{}", eq);
        let (inlist, n) = filter_expr("a", 3, &qualifier, '"', 0);
        assert_eq!(n, 3);
        assert!(
            inlist.to_string().contains("IN (:ds_0, :ds_1, :ds_2)"),
            "{}",
            inlist
        );
    }

    #[test]
    fn enumerates_join_sides_with_nullability() {
        let sites = enumerate_sql(
            "SELECT o.id, g.name FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
        );
        assert_eq!(sites.len(), 2);
        assert_eq!(
            sites[0].segments.last().map(|i| i.text.as_str()),
            Some("orders")
        );
        assert!(!sites[0].nullable);
        assert_eq!(
            sites[1].segments.last().map(|i| i.text.as_str()),
            Some("goods")
        );
        assert!(sites[1].nullable, "左连接右侧应判可空侧");
    }

    #[test]
    fn enumerates_set_operation_branches_and_cte_bodies() {
        let sites = enumerate_sql("SELECT * FROM goods UNION SELECT * FROM goods");
        assert_eq!(sites.len(), 2, "集合运算两个分支各一处");
        let sites = enumerate_sql("WITH t AS (SELECT * FROM goods) SELECT * FROM t");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        // CTE 体与外层 CTE 名引用都入枚举（基表引用口径）：CTE 名命中规则时
        // 条件注在 CTE 输出上——过滤只会更严，安全方向（行级注入不依赖目录，
        // 无法区分 CTE 与真表）。
        assert_eq!(names, vec!["goods", "t"]);
    }

    #[test]
    fn enumerates_table_shorthand_in_body_position() {
        // 集合体/派生表位置的 TABLE 简写（等价 SELECT * FROM t）入站点——
        // 评审缺陷：原先 body() 整支跳过，命中规则的简写零枚举整体旁路
        let sites = enumerate_sql("SELECT * FROM goods UNION TABLE goods");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert_eq!(names, vec!["goods", "goods"], "{names:?}");
        let sites = enumerate_sql("SELECT * FROM (TABLE goods) s");
        let names: Vec<&str> = sites
            .iter()
            .map(|s| s.segments.last().map(|i| i.text.as_str()).unwrap_or(""))
            .collect();
        assert_eq!(
            names,
            vec!["goods"],
            "派生表里的 TABLE 简写入站点: {names:?}"
        );
    }

    #[test]
    fn chained_right_join_nullifies_whole_left_chain() {
        // 链式右连接把整条左侧积累链空化（评审缺陷：原先只判位置 0，中间
        // 因子被并 WHERE 会把保留侧的合法行错误剔除）
        let sites = enumerate_sql(
            "SELECT * FROM a1 RIGHT JOIN b1 ON a1.x = b1.x RIGHT JOIN c1 ON b1.x = c1.x",
        );
        let nullability: Vec<bool> = sites.iter().map(|s| s.nullable).collect();
        assert_eq!(
            nullability,
            vec![true, true, false],
            "a1/b1 可缺、c1 保留侧非空"
        );
    }

    #[test]
    fn outer_apply_right_side_is_nullable() {
        // OUTER APPLY 右行可缺（LATERAL 左连接语义；评审缺陷：原先不判）
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::MsSqlDialect {},
            "SELECT * FROM a1 OUTER APPLY b1",
        )
        .expect("parse");
        let stmt = parsed.into_iter().next().expect("one statement");
        let sites = enumerate(&stmt);
        let nullability: Vec<bool> = sites.iter().map(|s| s.nullable).collect();
        assert_eq!(nullability, vec![false, true], "{nullability:?}");
    }

    #[test]
    fn max_ds_placeholder_index_scans_user_placeholders() {
        // 评审缺陷配套：注入编号避开用户 :ds_N 的最大序号
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            "SELECT * FROM goods WHERE a = :ds_0 AND b = :ds_3",
        )
        .expect("parse");
        let stmt = parsed.into_iter().next().expect("one statement");
        assert_eq!(max_ds_placeholder_index(&stmt), Some(3));
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            "SELECT * FROM goods",
        )
        .expect("parse");
        let stmt = parsed.into_iter().next().expect("one statement");
        assert_eq!(max_ds_placeholder_index(&stmt), None);
    }

    #[test]
    fn inner_then_right_join_propagates_nullification_leftward() {
        // 杀 row_scope.rs:298:36（`left_of[i + 1]` → `left_of[i]`：倒序循环里
        // left_of[i] 尚为初值 false，变异丢掉「向右传播」，链式右连接只认本位
        // 算子）。区分形态 = Inner 接 RIGHT JOIN（chain 注释口径「链式右连接里
        // 中间因子同样可缺」）；既有 chained_right_join 用例是 [Right, Right]，
        // 两个位置的 nullifies_left 都真、传播不参与，故幸存。
        // 原版 a1 经传播判可空 → [true, true, false]；变异 left_of[0]=false →
        // [false, true, false]。
        let sites =
            enumerate_sql("SELECT * FROM a1 JOIN b1 ON a1.x = b1.x RIGHT JOIN c1 ON b1.x = c1.x");
        let nullability: Vec<bool> = sites.iter().map(|s| s.nullable).collect();
        assert_eq!(nullability, vec![true, true, false], "{nullability:?}");
    }
}
