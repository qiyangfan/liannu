# 代码设计（仅文档，apply 阶段照此实现）

本文只写代码怎么落地：核心库的模块划分、核心类型、管线、错误模型、扩展步骤，以及 23 种
经典设计模式（GoF，四人帮那本书里的 23 个）在本引擎的逐一取舍。架构层面的取舍在
`design.md`，不重复。

## 0. 一句话的设计观

- **能用类型表达的约束，不靠纪律。** 该穷尽的匹配写成穷尽匹配，该拒绝的形态让它构造不出来。
- **能做成数据的差异，不写成分支。** 方言差异全在方言包里，规则代码里没有 `if 方言`。
- **能做成纯函数的判定，不留状态。** 引擎构造后不变，规则是「读模型与策略、追加问题项」的函数。

## 1. 模块划分

```
crates/liannu/src/
├── lib.rs             对外门面：只导出 Engine、Guarded、Policy、RowFilter、Report、Dialect 与三类错误
├── engine.rs          Engine：构造与 check / guard 两个方法，把各层串成管线
├── error.rs           InputError / PolicyError / EngineError
├── dialect/
│   ├── mod.rs         Dialect 枚举、Tier、登记表 DialectPack::of
│   ├── pack.rs        DialectPack、LexProfile、NameCase、Defaults 的类型定义
│   └── data/          每个方言一个文件，共 14 个，只有常量（postgres.rs、mysql.rs、oracle.rs …）
├── parse/
│   ├── gate.rs        解析门：长度门 → 括号预扫描 → 解析器 → 深度门
│   ├── depth.rs       括号预扫描与语法树深度
│   └── render.rs      guard 专用：把谓词并进语法树并渲染成 SQL
├── adapt.rs           解析器语法树 → 结构模型
├── model.rs           结构模型：StatementModel、QueryNode、BodyKind、TableRef、FuncCall
├── rules/             判定规则：每条规则一个文件的纯函数，mod.rs 里的 judge 定顺序
│   ├── mod.rs  root.rs  into.rs  nested.rs  lock.rs  func.rs  reserved.rs  schema.rs
├── scope.rs           guard：判定可不可以注入、生成注入计划
├── policy.rs          Policy：构造即校验、与方言默认合并、匹配器
└── report.rs          Report、Finding、Code、Verdict、文案表、规范序列化
```

谁依赖谁（箭头读作「依赖」）：

```
engine ─→ parse、adapt、rules、scope、report、policy
adapt  ─→ model、parse（取解析器类型）
rules  ─→ model、policy、report
scope  ─→ model、report、parse::render
policy ─→ dialect、model
report ─→ model、dialect
parse  ─→ dialect
```

- **认识解析器类型的只有 `adapt.rs` 与 `parse/`**。规则、策略、报告、方言包里不得出现
  `sqlparser::`。用一条门禁脚本守护：在 `rules/`、`policy.rs`、`report.rs`、`scope.rs`、
  `dialect/` 里搜 `sqlparser`，命中即失败。
- 方言包只有数据与纯函数，连语法树都不认识。
- `lib.rs` 之外的模块一律 `pub(crate)`，对外类型只在门面出现一次。

## 2. 核心类型

### 2.1 对外类型（就是契约）

