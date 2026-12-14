# Design

## Context

本变更的动机见 `proposal.md`，立项依据见 `research.md`，代码层面的模块划分、核心类型与设计
模式取舍见 `code-design.md`。这里只列约束设计的现状：

- 第 1 代引擎（kongming `packages/liannu` 0.2.0）：Rust 核心 1804 行 + Python 门面 442 行，判定规则
  已经过冻结基线回放与一轮对抗评审；编译产物只有 Python 扩展模块一种形态。
- 家族内两个消费方、两种方言：kongming 只支持 PostgreSQL，引擎默认影子模式，权威判定仍是内置
  sqlglot 路径；modou 用 MySQL，以 sqlglot 为唯一解析器。
- 真实语料 120/120 可解析、单语句判定 16 微秒——现有解析器与规则移植没有需要推倒的问题，
  需要推倒的是**形态与契约**。
- 解析器的语句种类会随升级扩张，规则直接对它点名、再用通配分支兜底就会漏（第 1 代漏了 MERGE）；
  手工点名位置的下钻遍历也会漏（第 1 代漏了 EXISTS / IN 子查询里的写语句）（`research.md` 1.10）。
- 「只认只读」核心规则跨方言通用，逐方言的成本是补缺口、配清单、建语料（`research.md` 1.6–1.8）。
- 家族先例：modou 的「一个内核、三种表面」（CLI 为体、MCP 为面、本地 Web 为薄层）与
  muniu 的 Rust 插件工作区（Cargo workspace + deny.toml + fmt/clippy 门禁）。

## Goals / Non-Goals

**Goals:**

- 核心库成为普通 Rust 库，任何 Rust 程序可直接引用；绑定相关依赖只出现在入口 crate。
- 一份契约、三个入口（Rust 库、命令行、Python 包）输出逐字节一致，由同一份语料守护。
- 判定核心与解析器之间有一层适配，方言差异全部收敛在方言包里；新增方言不改规则代码。
- PostgreSQL 与 MySQL 做成认证档方言；另外十二种常用方言以实验档登记（接通解析器、初版清单、冒烟集）。
- 判定语义与第 1 代逐条对齐，所有有意的行为变化显式登记（见下文「行为变化登记」）。
- 行级过滤没有「静默不过滤」的路径：拿不到可执行 SQL，就是被拒绝。
- kongming 与 modou 可以渐进采用，采用之前两者零改动。

**Non-Goals（设计层面）:**

- 不追求「解析通过等于数据库可执行」：引擎是语法树上的白名单，严格性交给数据库。
- 不做改写产物的逐字节渲染兼容：渲染归一差异（关键字大小写、别名显式化）只要语义等价即可。
- 不做运行时插件、规则脚本或方言自动探测。
- 不做预编译分发（安装器、各平台二进制）——发布工程在 `011-docs-release-portfolio`。
- 不为想象中的将来预建扩展点：适配层与方言包只承载已经出现的需求（两种认证方言、十二种实验方言）。

## Decisions

决策在 apply 阶段沉淀为 `docs/adr/ADR-0001`~`ADR-0009`，论证取自本节与 `research.md`。
原「开放问题」一节里的全部事项已经裁定，登记在文末「已裁定事项登记」。

### D1 独立仓库，而不是在 kongming 内拆 crate（ADR-0001）

**选择**：新仓 `liannu`，契约 2.0。

kongming 在 2026-09-12 曾裁定把引擎并入 monorepo（053 设计「实施期修订 6」），依据是五项独立性
检验全部不占。按同一组判据重估（右列是 v2 设计出来之后**能够达到**的能力，不是已经发生的事实）：

| 判据 | 第 1 代（Python 期，2026-09-12） | v2 可达能力 |
| --- | --- | --- |
| 外部消费方 | 无 | 命令行与 Python 包面向任何调用方；家族内另有 modou |
| 独立部署形态 | 无 | 单文件命令行 |
| 独立构建矩阵与发版 | 无（绑定在已否决的 Rust 路线上） | 有：cargo 与 wheel 两条构建线、独立版本号 |
| 演进驱动 | 仅 kongming 需求 | kongming 需求 + modou 需求 + 引擎自身契约演进 |
| 独立故障域 | 无 | 引擎缺陷影响所有消费方，需要独立的版本与回归语料 |

*备选*：留在 kongming 内拆成 core 与 python 两个 crate——能拿到大部分工程收益，但引擎永远只能
从 Python 调用，命令行与 MCP 都无处安放，modou 也用不上。*取舍*：独立仓多付的成本是一条发布线与
跨仓同步；只要消费方不止 kongming 一个，这笔成本就成立。

### D2 工作区分层（ADR-0006）

```
liannu/
├── Cargo.toml                  workspace
├── crates/
│   ├── liannu/                 核心库：解析适配 / 方言包 / 判定规则 / 行级过滤 / 报告与策略类型（纯库，零 IO）
│   ├── liannu-cli/             命令行：参数解析、输出、退出码（库函数化，可被其他入口调用）
│   └── liannu-python/          Python 扩展：pyo3 只出现在这一个 crate
├── python/liannu/              Python 薄门面：类型桩、异常、__main__ 与命令入口
├── corpus/                     一致性语料，按方言分目录
├── contracts/                  由 Rust 类型生成的 JSON Schema
├── docs/adr/  openspec/
├── deny.toml  clippy.toml  rust-toolchain.toml
└── .github/workflows/
```

核心库内部按依赖方向分四层，只允许上层依赖下层：方言包（纯数据与纯函数）→ 解析适配（解析器
语法树 → 引擎结构模型）→ 判定规则与行级过滤 → 报告与策略类型。规则层不得引用解析器的类型；
认识解析器类型的只有解析适配这一层（进与出都经过它）。核心库内部的模块划分见 `code-design.md`。

*备选*：单 crate 用 feature 开关控制绑定——拒绝：核心库会被动携带绑定依赖，feature 组合难以
穷举测试。*约束*：核心库的依赖树里不得出现任何绑定库；由 `cargo tree` 断言与 clippy 的
禁用方法清单（文件、网络、环境变量、时钟、随机数、进程）共同守护零 IO 红线。

### D3 判定契约（ADR-0002）

- **Rust 类型即契约**：报告与策略类型派生序列化与 JSON Schema 生成，`contracts/` 下的 Schema
  由类型生成并入库；其他语言的类型、文档都从它来，不手抄。
- **三态与码表**：verdict 取 PASS / BLOCKED / ERROR，码表固定（见 `report` 规格）。ERROR 优先于
  BLOCKED：没看懂就不谈拦截。
- **全量问题项**：第 1 代命中首个即返回；v2 输出全部命中项，顺序固定。自愈一次拿到全部问题，
  不用一轮改一处。顺序：先按语句序号，再按规则族（非只读根、SELECT INTO、嵌套写节点、行锁子句、
  禁止函数、保留表、schema 作用域）；解析门未过时只有错误级问题项，不进任何规则。
- **位置信息尽力而为**：解析器的位置能力仍在完善，所以位置是 SHOULD；取不到就省略，绝不给错位置。
- **兼容文本**：`reason` = 「码」或「码: 明细」。kongming 审计契约要求 reason 含
  `CROSS_SCHEMA`、`RESERVED_TABLE`、`FORBIDDEN_FUNC`，继续满足。
