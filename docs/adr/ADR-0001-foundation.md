# ADR-0001 001 基础判定：契约、门禁与适配

> 本篇按域并入原 ADR-0001~0009 共 9 篇（2026-12-14 合并；原始分篇内容见 git 历史）。
> 状态：已接受　日期：2026-12-12~2026-12-13

## ADR-0001 独立仓库，而不是在 kongming 内拆 crate

状态：已接受　日期：2026-12-12

## 决策

连弩引擎从 kongming 仓独立出来，建立新仓 `liannu`，对外契约定为 2.0（第 1 代是 kongming
仓内 `packages/liannu` 0.2.0，契约第 2 代）。

## 理由

按 2026-09-12 kongming 053 设计用过的五项独立性判据重估（右列是 v2 设计出来之后**能够达到**
的能力）：

| 判据 | 第 1 代（Python 期） | v2 可达能力 |
| --- | --- | --- |
| 外部消费方 | 无 | 命令行与 Python 包面向任何调用方；家族内另有 modou |
| 独立部署形态 | 无 | 单文件命令行 |
| 独立构建矩阵与发版 | 无（绑定在已否决的 Rust 路线上） | cargo 与 wheel 两条构建线、独立版本号 |
| 演进驱动 | 仅 kongming 需求 | kongming 需求 + modou 需求 + 引擎自身契约演进 |
| 独立故障域 | 无 | 引擎缺陷影响所有消费方，需要独立的版本与回归语料 |

五项判据不再全空。引擎是安全关卡，判定结果影响所有消费方；消费方不止 kongming 一个之后，
独立仓多付的成本（一条发布线、跨仓同步）成立。

## 备选方案

- **留在 kongming 内拆 core 与 python 两个 crate**：能拿到大部分工程收益，但引擎永远只能从
  Python 调用，命令行与 MCP 无处安放，modou 也用不上。拒绝。
- **一次性全发**：发布类动作逐个授权（011 D3），建仓与首次提交在前，其余动作各自单独授权。
  与本 ADR 不冲突。

## 影响

- kongming 依赖切到 liannu 2.0（git 标签起步），迁移在 kongming 仓另行立项。
- 契约演进规则（project.md 契约演进）从第一天生效。

## ADR-0002 判定契约：三态、码表、全量问题项与规范序列化

状态：已接受　日期：2026-12-12

## 决策

- **Rust 类型即契约**：报告与策略类型派生序列化与 JSON Schema 生成，`contracts/` 下的 Schema
  由类型生成并入库；其他语言的类型、文档都从它来，不手抄（红线 5）。
- **三态**：`verdict` 取 PASS / BLOCKED / ERROR。ERROR 优先于 BLOCKED：没看懂就不谈拦截。
- **码表固定 12 个**：错误级 3 个（`PARSE_ERROR`、`DEPTH_EXCEEDED`、`SQL_TOO_LARGE`）、
  拦截级 9 个（`EMPTY_STATEMENT`、`BLOCKED_ROOT`、`BLOCKED_INTO`、`BLOCKED_NODE`、
  `BLOCKED_LOCK`、`FORBIDDEN_FUNC`、`CROSS_SCHEMA`、`RESERVED_TABLE`、`SCOPE_NOT_APPLIED`）。
- **全量问题项**：第 1 代命中首个即返回；v2 输出全部命中项，先按语句序号、再按规则族排序
  （非只读根、SELECT INTO、嵌套写节点、行锁子句、禁止函数、保留表、schema 作用域）。
- **兼容文本**：`reason` = 「码」或「码: 明细」，继续满足 kongming 审计契约对
  `CROSS_SCHEMA`、`RESERVED_TABLE`、`FORBIDDEN_FUNC` 的要求。
- **语句类型词表**：只读为 `query`、`set_operation`、`subquery`；其余为 `insert`、`update`、
  `delete`、`merge`、`values`、`ddl`、`other`。不再借用第 1 代的 sqlglot 类名词表。
- **`contract_version` 独立于 `engine_version`**，首个版本均为 2.0.0。
- **问题项带 code 与 params**，message 与 suggestion 用英文；调用方按 code 与 params 自己本地化。
- **位置信息尽力而为**：取不到就省略，绝不给错位置。
- **规范序列化**：字段顺序取结构体声明顺序，映射一律用有序容器，不带时间与路径；数值字段只用
  整数且绝对值不超过 2^53−1，没有浮点数。

## 理由

三态取代 `(passed, reason)`：旧形态的三态靠字符串前缀区分，调用方只能做字符串匹配（kongming
的自愈正是这样），契约演进一次就要修一次消费方。全量问题项让自愈一次拿到全部问题，不用一轮改
一处。verdict 由 findings 派生（`Report::build` 是唯一写入点），三者不可能不一致——判定确定性
（红线 3）靠结构保证，不靠纪律。

## 备选方案

- **沿用 `(passed, reason)`**：拒绝，理由见上。
- **protobuf**：拒绝——纯 JSON 场景多一层工具链，MCP 与命令行都直接用 JSON。

## 影响

- `dialect_tier` 是本变更交付时的字段；002 新增 `dialect_evidence` 并让十四种方言全部默认可用，
  届时 `dialect_tier` 一律为 `certified`、保留字段以兼容。
- 新增码属向后兼容（次版本递增）；改变已有码的含义属破坏性变更（主版本递增）。

## ADR-0003 解析器选型与差分裁判

状态：已接受　日期：2026-12-12

## 决策

- **运行时解析器只用 sqlparser-rs 0.64.0**，方言只能是方言包登记过的那一种（禁用解析器自带的
  通用与标准方言），开启解析器的递归保护。
- **差分裁判长期保留**：PostgreSQL 用官方解析器（pg_query 18.1.0，测试期依赖）；MySQL 在
  持续集成里用对照解析器 sqlglot，接受它比 MySQL 本身宽松，最终裁定走真实数据库（开发期脚本，
  只认错误码 1064）。比对两项：①对标注为「该方言合法」的用例，裁判语句类别与引擎分类一致；
  ②单向断言——裁判认为含写操作的输入，引擎绝不能放行。
