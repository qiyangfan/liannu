# Tasks

## 1. 输入契约与公共事实模型

- [x] 1.1 定义 `PlanInput`、`query-plan-analysis/1` 报告、`interpretation/1` 迁移类型与 JSON Schema；验证：`cargo test --locked -p liannu --test contracts_sync` 通过且新增 schema 与 Rust 类型一致。
- [x] 1.2 建立有界计划树、保留未知节点与源节点 ID、十进制字符串数值和 `completeness`；验证：`cargo test --locked -p liannu plan_model` 覆盖精度、未知节点及 byte/depth/node 三类超限。
- [x] 1.3 实现 PASS/BLOCKED/ERROR 状态、稳定输入错误码与 `skipped_rules`；验证：`cargo test --locked -p liannu plan_report` 覆盖三态、格式错误和未配置 `PLAN.003` 阈值。
- [x] 1.4 先写每个 `PLAN.001`–`.005` 的命中与放行样例，再实现基于规范事实的规则；验证：`cargo test --locked -p liannu plan_rules` 每个编号至少一条命中与一条放行。

## 2. 方言计划适配器

- [x] 2.1 实现 PostgreSQL JSON 估算与 ANALYZE 格式解析；验证：`cargo test --locked -p liannu plan_postgres` 证明估算/实测字段分离、扫描命中与索引推断放行。
- [x] 2.2 实现 MySQL JSON v1、JSON v2 与 TREE 独立轮廓；验证：`cargo test --locked -p liannu plan_mysql` 覆盖 `possible_keys`/`key`、`ALL`、未知版本及不同格式不可混解析。
- [x] 2.3 实现 SQLite 原始 EQP 行解析与 SQLite 版本门控；验证：`cargo test --locked -p liannu plan_sqlite` 覆盖 `SCAN`/`SEARCH`、父子节点和格式漂移错误。
- [x] 2.4 实现 DuckDB EXPLAIN JSON、EXPLAIN ANALYZE JSON 与 profiling JSON 三种独立格式轮廓；验证：`cargo test --locked -p liannu plan_duckdb` 确认 estimated、actual 与 profiling 字段分开，且 actual/profile 不被估算格式误解析。
- [x] 2.5 实现 ClickHouse `json=1` 估算计划、声明必要采集设置的索引分析计划，以及 26.7+ `EXPLAIN ANALYZE` JSON 格式轮廓；验证：`cargo test --locked -p liannu plan_clickhouse` 覆盖估算/实测字段、索引过滤的 parts/granules 证据、设置声明缺失时不触发发现、未知节点 partial 与 malformed JSON。
- [x] 2.6 实现 Oracle DBMS_XPLAN 指定文本模式与结构化计划行投影；验证：`cargo test --locked -p liannu plan_oracle` 覆盖格式列声明、操作符保留与未支持版本错误。
- [x] 2.7 实现 SQL Server 估算/实际 Showplan XML 解析；验证：`cargo test --locked -p liannu plan_mssql` 覆盖 XML schema 版本、`MissingIndexes` 建议及 spill 字段。
- [x] 2.8 实现 Snowflake JSON 逻辑计划解析；验证：`cargo test --locked -p liannu plan_snowflake` 覆盖扫描/分区事实且不生成实测耗时。
- [x] 2.9 实现 BigQuery Jobs API `queryPlan` JSON 解析；验证：`cargo test --locked -p liannu plan_bigquery` 将输出标记为运行后证据，并证明无扫描范围数据时不触发 `PLAN.001`。
- [x] 2.10 实现 Redshift EXPLAIN 文本格式轮廓；验证：`cargo test --locked -p liannu plan_redshift` 确认相对成本以源值保留、不转换为时间。
- [x] 2.11 实现 Hive 普通/EXTENDED、ANALYZE 与 CBO 文本格式轮廓；验证：`cargo test --locked -p liannu plan_hive` 覆盖版本门控、估算/实际行数、未知段落 partial，并拒绝将 AUTHORIZATION/LOCKS JSON 当作计划。
- [x] 2.12 实现 Spark 文本计划阶段与模式解析；验证：`cargo test --locked -p liannu plan_spark` 确认扫描/Shuffle 只从物理计划产生。
- [x] 2.13 实现 Databricks 独立版本化计划文本适配器；验证：`cargo test --locked -p liannu plan_databricks` 覆盖独立格式 ID 与不兼容版本错误。
- [x] 2.14 实现 Teradata 静态 EXPLAIN 文本与 XML 适配器；验证：`cargo test --locked -p liannu plan_teradata` 覆盖两种格式、版本轮廓及动态计划来源不得归类为静态估算。

## 3. 公开 API 与命名迁移