- **语句类型词表**：只读为 `query`、`set_operation`、`subquery`；其余为 `insert`、`update`、
  `delete`、`merge`、`values`、`ddl`、`other`。替代第 1 代的 sqlglot 类名词表（`Delete`、
  `TruncateTable`），引擎不再借用旧实现的词汇。
- **方言与档位**：报告带 `dialect` 与 `dialect_tier`（`certified` 或 `experimental`），调用方与
  审计一眼能看出这条判定受不受契约保护。`dialect_tier` 是本变更交付时的字段；
  `002-dialect-matrix` 新增 `dialect_evidence`（A 级有官方裁判做差分，B 级靠对照解析器与官方
  文档）并让十四种方言全部默认可用，届时 `dialect_tier` 一律为 `certified`、保留字段以兼容。
- **问题项带 code 与 params**：文案（message、suggestion）是英文的，调用方要本地化就按 code 与
  params 自己渲染。modou 的规则文案是中文的，这条路是它接入的前提。
- **版本**：`contract_version` 独立于 `engine_version`。首个版本均为 2.0.0——用 2 表示契约代际，
  也避免与仓内 0.2.0 包同名混淆。

报告的规范序列化形态（字段顺序固定，无多余空白）：

```json
{
  "contract_version": "2.0.0",
  "engine_version": "2.0.0",
  "dialect": "postgres",
  "dialect_tier": "certified",
  "verdict": "BLOCKED",
  "code": "FORBIDDEN_FUNC",
  "reason": "FORBIDDEN_FUNC: pg_sleep",
  "statement_count": 1,
  "statements": [{"index": 0, "kind": "query", "readonly": true}],
  "main_table": null,
  "tables": [],
  "findings": [{
    "code": "FORBIDDEN_FUNC",
    "severity": "block",
    "message": "Function \"pg_sleep\" is not allowed.",
    "statement": 0,
    "location": {"start": {"line": 1, "column": 8, "offset": 7},
                 "end": {"line": 1, "column": 16, "offset": 15}},
    "params": {"function": "pg_sleep"},
    "suggestion": "Remove the call to pg_sleep."
  }]
}
```

*备选*：沿用 `(passed, reason)`——拒绝：三态靠前缀区分，调用方只能做字符串匹配（kongming 的
自愈正是这样）。*备选*：protobuf——拒绝：纯 JSON 场景多一层工具链，MCP 与命令行都直接用 JSON。

### D4 策略作为输入，方言默认可开关（ADR-0004）

```json
{
  "use_dialect_defaults": true,
  "reserved_table_prefixes": ["sys_", "chat_", "skill_", "judge_"],
  "reserved_table_names": ["alembic_version", "user_memory"],
  "reserved_schemas": ["rag"],
  "forbidden_functions": ["acme_internal_*"],
  "allowed_schemas": ["tenant_a", "public"]
}
```

- 策略在构造时校验、不可变、跨调用复用。第 1 代每次调用把四份清单从 Python 传进 Rust；v2 的
  清单在策略对象里只转换一次。
- **方言通用默认取全量，共三类**（内容见 D10）：①有副作用的函数——在一条查询里就能读写服务器
  文件、访问网络或改变服务器状态；②系统 schema；③系统表。`use_dialect_defaults` 为真时与调用方
  清单合并生效，默认为真。为什么要有默认：没有默认，
  `liannu check --dialect mysql "SELECT LOAD_FILE('/etc/passwd')"` 开箱即放行。为什么默认为真：
  这类事实的危险性不随调用方变化（红线 6）。为什么一次取全：第 1 代的清单只有 12 个函数，实测
  有 11 条语句调用了 16 个清单外的危险函数（`nextval`、`pg_advisory_lock`、
  `pg_terminate_backend`、`dblink_exec` 等），全部放行（`research.md` 1.6）；一次对照官方文档
  取全，比每出一次事补一个强。
- **函数清单支持前缀**：成员末尾带 `*`（如 `pg_ls_*`）表示同前缀的函数一律禁止，只用于整族都有
  副作用的函数家族。为什么：官方每个大版本都往家族里加成员（复制源一族 11 个名字同前缀），
  逐个点名跟不上版本；按前缀多拦的方向是安全的。
- `allowed_schemas` 省略表示不做 schema 作用域校验；提供了空清单表示拒绝所有带 schema 限定的
  表引用（与第 1 代行为一致，这次写入契约）；kongming 按租户构造策略并缓存。
- **kongming 保留方言默认**（裁定，原为待决）：v2 默认把 `pg_catalog`、`information_schema`、
  `pg_toast` 设为保留 schema，把 `pg_` 前缀的表设为系统表，读系统目录的查询会被拦。kongming 的
  提示词本就禁止模型探测系统目录（`research.md` 1.12），两者口径一致，不需要关。
- **kongming 侧的「清单单一权威源」如何继续成立**：清单定义从 `liannu.rules` 搬回 kongming 自己
  的配置模块，只定义一次，两个进程各构造一份策略对象；原来的「对象恒等断言」改为「两进程的
  策略文档逐字节相同」。

*备选*：引擎内置 kongming 的清单——违反红线「引擎不持有业务清单」。*备选*：保持每次调用传入
——转换开销照付，单源仍靠测试纪律维持。*备选*：不设方言默认——开箱即漏，对开源使用者是陷阱。

### D5 解析器、方言包与差分裁判（ADR-0003）

- 运行时只用解析器 0.64.0，方言只能是方言包登记过的那一种（禁用通用方言），开启递归保护；
  第 1 代的三层深度防护（括号预扫描、递归保护、语法树深度）原样移植。
- **方言包是策略**：同一套规则，换一种数据库就换一套配置。一个方言包只含五样东西——
  ①词法轮廓（括号预扫描用来跳过字符串、引用名与注释的规则）；②名字比较语义；③占位符形态；
  ④方言通用默认清单；⑤语料与就绪度记录。规则代码里出现方言分支即违规。
- **词法轮廓只影响第一层防护**：括号预扫描是防拒绝服务的第一层，后两层（解析器递归上限、
  语法树深度上限）与方言无关。预扫描的词法轮廓即使有偏差，后果也只是误拦或改由后两层拦截，
  判定的正确性不依赖它。
- **名字比较语义**（拒绝清单一律保守，允许清单一律从严）：

| | 拒绝清单（保留表、保留 schema、禁止函数） | 允许清单（允许的 schema） |
| --- | --- | --- |
| PostgreSQL（认证） | 折叠小写后比对，带引号也折叠 | 未加引号的折叠小写后比对（与服务端一致）；加引号的按原文比对 |
| MySQL（认证） | 折叠小写后比对，带反引号也折叠 | 一律按原文比对——服务端是否区分大小写取决于系统变量与操作系统，引擎无从得知 |
| 实验档方言 | 折叠小写后比对 | 一律按原文比对 |

  策略清单本身永不被折叠。
- **占位符**（裁定，原为开放问题）：不做事前替换。`:name` 与 `$1` 在两种认证方言下都能解析；
  `?` 只有 MySQL 能解析；PyMySQL 风格的 `%s` 解析不了，按解析失败拒绝（方向安全）。占位符属于
  客户端传参的写法，不属于任何方言，引擎无从得知调用方用哪种驱动——需要的调用方先把自己的
  占位符换成引擎认得的形态。