```rust
/// 14 种方言，对应解析器 0.64.0 自带的 14 种真实数据库方言；通用与标准方言不是真实数据库，不登记。
pub enum Dialect {
    Postgres, MySql,                                                    // 认证档
    Oracle, Mssql, Sqlite, ClickHouse, DuckDb,                          // 实验档
    Snowflake, BigQuery, Redshift, Hive, Spark, Databricks, Teradata,   // 实验档
}
pub enum Tier { Certified, Experimental }
pub enum Verdict { Pass, Blocked, Error }
pub enum Severity { Block, Error }

pub enum Code {
    ParseError, DepthExceeded, SqlTooLarge,                       // 错误级
    EmptyStatement, BlockedRoot, BlockedInto, BlockedNode, BlockedLock,
    ForbiddenFunc, CrossSchema, ReservedTable, ScopeNotApplied,   // 拦截级
}

impl Code {
    /// 新增码时编译器强制在这里归类。
    pub fn severity(self) -> Severity { /* 穷尽匹配 */ }
    /// 规则族序号，决定同一语句内问题项的先后。
    pub fn family(self) -> u8 { /* 穷尽匹配 */ }
    /// 文案与修正提示的唯一出处；参数从 params 取。
    fn render(self, params: &Params) -> (String, Option<String>) { /* 穷尽匹配 */ }
}

pub struct Finding {
    pub code: Code,
    pub severity: Severity,           // 由 code 派生，序列化时带上
    pub message: String,              // 英文，由 Code::render 产出
    pub statement: usize,
    pub location: Option<Span>,       // 取不到就不序列化
    pub params: Params,               // BTreeMap：键有序，序列化才逐字节稳定
    pub suggestion: Option<String>,
}

pub struct Report {
    pub contract_version: &'static str,
    pub engine_version: &'static str,
    pub dialect: Dialect,
    pub dialect_tier: Tier,
    pub verdict: Verdict,             // 由 findings 派生，不单独赋值
    pub code: Option<Code>,           // 首个问题项的码
    pub reason: String,               // 「码」或「码: 明细」
    pub statement_count: usize,
    pub statements: Vec<StatementInfo>,
    pub main_table: Option<TableRef>,
    pub tables: Vec<TableRef>,
    pub findings: Vec<Finding>,
}
```

`Report` 只有一个构造函数 `Report::build(context, statements, findings)`：它先按
「语句序号、规则族序号」稳定排序，再从问题项推出 verdict 与 code。verdict 没有第二个写入点，
三者不可能不一致。

```rust
pub struct PolicyDoc {               // 调用方给的原样文档，可序列化
    pub use_dialect_defaults: bool,   // 缺省为 true
    pub reserved_table_prefixes: Vec<String>,
    pub reserved_table_names: Vec<String>,
    pub reserved_schemas: Vec<String>,
    pub forbidden_functions: Vec<String>,
    pub allowed_schemas: Option<Vec<String>>,   // 缺省＝不校验；空清单＝全部拒绝
}

/// 已校验、已与方言默认合并。只能经 Policy::new 得到——非法的策略在类型上不存在。
pub struct Policy { effective: EffectivePolicy }

impl Policy {
    pub fn new(doc: PolicyDoc, dialect: Dialect) -> Result<Policy, PolicyError>;
    pub fn default_doc(dialect: Dialect) -> PolicyDoc;   // 供 policy show-default 导出
}
```

策略内部把字符串都预处理成好比较的形态，判定时不再做大小写转换：

| 清单 | 预处理 | 比对方式 |
| --- | --- | --- |
| 保留表前缀、保留精确名、保留 schema | 折叠小写 | 输入侧也折叠小写（带引号照样折叠） |
| 禁止函数 | 折叠小写，解析成三种形态 | `Bare` 比末段；`Qualified` 比完整限定名；`Prefix` 比末段前缀 |
| 允许的 schema | 原文不动 | 输入侧按方言取键（见 `NameCase`） |

```rust
pub enum RowFilter {
    Eq { column: String },                   // 恰好 1 个值
    In { column: String, values: usize },    // values 是值的个数，1 到 1000
}
```

**行级过滤的参数里没有值。** 引擎只需要三样：列名、比较方式（等于还是属于）、值的个数。个数
决定产物里有几个占位符——「属于 3 个值」渲染成 `IN (:ds_0, :ds_1, :ds_2)`，参数名列表有三项；
值本身由调用方按返回的参数名自己绑定。「产物不含过滤值」因此不是一条靠检查保证的规则，而是
引擎根本拿不到值。个数限定在 1 到 1000 之间：调用方把个数传错（比如传成 `usize::MAX`）时在
入口就报输入错误，不会走到「按个数生成占位符」那一步。列名只接受合法的标识符字符，否则报
输入错误——它是唯一一处由外部提供、拼进 SQL 的文本。

