# Design

## Context

现有核心库是纯计算、零 IO；`Analysis` 汇总 SQL 判定、静态 `advisories`、画像与可选语义结果。017 已将 `PERF.*` 限定为 SQL 结构与目录线索。旧 `explain` 从一次 `Analysis` 生成 `explain/1` 语义说明。14 种 SQL 方言已登记，但没有统一计划格式。

本设计遵循 ADR-0008/0009/0010 的方言登记与静态适配边界、ADR-0018 的旧语义报告背景、ADR-0021 的审核与安全判定分离、ADR-0079 的 PERF 编号基线。

## Goals / Non-Goals

**Goals:**

- 为 14 种已登记方言各实现至少一个有官方依据、显式版本化的计划输入适配器。
- 用计划自身明确给出的扫描、索引候选、行数、spill 与优化器建议产生独立 `PLAN.*` 发现。
- 保留估算、实测、来源与完整度边界；相同输入在所有公开分析入口生成相同报告。
- 将旧语义解释公开名迁移到 `interpret`，将 `explain` 用于计划分析。

**Non-Goals:**

- 不连接数据库、不自动发送或执行 `EXPLAIN`/`EXPLAIN ANALYZE`，不采集慢查询日志。
- 不根据一条计划给出必然慢、必然缺索引、必然应建索引或 SQL 安全结论。
- 不修改 `PERF.*` 编号、阈值、严重度或既有静态结论，不把计划字段塞进现有 `Analysis` 或安全报告。
- 不在 LSP 的普通 SQL 文档变更诊断中自动获取计划；计划只通过显式输入请求分析。
- 不加入运行时插件、数据库驱动、凭据管理或远端计划格式下载。

## Decisions

### 1. 分层使用独立操作与契约

保留 `analyze`/静态审核现有输出。新增 `query-plan-analysis/1`，操作名为 `explain`；旧语义报告使用 `interpretation/1` 与操作名 `interpret`。不把计划结果加入 `Analysis`，避免 SQL-only 调用发生输出变化，也避免 Rust 公共结构体新增字段造成无关兼容面。

三个结果各自有独立编号和证据来源：

- `advisory/1`：SQL 结构与目录触发的 `PERF.*`。
- `query-plan-analysis/1`：调用方计划载荷触发的 `PLAN.*`。
- `interpretation/1`：对一次 SQL `Analysis` 的人类可读说明。

即使调用方把静态审核与计划分析并排展示，也不自动合成“慢 SQL”布尔值。静态 SQL 与上传计划是否来自同一次执行，连弩不能证明；计划报告不宣称二者已严格关联。

### 2. 计划输入采用显式、版本化信封

核心接受单个有界输入对象，字段为：

- `dialect`：14 个登记方言之一。
- `format_id`：静态注册的方言/格式/形态标识，例如 MySQL JSON v1、JSON v2、TREE 分开标识。
- `product_version`：产品版本；只有稳定格式轮廓可证明无需版本时才允许省略。SQLite 与文本计划需提供。
- `source_kind`：`estimated`、`actual` 或 `dynamic`。适配器能从格式确定时由适配器覆盖；否则报告标记为调用方声明且未验证。
- `payload`：原始 JSON、XML、结构化行 JSON 或计划文本。SQLite 只收 EQP 原始行表示，不解析 shell 树形渲染。
- 可选 `sql`：仅供调用方关联和显示指纹；不执行、不保证与计划同源，也不回显原文。

格式 ID 可细分承载影响字段解释的采集模式。ClickHouse 的索引过滤统计仅由 `clickhouse-plan-json-indexes` 轮廓接收；该轮廓要求调用方声明采集时设置 `use_query_condition_cache=0` 与 `use_skip_indexes_on_data_read=0`。这属于来源声明，连弩不连接服务器验证；未提供该轮廓时不得据这些统计触发扫描范围发现。

每个格式轮廓由编译期注册表绑定到唯一方言解析器，禁止自动嗅探后换解析器。对当前可验证的实现轮廓建立静态版本清单；未知产品版本或格式 ID 返回 `ERROR`。核心初始硬限额为载荷 16 MiB、嵌套深度 256、节点数 100,000，并由强类型选项收紧或放宽到安全上限内。CLI 可读取计划文件，HTTP/MCP/WASM/语言绑定只接收内联载荷；文件读取始终留在 CLI 边界。

