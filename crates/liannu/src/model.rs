//! 结构模型：规则唯一认识的结构（code-design 2.3）。
//!
//! 模型是摊平的列表，不是树。规则不需要知道谁是谁的父节点，只需要回答
//! 「任意位置有没有」。例外只有两处——根语句类型与主表——直接看语法树。
//! 认识解析器类型的只有 `adapt.rs` 与 `parse/`，本模块只定义引擎自己的形态。

/// 根语句类型。只读三类之外一律拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StmtKind {
    /// 普通 SELECT；TABLE 简写在括号内按子查询记（简写作根是 SetExpr::Table 形态，见 stmt_kind）。
    Query,
    /// 集合运算（UNION / INTERSECT / EXCEPT / MINUS，v2 放行）。
    SetOperation,
    /// 括号包裹的只读查询，对外按子查询计。
    Subquery,
    Insert,
    Update,
    Delete,
    Merge,
    /// `VALUES (…)`，带不带括号都拦。
    Values,
    /// 建、删、改结构。
    Ddl,
    /// 其余一切：事务、授权、复制、管理命令…
    Other,
}

impl StmtKind {
    /// 只认前三种。穷尽匹配：新增种类时编译器强制归类。
    pub fn readonly(self) -> bool {
        matches!(
            self,
            StmtKind::Query | StmtKind::SetOperation | StmtKind::Subquery
        )
    }

    /// 对外词表（report::StatementInfo.kind）。
    pub fn word(self) -> &'static str {
        match self {
            StmtKind::Query => "query",
            StmtKind::SetOperation => "set_operation",
            StmtKind::Subquery => "subquery",
            StmtKind::Insert => "insert",
            StmtKind::Update => "update",
            StmtKind::Delete => "delete",
            StmtKind::Merge => "merge",
            StmtKind::Values => "values",
            StmtKind::Ddl => "ddl",
            StmtKind::Other => "other",
        }
    }
}

/// 查询体类别。穷尽匹配，没有通配分支——解析器新增查询体种类时编译失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Select,
    /// `TABLE t` 简写。
    Table,
    SetOperation,
    /// 括号包裹的查询。
    Subquery,
    Values,
    Write(WriteKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteKind {
    Insert,
    Update,
    Delete,
    Merge,
}

impl WriteKind {
    pub fn word(self) -> &'static str {
        match self {
            WriteKind::Insert => "insert",
            WriteKind::Update => "update",
            WriteKind::Delete => "delete",
            WriteKind::Merge => "merge",
        }
    }
}

/// 行锁子句强度。解析器只认得 `FOR UPDATE` 与 `FOR SHARE`
/// （`FOR NO KEY UPDATE` / `FOR KEY SHARE` / `LOCK IN SHARE MODE` 解析失败，
/// 方向同为拒绝，见 design.md D11）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockStrength {
    Update,
    Share,
}

impl LockStrength {
    /// 对外文本（params.lock 与 message）。
    pub fn text(self) -> &'static str {
        match self {
            LockStrength::Update => "FOR UPDATE",
            LockStrength::Share => "FOR SHARE",
        }
    }
}

/// 引擎自己的标识符：已去引号、保留大小写、记录引号形态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident {
    pub text: String,
    pub quoted: bool,
    /// 解析器给出的位置：(起行, 起列, 止行, 止列)，行列从 1 计、按字符计；
    /// 取不到为 None（engine 侧换算字节偏移）。
    pub span: Option<(u64, u64, u64, u64)>,
}

/// 表引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRef {
    /// 三段式名的 catalog 段（`catalog.schema.table`）；两段式与单名为 None。
    pub catalog: Option<Ident>,
    /// schema 段（三段式的中间段、两段式的前段）。
    pub schema: Option<Ident>,
    pub name: Ident,
    pub kind: TableKind,
    /// 表名含远端引用标记（Oracle 的 `t@dblink`）。
    pub remote: bool,
    /// 动态对象名（Snowflake 的 `IDENTIFIER('…')`）：名字在运行时才确定，
    /// 静态策略无法证明归属——一律拒绝（评审发现 A-P0-2/B-P0-2，fail-closed）。
    pub dynamic_name: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TableKind {
    Base,
    Cte,
    Function,
}

/// 函数调用：完整限定名 + 末段。表达式与 FROM 表函数两种位置都进这个清单。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuncCall {
    pub path: Vec<Ident>,
}

impl FuncCall {
    /// 末段（最后一段，含引号形态）。
    pub fn last(&self) -> &Ident {
        self.path.last().expect("function path is never empty")
    }
}