```rust
pub enum Guarded {
    Execute { sql: String, params: Vec<String> },
    Blocked(Box<Report>),
}

pub struct Engine { pack: &'static DialectPack, limits: Limits }

impl Engine {
    pub fn new(dialect: Dialect, options: EngineOptions) -> Result<Engine, InputError>;
    pub fn check(&self, sql: &str, policy: &Policy) -> Report;
    pub fn guard(&self, sql: &str, policy: &Policy, filter: &RowFilter)
        -> Result<Guarded, InputError>;
}
```

- `check` 不返回 `Result`：SQL 文本能引起的一切结果都在 `Report` 里。
- `Guarded` 只有两个变体，`Execute` 里的 SQL 一定带着谓词。「没过滤却拿到可执行 SQL」在类型上
  不存在。

### 2.2 方言包（数据）

```rust
pub struct DialectPack {
    pub dialect: Dialect,
    pub tier: Tier,
    pub lex: LexProfile,
    pub name_case: NameCase,
    pub ident_quote: char,                     // 双引号 / 反引号
    pub placeholders: &'static [&'static str], // 认得的占位符形态，只用于文档与语料
    pub defaults: Defaults,                    // 禁止函数、保留 schema、系统表前缀与名
}

/// 名字比较语义，只用于「允许清单」。拒绝清单一律折叠小写，不走这里。
pub enum NameCase {
    /// 未加引号的名字折叠小写（与服务端一致），加引号的按原文——PostgreSQL。
    FoldUnquoted,
    /// 一律按原文——MySQL 与实验档（是否区分大小写取决于服务端配置，引擎无从得知）。
    Exact,
}

impl NameCase {
    /// 允许清单用的键。策略清单本身永不折叠，所以大小写不同的策略成员天然只能匹配加引号的名。
    pub fn allow_key(self, ident: &Ident) -> String {
        match (self, ident.quoted) {
            (NameCase::FoldUnquoted, false) => ident.text.to_lowercase(),
            _ => ident.text.clone(),
        }
    }
}

impl DialectPack {
    /// 方言登记表。编译期穷尽：加了方言不登记，这里就编译失败。
    pub fn of(dialect: Dialect) -> &'static DialectPack {
        match dialect {
            Dialect::Postgres => &data::postgres::PACK,
            Dialect::MySql => &data::mysql::PACK,
            /* 其余十二个同理 */
        }
    }
}
```

### 2.3 结构模型（规则唯一认识的结构）

```rust
pub struct StatementModel {
    pub kind: StmtKind,           // 根语句的类型
    pub queries: Vec<QueryNode>,  // 语句内全部查询节点，先序、任意深度；根查询恒为第 0 项
    pub ctes: Vec<Ident>,         // 全部 CTE 别名
    pub tables: Vec<TableRef>,
    pub funcs: Vec<FuncCall>,
}

pub enum StmtKind {
    Query, SetOperation, Subquery,          // 只读三类
    Insert, Update, Delete, Merge, Values,  // 数据修改
    Ddl,                                    // 建、删、改结构
    Other,                                  // 其余一切：事务、授权、复制、管理命令…
}
impl StmtKind { pub fn readonly(self) -> bool { /* 只认前三种 */ } }

pub struct QueryNode { pub body: BodyKind, pub into: bool, pub locks: Vec<LockStrength> }

pub enum BodyKind {
    Select, Table, SetOperation, Subquery,   // 只读（Table 是 `TABLE t` 简写）
    Values,
    Write(WriteKind),
}
pub enum WriteKind { Insert, Update, Delete, Merge }
pub enum LockStrength { Update, NoKeyUpdate, Share, KeyShare }

pub struct Ident { pub text: String, pub quoted: bool }   // 已去引号，保留大小写
pub struct TableRef { pub schema: Option<Ident>, pub name: Option<Ident>, pub kind: TableKind }
pub enum TableKind { Base, Cte, Function }
pub struct FuncCall { pub path: Vec<Ident>, pub location: Option<Span> }
```