- **差分裁判（测试期依赖，长期保留）**：PostgreSQL 用官方解析器（pg_query 18.1.0，按 PostgreSQL 18
  语法；立项实测用的是 pglast 8.9，对应 PostgreSQL 18.6 语法（2026-12-13 实测），建语料时对两者裁定可能不同的写法
  逐条复核）。MySQL 没有离线可得的官方解析器绑定：持续集成里用对照解析器 sqlglot 30.23.0，
  并接受它比 MySQL 本身宽松；立项实测另用真实 MySQL 8.4 的预编译逐条裁定（`research.md` 1.8），
  这条路进 002 的裁判适配器。两者都不进运行时依赖。比对两项：①对语料中标注为
  「该方言合法」的用例，裁判给出的语句类型与引擎的语句类型一致；②一条单向断言——裁判认为
  含写操作的语句（数据修改 CTE、嵌套的 INSERT / UPDATE / DELETE / MERGE），引擎绝不能放行。
  第 2 项检验的正是第 1 代对抗评审里最危险的那类问题：遍历漏检导致写操作被当成读操作。
  为什么长期保留：解析器每次升级都会改变接受的范围，这个检查是升级时的第一道信号。
- **MySQL 的真实数据库裁判**（裁定，原为开放问题）：本变更做成开发期脚本，不进持续集成——出现
  sqlglot 与引擎判定不一致的真实用例时，拿它连一个 MySQL 做最终裁定（只认错误码：1064 是语法
  错误，1142、1146 这类是语法正确但没有权限或表不存在）。立项实测已按此法跑过全部 311 条，
  脚本与逐条结果在 `probe-data/judges/mysql_judge.py` 与 `probe-data/results/mysql_official.json`；
  002 把它接成容器里的正式裁判。
- **已知解析缺口与处理**：认证档的缺口逐条登记为「已知拒绝写法」进语料（PostgreSQL 14 条合法
  只读写法加 2 条行锁子句，MySQL 17 条，`research.md` 1.6、1.8），方向都是拒绝，不修；常见写法
  全部可解析。缺口是否补，
  分两条路——向上游贡献（慢，但所有人受益），或在适配层之前做针对单个写法的事前归一（快，
  但每条都是要维护的特例）。本变更两条都不走：没有任何真实查询落在缺口里，补缺口没有数据
  支撑；真实语料解析成功率门禁负责在缺口开始咬人时报警。

*备选*：官方解析器作运行时主解析器——拒绝：绑死 PostgreSQL、wheel 里要编译 C 库、protobuf
语法树改写困难、全部规则要重写，而真实语料上现解析器没有任何缺口。*备选*：双解析器运行时
互检——拒绝：双倍依赖与构建复杂度，没有实测收益。

### D6 默认拒绝收口：行级过滤只有一个放行入口（ADR-0005）

- **`guard` 取代改写接口**。调用方要带着行级过滤执行一条 SQL，只走 `guard`。结果只有两种：
  「可执行」（产物 SQL 与参数名列表，谓词已注入）或「拒绝」（判定报告，含问题项）。谓词注入不了
  的形态不再返回原文，而是拦截——问题码 `SCOPE_NOT_APPLIED`，原因（多语句、集合运算、派生表、
  表函数）放在 params 里。公开的改写接口不再存在。
- 为什么不留「已改写 / 未改写 / 错误」三分的结果：三分的结果里「未改写」照样带着一份原文，
  调用方只要漏判一次，就把没过滤的 SQL 发了出去。kongming 今天的降级——主表定位不到就不过滤
  （`research.md` 1.5）——正是这个形态。`guard` 让「没过滤却拿到可执行 SQL」在类型上不存在。
- 不需要过滤的调用方走 `check`。确实想「能过滤就过滤、不能就原样执行」的调用方自己组合：
  先 `check`，再决定是否执行。降级变成它显式写出来的选择，不再是引擎的默认行为。
- **产物自检**：引擎对产物再判定一次，放行、且语句类型与表引用与原查询一致才交出；不一致按
  引擎错误处理，不产出 SQL。
- 输入长度上限默认 64 KiB：真实查询最大 924 字节，上限留了约 70 倍余量；约 1 MiB 的对抗性
  输入就能把峰值内存推到约 1.2 GiB（`research.md` 1.3）。
- 非法上限、非法过滤参数在构造或调用时报输入错误，不再把配置错误伪装成每条 SQL 的判定结果。
- 注入谓词的限定名保留原引用的引号形态（PostgreSQL 双引号、MySQL 反引号）。
- SELECT INTO 的识别覆盖任意深度：顶层、CTE 体内、派生表内、集合运算的每个分支、表达式内子查询。
  MySQL 的 `SELECT … INTO @变量`（给会话变量赋值）在解析器里落在同一个字段（实测 0.64.0），
  同样被拦。
- 命令行退出码只有三个：0 表示放行或可执行，1 表示拒绝，2 表示用法或输入错误。

*备选*：保留三分结果、把「未改写」做得更显眼——拒绝：再显眼也要调用方自己负责检查，漏检的
后果与第 1 代相同。*备选*：`guard` 之外再保留 `rewrite` 给高级调用方——拒绝：两个入口做同一件
事，其中一个不带保护，等于保护可以绕过。

### D7 一致性语料是可执行规格（ADR-0007）

- 语料每条用例含：标识、方言、输入、策略、上限、标签（原子语法 / 对抗 / 真实 / 深度 / 已知拒绝
  写法）、是否为该方言的合法写法、期望的规范序列化报告。
- 来源迁移：第 1 代冻结基线 121 例 + 2 深度例（期望由 `passed/reason` 映射为 verdict/code）、
  第 1 代单测与对抗语料、kongming 评估集的真实查询（只取 SQL 文本，去重 120 条）。
- 新增：立项时的原子语法探针（PostgreSQL 320 条、MySQL 311 条、十二种实验方言合计 905 条）、
  MySQL 可执行注释 24 条、第 1 代缺陷用例（11 种形态）、行锁子句用例、`guard` 的拦截用例。
  立项探针里放在只读一组的行锁子句语句改标为应当拒绝（`research.md` 1.6）。
- **方言无关语料**：只用标准写法写、在任何方言下含义相同的一小组查询，在全部已启用方言上回放，
  除 `dialect` 与 `dialect_tier` 两个字段外输出必须逐字节相同。这是「规则里不许有方言分支」的
  可执行检查。
- 实验档方言只冻结原子语法冒烟集（解析结果只增不删），不要求对抗语料与差分裁判；四类语料与
  官方裁判在 002 补齐。
- 期望值冻结流程：首次由实现产出候选值，逐条审校后冻结；此后回放逐字节比对，修改期望值须附理由。
- 差分守卫（D5）与码表覆盖校验、对抗语料只增不删校验一起进语料门禁。

### D8 入口形态与分发（ADR-0001、ADR-0006）

- 命令行实现为库函数（输入参数与标准输入，返回退出码），原生二进制与 Python 包的 `liannu`
  命令入口调用同一份代码；007 的 MCP 服务与 HTTP 边车同样复用，表面层不出现业务逻辑。