- 第 1 代的三层深度防护（括号预扫描、解析器递归保护、语法树深度门）原样移植。
- 已知解析缺口不修：认证档缺口逐条登记为「已知拒绝写法」进语料（方向都是拒绝）；真实语料
  解析成功率门禁负责在缺口开始咬人时报警。

## 理由

真实语料 120/120 可解析、单条判定 14–16 微秒，现有解析器与规则没有需要推倒的问题。换
pg_query 当运行时主解析器绑死 PostgreSQL、wheel 要编译 C 库、protobuf 语法树改写困难、全部
规则要重写，而它带来的唯一能力（更准确）与「白名单判定」的路线无关——解析器宽松不是放行，
严格也不是安全（红线 7）。单向断言专查「写被当成读」，正是第 1 代对抗评审里最危险的那类
问题；解析器每次升级都会改变接受范围，这个检查是升级时的第一道信号。

## 备选方案

- **pg_query 作运行时主解析器**：拒绝，理由见上。
- **双解析器运行时互检**：拒绝——双倍依赖与构建复杂度，没有实测收益。
- **首轮跑完即撤差分裁判**：拒绝——撤了之后解析器升级无人守门。

## 影响

- 差分裁判是测试期依赖（pg_query 要编译 C 库），不进 wheel 与运行时依赖。
- MySQL 裁判的正式容器形态在 002（裁判适配器）；001 只保留开发期脚本。
- 解析器升级流程：穷尽匹配把新增变体变成编译错误 → 逐个裁定归类 → 全量语料 → 差分裁判；
  大版本升级走新 ADR。

## ADR-0004 策略作为输入，方言默认清单可开关

状态：已接受　日期：2026-12-12

## 决策

- 保留表、允许的 schema、行级与列级权限（006）是调用方的**策略输入**；策略在构造时校验、
  不可变、跨调用复用（构造即校验：非法策略拿不到 `Policy` 值）。
- **方言通用默认取全量，共三类**：①有副作用的函数（一条查询里就能读写服务器文件、访问网络
  或改变服务器状态）；②系统 schema；③系统表。`use_dialect_defaults` 为真时与调用方清单合并
  生效，默认为真。认证档清单逐条对照官方文档核实；实验档为初版（002 逐条核实补全）。
- **函数清单支持前缀写法**：成员末尾带 `*`（如 `pg_ls_*`）表示同前缀的函数一律禁止，只用于
  整族都有副作用的函数家族。
- `allowed_schemas` 省略表示不做 schema 作用域校验；提供空清单表示拒绝所有带 schema 限定的
  表引用（写入契约）。
- 禁止函数清单的匹配规则：成员不含点号时与函数名末段比对（折叠小写）；含点号时与完整限定名
  比对（各段折叠小写）；末尾带 `*` 时与末段名的前缀比对。
- kongming 接入后**保留方言默认开启**（已裁定）：引擎默认把 `pg_catalog`、`information_schema`、
  `pg_toast` 设为保留 schema、`pg_` 前缀表设为系统表，与 kongming「禁止模型探测系统目录」的
  产品口径一致。

## 理由

红线 6：`sys_user`、`rag.query_history` 是业务事实，写死在引擎里第二个消费方就没法用；而
`pg_read_file`、`load_file`、`pg_sleep` 这类函数的危险性不随调用方变化，不设默认等于开箱即漏。
第 1 代的清单只有 12 个函数，实测 11 条语句调用 16 个清单外的危险函数全部放行；一次对照官方
文档取全，比每出一次事补一个强。前缀写法是因为官方每个大版本都往函数家族里加成员，逐个点名
跟不上版本，按前缀多拦的方向是安全的。

## 备选方案

- **引擎内置 kongming 的清单**：违反红线 6，拒绝。
- **保持每次调用传入清单**：转换开销照付，单源仍靠测试纪律维持，拒绝。
- **不设方言默认**：开箱即漏，对开源使用者是陷阱，拒绝。
- **函数白名单（默认全禁）**：没有消费方需求与实测数据，且会拦掉大量只读函数，拒绝。

## 影响

- 清单内容与复核记录进 `docs/contract.md`；清单数据文件带来源注释。
- 默认清单调用方可查看（`policy show-default`）、可关闭、可追加。

## ADR-0005 默认拒绝收口：guard 入口、行锁子句、输入上限

状态：已接受　日期：2026-12-12

## 决策

**带行级过滤放行只有一个入口 `guard`**，结果只有两种：「可执行」（产物 SQL 与参数名列表，
谓词已注入）或「拒绝」（判定报告）。谓词注入不了的形态（多语句、集合运算、派生表、表函数、
主表定位不到）一律拦截，问题码 `SCOPE_NOT_APPLIED`、原因放 params，不返回原文 SQL。
公开的改写接口不再存在。

- **产物自检**：引擎对产物再判定一次；不是 PASS、或语句类型与表引用与原查询不一致，按引擎
  错误处理，不产出 SQL。
- **行锁子句按写处理**：查询的任意深度出现行锁子句即拦截，问题码 `BLOCKED_LOCK`，params 含
  锁强度。PostgreSQL 认 4 种、MySQL 认 3 种；解析不了的形态（`FOR NO KEY UPDATE`、
  `FOR KEY SHARE`、`LOCK IN SHARE MODE`、Oracle `WAIT n`）按解析失败拒绝，方向相同。
  该规则不进策略，调用方关不掉。
- **输入长度上限默认 64 KiB**；非法上限（深度上限小于 1、长度上限非正）在构造时报输入错误，
  最大整数仍合法。