### 3. 每种方言独立适配，公共层只消费已证事实

官方资料矩阵与格式边界详见 `research.md`。适配器最少覆盖：

| 方言 | 计划格式轮廓 |
| --- | --- |
| PostgreSQL | JSON；估算与 `ANALYZE` 实测字段分离 |
| MySQL | JSON v1、JSON v2、TREE 分别解析 |
| SQLite | 带版本的原始 `EXPLAIN QUERY PLAN` 结构化行 |
| DuckDB | `duckdb-explain-json`、`duckdb-analyze-json`、`duckdb-profiling-json` 三个独立格式 ID |
| ClickHouse | `clickhouse-plan-json`、要求产品版本 25.9+ 且声明必要采集设置的 `clickhouse-plan-json-indexes`、要求产品版本 26.7+ 的 `clickhouse-analyze-json` |
| Oracle | 指定 `DBMS_XPLAN.DISPLAY` 模式文本或明确结构化计划行投影 |
| SQL Server | 带 schema 版本的 Showplan XML |
| Snowflake | `EXPLAIN USING JSON` |
| BigQuery | Jobs API `statistics.query.queryPlan` JSON，固定标作运行后统计 |
| Redshift | 版本约束的 EXPLAIN 文本 |
| Hive | 普通/EXTENDED、ANALYZE 与 CBO 使用独立文本格式 ID；AUTHORIZATION/LOCKS 的 JSON 不属于计划 |
| Spark | 区分 EXPLAIN 模式与逻辑/物理阶段的文本计划 |
| Databricks | 独立于 Spark 的版本化计划文本适配器 |
| Teradata | `teradata-explain-text` 与 `teradata-explain-xml` 使用独立格式 ID；动态来源不套用静态格式轮廓或静态计划发现 |

适配器把源字段映射为有限公共事实：操作符、对象引用、访问范围、候选/选中索引、估算/实际行数、循环数、成本、耗时、读取/分区量、spill 与来源建议。公共规则只看这些带来源的可选事实，不分支解析器类型；方言差异留在各自适配器。适配器输出保存原操作符标签和源节点 ID，保留节点关系，未知节点不能被默默删除。由于 ADR-0009 禁止运行时插件，格式 ID 与版本表由仓库代码固定。

### 4. 计划风险按可证据化的事实判定

- `PLAN.001`：只在适配器确认访问路径或计划扫描范围时产生；单纯读取/scan 节点没有范围证据时只保留为普通节点事实。编译期分区剪枝上界不得描述成运行时实际读取量。
- `PLAN.002`：只在一个格式同时提供非空候选索引和空的选中索引时产生；当前 MySQL `possible_keys`/`key` 满足这一证据，不从 PostgreSQL `Seq Scan` 反推。
- `PLAN.003`：estimated rows 与 actual rows 必须对应同一源节点；以调用方配置的整数比例阈值比较。未配置阈值时在 `skipped_rules` 标明 `PLAN.003` 未启用，不以猜测默认值判定。
- `PLAN.004`：输入明确给出 spill 且数值大于零时产生。
- `PLAN.005`：输入计划内有明确的优化器 missing-index recommendation 时转述并标明来源，不转换为连弩建议。

发现只说计划选择了什么或计划统计差多少，不转换成真实耗时或跨数据库成本分数。成本、耗时、行数等非整数以规范十进制字符串保真，禁止浮点数舍入。每个编号实现时补命中与放行样例；对不提供相应源字段的方言，该规则明确不适用并在完整度/跳过信息中说明。

### 5. 报告状态明确表达复核、部分解析和输入错误

`query-plan-analysis/1` 的 `status` 为 PASS、BLOCKED 或 ERROR，并含独立 `completeness`：

- PASS：格式完整解析，未产生计划发现；只表示当前支持的规则未命中。
- BLOCKED：有计划发现需要复核，或未知节点使分析不完整；不表示 SQL 安全报告被拦截。
- ERROR：载荷畸形、超限、方言/格式/版本不匹配；提供稳定错误码，不返回伪 PASS。

未知操作符但其父子结构可读时，保留原节点并设 `completeness=partial`；无法构造树的格式错误则为 ERROR。报告不回显 SQL、过滤条件或整份计划载荷。所有字段采用固定顺序与有序容器，稳定排序后序列化。

