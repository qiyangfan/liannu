//! 结构模型：规则唯一认识的结构（code-design 2.3）。
//!
//! 模型是摊平的列表，不是树。规则不需要知道谁是谁的父节点，只需要回答
//! 「任意位置有没有」。例外只有两处——根语句类型与主表——直接看语法树。
//! 认识解析器类型的只有 `adapt.rs` 与 `parse/`，本模块只定义引擎自己的形态。

/// 根语句类型。只读三类之外一律拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StmtKind {
    /// 普通 SELECT（含 TABLE 简写作根的括号形态？不——TABLE 简写在括号内记为子查询）。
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}