- **过滤参数**：列名只接受合法标识符字符；等于恰好 1 个值、属于 1 到 1000 个值；参数里没有
  值本身，只有值的个数——非法过滤参数报输入错误，不产出任何 SQL 文本。
- **谓词的限定名保留原引用的引号形态**（PostgreSQL 双引号、MySQL 反引号）。
- **SELECT INTO 的识别覆盖任意深度**（顶层、CTE 体内、派生表内、集合运算分支、表达式内子查询）；
  MySQL 的 `SELECT … INTO @变量` 同样被拦。
- 命令行退出码只有三个：0 放行或可执行，1 拒绝，2 用法或输入错误。

## 理由

第 1 代的改写接口返回「已改写 / 未改写 / 错误」三分结果，「未改写」照样带着一份原文，调用方
漏判一次就把没过滤的 SQL 发了出去；kongming 的降级（主表定位不到就不过滤）正是这个形态。
「没过滤却拿到可执行 SQL」要在类型上不存在（红线 2 的默认拒绝）。行锁子句要 UPDATE 权限、
把行锁持有到事务结束，不是只读；第 1 代对可解析的 4 种全部放行。输入上限是因为约 1 MiB 的
对抗性输入就能把峰值内存推到约 1.2 GiB，而真实查询最大 924 字节。

## 备选方案

- **保留三分结果、把「未改写」做得更显眼**：再显眼也要调用方自己检查，漏检后果与第 1 代相同，
  拒绝。
- **`guard` 之外保留 `rewrite` 给高级调用方**：两个入口做同一件事，其中一个不带保护等于保护
  可以绕过，拒绝。
- **行锁子句维持放行**：只读分析没有理由锁行，放行等于允许一条「查询」卡住生产写入，拒绝。

## 影响

- 「先锁再改」需求的调用方会被拦：这类调用不该走只读通道，属预期行为。
- `INTERSECT` / `EXCEPT` 从拒绝变为放行（只读根白名单收全集合运算）；`VALUES` 根语句与括号
  包裹写法仍拦；`(TABLE t)` 从拒绝变为放行。全部登记在 design.md「行为变化登记」。

## ADR-0006 技术栈与工作区分层

状态：已接受　日期：2026-12-12

## 决策

- **Rust stable，Cargo workspace**，三个成员：
  - `crates/liannu`：核心库（解析适配 / 方言包 / 判定规则 / 行级过滤 / 报告与策略类型），
    纯库、零 IO，`#![forbid(unsafe_code)]`，可编译到 WASM；
  - `crates/liannu-cli`：命令行，库函数化（参数与标准输入 → 退出码），供其他入口复用；
  - `crates/liannu-python`：Python 扩展（pyo3 只出现在这一个 crate）。
- Python 侧另有薄门面 `python/liannu/`（类型桩、异常、`__main__` 与命令入口）。
- 核心库内部按依赖方向分四层：方言包 → 解析适配 → 判定规则与行级过滤 → 报告与策略类型；
  规则层不得引用解析器的类型，认识解析器类型的只有解析适配层。
- 绑定相关依赖（pyo3）与异步运行时只允许出现在各自的入口 crate，由 `cargo tree` 门禁守护。
- 核心库 `rust-version = "1.96"`（立项时稳定版 1.98 往前两个小版本）；持续集成固定用最低版本
  对核心库跑 `cargo check --locked`。
- 许可证 Apache-2.0（owner 2026-12-13 确认，在 Apache-2.0 与 MIT 之间授权自裁，取 Apache-2.0，
  理由是带专利授权条款；以来源仓库 LICENSE 为准，不取第 1 代 crate 元数据里的 MIT）。

## 理由

核心库成为普通 Rust 库，任何 Rust 程序可直接引用；单 crate 用 feature 开关控制绑定会让核心库
被动携带绑定依赖、feature 组合难以穷举测试。分层让「规则里没有方言分支」与「解析器升级只影响
适配层」可由编译器与门禁脚本机械检查，不靠纪律。

## 备选方案

- **单 crate + feature 开关**：拒绝，理由见上。
- **分层不做、一个 core 目录平铺**：规则会直接读到解析器类型，第 1 代的漏检形态复发，拒绝。

## 影响

- wheel 的目标平台按消费方定：macOS arm64、Linux x86_64、Linux arm64。
- kongming 接入先以 git 标签依赖；之后可改为 wheel 直链。

## ADR-0007 一致性语料是可执行规格

状态：已接受　日期：2026-12-12

## 决策

- `corpus/` 下的一致性语料是行为的可执行规格：每条用例含标识、方言、档位、输入、策略、上限、
  标签（原子语法 / 对抗 / 真实 / 深度 / 已知拒绝写法）、是否为该方言合法写法、期望的规范序列化
  报告。
- **所有入口回放同一份语料**（Rust 库、命令行、Python 包），输出逐字节比对；方言无关语料在
  全部已启用方言上回放，除 `dialect` 与 `dialect_tier` 外逐字节相同——这是「规则里不许有方言
  分支」的可执行检查（红线 4）。
- 期望值冻结流程：首次由实现产出候选值，逐条审校后冻结；此后回放逐字节比对，修改期望值须附
  理由。对抗语料与实验方言冒烟集**只增不删**，由校验脚本强制。
- 语料门禁还包括：码表覆盖校验（每个问题码有命中用例、每个拦截码有放行用例）与差分守卫
  （ADR-0003 的两项比对）。

## 理由

「一次解析，处处一致」靠纪律守不住，只能靠同一份语料在各入口上回放（红线 4）。第 1 代所在
链路一条 SQL 被重复解析约 11 次，入口一多行为漂移就是必然。期望值冻结后语料就是回归网，
修改判定逻辑时任何行为变化都会被逐字节比对暴露。

## 备选方案

- **各入口各写各的测试**：漂移正是测试不一致造成的，拒绝。
- **快照测试代替语料**：快照只锚定单一入口，跨入口一致性还是要语料，两者并存但以语料为准。

