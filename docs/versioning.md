# 版本与弃用政策（011 任务 4.1）

## 各契约独立版本号

| 契约 | 当前 | 演进规则 |
| --- | --- | --- |
| 判定报告（report） | 2.0.0 | 新增可选字段/新增码 = 次版本递增；删除字段/改码含义 = 主版本递增 |
| 策略（policy） | 2.0.0 | 同上 |
| 执行计划（plan） | 1 | 见 006 ADR-0037 |
| 血缘（lineage） | 1 | 见 003 ADR-0016 |
| 画像（profile） | 1 | 见 003 ADR-0017 |
| 规则清单（rules） | 1 | 见 004 ADR-0020 |
| C 接口 | 2 | 见 008 ADR-0045；018 破坏性迁移升 2（ADR-0081） |
| 格式化（format） | 1 | 见 005 ADR-0028 |
| 解释（interpretation） | 1 | 见 003 ADR-0018；018 由旧 `explain/1` 迁移改名（ADR-0081） |
| 计划分析（query-plan-analysis） | 1 | 见 018 ADR-0080 |
| 工作负载分析（workload-analysis） | 1 | 见 019 ADR-0086 |
| 审核（advisory） | 1 | 见 004 ADR-0021 |

## 兼容规则

- 新增可选字段、新增判定码、新增规则、新增方言 = 向后兼容（次版本递增）。
- 删除字段、改变已有码的含义、收紧已发布方言的默认行为 = 破坏性变更（主版本递增）。
- 已发布版本的码表与规则编号不改义；废弃的码与规则保留并标注，至少保留两个次版本，
  移除只发生在主版本里。
- `dialect_tier` 字段已按 002 的弃用政策移除（报告契约 3.0.0；证据等级由 `dialect_evidence` 承载）。
- Go 绑定发布主版本 4 时，模块路径带 `/v4`：`github.com/qiyangfan/liannu/go/v4`；
  使用 Go 绑定的调用方须同步更新 import 路径。

## 门禁