- 命令行多一个只读子命令 `liannu dialects`：列出方言、档位与是否默认开启，开源使用者不用翻文档。
- 本变更只维护两条分发线：crates.io（核心库）与 PyPI（wheel，maturin 构建，abi3 一个包兼容多个
  Python 版本——kongming 本地 3.13、容器 3.14）。原生二进制在本变更靠 `cargo install`；
  预编译二进制、安装器、Homebrew 公式与容器镜像在 `011-docs-release-portfolio`（当初按
  「最小形态」判为不做，2026-12-12 按 owner「做全做透」的方向改判，见文末「已裁定事项登记」）。
- WASM：本变更只保留「核心库能否编译到 WASM」的检查——它就是零 IO 红线的机器证明；WASM 包与
  网页演练场在 `008-polyglot-bindings`。
- wheel 的目标平台按消费方定：macOS arm64（本机开发）与 Linux x86_64、Linux arm64（容器与 CI）。
  modou 的「核心秒级安装」不允许它的用户装 Rust 工具链，所以这三个平台的预编译 wheel 是 modou
  接入的硬前提。
- kongming 接入：先以 git 标签依赖（构建期编译，与今天的要求相同）；之后可改为 wheel 直链，
  把 Rust 工具链从 kongming 的镜像构建里拿掉。
- MCP 服务的工具面在 `007-protocol-surfaces` 定稿：十一个工具，比命令行子命令细，因为模型需要
  「只看规则清单」「只导出默认策略」这类不带 SQL 的调用。
- 许可证：取 Apache-2.0——第 1 代 crate 元数据写的是 MIT，但代码所在仓库的 LICENSE 是
  Apache-2.0，以来源仓库为准；也与 modou 的取法一致。owner 2026-12-13 已确认（在 Apache-2.0
  与 MIT 之间授权自裁，取 Apache-2.0，理由是带专利授权条款）。

### D9 扩展结构：适配层 + 方言包，不做运行时插件（ADR-0009）

**选择**：判定核心不直接读解析器的语句种类，中间隔一层适配；方言差异用方言包承载；不提供
运行时发现实现的机制。

```
┌──────────── 入口（薄适配） ───────────────┐  命令行 / Python 包；007 起另有 MCP 与 HTTP
│  只做参数转换与输出，不含判定逻辑              │
├──────────── 判定核心 ────────────────────┤
│  规则：根只读 / SELECT INTO / 嵌套写 / 行锁     │  只认引擎自己的结构模型
│        禁止函数 / 保留表 / schema 作用域       │  固定顺序，纯函数
├──────────── 适配层（穷尽匹配） ────────────┤
│  解析器语法树  →  结构模型                     │  只读三类之外，一律归为写
│  结构模型 + 谓词 → 可执行 SQL（guard 专用）     │
├──────────── 方言包（策略，封闭集合） ────────┤
│  词法轮廓 / 名字比较 / 占位符 / 默认清单 / 语料 │
└──────────────────────────────────────────┘
```

三种常见扩展手法在这里的取舍（23 种经典设计模式的逐一取舍见 `code-design.md` 第 5 节）：

| 手法 | 用不用 | 用在哪、为什么 |
| --- | --- | --- |
| 适配器模式 | 用 | 解析器语法树 → 引擎结构模型。规则只认结构模型，不认解析器的枚举 |
| 策略模式 | 用 | 方言包。方言是仓库内的封闭集合，用只能在本仓实现的枚举加静态登记表承载，不用可被外部实现的开放接口 |
| SPI（运行时发现实现） | 不用 | 要从文件、环境变量或网络找实现，违反零 IO 与确定性红线；外部实现还能绕过语料门禁 |

适配层的核心规则：**穷尽匹配，且不做兜底分支**。查询体映射到「只读三类」之外的全部归为写节点，
并写明节点类型名；解析器升级新增语句种类时，适配层编译失败，必须有人看一眼新种类该归哪边。
0.64.0 的查询体与语句枚举都没有标 `non_exhaustive`，穷尽匹配能被编译器强制（`research.md`
2.1）。结构模型只收录规则真正用到的信息——语句类型、是否只读、各层查询体的类别、有无 INTO、
有无锁子句、CTE 别名、表引用、函数调用、最外层查询的主表——不追求复刻整棵语法树。

*证据*：第 1 代的规则直接对着解析器的查询体枚举点名，点了 `Insert`、`Update`、`Delete` 三种，
再用通配分支兜底，第四种 `Merge` 漏网，藏在 WITH 子句里的 MERGE 被判放行（`research.md` 1.10）。
这不是粗心，是结构问题：点名式判定每遇到一次枚举扩张就要重新点一遍名。

*备选*：规则继续直接读解析器语法树，补上 MERGE 分支——补的是症状，下次枚举扩张还会漏。
*备选*：方言与规则做成可热加载的插件（动态库、脚本、配置文件里的规则）——运行时 IO、不可穷举
测试、第三方实现绕过门禁，三条都踩红线。*备选*：用配置文件写规则——规则是安全判定的主体，
放进配置等于把判定逻辑交给了不受门禁约束的文件。*代价*：多一层映射与一个内部模型类型，约数百行；
换来解析器隔离、编译期穷尽检查，以及「方言无关语料」这种跨方言的一致性测试。

### D10 方言分两档（ADR-0008）

| | 认证档 | 实验档 |
| --- | --- | --- |
| 方言 | PostgreSQL、MySQL | Oracle、SQL Server、SQLite、ClickHouse、DuckDB、Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata |
| 方言包五样 | 齐备并逐项核实 | 词法轮廓取通用版；名字比较取保守规则；占位符不另处理；默认清单为初版；语料只有冻结的冒烟集 |
| 是否默认可用 | 是 | 否，构造时须显式开启 |
| 报告标识 | `dialect_tier: "certified"` | `dialect_tier: "experimental"` |
| 语料门禁 | 原子语法 + 对抗 + 深度 + 真实查询 + 差分裁判 | 冻结的原子语法冒烟集 |
| 契约保护 | 行为受契约版本约束 | 不承诺；调整不构成破坏性变更 |

- **为什么要分档**：实测表明「只认只读」核心规则跨方言通用，接通一种方言几乎零成本；但每种
  数据库都有自己「一句查询就能干副作用」的形态（SQL Server 的 `SELECT … INTO`、DuckDB 的
  `query()` 表函数、Oracle 的 `UTL_HTTP`），没逐条核实过就标成「已支持」，等于给人虚假的安全感。
  分档让接通快、承诺诚实。
- **为什么十二种一次登记**：登记一种方言的成本是「一个数据文件加一份冒烟集」，规则代码一行
  不改（`code-design.md` 4.1）；解析器 0.64.0 自带这十二种方言，立项实测也都跑过
  （`research.md` 1.7）。不登记没有理由；登记了不核实才是问题——所以核实之前一律实验档。
- **两档的去向**：分档是本变更交付时的诚实标注，不是长期结构。`002-dialect-matrix` 补齐
  十四种方言的默认清单、内置函数登记表与四类语料，接上九个官方裁判，用证据等级（A 级有官方
  裁判做差分，B 级靠对照解析器与官方文档）取代两档，实验档开关随之取消。

**认证档的默认清单**（对照官方文档核实，`research.md` 1.12；apply 阶段建清单时逐条复核）：

PostgreSQL——