## 影响

- 语料规模（001 交付时）：第 1 代冻结基线 121 例 + 深度例 2 条、pytest 用例 28 例、kongming
  真实查询 120 条、PostgreSQL 原子 320 条、MySQL 原子 311 条、十二种实验方言冒烟集 905 条、
  MySQL 可执行注释 24 条、第 1 代缺陷用例（11 种形态）与 guard 拦截用例。
- 实验档只冻结冒烟集；四类语料与官方裁判在 002 补齐。

## ADR-0008 方言分两档：认证档与实验档

状态：已接受　日期：2026-12-12（002 将以证据等级取代两档）

## 决策

十四种方言全部登记，分两档：

- **认证档**：PostgreSQL、MySQL。方言包五样（词法轮廓、名字比较语义、占位符、默认清单、语料）
  齐备并逐项核实；默认可用；行为受契约版本约束。
- **实验档**：Oracle、SQL Server、SQLite、ClickHouse、DuckDB、Snowflake、BigQuery、Redshift、
  Hive、Spark、Databricks、Teradata。词法轮廓取通用版、名字比较取保守规则、默认清单为初版；
  默认不可用（构造时须显式开启）；报告标 `dialect_tier: "experimental"`；调整不构成破坏性变更。

每种对外标注证据等级是诚实标注，不是交付批次；接一种方言的成本是「一个数据文件加一份冒烟集」，
规则代码一行不改。

## 理由

实测表明「只认只读」核心规则跨方言通用，接通一种方言几乎零成本；但每种数据库都有自己
「一句查询就能干副作用」的形态（SQL Server 的 `SELECT … INTO`、DuckDB 的 `query()` 表函数、
Oracle 的 `UTL_HTTP`），没逐条核实过就标「已支持」等于给人虚假的安全感（红线 11：说的每一句
都要有证据）。分档让接通快、承诺诚实。十二种一次登记是因为登记成本几乎为零而立项实测也都
跑过；登记了不核实才是问题，所以核实之前一律实验档。

## 备选方案

- **001 只登记 PostgreSQL 与 MySQL**：开源项目只认两种数据库说不过去，且登记成本为零，拒绝。
- **十四种一律按认证档交付**：九种的默认清单没有逐条核实就标「受契约保护」，拒绝。
- **按证据等级（A/B）直接交付**：002 的路线——001 先按两档交付，002 补齐事实后用证据等级
  取代两档并取消实验档开关。

## 影响

- 两档的去向：002 补齐十四种方言的默认清单、内置函数登记表与四类语料，接上九个官方裁判，
  用证据等级取代两档，实验档开关随之取消，届时 `dialect_tier` 一律为 `certified`。

## ADR-0009 扩展结构：适配层 + 方言包，不做运行时插件；遍历纪律

状态：已接受　日期：2026-12-12

## 决策

**适配层（穷尽匹配）**：判定核心不直接读解析器的语句种类；解析结果先经适配层映射为引擎自己的
结构模型。映射必须穷尽匹配——查询体归入「只读三类」（SELECT、TABLE 简写、集合运算、子查询）
之外的全部归为写节点并写明节点类型名；根语句类型剥掉括号再定，括号内的查询体逐项归类、不用
通配分支。解析器升级新增语句种类时编译失败，必须有人看一眼新种类该归哪边。

**方言包（策略）**：方言差异只进方言包——词法轮廓、名字比较语义、占位符形态、默认清单、语料
是方言包的全部内容；规则代码里出现方言分支即违规（门禁脚本在规则、策略、报告、scope、方言
目录里搜 `sqlparser`，命中即失败）。方言与规则都在仓库内静态注册，**不做运行时插件**：不从
文件、环境变量或网络发现实现。

**遍历纪律**：需要覆盖「任意位置」的判定——嵌套写节点、SELECT INTO、行锁子句、CTE 别名、
表引用、函数调用——一律用解析器的通用遍历器做一次全树扫描，钩子里只做分类或记录，不手工
下钻。钩子默认是空实现，依赖的每个钩子都必须显式实现并有对抗用例证明「确实到达该位置」。

## 理由

第 1 代的两次漏检形式不同、根子相同：规则直接对着解析器的查询体枚举点名并用通配分支兜底，
第四种 `Merge` 漏网，藏在 WITH 里的 MERGE 被判放行；手工下钻只沿「FROM → 派生表 → 嵌套 JOIN」
走，EXISTS、IN 子查询里的写语句整棵没人看（2026-12-12 实测，11 种形态）。修复实践已验证：
改用解析器通用遍历器、查询体逐项点名后，删掉 134 行手工下钻代码，11 种漏网形态全部拦下，
原有行为只增不减。运行时插件违反零 IO 与确定性红线（要读外部资源），第三方实现还能绕过
语料门禁标着「已认证」其实没验过。

## 备选方案

- **规则直接读语法树、补上 MERGE 分支**：补的是症状，下次枚举扩张还会漏，拒绝。
- **手工下钻、补上 EXISTS 与 IN 两种位置**：位置是枚举不完的，拒绝。
- **热加载插件（动态库、脚本、配置文件规则）**：运行时 IO、不可穷举测试、绕过门禁，三条都
  踩红线，拒绝。
- **配置文件写规则**：规则是安全判定的主体，放进配置等于把判定逻辑交给不受门禁约束的文件，
  拒绝。

## 影响

- 多一层映射与一个内部模型类型（约数百行），换来解析器隔离、编译期穷尽检查与方言无关语料
  一致性测试。
- 规则不做成 trait 对象：七条规则没有运行时可选、没有各自状态、顺序固定，七个纯函数加一个
  `judge` 更短、更好测。


## ADR-0087 多模型数据访问路线：模型独立契约，不做万能 AST（020）