模型是摊平的列表，不是树。规则不需要知道谁是谁的父节点，只需要回答「任意位置有没有」。
例外只有一处——根语句的类型——见 3.2。

## 3. 管线

### 3.1 判定（check）

```
输入
 │ ① 长度门      字节数超过上限 → SQL_TOO_LARGE，到此为止
 │ ② 括号预扫描  按方言词法轮廓跳过字符串、引用名、注释；括号深度超限 → DEPTH_EXCEEDED，到此为止
 │ ③ 解析        解析器报错 → PARSE_ERROR；空语句段 → EMPTY_STATEMENT；否则得到语句列表
 │ ④ 深度门      解析器递归保护触发或语法树深度超限 → DEPTH_EXCEEDED
 │ ⑤ 适配        每条语句：一次遍历建出结构模型
 │ ⑥ 判定        rules::judge，七条规则按固定顺序执行
 │ ⑦ 汇总        Report::build：排序、推出结论
```

①–④ 合称解析门。门没过就只有错误级问题项，不进任何规则。门内的拒绝越早越便宜：长度门是
常数时间，预扫描是线性时间，都在解析之前。

### 3.2 适配层：一次遍历，穷尽该穷尽的

```rust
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

struct ModelBuilder { queries: Vec<QueryNode>, ctes: Vec<Ident>, tables: Vec<TableRef>, funcs: Vec<FuncCall> }

impl Visitor for ModelBuilder {
    type Break = ();
    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // 记 CTE 别名；记查询节点（body_kind、有无 INTO、锁子句强度）
    }
    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        // 有 INTO 子句 → 给当前的查询节点打标
    }
    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        // 基表、CTE 引用；带参数的（FROM 位置的表函数）除了记成表引用，再记一笔函数调用
    }
    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        // 表达式位置的函数调用
    }
}
```

五条纪律：

1. **遍历交给解析器。** 引擎不写一行「往哪里下钻」。CTE、派生表、LATERAL、EXISTS、IN、函数
   参数里的子查询，访问者都会走到。
2. **穷尽用在「默认分支会放行」的地方。** 查询体枚举必须穷尽（上面的 `body_kind`）；根语句
   （一百多个变体）保留通配分支，但通配分支本身就是拒绝——`_ => StmtKind::Other`。安全上要紧
   的不是「穷尽」这个形式，而是「兜底的方向是拒绝」。
3. **钩子默认是空实现，所以要逐个点名。** `ModelBuilder` 显式实现四个钩子；每个钩子配一条
   「确实到达该位置」的对抗用例（例如「EXISTS 子查询里的 DELETE」证明 `pre_visit_query` 走到了
   表达式内部的查询）。
4. **「位置」信息直接看语法树，不硬塞进摊平的列表。** 两处：根语句类型与主表。
5. **同一种东西会从不同的钩子经过。** 函数既可以是表达式（`pg_sleep(1)`），也可以是 FROM
   位置的表函数（`dblink(…)`、`pg_read_file(…)`）。实测 0.64.0：表函数只触发表引用钩子，
   表达式钩子一次都不触发——函数清单若只在表达式钩子里记，`SELECT * FROM dblink(…)` 就是
   漏网。所以表引用钩子遇到带参数的表名时同时记一笔函数调用，两种位置各配一条对抗用例。

```rust
/// 剥掉括号后的查询体。
fn effective_body(body: &SetExpr) -> &SetExpr {
    match body { SetExpr::Query(inner) => effective_body(&inner.body), other => other }
}

/// 根语句类型。括号包裹的语句不能只看最外层：(DELETE … RETURNING …)、(VALUES …)、
/// (TABLE t) 都是解析器接受的写法（0.64.0 实测），按最外层记会全算成只读的子查询。
/// 做法是剥掉括号后按括号内的查询体定类型：没有通配分支，每条路径都点名。
fn root_kind(query: &Query) -> StmtKind {
    match &query.body {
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
// 归类处：Statement::Query(query) => root_kind(query)；其余语句种类走 StmtKind 的穷尽映射

/// 主表：最外层有效查询（剥掉括号后）FROM 的第一项。集合运算与 VALUES 没有主表。
fn outermost_select(stmt: &Statement) -> Option<&Select> {
    let Statement::Query(query) = stmt else { return None };
    match effective_body(&query.body) {
        SetExpr::Select(select) => Some(select),
        _ => None,
    }
}
```