- 契约结构定义（contracts/*.schema.json）的差异检查与发布门禁随 011 发布流水线。
- 编号不复用：停用的规则留在清单里（ADR-0020）。

## Rust API 版本与 JSON 契约版本独立（017 ADR-0079）

给公开 Rust 结构体新增字段会使外部结构体字面量构造不编译（Cargo SemVer），属主版本
变更；对应 JSON 字段为可选新增，各 JSON 契约主版本不变。两者独立演进：
3.0.0 起 Rust 包版本 3.0.0，`advisory/1` 与目录契约主版本不变（差异明细见
`CHANGELOG.md` 3.0.0 一节）。

## 018 `explain` → `interpret` 迁移表（破坏性；不留旧语义别名）

| 旧公开名（语义解释用途） | 新公开名 / 用途 |
| --- | --- |
| Rust `liannu::explain::{explain, ExplainReport}` | `liannu::interpret::{interpret, InterpretationReport}`（契约 `interpretation/1`）；`liannu::explain` 模块改为计划分析 |
| CLI `liannu explain <SQL>` | `liannu interpret <SQL>`；`liannu explain --dialect --plan-format --plan-file` 分析调用方提供的计划 |
| Python `Engine.explain`（语义） | `Engine.interpret`；`Engine.explain` 接收计划输入信封 |
| Node/WASM `engine.explain[_text][_async]`（SQL） | `engine.interpret[_text][_async]`；`explain[_text]` 接收计划信封 |
| C `liannu_explain`（SQL） | `liannu_interpret`；`liannu_explain` 接收计划信封 JSON；`liannu_abi_version` 返回 2 |
| MCP `explain_sql` | `interpret_sql`；新增 `explain_plan`（内联计划载荷） |
| HTTP `/v1/explain`（语义） | `/v1/interpret`；`/v1/explain` 只接收计划输入 |
| REPL `:explain`（语义） | `:interpret`；`:explain` 接收粘贴的计划块（REPL 本体为 009 持续项，落地时随本表执行） |
| LSP / VS Code / 演练场 | `liannu/explainPlan` 显式计划请求；演练场新增计划面板（载荷不进分享链接） |

## 第 1 代接口迁移

第 1 代（kongming packages/liannu 0.2.0）的 `(passed, reason)` 到 2.0 的三态对照表：
passed=true 且 reason 为空 → PASS；reason 以 BLOCKED/EMPTY 开头 → BLOCKED；
reason 以 PARSE_ERROR/DEPTH_EXCEEDED 开头 → ERROR。

## 019：JVM / Go 绑定与 C 面加式扩展

- C 接口（ABI 版本 2）加式扩展：策略/目录/引擎选项句柄与六个带句柄操作变体
  （见 ADR-0083）；既有函数签名零改动，加式扩展不升 ABI 版本。
- JVM 绑定 `liannu-java`（FFM，最低 JDK 22，无预览特性）；Go 绑定 `liannu-go`
  （cgo，最低 Go 1.24）。两入口跑同一份语料（`corpus/` + `corpus/plans/` 跨入口
  案 + `corpus/workload/`），输出与冻结期望逐字节一致。
- 类型声明由契约生成（`gen_java_types`/`gen_go_types`，产物入库，同步守卫逐字节）。

## 019：工作负载分析（workload-analysis/1）

- 独立契约版本：`workload-analysis/1`（ADR-0086），与引擎发布版本、产品包版本
  相互独立；字段语义在同一契约下稳定，新增可选字段/跳过原因码为次版本演进。
- 十契约入口（Rust/C/Python/Node/WASM/JVM/Go/CLI/MCP/HTTP）对同一规范化输入
  产生与 `corpus/workload/` 冻结期望逐字节相同的规范报告 JSON；CLI 退出码
  0（PASS）/ 1（BLOCKED 需复核）/ 2（输入或用法错误）。
- 宿主采集开关默认关闭，属宿主面不属核心契约：开关默认值、适配器交接方式的
  变化不改变报告契约版本。


## 023：标识符匹配语义方言化（Rust API 破坏 + 结论变化清单）

- **Rust API 破坏（`find_table` 签名，ADR-0088）**：
  旧 `find_table(schema: Option<&str>, table: &str)` → 新
  `find_table(schema: Option<(&str, bool)>, table: (&str, bool), mode: MatchMode)`。
  引用侧（含 schema 段）携带引号标记；`mode` 取 `方言.pack().identifier_matching
  .with_policy_stricter(目录.case_sensitive).table_mode()`（或列类 `column_mode()`）。
  一行式迁移：`find_table(schema.map(|s| (s, false)), (table, quoted), mode)`。
  不留旧签名并存变体（3.0.0 主版本线内收敛）。
- **匹配口径来源**：匹配语义由方言包事实 `identifier_matching` 决定（表类/列类两
  `MatchMode`；CTE 与别名跟随表类）。目录 `case_sensitive` 策略只在查询名与目录
  canonical 名比较时按轴取更严格者；CTE 与别名只用方言事实，画像不读取目录策略。
  折叠仍为 ASCII（KP-05）。名称解析、目录表匹配、画像 CTE 判定三处共用同一共享
  匹配函数，算法一致、模式按匹配对象选择。
- **结论变化清单（「带引号 × 大小写不同」与「目录策略 × 限定名」两类组合；无引号
  非限定路径逐字节不变——既有冻结语料的机器证明）**：
  1. SQLite/DuckDB/Redshift/Hive/Spark/Databricks/Teradata/MSSQL/MySQL 的带引号
     CTE 引用：从「不匹配」（引号即精确的旧口径）变「按方言折叠匹配」——归属表的
     CTE 归类与画像读集合随之修正；
  2. PostgreSQL/Oracle/Snowflake/ClickHouse/BigQuery（表类）的带引号表引用：从
     「误匹配目录」（旧口径一律折叠）变「精确比对不命中」——语义校验如实给出
     SEM.001「表不在目录里」（与真实引擎报错对齐），不再误判存在；
  3. 同一条查询上血缘与画像对带引号 CTE 的判定不再打架（画像改走共享匹配函数）；
  4. 折叠方向按方言事实表达：Oracle/Snowflake 未引号折大写（登记为 FoldUpper，
     相等性判定与 FoldLower 等价，方向为官方证据保真）；
  5. 列类定义侧引号：CTE/派生表输出列带引号定义（`AS "X"`）按引号轴精确——
     引号精确方言（PG 等）上未引号引用不再折叠命中带引号定义列（与真实引擎
     「column 不存在」对齐）；
  6. schema 限定段同口径：旧实现 schema 段无条件折叠（不看目录策略与引号）；现在
     按同一匹配模式执行——`case_sensitive=true` 目录、或带引号 schema 段落在引号
     精确方言上，大小写不同的限定段从「命中」变 SchemaMissing（与表轴同向收紧）。
  7. DDL 目录 canonical 化：`build_from_ddl` 把未引号表/列/主键/索引列按方言登记
     为数据库 canonical 名（PG 折小写、Oracle 折大写、精确方言保原文）；此前 PG
     `CREATE TABLE Foo` 会保留 `Foo`，导致后续未引号 `foo` 查不到。
  8. 目录身份与性能审核：目录校验/合并按方言身份键处理（精确方言可保留 canonical
     拼写不同的同名折叠对象）；PERF.008/.016/.018/.023/.031/.033 的列、索引列与
     唯一性证明改走列类共享匹配，不再与语义解析的「列不存在」结论打架。
  契约 `case_sensitive=false` 的既有调用方若曾依赖「带引号引用折叠匹配目录」的旧
  行为，在上述方言上的结论会从「匹配」变「不匹配」（变严、fail-closed 方向）；
  `case_sensitive=true` 目录的表/列匹配行为不变（全精确），仅 schema 限定段如第 6 条
  收紧为精确。
- **对抗语料矩阵**：`corpus/identifiers/` 43 案（14 方言 ≥2 案；覆盖三个分歧方向、
  两类折叠方向、策略合成、BigQuery 对象类分裂与列引号轴），十契约入口逐字节回放
  与冻结期望一致；既有冻结语料（1979 主案、plans、autofix、workload）逐字节不变。
- **迁移要点**：自己构造目录的调用方应继续提供数据库 canonical 名；由 DDL 生成的
  目录会自动 canonical 化。性能审核消费目录时无需额外折叠；如果旧流程曾把 DDL 原文
  直接写入目录，PG/Oracle 等方言上的未引号查询需要重建目录。
