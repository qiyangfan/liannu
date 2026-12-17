# Proposal

## Why

静态 `PERF.*` 规则能从 SQL 结构与目录给出风险线索，却不能知道优化器实际选择了什么访问路径；数据库计划又因方言、产品版本与输出格式各异，不能套用一套未经校验的通用文本规则。连弩需要把静态线索与调用方提供的计划证据分层呈现，并覆盖仓库登记的 14 种方言。

现有 `explain` 已用于 SQL 判定、语义、画像与血缘的说明报告；SQL 的 `EXPLAIN` 是数据库计划语法。按用户授权，本变更将旧语义操作改名为 `interpret`，并将 `explain` 用于计划分析。

## What Changes

- 保持现有 `PERF.*` 静态审核的编号、规则语义与输出位置；其结论仍只来自 SQL 结构、画像、审核选项和调用方目录，不读取计划，也不判断 SQL 必然慢。
- 新增独立的计划分析报告与 `PLAN.*` 发现编号。输入为调用方提供的、带方言与格式标识的数据库计划产物；14 种已登记方言各有明确的输入格式与版本边界。
- 按计划中能直接证实的内容提示全表/分区扫描、显式候选索引未被选用、估算与实际行数偏差、显式落盘或优化器明确给出的索引建议。不能从计划字段推出的事实不猜测；扫描路径本身不等同于 SQL 一定慢。
- 静态审核与计划发现保持独立契约、独立编号与独立证据来源；计划发现不并入 `PERF.*` 或安全 `findings`，不改变 `report.verdict`。
- **BREAKING**：将现有语义报告的公开操作、模块/类型名、工具名与路由名统一从 `explain` 迁移为 `interpret`；`explain` 接受计划输入并返回计划分析报告，不提供旧语义操作的兼容别名。
- **BREAKING**：更新 Rust、C ABI、Python、Node、WASM、JVM、Go、CLI、MCP、HTTP、REPL、LSP、VS Code 与网页演练场的相应契约；提升 C ABI 主版本，并按发布时实际版本基线提升包主版本。
- 新增研究矩阵、14 方言计划样例与跨入口一致性任务；实施后同步版本文档、蓝图、迁移说明与 ADR。

## Capabilities

### New Capabilities

- `query-plan-analysis`: 对调用方提供的 14 方言计划产物做纯解析与风险提示，标明计划来源、格式、版本、估算或实测性质及分析完整度。
- `interpretation`: 承接原有语义解释报告行为；公开名称迁移为 `interpret`，内容和原有四种呈现能力保持一致。

### Modified Capabilities

- `explain`: 移除其原有语义解释职责；该名称改用于查询计划分析，旧语义报告迁入 `interpretation`。
- `performance-risk-audit`: 明确静态性能审核与计划分析是两条独立证据通道，禁止把两者合并成“慢 SQL”布尔结论。
- `cli`、`cli-conventions`: 新增计划输入的 `explain` 命令，旧语义命令改为 `interpret`，定义报告状态与退出码。
- `python-api`、`python-binding`、`node-binding`、`wasm-binding`、`jvm-binding`、`go-binding`、`c-abi`: 公开 `explain` 计划分析与 `interpret` 语义报告，更新类型、契约及 ABI 版本。
- `mcp-server`、`http-sidecar`: 将语义工具/路由改名为 `interpret`，新增计划分析工具/路由及其输入输出契约。
- `repl-and-watch`: `:interpret` 生成原语义报告，`:explain` 接收用户粘贴的计划产物。
- `language-server`、`vscode-extension`、`web-playground`: 以显式计划输入动作暴露分析能力；实时 SQL 诊断不自动连接数据库或获取计划。
- `versioning-policy`: 登记新计划报告契约及公开命名、C ABI 和包版本的破坏性迁移规则。

## Impact

- 核心实现范围：计划输入信封、限额校验、14 个方言专属适配器、规范计划节点事实、`PLAN.*` 发现、报告序列化与一致性语料。
- 计划来源覆盖 PostgreSQL JSON、MySQL JSON/TREE、SQLite 原始 EQP 行、DuckDB 估算/实测 JSON 与独立 profiling JSON、ClickHouse 估算/实测 JSON、Oracle DBMS_XPLAN/计划行、SQL Server Showplan XML、Snowflake JSON、BigQuery 作业计划 JSON、Redshift/Hive/Spark/Databricks 文本计划及 Teradata 文本/XML 计划。详细边界见 `research.md`。
- 需要更新现有 `explain/1` 语义契约名为 `interpretation/1`，并新增 `query-plan-analysis/1`；二者及 `advisory/1` 不互相嵌套或替代。
- 本变更包含破坏性 API 迁移，发布时遵循项目既有版本政策；本提案不预设具体主版本号。实施前根据正式发布记录与届时的发布安排确认目标版本。
- 设计依据包括 ADR-0008/0009/0010 的 14 方言与静态适配边界、ADR-0018 的旧语义解释契约、ADR-0021 的审核与安全判定分离、ADR-0079 的静态 PERF 编号兼容边界；新计划输入及报告决策在实施时追加 ADR。