括号里的九种查询体逐项有归属（下表前两列是 0.64.0 的实测结果）：

| 输入 | 剥掉括号后 | 根语句类型 | 结论 |
| --- | --- | --- | --- |
| `(SELECT 1)`、`((SELECT 1))` | SELECT | `subquery` | 放行 |
| `(SELECT 1 UNION SELECT 2)` | 集合运算 | `set_operation` | 放行 |
| `(TABLE t)` | TABLE 简写 | `subquery` | 放行（第 1 代拒绝，已登记为行为变化） |
| `(VALUES (1), (2))`、`((VALUES (1)))` | VALUES | `values` | 拦截，`BLOCKED_ROOT` |
| `(DELETE … RETURNING *)`、`((DELETE …))` | DELETE | `delete` | 拦截，`BLOCKED_ROOT` |
| `(INSERT …)`、`(UPDATE …)`、`(MERGE …)` | INSERT / UPDATE / MERGE | 同名 | 拦截，`BLOCKED_ROOT` |

这里不能有通配分支。早先的草稿对「括号里的其他查询体」写的是 `_ => Subquery`——方向是放行：
`(VALUES (1), (2))` 会被当成只读的子查询，而不带括号的 `VALUES (1), (2)` 是拦截的，同一条语句
包一层括号就换了结论。改成对括号内的查询体递归归类之后，每条路径都点名，通配分支没有了。

### 3.3 规则层：一组纯函数

```rust
pub(crate) fn judge(model: &StatementModel, policy: &Policy, out: &mut Vec<Finding>) {
    root::check(model, policy, out);      // 根语句类型不是只读三类
    into::check(model, out);              // 任意深度的 INTO
    nested::check(model, out);            // 只读查询里、任意位置的数据修改
    lock::check(model, out);              // 任意查询节点的锁子句非空
    func::check(model, policy, out);      // 禁止函数
    reserved::check(model, policy, out);  // 保留表：末段名、CTE 别名、保留 schema
    schema::check(model, policy, out);    // 允许的 schema
}
```

- `nested` 的前提是根语句只读。根语句本身就是写语句（`DELETE …`、括号包裹的
  `(DELETE …)`、`INSERT … SELECT …`）时，由 `root` 报一条问题项就够了；再报它里面的写节点
  是噪音。所以括号包裹的写语句只有一个问题项：`BLOCKED_ROOT`，语句类型照实写 `delete`；
  括号包裹的 `(VALUES …)` 同理，只有一项 `BLOCKED_ROOT`，类型 `values`。
- 每条规则的签名相同：读模型与策略，往 `out` 追加问题项。没有 trait，没有规则对象。

### 3.4 带行级过滤放行（guard）

```
guard(sql, policy, filter)
 │ ⓪ 校验过滤参数：列名必须是合法标识符，值的个数符合「等于恰为 1 个 / 属于 1 到 1000 个」→ 否则 InputError
 │ ① 同 check 的 ①–⑤，得到语法树与结构模型（不重复解析）
 │ ② 判定不是 PASS → Blocked(报告)，与直接判定逐字节相同
 │ ③ scope::why_not(model) 说注入不了 → 报告追加 SCOPE_NOT_APPLIED → Blocked(报告)
 │ ④ scope::plan(model, filter) 生成注入计划：限定名、列名、参数名列表——纯数据
 │ ⑤ parse::render：把谓词并进语法树并渲染成 SQL（适配层的「出」方向）
 │ ⑥ 产物自检：对产物再判定一次；不是 PASS，或语句类型与表引用变了 → EngineError，不交出
 └ Execute { sql, params }
```