/// 单个查询节点。
#[derive(Debug, Clone)]
pub struct QueryNode {
    pub body: BodyKind,
    /// 有无 SELECT INTO（含 MySQL 的 `SELECT … INTO @变量`）。
    pub into: bool,
    pub locks: Vec<LockStrength>,
    /// 语句根查询标记（括号剥离后；PERF.002/.039 只看根块）。
    pub is_root: bool,
    /// 行数上限（LIMIT <n> / FETCH / TOP；LIMIT ALL 与只有 OFFSET 不算）。
    pub has_limit: bool,
    /// 常量 OFFSET 值（表达式或取不出为 None）。
    pub offset: Option<i64>,
    /// 排序项（随机函数与简单列引用）。
    pub order_by: Vec<OrderItem>,
    /// 查询块嵌套深度（根=1，逐层 +1；PERF.020）。
    pub block_depth: usize,
    /// SELECT 块形态（body=Select 时非 None）。
    pub shape: Option<SelectShape>,
    /// 集合运算节点：是否为去重形态（UNION 不带 ALL；PERF.015）。
    pub dedup_set_op: bool,
    /// 集合运算节点：算子词（union / intersect / except / minus）。
    pub set_op: Option<&'static str>,
    /// 本块（含子块）规范渲染文本（PERF.037 子查重）。
    pub canonical: String,
    /// 相关子查询标记：限定列引用命中外层作用域的别名（PERF.021）。
    pub correlated: bool,
    /// 本查询块处于外层投影位置（PERF.021 只看投影中的子查询）。
    pub in_projection: bool,
}

/// 语句的结构模型：一次遍历建出，规则与注入计划共用同一份结果。
#[derive(Debug, Clone)]
pub struct StatementModel {
    /// 根语句的类型（剥掉括号后）。
    pub kind: StmtKind,
    /// 语句内全部查询节点，先序、任意深度；根查询恒为第 0 项。
    pub queries: Vec<QueryNode>,
    // CTE 别名清单在建树期间用于引用判定（kind=Cte，adapt::ModelBuilder.ctes）；
    // 003 的作用域树在此之上重建，模型里不保留语句级扁平清单（对抗评审缺陷 1 的
    // 教训：语句级清单会把跨作用域的引用误豁免）。
    /// 全部表引用（FROM 位置；函数表同时进 funcs）。
    pub tables: Vec<TableRef>,
    /// 全部函数调用（表达式位置 + FROM 表函数位置）。
    pub funcs: Vec<FuncCall>,
    /// 主表：最外层有效查询（剥掉括号后）FROM 的首项；集合运算与 VALUES 没有主表。
    pub main_table: Option<TableRef>,
    /// 语法树最大深度（与判定同一次遍历计数）。
    pub depth: usize,
    /// 审核事实（017 D2；写语句根的形态，查询块形态在 queries[].shape）。
    pub audit: StatementAudit,
    /// 根查询 DISTINCT 的排序项全部不在选择列表（021；SEM.005 修法草稿的
    /// 前提条件；只看根查询——修法区间按根层 ORDER BY 子句整段丢弃，
    /// 子查询/集合运算臂不触发，嵌套场景不给出修法）。
    pub sem005_drop_order: bool,
}

// ── 审核形态（017 D2：一次遍历建出，规则只读这份结构）──────────────

/// 引擎自己的源码位置：解析器行列（1 起、按字符计）；取不到为 None。
/// 字节偏移由 engine 侧按输入文本换算，模型不存假偏移。
pub type SourceSpan = (u64, u64, u64, u64);

/// 投影项形态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionItem {
    pub kind: ProjectionKind,
    pub span: Option<SourceSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionKind {
    /// `*` 或 `t.*`（qualifier 为 `t` 或 None）。
    Wildcard { qualifier: Option<String> },
    /// 简单列引用（含限定）。
    Column {
        table: Option<String>,
        name: String,
        name_quoted: bool,
    },
    /// 聚合函数调用（COUNT/SUM 一类）。
    Aggregate { function: String },
    /// COUNT(列) 形态（非 * 、非 DISTINCT、非常量字面量）。
    CountColumn { argument: String },
    /// 投影位置的子查询（correlated 在查询节点上标记）。
    Subquery,
    /// 其余表达式。
    Expression,
}

/// 比较运算的两侧操作数形态（谓词与类型族规则的输入）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    Column {
        table: Option<String>,
        name: String,
    },
    /// 字面量（family 见 LiteralFamily；value 用于可证明的常量比较）。
    Literal(LiteralValue),
    /// 列被函数包裹：`lower(email)`。
    FunctionOverColumn {
        function: String,
        column: String,
    },
    /// 列参与算术：`id + 1`。
    ArithmeticOverColumn {
        operator: String,
        column: String,
    },
    Other,
}

/// 字面量分类（整数只存 i64；小数与文本存原文，不做浮点）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiteralValue {
    Int(i64),
    /// 数值原文（小数/科学计数）：不做算术，只参与类型族归并。
    Numeric(String),
    Str(String),
    Bool(bool),
    Null,
    Date,
    Time,
    Timestamp,
    /// 参数/占位符（`?`、`$1`、`@a`）：值未知。
    Placeholder,
    Other,
}