- **决策**：产品定位收敛为「AI 应用数据访问分析内核」，SQL 保持为唯一主干与当前唯一
  已实现模型；非 SQL 能力按**模型独立契约**增量进入（MongoDB 请求/聚合管道、
  Elasticsearch Query DSL、Redis 命令、向量检索请求各自拥有输入类型、规则与风险事实）。
  模型之间可共享的仅限语义完全一致的外壳：来源身份、证据类别、时间窗、采样完整度与
  有明确定义的数值单位；请求树、计划算子与风险解释一律不统一。
- **比较过的三个方案**：
  - *SQL-only 不动*：复杂度最低、零迁移，但无法表达文档、搜索、缓存与 AI 检索的数据
    访问风险——定位与真实使用场景脱节，弃。
  - *把非 SQL 产品塞进 SQL `Dialect`*：表面省事，实际把方言包变成产品分支大杂烩，
    混淆「SQL 方言」与「非 SQL API」两个概念，规则反例与维护成本随产品数膨胀，弃。
  - *万能查询/计划 AST*：统一树要付转换成本并丢失来源节点含义（`COLLSCAN`、
    `shard time`、`DB hits` 各有产品语义），验证容易变成验证归一化而非产品事实，弃。
  - *模型独立契约（取）*：纯核心内以数据访问模型隔离输入、规则与结果；共享外壳仅限
    可统一定义的元数据。复杂度中等；不新增核心依赖；SQL API 原样保留、新模型增量
    进入；回退方式 = 单个模型契约整体下线，不触碰 SQL 主干字节。
- **不按产品拆 crate**：模型契约先同居核心；仅当模型专属解析依赖违反 WASM 编译、
  许可证、`unsafe` 或构建边界时才拆纯库 crate。规划期拆包只增加门面与发布组合，收益不足。
- **路线等级（表达价值与边界，不是开发批次或版本号）**：基线 = 14 种 SQL 方言 +
  018 计划分析 + 019 工作负载（SQL-only）；P1 = MongoDB、Elasticsearch（独立引擎方向）；
  P2 = Redis/Valkey 命令与缓存观测、向量检索（先逐产品选定契约）；P3 = 图、宽列、
  其他文档/搜索、专有时序语言（候选）；范围外 = 消息队列、注册/配置/协调、通用 JDBC
  与 SaaS 业务连接器（不是数据访问分析）。
- **支持声明的判据**：连接协议兼容 ≠ 计划格式兼容（TiDB 之于 MySQL、Easysearch 之于
  Elasticsearch）；多模式产品（Spanner、OceanBase、DynamoDB）按实际 API 逐个声明；
  SQL 网关（Kyuubi）按底层引擎分析；连接模板（JDBCX、Custom (MySQL/PostgreSQL)）
  不产生支持承诺。103 个截图卡片的全量映射在 `blueprint.md` 第 15 节维护。
- **Memcached 契约落地（043）**：登记表以官方 Memcached 1.6.47 `protocol.txt` 为唯一命令规范源，版本快照与 manpage 入库于 `corpus/memcached/metadata/`；官方没有机器可读命令元数据，因此登记表人工甄别，每条记录回指协议章节并标 `OfficialProtocolDocument`。二进制协议按官方弃用声明不收录。与 Redis 034 的码集差异有两项：不设 `SCRIPT_EXECUTION`，因为 Memcached 没有脚本设施；不设 `NO_EXPIRY_WRITE`，因为存储命令必须声明 exptime，且内存 LRU 逐出不具备 Redis 持久存储无界增长的结构前提。命令名严格遵循官方「全小写且大小写敏感」口径；大写形态不归一，按 `UNKNOWN_COMMAND` fail-closed。042–045 分别承接外壳、模型、服务与绑定面。

## ADR-0088 标识符匹配语义收敛为方言事实 + 单一共享匹配函数（023）

- **决策**：标识符（表/CTE/别名/列）的匹配口径收敛为方言包事实 `identifier_matching`
  （表类含 CTE 与别名、列类两个 `MatchMode`：未引号轴 fold_lower / fold_upper / exact，
  引号轴 fold / exact）；名称解析、目录表匹配、画像 CTE 判定三处共用 resolve 的唯一
  匹配入口 `identifier_matches`（ASCII 折叠，KP-05 口径），不再各自私设口径。14 方言
  逐条登记官方证据（023 变更 research.md；ClickHouse 为探针口径，官方后续明确以官方为准）。
- **比较过的三个方案**：
  - *现状登记不修*：零改动，但 resolve/catalog/profile 三口径互相矛盾（同一输入上
    血缘与画像打架、PG 带引号引用误判目录存在），已知缺陷不得放任，弃。
  - *局部补丁*（在 profile 补引号标记、catalog 补引号参数而不动口径来源）：修一处
    错一处，方言语义仍散在三个调用点，下一个边缘（fold_upper、对象类分裂）还会再错，弃。
  - *事实 + 共享函数（取）*：方言差异沿数据走（红线「方言差异只进方言包」的同类实体
    差异表达），三调用点共享唯一比较算法；CTE/别名按方言事实匹配，目录查找使用与调用方
    策略合成的模式，画像仍不依赖目录。
- **策略合成（保守方向）**：调用方目录的 `case_sensitive` 策略只在 SQL 名与目录对象比较时
  与方言事实按轴取更严格者（任一方精确即精确）——引擎零 IO 拿不到部署真相（MySQL
  `lower_case_table_names`、SQL Server 排序规则、Snowflake 会话开关、Redshift/BigQuery
  开关），向精确收是 fail-closed：宁可判「目录里找不到」，不误判存在。
- **Rust API 破坏（并入未发布 3.0.0）**：`catalog::find_table` 签名改为
  `find_table(schema: Option<(&str, bool)>, table: (&str, bool), mode: MatchMode)`——
  引用侧（含 schema 段）携带引号标记、匹配模式显式传入。一行式迁移：
  `find_table(schema.map(|s| (s, false)), (table, quoted), mode)`。不留旧签名并存变体。