- ④ 与 ⑤ 分开：判定层只产出「要注入什么」，不认识语法树；渲染是适配层的本职。
- ⑥ 多花一次解析（约十几微秒），换来「引擎交出去的 SQL 一定过了它自己的关」。行级过滤是安全
  边界，这次自检值这个价。

### 3.5 错误模型：两条通道

| 情况 | 通道 | 形态 |
| --- | --- | --- |
| 输入太长、太深、解析失败、空语句 | 判定通道 | 报告里的问题项 |
| 命中任何规则 | 判定通道 | 报告里的问题项 |
| 行级过滤注入不了 | 判定通道 | `SCOPE_NOT_APPLIED`，`Guarded::Blocked` |
| 调用方给错参数（方言未登记、上限非法、过滤列名或值数量非法） | 调用通道 | `Result::Err(InputError)` |
| 策略文档非法 | 调用通道 | 构造策略时 `Err(PolicyError)` |
| 引擎自身不变量被破坏（产物自检失败） | 调用通道 | `Err(EngineError)` |

原则只有一条：**SQL 文本能引起的一切结果都走判定通道**。输入不可信，不能让它触发异常。
只有调用方传错参数才走调用通道。核心库不用 `unwrap` 表达控制流；绑定层在最外层兜住 panic，
转成 `EngineError`。

## 4. 扩展步骤

### 4.1 加一种方言

1. `Dialect` 枚举加一个变体。编译器立刻在登记表 `DialectPack::of` 报「缺分支」。
2. `dialect/data/` 加一个文件：档位、词法轮廓、名字比较、占位符、默认清单——全是常量。
3. 加语料：新方言先登记为实验档，带原子语法冒烟集。`liannu dialects` 的输出快照随之更新。
4. 跑全量语料与方言无关语料。

验收标准：规则代码的改动行数为零。适配层与规则层一行都不用动；如果动了，说明有方言差异
漏进了方言包以外的地方。

### 4.2 加一条规则

前提是证据：来自某个消费方的需求，或一组实测数据（宪法「判定类别不凭推测扩张」）。

1. 模型里补这条规则要的事实：`ModelBuilder` 加一个字段与一次分类。
2. `rules/` 加一个文件：一个纯函数。
3. `Code` 加一个变体。编译器强制在 `severity`、`family`、`render` 三处归类。
4. 进 `judge` 的固定顺序。语料加命中用例与放行用例，码表覆盖校验会强制它们存在。
5. `design.md`「行为变化登记」加一行，契约版本按规则递增。

### 4.3 加一个入口（命令行、Python 包，以及 007 的 MCP 服务与 HTTP 边车）

入口只做三件事：把入参转成核心库的类型、调用 `check` 或 `guard`、把结果输出。入口 crate
不得依赖解析器；回放同一份语料，输出逐字节一致。

### 4.4 升级解析器

穷尽匹配把新增的变体变成编译错误 → 逐个裁定归类（只读还是写）→ 全量语料 → 差分裁判 →
大版本升级走 ADR。

## 5. 23 种设计模式的取舍

判断标准是三个问题：**这里有没有该模式解决的那种变化？用语言自带的东西够不够？引入它会不会
带来状态、IO 或绕过门禁的口子？** Rust 的枚举加 `match` 能替代其中一大半类层级方案——模式要
解决的问题还在，只是不需要那套类结构。

### 创建型（5 种）：都不用

| 模式 | 取舍 | 理由 |
| --- | --- | --- |
| 抽象工厂 | 不用 | 「随方言一起变的一整套部件」确实存在（词法轮廓、名字比较、默认清单），但全是静态数据。一份 `static` 常量就是产品族，不需要「先造工厂、再由工厂造部件」两层间接 |
| 生成器 | 不用 | `EngineOptions`、`Limits` 只有两三个字段。Rust 的具名字段结构体字面量已经有生成器的可读性，没有它的样板代码 |
| 工厂方法 | 不用 | 没有需要由子类决定实例化哪个类的场景。`Policy::new` 返回 `Result` 是「构造即校验」，不是工厂 |
| 原型 | 不用 | 没有需要克隆的已配置对象。引擎与策略不可变，按引用共享 |
| 单例 | 不用 | 登记表是不可变的静态常量，不是带惰性初始化和全局访问点的单例。全局可变状态违反确定性红线 |