- 禁止函数（按用途分组）：
  - 服务器文件读与目录列举：`pg_read_file`、`pg_read_binary_file`、`pg_stat_file`、`pg_ls_*`
  - 服务器信号与日志：`pg_cancel_backend`、`pg_terminate_backend`、`pg_reload_conf`、
    `pg_rotate_logfile`、`pg_log_backend_memory_contexts`
  - 备份、恢复与复制控制：`pg_create_restore_point`、`pg_backup_*`、`pg_start_backup`、
    `pg_stop_backup`（旧名，PostgreSQL 14 及以前）、`pg_switch_wal`、`pg_promote`、
    `pg_wal_replay_*`、`pg_export_snapshot`、`pg_log_standby_snapshot`、
    `pg_create_physical_replication_slot`、`pg_create_logical_replication_slot`、
    `pg_copy_physical_replication_slot`、`pg_copy_logical_replication_slot`、
    `pg_drop_replication_slot`、`pg_replication_slot_advance`、`pg_replication_origin_*`、
    `pg_logical_*`、`pg_sync_replication_slots`
  - 状态维护：`pg_restore_relation_stats`、`pg_clear_relation_stats`、`pg_restore_attribute_stats`、
    `pg_clear_attribute_stats`、`pg_restore_extended_stats`、`pg_clear_extended_stats`、
    `brin_summarize_new_values`、`brin_summarize_range`、`brin_desummarize_range`、
    `gin_clean_pending_list`；事务号分配：`txid_current`、`pg_current_xact_id`（给当前事务分配
    事务号——事务号是有量的服务器状态，分配了就不回收）
  - 配置、延时与通知：`set_config`、`pg_sleep`、`pg_sleep_for`、`pg_sleep_until`、`pg_notify`
  - 咨询锁：`pg_advisory_*`
  - 序列（改变序列状态，不随事务回滚）：`nextval`、`setval`
  - 大对象写入与文件互通：`lo_creat`、`lo_create`、`lo_from_bytea`、`lo_import`、`lo_export`、
    `lo_unlink`、`lo_put`、`lowrite`、`lo_truncate`、`lo_truncate64`
  - 跨库访问（dblink 扩展整族）：`dblink`、`dblink_*`
- 保留 schema：`pg_catalog`、`information_schema`、`pg_toast`
- 系统表：前缀 `pg_`。为什么单列：不带 schema 限定的系统表靠搜索路径也能访问到，保留 schema
  规则只看显式限定名，拦不住裸名。
- 有意放行的只读同类：`currval`、`lastval`（只读序列的当前值，不推进）、`current_setting`
  （只读会话设置）、`txid_current_if_assigned` 与 `pg_current_xact_id_if_assigned`（只读已经
  分配的事务号）、`lo_get` 与 `loread`（只读大对象内容，读权限由数据库的大对象权限管）。它们
  都不改变任何状态。立项探针曾把 `current_setting` 与 `lo_get` 和写函数放进同一条语句、标成
  「应当拒绝」；按「只读 = 不改变任何状态」的口径，它们本身是只读的（`research.md` 1.6）。

MySQL——

- 禁止函数：`load_file`、`sleep`、`benchmark`、`get_lock`、`is_free_lock`、`is_used_lock`、
  `release_lock`、`release_all_locks`、`source_pos_wait`、`master_pos_wait`、
  `wait_for_executed_gtid_set`
- 保留 schema：`mysql`、`information_schema`、`performance_schema`、`sys`
- 系统表：无——系统对象全部在上述四个 schema 里。

**实验档的默认清单**（初版，取自立项实测里「只认只读拦不住」的调用——`research.md` 1.7 逐方言
列出；未逐条对照官方文档，核实与补全在 002）：

| 方言 | 禁止函数（初版） | 保留 schema | 保留表 |
| --- | --- | --- | --- |
| Oracle | `utl_http.request`、`utl_inaddr.get_host_address`、`utl_inaddr.get_host_name`、`dbms_xmlgen.getxml` | `sys`、`system` | 前缀 `dba_`、`v$` |
| SQL Server | `openrowset`、`openquery`、`opendatasource`、`openxml` | `sys`、`information_schema` | — |
| SQLite | `load_extension`、`writefile`、`readfile` | — | `sqlite_master`、`sqlite_schema`、`sqlite_temp_master`、`sqlite_temp_schema` |
| ClickHouse | `file`、`url`、`s3`、`hdfs`、`mysql`、`postgresql`、`remote`、`cluster`、`jdbc`、`odbc`、`mongodb`、`redis`、`kafka`、`rabbitmq`、`executable`、`sleep` | `system`、`information_schema` | — |
| DuckDB | `read_csv`、`read_csv_auto`、`read_parquet`、`read_json`、`read_json_auto`、`read_json_objects`、`read_ndjson`、`read_ndjson_auto`、`read_text`、`read_blob`、`glob`、`getenv`、`nextval`、`query`、`query_table`、`postgres_scan`、`postgres_query`、`sqlite_scan`、`sqlite_query`、`mysql_scan`、`mysql_query`、`parquet_scan`、`parquet_metadata`、`sniff_csv`、`duckdb_secrets`、`duckdb_settings` | `information_schema`、`pg_catalog` | — |
| Snowflake | `system$cancel_all_queries`、`system$abort_session`、`system$wait`、`result_scan` | `account_usage`、`information_schema` | 前缀 `@`（暂存区引用，读的是上传的文件不是表） |
| BigQuery | `sleep`、`external_query` | `information_schema`（带区域前缀的写法里它仍然是 schema 段） | — |
| Redshift | `pg_terminate_backend`、`pg_cancel_backend`、`pg_sleep` | `pg_catalog`、`information_schema` | 前缀 `stl_`、`svv_` |
| Hive | `reflect`、`java_method` | `information_schema` | — |
| Spark、Databricks | `reflect`、`java_method` | `system`、`information_schema`，以及出现在 schema 位置的数据源格式名（初版：`csv`、`parquet`） | — |
| Teradata | `read_nos` | `dbc` | — |

有两处写法在解析器里不是函数调用（0.64.0 实测），初版清单靠表与 schema 的规则拦：Snowflake 的
`FROM @暂存区名 (…)` 是一个名字以 `@` 开头、带参数的表，用保留表前缀 `@` 拦；Spark 的
``csv.`/etc/passwd` `` 是两段式表名（格式名在 schema 位置、路径在表名位置），用保留 schema 里的
格式名拦。

**实验档的已知缺口**（`research.md` 1.7 实测「只认只读」拦不住、初版清单也覆盖不到的写法；
补法在 002）：

| 方言 | 写法 | 为什么现有规则覆盖不到 |
| --- | --- | --- |
| Oracle | `seq.NEXTVAL` 取序列值 | 伪列写法，不是函数调用，函数清单匹配不到 |
| Oracle | `FROM t@dblink` 访问远端库 | 远端表写在表名里，不是函数 |
| SQL Server | `WITH (UPDLOCK)` 锁提示 | 是表提示，不是行锁子句 |

- **函数名的匹配**：清单成员不含点号时与函数名末段比对（折叠小写）；含点号时与完整限定名比对
  （各段折叠小写）；末尾带 `*` 时与末段名的前缀比对。Oracle 的危险调用都是「包名.函数名」形态，
  末段 `request` 太泛，只能按限定名拦。