- **行为变化面**：结论变化集中在「带引号 × 大小写不同」组合（三个分歧方向：SQLite 族
  带引号 CTE 从漏匹配变匹配、PG 族带引号表引用从误匹配变不匹配、resolve/profile 打架
  消失），另两处同向收紧：带引号列定义按引号轴精确（未引号引用不再折叠命中 `AS "X"`
  类定义列）、schema 限定段同口径（旧实现无条件折叠，CS 目录或带引号限定段下大小写
  不同不再命中）；JSON 契约结构不变。既有冻结语料逐字节不变（变化组合零踩踏的
  机器证明）；新对抗语料 `corpus/identifiers/` 43 案（14 方言 ≥2 案矩阵）十入口逐字节回放。
- **实施期补口**：`build_from_ddl` 先按方言把未引号 DDL 名落成数据库 canonical 名
  （PG 折小写、Oracle 折大写、精确方言保原文），目录校验/合并改用同一身份键，避免
  `CREATE TABLE Foo` 被 PG 消费者查不到；性能规则的目录列、索引列与主键证明改用列类
  共享口径，不再在语义解析判「列不存在」后仍用私设折叠读取类型。

## ADR-0090 多模型证据外壳：字段白名单即宪法，负载单一挂载点（031）

- **决策**：非 SQL 模型报告的唯一共享层是 `model-envelope/1` 外壳，自身字段白名单
  冻结为九项（契约版本、模型、产品声明、版本声明、证据类别、采样完整度、可选时间窗、
  结论三态、负载挂载点），机器守卫（`FIELD_WHITELIST` + 键集合断言测试）拦新增字段——
  扩白名单必须先改本 ADR。模型负载以 `serde_json::Value` 整体挂载（外壳不拆解不翻译；
  确定性由 serde_json 有序映射保证），负载内部结构由各模型契约独立定义、schema 各自
  登记，外壳层零知识。结论三态复用既有 `Verdict`（PASS/BLOCKED/ERROR）；模型 finding
  用自有类型（SQL `Code` 是固定码表不共用）。外壳只嵌契约版本不嵌引擎版本（与
  workload、query-plan 同口径），冻结语料不随引擎 bump 重生成。
- **fail-closed 口径**：未知字段、未知枚举值、契约版本不符、声明为空、时间窗倒置
  一律拒绝（构造与解析双入口同口径，稳定错误码 ENVELOPE_*）；错误态（verdict=ERROR）
  是「负载合法但分析报错」的语义，输入坏不产出外壳而是拒绝。
- **比较过的方案**：复用 SQL report 头（白名单失去封闭性，弃）；外壳内定义各模型
  负载字段（每接一个模型改一次外壳类型与 schema，模型间发布耦合，违宪，弃）；
  泛型 `ModelEnvelope<P>` 按模型实例化（schema 组合爆炸、031 期无实例可派生，弃）；
  单一 `payload` 透传挂载点（取）。
- **落地事实**：`crates/liannu/src/envelope/`（031），`contracts/model-envelope.schema.json`
  由类型派生入库，`corpus/envelope/` 冻结语料（12 案：四模型来源身份、证据四值、
  完整度三值、时间窗两态、三态、三类拒绝）逐字节回放；`ts_types_sync` 生成物同步。
  完整度命名 `SamplingCompleteness`（与既有 `explain::Completeness` 的节点解析完整度
  语义不同，TS 生成器重名守卫抓出后改名）。
- **Memcached 外壳扩展（042，owner 已授权实施）**：全谱系重裁按五关准则将 Memcached
  列为 P2 末位；外壳 `ModelKind` 封闭枚举新增 `memcached`，不扩九字段白名单、不改
  fail-closed 语义。`ModelKind` 是 Rust 对外类型且映射到冻结 JSON Schema 与各语言类型桩，
  增变体是消费者可见的契约扩展；本次在未发布的 4.0.0 主版本内承载，043 模型负载与
  044/045 入口接线依赖此变更。若回退，撤销枚举值并重生成 schema/类型桩，不迁移数据。

## ADR-0091 MongoDB 契约落地：Extended JSON v2 词表封闭与运算符零上报（032）

- **决策**：输入为 wire 命令文档（canonical/relaxed Extended JSON v2），支持 find、
  aggregate、count、distinct、update、delete、mapReduce 七命令；`$` 词表（类型标签 /
  运算符 / 聚合阶段三张静态表）按 9.0 冻结，未知 `$` 键 fail-closed 拒绝（扩展走 ADR
  与登记管线）。十个拦截码：UNSUPPORTED_COMMAND（兜底）、SERVER_SIDE_JS（含 mapReduce）、
  UNBOUNDED_FIND、FULL_SCAN_SHAPE、FIELD_EXPOSURE、AGGREGATION_FAN_OUT、
  UNBOUNDED_AGGREGATION、AGGREGATION_WRITE_STAGE、PRIVILEGED_META_STAGE、
  WRITE_ALL_DOCS（只用于 update/delete 全集合写入）。
- **运算符键零上报**：`$ne`/`$gt` 等运算符键是查询语言正常词汇，官方 FAQ 明确
  「users cannot hijack a query」；运算符注入的风险在生产链路（应用把未校验的外部
  JSON 直转查询文档，见官方 client-libraries best practices），不在请求结构层。
  注入相关的唯一上报面是官方安全清单点名的服务端 JS 执行承载（$where/$function/
  $accumulator/mapReduce，缓解：--noscripting）。
- **诚实边界**：不报实际索引使用（planner 运行时选计划）、不报集合规模、正则只按
  句法前缀条件表述（/^a/ 与 /^a.*/ 官方明示效率不同）、$expr 只按官方文档化范围。
- **来源声明语义**：product/declared_version 为空是调用方用法错误层（Err，对齐
  「方言未登记」）；请求内容问题一律产出 verdict=ERROR 报告（稳定错误码），不抛异常。