### 结构型（7 种）：用适配器与外观

| 模式 | 取舍 | 理由 |
| --- | --- | --- |
| 适配器 | **用** | `adapt.rs` 把解析器语法树转成引擎自己的结构模型，`guard` 的产物渲染是反方向。规则层从此不认解析器的枚举，解析器升级只影响这一层 |
| 桥接 | 不用 | 「判定」与「方言」两个变化维度靠数据（方言包）正交组合，不需要两个对象层级各自演化再连接 |
| 组合 | 不用（树由解析器提供） | 语法树本身就是组合体。适配时一次遍历把树摊平成节点列表，规则只看列表，不区分叶子与容器，也就不需要「叶子与容器同一个接口」的类层级 |
| 装饰器 | 不用 | 没有需要动态叠加的职责。「带计数的引擎」「带日志的引擎」会引入状态与 IO |
| 外观 | **用** | `lib.rs` 只导出 `Engine`、`Policy`、`RowFilter`、`Guarded`、报告类型、`Dialect` 与三类错误，把解析门、适配、判定、过滤、序列化藏在少数几个类型后面。命令行的 `run(参数, 输入) → 退出码` 是同一张脸，Python 命令入口与 007 的 MCP 服务、HTTP 边车都调它 |
| 享元 | 不用 | 没有海量细粒度对象。策略清单合计一百多个短字符串，不值得做共享池 |
| 代理 | 不用 | 没有需要替身的昂贵或远端对象（零 IO）。Python 包里的引擎类是对 Rust 对象的直接绑定，由绑定库生成，不是设计出来的代理 |

### 行为型（11 种）：用策略与访问者，命令用枚举代替

| 模式 | 取舍 | 理由 |
| --- | --- | --- |
| 责任链 | 不用 | 规则不是「处理不了就传给下一个」：每条规则对每条语句都执行（为了输出全部问题项），顺序写死在 `judge` 一个函数里。解析门的四步是固定管线，不是可替换的处理者 |
| 命令 | **用枚举代替** | 命令行子命令是「请求即枚举」：`enum Command { Check { .. }, Guard { .. }, … }` 加一个 `run(Command) → 退出码`。采纳了模式的目的（调用方只认一个入口、子命令可增），用一次 `match` 实现，不建命令对象层级 |
| 解释器 | 不用 | 没有自定义的小语言，规则脚本已被否决。函数清单里 `pg_ls_*` 的前缀匹配是一个纯函数，不是解释器 |
| 迭代器 | **用语言内建的** | 规则是 `model.funcs.iter().filter(…)` 这样的链。标准库的 `Iterator` 就是这个模式，不自建遍历接口 |
| 中介者 | 不用 | 规则之间不通信，都是读模型与策略、追加问题项的纯函数，没有需要居中协调的同事对象 |
| 备忘录 | 不用 | 引擎没有需要撤销的状态。`guard` 不在原语法树上改完留痕，每次从原输入重新出发 |
| 观察者 | 不用 | 没有事件订阅。进度回调意味着回调里可以做 IO，还带来调用顺序的不确定 |
| 状态 | 不用 | 引擎构造后无状态。解析门的拒绝是 `Code` 枚举的几个变体，不是状态机 |
| 策略 | **用** | 方言包。同一个问题（怎么比较名字）有按方言选取的算法：`NameCase` 的两个变体加一次 `match`。集合封闭、编译期穷尽、静态分发，而且方言包是可导出的数据 |
| 模板方法 | 不用，并明确警惕 | 没有继承体系；公共骨架靠组合（`judge` 调一组同签名的纯函数）。它的「钩子默认空实现」正是第 1 代漏检的温床——遍历器的默认空钩子让没实现的检查静默跳过 |
| 访问者 | **用，且克制** | 遍历委托给解析器的 `Visitor`，引擎只写一个 `ModelBuilder`、四个钩子（3.2）。克制之处：钩子里能穷尽的枚举必须穷尽；每个钩子配一条「确实到达」的对抗用例 |