*备选*：001 只登记 PostgreSQL 与 MySQL、其余不登记——开源项目只认两种数据库说不过去，且登记
成本几乎为零（不改规则代码）。*备选*：001 不分档、十四种一律按认证档交付——其中九种的默认
清单没有逐条核实过就标成「受契约保护」，等于给人虚假的安全感；先把事实补齐（002）再给承诺。

### D11 行锁子句按写处理（ADR-0005）

**选择**：查询的任意深度出现行锁子句即拦截，问题码 `BLOCKED_LOCK`，params 含锁的强度。
PostgreSQL 认 4 种（`FOR UPDATE`、`FOR NO KEY UPDATE`、`FOR SHARE`、`FOR KEY SHARE`），
MySQL 认 3 种（`FOR UPDATE`、`FOR SHARE`、`LOCK IN SHARE MODE`）。行锁 = 查询顺手把查到的行
锁住，事务结束前别人改不了。

- **依据**（官方文档，`research.md` 1.12）：锁子句需要写权限——PostgreSQL 要 UPDATE 权限，MySQL
  的 `FOR UPDATE` 要 DELETE、LOCK TABLES、UPDATE 三者之一——并把行锁持有到事务结束，其他会话
  的写入会被它卡住。这不是只读。
- **第 1 代的行为**：可解析的 4 种形态全部放行。
- **为什么能不含方言分支**：解析器把锁子句放在查询体的独立字段 `locks` 里，规则只看这个字段
  是否非空，不猜写法。解析不了的形态（`FOR NO KEY UPDATE`、`FOR KEY SHARE`、
  `LOCK IN SHARE MODE`、Oracle 的 `WAIT n`）按解析失败拒绝，方向相同。
- **规则不是清单**：它不进策略，调用方关不掉。只读通道里没有「先锁再改」的正当需求。

*备选*：维持第 1 代的放行——拒绝：只读分析没有理由锁行，放行等于允许一条「查询」卡住生产写入。
*代价*：确有「先锁再改」需求的调用方会被拦；这类调用不该走只读通道，属预期行为。实验档里
SQL Server 的锁提示是表提示，本规则覆盖不到（见 D10 的已知缺口）。

### D12 遍历纪律：交给解析器的通用遍历器（ADR-0009）

**选择**：需要覆盖「任意位置」的判定——嵌套写节点、SELECT INTO、行锁子句、CTE 别名、表引用、
函数调用——一律用解析器的遍历器做一次全树扫描（`code-design.md` 3.2），在钩子里只做分类或
记录；不写手工下钻。

- **穷尽能穷尽的枚举**：钩子里对查询体、锁子句这类变体少的枚举必须穷尽匹配，不用通配分支；
  上百种变体的表达式枚举不做穷尽匹配，由差分裁判兜底（D5）。
- **钩子默认是空实现**：遍历器的每个钩子不实现就等于跳过。依赖的每个钩子都显式实现，并由
  对抗用例证明它真的到达了该到达的位置。
- **依据**：第 1 代的手工下钻只沿「FROM → 派生表 → 嵌套 JOIN」走，表达式层的子查询另由一个
  只认标量子查询的收集器处理；EXISTS、IN 里的写语句整棵没人看（`research.md` 1.10）。同日的
  修复改用遍历器，删掉 134 行下钻代码，11 种漏网形态全部拦下，原有行为只增不减。

*备选*：继续手工下钻、补上 EXISTS 与 IN 两种位置——补的是症状，位置是枚举不完的。

### 行为变化登记

相对第 1 代的有意变化，除标注「不变」的以外都是 Breaking，kongming 接入时逐项核对：

| 项 | 第 1 代 | v2 |
| --- | --- | --- |
| 判定结果 | `(passed, reason)`，三态靠前缀 | verdict 枚举 + 全量 findings；保留 reason 文本 |
| 语句类型名 | sqlglot 类名（`Delete`） | 引擎词表（`delete`） |
| 位置信息 | 无 | 尽力提供 |
| 绑定参数名 | `km_ds_N` | `ds_N`（调用方按返回的参数名映射，无影响） |
| 过滤类型 | 字符串；未知值按「属于」处理 | 枚举「等于 / 属于」；不需要过滤则不调用 `guard` |
| 非法过滤参数 | 未知类型按「属于」处理，值的数量不校验 | 报输入错误，不产出任何 SQL 文本 |
| 行级过滤入口 | `rewrite` 返回「已改写 / 未改写 / 错误」，未改写时原样返回原文 | `guard` 只产出「可执行」或「拒绝」；注入不了即拦截（`SCOPE_NOT_APPLIED`），不返回 SQL 文本；`rewrite` 不再是公开接口 |
| 多语句行级过滤 | 只处理首条，其余被丢弃 | 拦截（`SCOPE_NOT_APPLIED`，原因 MULTI_STATEMENT） |
| 引号形态 | 谓词限定名丢失引号 | 保留引号 |
| 行锁子句（`FOR UPDATE`、`FOR SHARE` 及变体） | 放行 | 拦截，`BLOCKED_LOCK` |
| 藏在 CTE、派生表、EXISTS / IN 子查询里的 MERGE 与写语句 | 放行（缺陷；kongming 侧已修） | 拦截，`BLOCKED_NODE` |
| 输入长度 | 无上限 | 默认 64 KiB |
| 非法上限（深度上限小于 1、长度上限非正） | 负数、0、1 按每条 SQL 受控拒绝（DEPTH_EXCEEDED） | 构造时报输入错误；最大整数仍合法 |
| 规则清单 | Python 定义、每次注入；无默认 | 策略输入、一次构造；另有可关闭的方言通用默认清单（三类） |
| 禁止函数清单的写法 | 只能逐个点名 | 另支持前缀（末尾 `*`） |
| `INTERSECT`、`EXCEPT`（含 ALL）作根语句 | 被 `BLOCKED_ROOT` 拒绝 | 放行（只读） |
| `VALUES (…)` 作根语句（带不带括号都一样） | 被 `BLOCKED_ROOT` 拒绝 | 不变；括号包裹的写法按括号内的类型归类，不靠通配分支 |
| 括号包裹的 `(TABLE t)` | 拒绝（TABLE 简写归为未知命令） | 放行（只读，等同 `TABLE t`；表引用照常提取，受保留表与 schema 规则约束） |
| 允许的 schema 为空集合 | 拒绝全部限定名（未立约） | 不变，写入契约 |
| 保留 schema、CTE 别名的大小写 | 一律折叠小写 | 不变，写入契约 |
| 方言 | 仅 PostgreSQL | PostgreSQL、MySQL 认证档；另十二种实验档须显式开启（Oracle、SQL Server、SQLite、ClickHouse、DuckDB、Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata） |

## 消费方迁移（kongming 侧，在 kongming 仓另行立项，不在本变更范围）

1. **接入**：kongming 依赖切到 liannu 2.0（git 标签）；适配层按 2.0 契约重写——findings 映射回
   Verdict，策略在启动时构造；保持影子模式。
2. **观察**：影子对拍的不一致归零；用 kongming 既有测试资产回放语料。
3. **切主**：引擎成为权威判定。
4. **退役**：删除内置 sqlglot 实现、影子/降级/导出脚本与仓内旧包；规格「SQL 安全引擎降级」改为
   默认拒绝（引擎不可用即拒绝执行，不再降级到内置路径）；ADR-017 标注为被取代并更正 pg_query 论据。