- **落地事实**：`src/mongo/`（51 单测）、`corpus/mongo/` 27 案逐字节回放、
  `contracts/mongodb-input.schema.json` 与 `contracts/mongodb-analysis.schema.json`
  （输入与负载契约），CLI `mongo` 子命令（退出码 0/1/2）、ADR-0087 增补见本条。

## ADR-0092 Elasticsearch 契约落地：封闭字段面与 hedging 措辞纪律（033）

- **决策**：输入为 `_search` 请求体，body 顶层字段 / 查询类型 / 聚合类型三张封闭
  表按 9.6 冻结，未知键 fail-closed 拒绝（`ES_UNKNOWN_FIELD` / `ES_UNKNOWN_QUERY_TYPE`
  / `ES_UNKNOWN_AGG_TYPE`）；索引目标在 URL 不在 body，`targets` 是调用方填入的纯
  inventory，引擎不判越权。九个拦截码：FULL_SCAN_SHAPE、LEADING_WILDCARD、
  SCRIPT_EXECUTION（六入口统一为 body 内 script 键 + sort `_script`）、
  DEEP_PAGINATION_WINDOW（from+size 越文档化默认 10,000）、UNBOUNDED_AGGREGATION
  （significant_terms；terms size > 官方默认 10；cardinality precision_threshold
  ≥ 官方封顶 40000——composite 默认 size 10 + after 流式分页属有限默认分页，
  不归无界）、PARTIAL_RESULTS
  （terminate_after / timeout / track_total_hits 各自成发现）、FIELD_EXPOSURE
  （只看 `_source`，`fields` 清单不抑制；建议只提 _source.includes/excludes）、
  EXPENSIVE_TERM_SHAPE（prefix / fuzzy max_expansions > 50）、ALL_FIELDS_QUERY。
- **hedging 纪律**：官方 cost 措辞全是 can/may 级——发现说明跟随（有架构测试断言
  禁止 is slow / will be expensive 类绝对断言）；是否实际昂贵取决于目标索引结构，
  静态不可知（020 证据边界）。
- **淘汰项记录**：composite「无界」不采纳（官方为默认 size 10 + after 流式分页，
  只引 "is expensive" 警告）；pre_filter_shard_size 不作完整性风险（官方仅描述为
  预筛参数）；cardinality 默认 3000 未在文档复现，不冻结；match operator OR 默认
  不设码（噪音面大于事实面）。
- **落地事实**：`src/es/`（53 单测）、`corpus/es/` 37 案逐字节回放、
  `contracts/elasticsearch-analysis.schema.json`、CLI `es` 子命令。

## ADR-0093 Redis 契约落地：官方元数据登记表与容器子命令归一（034）

- **决策**：输入为 RESP 数组文本形式（inline/对象形态拒收）；登记表 =
  官方 8.12 分支 `src/commands/**.json` 合并快照（480 条源条目 = 460 可执行命令
  + 20 容器项，since 1.0.0–8.12.0，入库 `corpus/redis/metadata/commands-8.12.json`，
  生成器过滤容器项产出 460 条静态表）。
  六个拦截码 + UNKNOWN_COMMAND 兜底：KEYSPACE_SCAN（KEYS 官方 WARNING）、
  UNBOUNDED_READ（官方复杂度以元素数为变量的命令族 + 形状判定：LRANGE/ZRANGE/
  GETRANGE 的 -1 端点、SORT 无 LIMIT、SPOP 带 count、BITCOUNT 无区间）、
  DESTRUCTIVE_COMMAND（自命名：FLUSHALL/FLUSHDB/SWAPDB/CLUSTER RESET/
  SCRIPT FLUSH/FUNCTION FLUSH/SFLUSH/TRIMSLOTS——官方无 DESTRUCTIVE flag，@dangerous 是 ACL
  类别，登记表命名不撞官方术语）、ADMIN_COMMAND（登记表 admin flag，官方
  「normal applications will never need」）、SCRIPT_EXECUTION（scripting 组 +
  EVAL*/FCALL*/FUNCTION LOAD；脚本体不做语义分析——诚实边界）、
  NO_EXPIRY_WRITE（SET 无 EX/PX/EXAT/PXAT——KEEPTTL 只在键已有 TTL 时保留，静态无法
  证明；APPEND 无修剪通道）。
- **容器子命令归一**：RESP 的 `CONFIG SET x` 命令名是 CONFIG、子命令是首参数；
  登记表按官方全名（CONFIG SET）登记——首查裸名，未中按全名重查并消费首参数；
  arity 官方个数含命令名本身（容器子命令全名占多词），按词数折算校验。
- **Valkey 边界**：登记表冻结 Redis 8.12；Valkey-only 名单（research 的 54 条差异
  命令逐条甄别后 18 条——其余为 Redis 8.12 已收编或双方较新命令，其中
  DELEX/HOTKEYS GET/MSETEX/CLUSTER SYNCSLOTS/HOTKEYS RESET 显式记入剔除注记，
  静态一致性测试守卫）只出现在 UNKNOWN_COMMAND 提示文本，不参与
  判定——两声明下判定逐字节相同（语料对照）。
- **登记表事实全落地**：flags（规则判定）、ACL 类别（发现说明）、复杂度带
  （机械推导 fast/scaled/other，负载承载）、since（负载承载）；批量扇出键数
  （MGET/MSET/DEL/UNLINK/SINTER/SUNION/SDIFF）为负载事实，无阈值。
- **落地事实**：`src/redis/`（29 单测）、`corpus/redis/` 36 案逐字节回放（ERROR
  样例同样冻结完整外壳 JSON）、`contracts/redis-input.schema.json` 与
  `contracts/redis-analysis.schema.json`、CLI `redis` 子命令。

## ADR-0094 Milvus 契约落地与向量首产品选定（035）