**合计**：用 4 种（适配器、外观、策略、访问者），用语言内建代替 2 种（迭代器、命令），
其余 17 种不用。

### 两个容易走偏的地方

- **规则不要做成策略模式的 trait 对象。** 看起来很自然：一个 `Rule` trait，七个实现，一个
  规则列表。但七条规则没有运行时可选、没有各自的状态、顺序固定—— trait 对象在这里只带来
  动态分发和「实现可以散落在任何地方」的可能。七个纯函数加一个 `judge` 更短、更好测。
  策略模式留给真正「按方言二选一」的地方。
- **兜底不能是放行。** 第 1 代的两次漏检（MERGE 没归类、EXISTS / IN 没走到）形式不同，根子
  相同：某个位置没人看，而没人看等于放行。所以本设计里凡是「漏了就放行」的点，要么穷尽匹配
  交给编译器，要么保留通配分支但让通配分支拒绝，要么配一条对抗用例。

### 不是模式、但同样在用的几个手法

- **构造即校验**：`Policy::new` 返回 `Result`，非法策略拿不到 `Policy` 值。
- **让非法状态构造不出来**：`Guarded` 只有两个变体；`RowFilter` 里没有值本身，只有值的个数。
- **静态登记表**：方言登记表是一次穷尽 `match`，不是配置文件，也不是插件发现。
- **文案单一出处**：`Code::render` 穷尽匹配，加码必须写文案。
- **规范序列化**：字段顺序取结构体声明顺序，映射一律用有序容器，不带时间与路径；字符串只转义
  必须转义的字符（双引号、反斜杠、小于 0x20 的控制字符），不转义非 ASCII；数值字段只用整数且
  绝对值不超过 2^53−1，没有浮点数，小数用十进制文本（`008-polyglot-bindings/design.md` D1）。

## 6. 谁来保证什么

| 约束 | 保证方式 |
| --- | --- |
| 解析器新增查询体种类时必须有人裁定 | 编译器：`body_kind` 穷尽匹配 |
| 新增方言必须登记 | 编译器：`DialectPack::of` 穷尽匹配 |
| 新增问题码必须归类并写文案 | 编译器：`severity`、`family`、`render` 穷尽匹配 |
| 规则层不认识解析器类型 | 门禁脚本：指定目录搜 `sqlparser` |
| 入口不含判定逻辑 | 门禁脚本：入口 crate 依赖树不含解析器 |
| 零 IO | clippy 禁用方法清单 + wasm 目标编译检查 |
| 同一次调用里输入只解析一次、只遍历一次 | 结构：判定与注入计划共用同一次适配结果（`guard` 对产物的再判定是另一条输入，另算一次） |
| 括号包裹的根语句不被当成只读 | 编译器：`root_kind` 穷尽匹配、没有通配分支；对抗语料（`(VALUES …)`、`(TABLE t)`、`((DELETE …))`） |
| FROM 位置的表函数进函数清单 | 对抗语料（`dblink(…)`、`pg_read_file(…)` 作表函数） |
| 遍历钩子确实到达各个位置 | 对抗语料（EXISTS、IN、函数参数、LATERAL、多层括号） |
| 官方认为含写操作的输入不被放行 | 差分裁判的单向断言 |
| 所有入口行为一致 | 同一份语料逐字节回放 |
| 行级过滤不泄漏值、不静默降级 | 类型（`RowFilter` 只有值的个数、`Guarded` 两变体）+ 语料 |

## 7. 代码约定（进 `AGENTS.md`）

- `#![forbid(unsafe_code)]`；公开项带文档与类型标注；注释写原因、边界与限制，不复述语法。
- 测试与规则同一个文件（Rust 惯例），语料回放与差分裁判放在 `tests/`。
- 提交前四项门禁全绿；语料期望值的任何改动都要附理由。
