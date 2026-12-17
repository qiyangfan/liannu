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
| 审核（advisory） | 1 | 见 004 ADR-0021 |

## 兼容规则

- 新增可选字段、新增判定码、新增规则、新增方言 = 向后兼容（次版本递增）。
- 删除字段、改变已有码的含义、收紧已发布方言的默认行为 = 破坏性变更（主版本递增）。
- 已发布版本的码表与规则编号不改义；废弃的码与规则保留并标注，至少保留两个次版本，
  移除只发生在主版本里。
- `dialect_tier` 字段按 002 的弃用政策保留两个次版本后废弃（当前一律 certified）。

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
reason 以 PARSE_ERROR/DEPTH_EXCEEDED 开头 → ERROR。`dialect_tier` 字段保留。