**第 1 代缺陷的处置**：立项实测发现两类漏网（规则点名不全漏了 MERGE；手工下钻漏了 EXISTS / IN
子查询），已于 2026-12-12 在 kongming 主工作区修复并验证（`research.md` 1.10；本文写作时该修复
尚未提交）。切主之前它已经不存在。

**已裁定、kongming 接入时照此执行的事项**（原为「需要 kongming 侧决策」，本仓给出结论）：

- **方言通用默认清单保留开启**：与 kongming「禁止模型探测系统目录」的口径一致（D4）。
- **主表定位不到时拒绝执行**：现状是 UNION、子查询 FROM 降级为不过滤并记告警。接入后走
  `guard`，这类查询得到 `SCOPE_NOT_APPLIED`，不执行（D6）。为什么：行级权限是安全边界，
  「定位不到」和「不需要」不是一回事。
- **多语句在执行入口直接拒绝**：防火墙对多条只读语句照旧放行（判定是逐条的），但行级过滤只对
  单条语句生效。执行入口拒绝多语句，比在引擎里把只读多语句也判成违规更准确——问题出在
  「带过滤执行」这个动作上，不在语句本身。
- **自愈改为按 code 与 params 判断**：reason 的语句类型名与解析器明细会变，`INTERSECT` /
  `EXCEPT` 从拒绝变为放行；字符串匹配的自愈逻辑应改为按 code 判断，文案由 kongming 自己渲染。
- **第 1 代缺陷已修**：切主的前提之一已经满足。

## 第二消费方：modou（接入不在本变更范围）

**modou 需要什么**（`research.md` 1.11）：MySQL 的建表与写法规则审核、ALTER 风险预警、谓词列提取、
给模型切表结构、慢查询指纹——六处用法都建立在「拿到一棵能走的语法树」上。

**本引擎能提供什么**：MySQL 做成认证档方言，表引用与主表提取（modou 的切表结构与指纹两处直接
可用）；规则审核所需要的建表结构提取与 26 条规则本身不在本变更，见下。

**为什么接入不放进 001**：

- 分发前提：modou 是纯 Python 包，宪法要求「核心保持秒级安装」；依赖本引擎就必须有预编译 wheel，
  而发布 wheel 需要单独授权。
- 决策前提：modou 的 ADR-0006 与宪法写明「sqlglot 是唯一 SQL 解析器；禁止引入第二套解析依赖」，
  改这条是 modou 侧的决策。
- 能力前提：规则审核需要引擎暴露建表结构（列、类型、约束、索引、表选项），这是另一类判定，
  在 `004-advisory-rules` 里随规则包一起提供。

**规范审核规则包的归属**（裁定，原为「由 owner 决定」）：规则放本引擎，阈值与停用清单放策略，
文案由 modou 按问题项的 code 与 params 渲染成中文；建表结构提取随 `004-advisory-rules` 一并提供。
为什么：一份实现同时服务命令行、Python 包与 007 的 MCP 服务，并受同一份语料门禁约束，验收标准是
modou 现有的规则测试向量全部通过。*备选*：规则留在 modou——那样 modou 要长期养两套解析器
（规则审核用 sqlglot、其余车道用本引擎），接入的理由就少了一半；而「每条规则是一个取语法树与
阈值、返回问题的函数」本来就是引擎规则的形态。

**接入路线**（由近及远，每步可独立停下）：

1. **本仓**：001 交付 MySQL 认证档 → 004 交付规范审核规则包（含建表结构提取）→ 发布三平台
   wheel（需授权）。
2. **modou 侧**：立 change 修改 ADR-0006 → 规则审核车道换用本引擎，其余五处暂时留在 sqlglot。
   过渡期 modou 里有两个解析器，但各管各的车道，同一条语句不会被两边重复判定——这是分工，不是
   kongming 那种对同一条 SQL 双轨判定。
3. **之后**：ALTER 预警等车道等两件事——解析器补上改表缺口（`research.md` 1.8），或向上游贡献；
   引擎提供分词或归一化接口（指纹车道需要）。

**风险与边界**：modou 宪法规定解析只服务预警、结论不依赖解析器，所以解析器覆盖的差异只影响
预警的多少，不会产生错误结论——这是接入在 modou 侧风险可控的根本原因。改表缺口集中在表选项、
索引可见性与分区维护，ALTER 预警车道在这些写法上会退化为「待人工复核」，比现状多提示、不少提示。

**本引擎向 modou 借的三样**：命令行与 MCP 一比一对照的测试写法（007 立项时用）；版本条件注释
解包与 `DELIMITER` 切分的经验（进 MySQL 语料）；「解析不了就明说」的可见缺口原则（与本引擎的
ERROR 态一致）。

## 与其余十个变更的关系

十一个变更已全部立项，依赖关系的总表在 `blueprint.md` 第 5 节。各变更从本变更接走什么：

| 变更 | 接走本变更的什么 | 依赖 |
| --- | --- | --- |
| 002 `dialect-matrix` | 取代两档：证据等级、逐条核实的默认清单、内置函数登记表、官方裁判适配器 | 001 |
| 003 `query-understanding` | 在结构模型之上做名字解析、语义校验、血缘、画像与解释 | 001、002 |
| 004 `advisory-rules` | 在「一次解析、一个结构模型」之上做建议类规则与内容扫描；含 modou 的 26 条规则与建表结构提取 | 001、002、003、005 |
| 005 `formatter` | 复用解析器与方言词法轮廓，自带保真的词法处理 | 001、002 |
| 006 `authorization` | 把 `guard` 的单谓词注入扩成谓词树、逐表注入、列级权限与执行计划 | 001、002、003 |
| 007 `protocol-surfaces` | MCP 服务、HTTP 边车、持续集成接入件，都调同一份库函数 | 001–006 的能力面 |
| 008 `polyglot-bindings` | 以 Rust 类型为源生成其余语言的类型；C 接口 | 001–006（接口面覆盖全部能力） |
| 009 `editor-and-cli` | 语言服务器、编辑器扩展、命令行的其余子命令 | 001、004、005 |
| 010 `assurance` | 模糊测试、变异测试、属性、形式化证明、基准、供应链 | 覆盖全部变更 |
| 011 `docs-release-portfolio` | 文档站、发布工程、发布的顺序与授权、作品集 | 覆盖全部变更 |

modou 仓与 kongming 仓的接入各自在对方仓库立项，前提见上面两节。

## Risks / Trade-offs

- [对外采用不确定，冷启动真实] → 这个项目首先是作品集与学习载体，星数不是成功标准；工程指标（单一实现、契约质量、语料规模、可证明的性质）才是。本变更的入口只有命令行与 Python 包两个，其余入口在 007–009，各由同一份语料守护。
- [解析器过宽，对无效 SQL 误放行约 28.7%（第三方基准报告值）] → 引擎是语法树白名单；数据库只读连接兜底；差分守卫进语料门禁。
- [解析器拒绝合法写法] → 默认拒绝，方向安全；认证档的已知缺口逐条登记为「已知拒绝写法」；
  真实查询解析成功率进语料看护，新写法登记即回归。
- [实验档被误当成可靠] → 默认不开启；报告带档位；命令行对实验档在标准错误打一行提示；文档写明不承诺与已知缺口。
- [方言默认清单拦了合法查询] → 默认清单只收方言通用事实的三类；调用方可关；
  kongming 保留默认（已裁定）。