- [x] 3.1 将 Rust 语义解释模块、函数和类型迁至 `interpret`/`InterpretationReport`，并提供新的计划 `explain` API；验证：`cargo test --locked -p liannu` 覆盖旧语义行为和新计划契约。
- [x] 3.2 更新 Rust 生成的 `interpretation/1`、`query-plan-analysis/1` schema 和所有语言类型；验证：`cargo test --locked -p liannu --test contracts_sync --test ts_types_sync` 通过。
- [x] 3.3 新增 `liannu explain --dialect --plan-format --plan-file` 与旧语义 `liannu interpret`；验证：`cargo test --locked -p liannu-cli --test explain_cli` 覆盖文件读取、退出码 0/1/2、旧名移除与输出一致。
- [x] 3.4 将 C 符号迁为 `liannu_interpret` 和计划 `liannu_explain`，升 ABI 到 2 并生成头文件；验证：C ABI 头文件生成差异为空且 `cargo test --locked -p liannu-c` 覆盖两个契约。
- [x] 3.5 更新 Python、Node 与 WASM 的 `interpret`/`explain` 同步和异步接口；验证：Python、Node、WASM 的计划与语义夹具回放均与 Rust 输出逐字节一致。
- [x] 3.6 更新 JVM 与 Go 绑定的方法和生成记录类；验证：JVM/Go 一致性向量对 `interpretation/1` 与 `query-plan-analysis/1` 均逐字节匹配 （原阻塞「绑定本体未实现」已解除：2026-12-17 由 019-jvm-go-bindings 落地 `java/`（FFM，七操作含 explain/interpret）与 `go/`（cgo，`Explain`/`Interpret`），两入口回放 `corpus/plans/` 跨入口 27 案与 `corpus/` 主语料逐字节一致（mvn CorpusReplayTest 3/3、go TestCorpusReplay/TestPlanCorpus 绿），验证即本条验证口径）
- [x] 3.7 更新 MCP 工具为 `interpret_sql`、`explain_plan` 并加入 14 方言输入 schema；验证：`cargo test --locked -p liannu-cli --test mcp_gates --test mcp_stdio` 覆盖工具数、参数 schema 与返回契约。
- [x] 3.8 更新 HTTP `/v1/interpret` 与 `/v1/explain`；验证：`cargo test --locked -p liannu-server` 覆盖合法报告 HTTP 200、非法请求 400 以及 CLI 逐字节一致。
- [x] 3.9 更新 REPL `:interpret`/`:explain` 计划块模式、LSP 显式计划请求与 VS Code 操作；验证：`cargo test --locked -p liannu-cli --test repl_replay` 与 `cargo test --locked -p liannu-lsp --test replay` 覆盖计划输入、普通 SQL 诊断不联网 （终态：LSP `liannu/explainPlan` 与 VS Code 五命令已落地（lsp replay 绿、tsc 绿）= 本条 LSP/VS Code 部分完成；REPL 本体经 owner 拍板**不做**（2026-12-16，CLI 与演练场覆盖同一使用场景，翻转条件见仓记忆），`:interpret`/`:explain` 随宿主裁决关闭，`repl_replay` 不再交付——本条按 LSP/VS Code 完成口径勾结，REPL 增量不欠账）
- [x] 3.10 更新 WASM 网页演练场计划面板及分享链接；验证：`node --test packages/wasm/test/replay.test.mjs` 覆盖 14 方言样例及计划载荷不进入链接片段。

## 4. 证据、版本与整体验收

- [x] 4.1 为 14 种方言各冻结至少一份脱敏官方格式计划样例、版本元数据与规范预期；验证：`cargo test --locked -p liannu --test plan_corpus` 全部格式回放通过。
- [x] 4.2 更新版本文档、迁移表、ADR 与蓝图，核对主版本发布基线并登记 C ABI 2；验证：迁移表逐项覆盖旧 Rust/CLI/绑定/MCP/HTTP/REPL 名称，`openspec validate 2026-12-16-018-query-plan-audit --strict --no-interactive` 通过。
- [x] 4.3 回放静态性能审核、计划分析与安全判定的隔离语料；验证：现有 `PERF.*` 编号/输出保持基线，新增计划发现不改变 `report.verdict` 或 `advisory/1`。
- [x] 4.4 运行仓库完整门禁与跨入口一致性；验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`cargo machete`、`cargo llvm-cov --workspace --summary-only --fail-under-lines 71`、`cargo deny check`、WASM/LSP/MCP/mapper 及所有绑定语料门禁全绿。

## Workflow follow-up

- 按项目发布授权与门禁结果归档本变更；归档后复核 `explain`、`interpretation`、`query-plan-analysis` 主规格与版本文档一致。
