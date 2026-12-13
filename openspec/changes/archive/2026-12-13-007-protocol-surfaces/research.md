# 调研事实库（007-protocol-surfaces，2026-12-12）

> 口径：**已核实**（主会话当场读官方规范页面）、**实测**（版本号来自 crates.io 与 npm 的接口查询）、
> **报告值**（调研员查官方文档后报告）、**已知公开做法**（apply 阶段核实并补链接）。

## 1. MCP（模型上下文协议）规范，2026-07-28 版（已核实，2026-12-13 按现行版本重读）

来源：https://modelcontextprotocol.io/specification/2026-07-28 的 changelog、basic/transports、
basic/transports/streamable-http、server/tools 四页，以及官方 Rust 实现的仓库说明
（modelcontextprotocol/rust-sdk）。立项初稿读的是 2025-06-18 版；现行版本是 2026-07-28，
对本变更有影响的变化列在最后。

- **工具的定义**：`name`、`title`（可选）、`description`、`inputSchema`、`outputSchema`（可选）、
  `annotations`（可选）。声明了 `outputSchema` 的工具，返回的结构化结果必须符合它（原文：
  Servers MUST provide structured results that conform to this schema）。
- **工具的结果**：`content`（文本、图片、资源链接等）与 `structuredContent`（一个 JSON 值）；
  出于向后兼容，返回结构化内容的工具应当同时在 `content` 里放一份序列化后的 JSON 文本。
- **错误的两种形态**：协议错误（JSON-RPC 错误：工具不存在、请求头与请求体不一致、协议版本不支持）
  与工具执行错误（`isError: true`，放在结果里：输入数据不合法、业务规则拒绝）。
- **注解不可信**：客户端必须把工具注解视为不可信，除非服务端可信（原文：clients MUST consider
  tool annotations to be untrusted unless they come from trusted servers）。
- **传输只有两种**：标准输入输出（stdio）与 Streamable HTTP。HTTP+SSE 已列为本版要下线的功能。
  Streamable HTTP 的要点：每条消息是一次 POST，应答是一个 JSON 对象或一条只属于这次请求的
  事件流；客户端的 `Accept` 必须同时列出 `application/json` 与 `text/event-stream`；客户端要带
  `MCP-Protocol-Version` 请求头（现为 `2026-07-28`），另有标准路由头 `Mcp-Method`、`Mcp-Name`。
- **本地服务的安全要求**：Streamable HTTP 的服务端必须校验 `Origin` 请求头（防 DNS 重绑定）——
  带了 `Origin` 而它不对的，必须回 403；应当在本地运行时只绑定 127.0.0.1；应当对连接做鉴权。

相对 2025-06-18 版、对本变更有影响的变化（都来自官方的关键变化清单）：

| 变化 | 对连弩的影响 |
| --- | --- |
| 协议改成无状态：去掉 `initialize` 握手与会话，去掉 `Mcp-Session-Id` 头；每个请求在 `_meta` 里自带协议版本与客户端能力 | 与边车「无状态」的取向一致；`liannu-mcp` 不需要维护任何会话 |
| 新增 `server/discover`，服务端必须实现，用来告知支持的协议版本与能力 | 由 rmcp 提供，本变更只验证它能应答 |
| `Origin` 不对时必须回 403（原版只说必须校验） | 规格里写明 403 |
| 所有结果带 `resultType`（`complete` 或 `input_required`），引入多轮请求 | 连弩的工具都是一轮出结果，由 rmcp 填 `complete` |
| `outputSchema` 可以是任意 JSON 结构类型，`structuredContent` 可以是任意 JSON 值 | 连弩的工具都返回 JSON 对象，不受影响 |
| 去掉 `ping`、`logging/setLevel`；日志特性与 Roots、Sampling 列为将下线 | 与「日志只写标准错误」一致 |
| 资源订阅改为 `subscriptions/listen` | 连弩的三个资源是静态的，不做订阅 |