- [扩展带来的有副作用函数不在默认清单] → 默认清单只覆盖官方文档的内置函数；pg_cron、
  pgsql-http 这类扩展的函数由调用方按需加进策略。引擎不知道函数的实现，未列进清单的函数
  由数据库权限兜底；「函数白名单」模式没有消费方需求与实测数据，不做。
- [前缀拦得过多] → 前缀只用于整族都有副作用的函数家族；确有需求的调用方可关默认后自带清单。
- [行锁规则拦了「先锁再改」类调用] → 这类调用不该走只读通道；问题项带 `BLOCKED_LOCK` 与修正提示。
- [适配层随解析器升级失效] → 穷尽匹配让升级在编译期暴露；Cargo.lock 入库；升级专项跑全量语料；
  大版本升级走 ADR。
- [遍历器的钩子被漏实现] → 依赖的钩子逐个有对抗用例；差分裁判的单向断言兜底（D5）。
- [默认上限对子查询更紧] → 上限约束的是语法树深度，子查询每层约占 3 层，默认只放行 9 层嵌套
  （`research.md` 1.4）；真实查询远低于此，上限可配置，实际边界已写入语料。
- [位置信息不完整] → 定为 SHOULD，取不到即省略；语料不把位置作为比对键，位置单测覆盖。
- [语料期望值可能固化错误] → 首次生成逐条审校；对抗语料只增不删；修改附理由。
- [MySQL 没有离线可得的官方解析器当裁判] → sqlglot 做差分并接受其宽松；开发期备真实数据库
  裁定脚本，不进持续集成（已裁定，立项语料已按此法跑过）；002 把它接成容器里的正式裁判。
- [单人维护多入口、多方言] → 入口 crate 只做参数转换与输出；方言差异只在方言包；实验档不背认证成本。
- [跨仓同步成本] → 契约版本化，kongming 钉标签；迁移完成前第 1 代包保持不动。
- [差分裁判把 C 编译带进开发与 CI 环境] → 只作开发期依赖，不进 wheel；成本过高时按 ADR 关闭。
- [预编译 wheel 的平台覆盖] → 本变更只做消费方所在的三个平台，011 扩到主流平台；未覆盖的平台回退到源码构建（需要 Rust 工具链）。

## Migration Plan

- 本变更不触及任何运行中的系统：新仓从零建，kongming 与 modou 零改动。
- 回滚：新仓独立，放弃即回滚；kongming 继续使用仓内 0.2.0，modou 继续使用 sqlglot。
- kongming 的四步迁移每步可独立回退：模式开关退回影子，依赖钉回旧版本。
- 实验档方言不承诺行为；002 取消两档、调整默认清单不构成对已有用户的破坏（发布之前不存在
  已有用户）。

**建仓与发布的顺序**：十八个对外动作的顺序、逐个授权的流程与技术强制点在
`011-docs-release-portfolio/design.md` D3，本节不重复。与本变更直接相关的三条：本地建仓与首次
提交按仓规须 owner 明确要求；建远程仓库与推送、发布到 crates.io 与 PyPI 各需单独授权；modou
接入依赖预编译 wheel，kongming 在此之前可以走 git 标签依赖。

## 已裁定事项登记

原「开放问题」与「需要消费方决策」的事项，按 owner 2026-12-12 的授权由本仓裁定如下；要纠正
其中任何一项，改对应小节并在 ADR 里补记。其中预编译分发、WASM、MCP 工具面、其余方言的登记
四项，最初是按「最小形态」的取向裁定的；owner 同日明确「一步到位、做全做透」之后已经改判，
表里是改判后的结论，「比较过的替代方案」一栏保留当初的选项。

| 事项 | 裁定 | 主要理由 | 比较过的替代方案 | 详见 |
| --- | --- | --- | --- | --- |
| 行锁子句 | 拦截，新增 `BLOCKED_LOCK` | 要写权限、锁持有到事务结束，不是只读 | 维持第 1 代放行 | D11 |
| 行级过滤的入口 | 只保留 `guard`，注入不了即拦截 | 让「没过滤却拿到可执行 SQL」在类型上不存在 | 保留「已改写 / 未改写 / 错误」三分结果 | D6 |
| 方言默认清单 | 取全量三类；kongming 保留开启 | 第 1 代清单漏了 16 个危险调用；kongming 提示词本就禁止探测系统目录 | 只收少量函数；kongming 关闭默认 | D4、D10 |
| 禁止函数清单的写法 | 支持前缀 | 官方版本持续往函数家族里加成员 | 逐个点名 | D4 |
| 遍历方式 | 解析器的通用遍历器 | 手工下钻漏位置；修复实践已验证 | 补齐手工下钻的位置 | D12 |
| 差分裁判 | 长期保留，两个认证档方言都配，加单向断言 | 解析器升级会改变接受范围；它专查「写被当成读」 | 首轮跑完即撤 | D5 |
| MySQL 真实数据库裁判 | 开发期脚本，不进持续集成 | 持续集成里养数据库成本高，sqlglot 已能发现问题 | 持续集成里常驻数据库 | D5 |
| PyMySQL 风格占位符（`%s`） | 引擎不归一，按解析失败拒绝 | 占位符属于客户端驱动，引擎无从得知 | 引擎事前替换 | D5 |
| 其余方言怎么登记 | 十二种一次登记为实验档，不逐个立 change 升级 | 登记一种方言不改规则代码，立项实测也都跑过；002 用证据等级取代两档 | 001 只登记 PostgreSQL 与 MySQL | D10 |
| kongming：主表定位不到 | 拒绝执行 | 行级权限是安全边界，不允许静默不过滤 | 维持降级并告警 | 消费方迁移 |
| kongming：多语句 | 执行入口拒绝多条语句 | 行级过滤只对单条语句生效 | 在引擎里把只读多语句判为违规 | 消费方迁移 |
| kongming：自愈 | 按 code 与 params 判断 | reason 文本会随契约变化 | 继续字符串匹配 | 消费方迁移 |
| modou 规范审核规则的归属 | 规则在引擎（004），阈值在策略，文案由 modou 渲染 | 一份实现服务所有入口并受语料门禁约束 | 规则留在 modou、长期两套解析器并存 | 第二消费方 |
| 预编译二进制与安装器 | 在 011 做：多平台二进制、三种安装器、Homebrew 公式 | 求职项目的使用者第一眼看到的是「一条命令装上」；成本在发布流水线，一次性 | 不做，只靠 `cargo install` 与 Python 包 | D8 |
| WASM 网页版 | 001 只保留能否编译到 WASM 的检查；WASM 包与网页演练场在 008 | 检查本身是零 IO 的证明；浏览器里零网络请求的演练场是作品集的门面 | 不做网页版 | D8 |
| MCP 服务的工具面 | 在 007 定稿：十一个工具，比命令行子命令细 | 模型需要「只看规则清单」「只导出默认策略」这类不带 SQL 的调用；表面层仍只做参数转换 | 四个工具，与命令行子命令一一对应 | D8 |
| 建仓、推送与发布 | 见 011 D3 的十八个对外动作 | 对外动作逐个授权，按依赖排顺序 | 一次性全发 | Migration Plan |
| 聚合层 README | 已补一行 | 新仓库已是家族成员 | 等 apply 后再补 | — |