CLI 退出码为 PASS=0、BLOCKED=1、输入/用法错误=2。MCP 将合法结果（包括 BLOCKED/ERROR 状态报告）作为正常工具结果返回；HTTP 对合法请求返回 200 与报告，非法请求 JSON/字段返回 400。入口只做输入转换、文件读取（CLI）与输出。

### 6. 名称迁移覆盖所有直接分析入口

本变更统一实施且不保留旧名兼容层：

| 旧语义公开名 | 新公开名/用途 |
| --- | --- |
| Rust `liannu::explain` 语义函数与报告类型 | `liannu::interpret`；`InterpretationReport`，契约 `interpretation/1` |
| CLI `liannu explain <SQL>` | `liannu interpret <SQL>`；`liannu explain --dialect ... --plan-format ... --plan-file ...` 分析计划 |
| Python/Node/WASM/JVM/Go `explain` 语义方法 | `interpret` 语义方法；`explain` 接受计划输入 |
| C ABI `liannu_explain` 语义函数 | `liannu_interpret`；`liannu_explain` 用于计划分析；ABI 从 1 升 2 |
| MCP `explain_sql` | `interpret_sql`；新增 `explain_plan` |
| HTTP `/v1/explain` 语义路由 | `/v1/interpret`；`/v1/explain` 用于计划分析 |
| REPL `:explain` 语义命令 | `:interpret`；`:explain` 用显式格式元数据解析粘贴计划块 |

LSP 的现有 SQL 文档分析继续走静态流程，另加显式计划请求；VS Code 的计划命令由用户粘贴数据后调用该请求。WASM 网页演练场新增计划面板，计划数据不自动编码进分享链接。所有这些入口共用同一 Rust 计划解析与报告序列化。

### 7. 主版本纳入发布

`explain` 的输入形态、结果语义及 HTTP/MCP 命名都会改变；旧语义方法、报告类型与 C 符号删除。根据 `versioning-policy`，不做两次次版本别名迁移。该破坏性迁移按项目既有政策进入适用的主版本；本变更不指定具体版本号。实施时依据正式发布记录和届时发布安排确认目标版本，不能仅凭其他尚未发布的工作计划推定。C ABI 版本升至 2。发布文档同步列明所有旧名到新名的映射。

## Risks / Trade-offs

- [官方文本计划格式会随版本变化] → 对每种接受的版本/模式建冻结夹具；未知版本返回 ERROR，未识别节点保留并标记 partial。
- [计划来自用户且可伪造或与给定 SQL 不匹配] → 报告注明来源由调用方提供且未验证；不声称连弩测得、认证或绑定了这份执行。
- [扫描节点对小表与分析型仓库可能合理] → 只陈述计划事实并标注条件，不写成“必然慢”。
- [格式内包含敏感标识符与谓词] → 规范报告只输出源节点 ID、必要操作符、结构化指标与发现参数，不回显原计划、SQL 或筛选文本；日志不记录载荷。
- [一次改名影响多个 SDK 与服务] → 单一主版本同时更新 bindings、MCP、HTTP、CLI、REPL、LSP、编辑器与文档，并提供完整迁移表；旧名称不留别名。
- [14 种适配器扩大维护面] → 每种格式有显式适用范围、版本矩阵、真实计划夹具与规范预期；只有达到该证据要求的格式标为 supported。

## Migration Plan

1. 核对将要发布的版本基线与登记的 14 方言格式矩阵，冻结适配器格式 ID。
2. 先实现纯核心输入、规范事实、报告与 14 组样例；静态 `PERF.*` 结果与既有 `Analysis` 维持字节级不变。
3. 在同一变更中完成 `explain`→`interpret` 迁移、C ABI v2 与所有直接 API/服务入口；生成并更新契约。
4. 更新 REPL、LSP 显式请求、VS Code 与 WASM 演练场；保持普通 SQL 文档诊断无数据库依赖。
5. 更新规则/契约文档、主版本变更日志、迁移指南、蓝图和 ADR；运行全部仓库门禁及 14 方言计划语料、全入口回放。
6. 实施前依据正式发布记录与发布安排确认目标主版本，并协调尚未发布的相关变更；本提案不预设版本号。回滚只能整批回退到前一主版本，不能保留重名的旧接口。