- **向量首产品选定（020 留下的逐产品决策）**：Milvus。选型理由：RESTful API v2
  JSON 官方文档化最完整（v1 已宣布弃用；gRPC proto 的向量走二进制
  placeholder_group，JSON 化丢失语义）；布尔表达式有官方模板占位符机制
  （exprParams/filter_params），与 SQL 侧谓词占位符约定同构；参数语义有官方
  参数页可作证据。Qdrant/Weaviate/Chroma 保持候选，各自独立裁决，不继承本契约
  任何规则（020「不合成通用向量 AST」）。
- **决策**：输入为 RESTful v2 请求体按端点分派（search/query/hybrid_search/get/
  insert/upsert/delete + 集合管理面），字段面 camelCase 按 3.0 冻结、未知字段
  fail-closed 拒绝；`searchParams` 内 metric 键按官方 REST 指南收 `metric_type`
  （camelCase 双收并注记「可能被忽略」——官方 API 参考与指南两处口径分裂）；
  partitionName 读面复数/写面单数。十个拦截码 + 集合管理独立事实族：
  NO_FILTER、UNBOUNDED_LIMIT（缺失 + limit+offset ≥ 16384 官方硬上限）、
  VECTOR_FIELD_EGRESS（"*"/annsField 同名弱事实——无 schema 不判强事实）、
  FULL_COLLECTION_SCOPE、EMBEDDED_LITERAL（引号/非 ASCII 字面量且无模板占位；
  官方不用「注入」措辞，按结构完整性/转义风险表述）、EXTREME_ANN_PARAMS
  （ef > 10K、nprobe > 65536、search_list < limit——只报参数事实）、
  RANGE_INVERSION（radius/range_filter 方向有效性表；metric_type 未声明时为
  待定事实）、WIDE_DELETE（非单等值形态；无 schema 时以单一 == 比较近似主键
  等值，说明写明近似）、INSERT_BULK_FACT（data JSON 文本长度达到 32 MiB 静态阈值；阈值取每 RPC 64 MiB 上限的一半，不等同 protobuf 线缆大小且不证明服务端违规；含重复 id 官方「同键再建实体」语义）、COLLECTION_MANAGEMENT。
- **静态不可声称**：召回/质量（ANN 近似是官方定性）、延迟（无数值模型）、索引
  存在性（REST describe 不返回索引类型）、加载状态、过滤后基数。
- **官方口径分裂记录**：`searchParams.metricType`（API 参考 schema）vs
  `metric_type`（REST 指南）；官方 hybrid 示例的 search[] 元素带 outputFields
  （字段面冻结含之）。
- **落地事实**：`src/milvus/`（44 单测）、`corpus/milvus/` 17 案逐字节回放、
  `contracts/milvus-input.schema.json` 与 `contracts/milvus-analysis.schema.json`、CLI
  `milvus` 子命令（--endpoint）。

## ADR-0095 收口剩余产品路线：全部候选不做（2026-12-23）

- **决策**：020/blueprint 第 15 节中尚未立项的所有产品候选全部裁决为不做，不形成后续待办。包含：
  - 向量：Qdrant、Weaviate、Chroma。
  - 图：Neo4j/Cypher、NebulaGraph/nGQL；宽列：Cassandra CQL、HBase row-key API。
  - 文档与搜索：DynamoDB API、DynamoDB PartiQL、Easysearch、Solr、CouchDB Mango、Meilisearch、Manticore Search。
  - 专有时序：VictoriaMetrics MetricsQL。
  - 关系型 SQL：MariaDB、Firebird、CockroachDB、IBM Db2、Informix、Cloud Spanner 的 GoogleSQL 与 PostgreSQL 两模式、InterSystems IRIS SQL、InterSystems Caché SQL、Dolt。
  - 分析型 SQL：Apache Cloudberry、Databend、SAP HANA、Vertica、Exasol、Apache Doris、SelectDB、StarRocks、Trino、PrestoSQL、Apache Impala、Dremio、Kylin、Apache Ignite SQL、Apache Phoenix SQL。
  - 国产 SQL：OpenTenBase、TiDB、OceanBase、GoldenDB、TDSQL、PolarDB（MySQL 模式）、GreatSQL、GBase、openGauss、GaussDB、KWDB、KingbaseES、HighGo、UXDB、YashanDB、Vastbase、Dameng、Inceptor、ArgoDB、SUNDB、OSCAR、XuguDB。
  - 轻量 SQL：rqlite、Turso/libSQL、Cloudflare D1、Microsoft Access、H2；时序 SQL：QuestDB、TDengine、CnosDB、Apache IoTDB SQL、InfluxDB 的 InfluxQL、Flux 与 SQL 模式。
  - JDBCX/Custom 连接卡、Apache Kyuubi 网关、Salesforce SaaS 连接器、Apache Ignite key-value API 及 IRIS/Caché 对象与 Globals API 不建立独立 SQL 分析产品；它们不是独立 SQL 引擎或属于非目标产品形态。
- **依据**：截至本决策，已核对的真实下游是 SQL 面；没有具名下游提出上述产品的集成需求。现有四个非 SQL 模型已经验证独立契约、跨入口回放与不共用规则的架构。候选清单本身不提供产品需求证据。
- **比较过的治理方案**：继续逐产品提案并实现能扩大名义覆盖，但每项都要独立冻结官方输入/版本、定义模型契约与发现边界、建立官方差分或反例集、接入入口并长期更新。扩展不改善运行时性能，却线性增加正确性证明、版本兼容和发布负担；对安全分析器，未验证的覆盖声明还会降低而不是提高可信度。关闭候选路线可让现有 14 方言与 4 个非 SQL 契约保持可验证，运行时复杂度、性能、对外契约、测试矩阵和迁移成本均不变化。
- **重开门槛**：仅当出现具名消费方或可复核的明确需求，且能冻结产品/模式/版本边界与官方证据时，才新开独立 ADR 与 OpenSpec 变更；本条列出的候选不作为排队项目。