官方 Rust 实现 rmcp 3.13.0 的说明（已核实）：它实现 2026-07-28 版并兼容 2025-11-25 及更早的版本；
工具的 `inputSchema` 与 `outputSchema` 由参数类型的字段生成；Streamable HTTP 默认就是无会话的。

## 2. 依赖（实测版本）

| 用途 | 依赖 | 版本 |
| --- | --- | --- |
| MCP 的 Rust 实现 | rmcp | 3.13.0（支持标准输入输出与 Streamable HTTP） |
| HTTP 框架 | axum | 0.8.9 |
| 接口说明 | utoipa | 6.0.0 |
| 跨域、体积限制、压缩等中间件 | tower-http | 0.7.1 |
| 指标 | metrics | 0.25.1 |
| 异步运行时 | tokio | 1.54.2 |
| PostgreSQL 驱动 | tokio-postgres、sqlx | 0.7.19、0.9.1 |
| MySQL 驱动 | mysql_async | 0.37.1 |
| SQL Server 驱动 | tiberius | 0.13.0 |
| SQLite 驱动 | rusqlite | 0.44.0 |
| DuckDB 驱动 | duckdb | 1.20001.0 |
| ClickHouse 驱动 | clickhouse | 0.15.3 |

版本核对（已核实，2026-12-13 向 crates.io 的接口查询）：上表 13 个版本号都仍是最新。

## 3. 调研员指出的「检查与执行不一致」（报告值）

没有任何一个先例在放行产物里带可核对的摘要。调用方拿到「放行」之后，真正拿去执行的 SQL 可能已经
不是被检查的那一条——被框架再包一层、被驱动改写、被别的代码拼接。连弩的应对分两步：006 在执行
计划里带 `sql_digest` 与 `policy_digest`；本变更的 `liannu-verify` 在执行之前核对摘要，只执行
「由放行产出、摘要一致」的 SQL。

## 4. 各家持续集成平台的约定（已知公开做法，apply 阶段核实）

- **GitHub 代码扫描**：上传 SARIF 文件即入代码扫描告警；官方动作 `github/codeql-action/upload-sarif`
  接受一个 SARIF 文件。代码扫描只对两种仓库开放（已核实，2026-12-13 读官方文档）：GitHub.com 上的
  公开仓库，以及开了 GitHub Code Security 的组织仓库——「If you want to use code scanning on private
  repositories, you need a GitHub Code Security license」。所以验证这个入口的测试仓库必须是公开的。工作流命令 `::error`、`::warning`、`::notice` 可以在源码上直接画注记。
- **GitLab 代码质量**：流水线产物里放一份代码质量报告（JSON 数组，每项含描述、检查名、指纹、
  严重度、位置），GitLab 在合并请求的差异视图里展示。SARIF 需要转换成这个格式。
- **提交前钩子**：仓库里放一份钩子定义文件（钩子 id、名字、入口、语言类型），由 pre-commit
  框架安装与调用。

## 5. 本机没有、需要 apply 阶段核实的

- ~~rmcp 3.13.0 对 `outputSchema` 的支持程度。~~ 2026-12-13 已核实：支持，结构由参数类型的字段生成。
  工具注解（只读提示、是否访问外部世界）的生成方式仍在 apply 阶段对着 rmcp 的文档确认。
- 并发上限的默认值 32 是估的（常见持续集成运行器 4 核、留出余量）；apply 阶段用压测校准：
  以九成九延迟开始陡增的并发数为准改默认值，并记入须知项。
- 各数据库驱动落实「语句超时」的接口（连接级、语句级、取消查询）与「只读事务」的开关。
- 从各数据库的系统目录拉取表、列、类型、可空、主键、外键、注释的查询语句（五种没有官方裁判的
  方言——Oracle、Snowflake、Redshift、Databricks、Teradata——要逐个对照文档）。
- GitHub Action 的发布方式（组合动作还是 JavaScript 动作）与多平台二进制的分发方式（见 011）。