/// 谓词形态（WHERE / HAVING / ON / 写语句 WHERE 共用一份词表）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Predicate {
    pub span: Option<SourceSpan>,
    /// 原文渲染（解析器渲染，截断由规则层负责）。
    pub text: String,
    pub form: PredicateForm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PredicateForm {
    Comparison {
        /// `=`、`<>`、`!=`、`<`、`>`、`<=`、`>=`。
        operator: String,
        left: Operand,
        right: Operand,
    },
    Like {
        negated: bool,
        /// 静态字面量模式（非字面量为 None：不猜测）。
        pattern: Option<String>,
        /// 显式 `ESCAPE 'c'` 的转义字符。
        escape: Option<char>,
        target: Option<String>,
    },
    InList {
        negated: bool,
        length: usize,
        null_members: usize,
        target: Option<String>,
    },
    NullTest {
        negated: bool,
        /// (限定词, 列名)；表达式为 None。
        target: Option<(Option<String>, String)>,
    },
    /// 布尔字面量谓词（`WHERE TRUE`）。
    BoolLiteral(bool),
    /// OR 串联的多列等值（各列去重后的名字）。
    OrEquality {
        columns: Vec<String>,
    },
    Other,
}

/// JOIN 形态（连接条件与等值列对）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinShape {
    /// inner / left / right / full / cross / natural / semi 等（小写词）。
    pub kind: String,
    /// 有显式 ON / USING / NATURAL 条件。
    pub has_condition: bool,
    /// 等值列对（限定词, 列名）×2；解析不出的形态为空。
    pub equijoin: Vec<(ColumnSide, ColumnSide)>,
    /// 右侧因子的表名（末段；派生表为 None）。
    pub right_table: Option<String>,
    /// 右侧因子的别名。
    pub right_alias: Option<String>,
    pub span: Option<SourceSpan>,
}

/// 等值列的一侧。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnSide {
    pub qualifier: Option<String>,
    pub name: String,
}

/// 排序项。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderItem {
    /// 命中随机函数（rand/random）时为函数名。
    pub random_function: Option<String>,
    /// 简单列引用名（PERF.033 的排序键检查用；表达式为 None）。
    pub column: Option<String>,
}

/// FROM 项（PERF.016 单基表判定与 .031/.033 的名字归属）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FromItem {
    /// 表名末段（派生表/表函数为 None）。
    pub table: Option<String>,
    pub table_quoted: bool,
    pub alias: Option<String>,
    pub alias_quoted: bool,
    /// 是否为 JOIN 链上的右侧因子（.034 只看被连接方也含主因子）。
    pub joined: bool,
}

/// 窗口函数使用（PERF.025）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowUse {
    pub function: String,
    pub partitioned: bool,
}

/// 单个查询块的审核形态（body=Select 时才建；写语句根见 StatementAudit）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectShape {
    pub distinct: bool,
    pub projection: Vec<ProjectionItem>,
    /// 命中的窗口函数（无分区的不单独标，partitioned 字段在 WindowUse）。
    pub windows: Vec<WindowUse>,
    /// FROM 项（含 JOIN 链与逗号分隔的全部因子）。
    pub from_items: Vec<FromItem>,
    /// 显式 JOIN 清单。
    pub joins: Vec<JoinShape>,
    /// 逗号分隔的 FROM 组数（>1 即有逗号连接）。
    pub from_groups: usize,
    pub has_where: bool,
    pub where_predicates: Vec<Predicate>,
    pub having_predicates: Vec<Predicate>,
    /// HAVING 的 AND 分支（PERF.024：分支级聚合标记）。
    pub having_conjuncts: Vec<(bool, String)>,
    pub group_by: bool,
    /// 逗号连接之外，限定词（别名/表名，折叠小写）在投影与 WHERE/HAVING/GROUP BY/
    /// ORDER BY 中的使用集合（PERF.034）。
    pub qualifiers_outside_joins: Vec<String>,
    /// 连接条件（ON）里的限定词集合（PERF.034 区分「只用于连接」）。
    pub join_qualifiers: Vec<String>,
    /// 语句内出现过裸列引用（无限定词）即记数（PERF.034 的保守放行条件）。
    pub unqualified_refs: usize,
}

/// 写语句根的审核形态（INSERT / UPDATE / DELETE / MERGE）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatementAudit {
    /// INSERT 形态（根语句为 Insert 时）。
    pub insert: Option<InsertShape>,
    /// UPDATE/DELETE 根的 WHERE 谓词。
    pub write_predicates: Vec<Predicate>,
    /// UPDATE/DELETE 带 LIMIT（MySQL 形态；PERF.012）。
    pub write_limit: bool,
    /// 方言特有 upsert 形态词（on_duplicate_key_update / on_conflict /
    /// replace_into / merge；PERF.028）。MERGE 语句只记录形态词，
    /// 目标/源表的额外条件形态不建模。
    pub upsert_form: Option<&'static str>,
    /// Migration operations that must be reviewed independently of execution safety.
    pub migration_action: Option<MigrationAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationAction {
    DropTable,
}

/// INSERT 审核事实（PERF.027 列清单、PERF.036 行数）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InsertShape {
    pub table: Option<String>,
    /// 显式列清单（不含 BY NAME 形态）。
    pub has_column_list: bool,
    /// VALUES 行数（INSERT … SELECT 为 None）。
    pub values_rows: Option<usize>,
}
