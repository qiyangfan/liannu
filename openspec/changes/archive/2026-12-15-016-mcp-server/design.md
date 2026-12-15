# Design

## Context

007 1.1 已把命令行背后的库函数收成服务函数层（与 HTTP 边车同源，三入口逐字节一致）；`mcp-server` 规格已宣告 11 工具、结构化结果、错误形态、路径红线、上限限速、双传输。rmcp 3.14.0（2026-12-14，官方 Rust SDK，MSRV 1.88 < 仓内 1.98.1）解除唯一阻塞。调研实锤：rmcp 3.x 无条件依赖 tokio（无 no-tokio 构建）；`stdio()` 在 `transport-io` feature 后面（默认不含）；`#[tool_router(server_handler)]` + `#[tool]` + schemars 派生是官方惯用写法；工具级失败走 `CallToolResult::error`（isError 置位、content 可达调用方 UI），协议级错误走 `Err(McpError)`（仅未知工具等路由问题）。

## Goals / Non-Goals

**Goals:**
- 11 工具全量 + 双传输（stdio + Streamable HTTP）+ 错误/路径/限速纪律，全部按既有规格场景验收
- 核心库零改动：tokio/rmcp 只进 liannu-cli 依赖树
- 注册表上架可复现（server.json 入库 + 版本同步流程）

**Non-Goals:**
- 资源与提示模板（007 2.6 持续项）
- 执行类工具（规格红线）
- 数据库确认侧（007 5.x）

## Decisions

### D1 分发形态：`liannu mcp` 子命令

不另立 crate/二进制：`liannu` 已在 crates.io 且二进制成熟，`cargo install liannu` 一步给出 CLI 与 MCP server；注册表条目最干净（identifier=`liannu` + `packageArguments: [{"type":"positional","value":"mcp"}]`，sysknife 先例同构）。规格 Purpose 里的 `liannu-mcp` 是服务名（文档/日志面用），requirements 未绑定二进制名，无需规格改动。rmcp 依赖只进 liannu-cli 的 Cargo.toml；`cargo tree` 门禁断言核心库依赖树无 tokio。

### D2 工具定义与结果

参数结构体 `#[derive(Deserialize, schemars::JsonSchema)]`——直接复用契约类型（判定/审核/血缘等已是 schemars 派生），inputSchema/outputSchema 与 contracts/ 同源。结果：`CallToolResult::structured(contract_json)` + `content` 含英文摘要与同一份 JSON 文本。错误形态按规格二分：用法错误（方言未登记等）→ `CallToolResult::error`（不回显 SQL、无堆栈）；输入超限 → 正常结果（verdict=ERROR 报告，内核既有行为）；未知工具名 → `Err(McpError)`。日志只写 stderr、默认不记 SQL（stdout 是协议通道）。

### D3 上限与限速

输入字节上限与内核一致（EngineOptions 默认 64 KiB 面）；并发限速在 service 层信号量（超限不排队、立即拒绝），两个场景的数字与 HTTP 边车对齐（同一服务函数层）。

### D4 传输

stdio：`ServiceExt::serve(stdio())` + `waiting()`。Streamable HTTP：rmcp 的 streamable-http feature，默认绑定 `127.0.0.1`、显式 `--http-addr` 才对外；`Origin` 校验（来源不符拒绝、无 Origin 头照常）、无会话状态（与 HTTP 边车同口径）。

### D5 注册表上架流程

前置：`liannu 2.1.0` 发布（crates.io，README 增**可见** `mcp-name: io.github.qiyangfan/liannu` 行——校验器探测 crates.io 渲染 README，HTML 注释被剥离无效）；`server.json` 入库（`$schema 2025-12-11`、description ≤100 字符、版本与 Cargo.toml 同步、packages 引用 cargo/liannu）；`mcp-publisher login github`（设备流，个人命名空间 `io.github.qiyangfan/*` 可用——组织命名空间才需要 PAT）→ `validate` → `publish`。版本元数据不可变：发版即新 server.json 版本。发布顺序：门禁全绿 → crates.io 2.1.0 → 注册表 publish（两条外部动作各记留痕表）。

### D6 风险与权衡

- **tokio 进 CLI 依赖树**：CLI 二进制体积与编译时间增加——接受（MCP 是核心产品面）；若未来嫌重，拆 `liannu-mcp` crate 的路径已核实（rustunnel 先例，注册表写法只差 identifier）。
- **rmcp 3.14 的 `#[tool]` 宏生成 schema 与 contracts/ 的 schema 可能有字面差异**（宏从字段注释生成 description 等）——校验用例以「结构合法」为准（规格场景措辞），不要求与 contracts/*.schema.json 逐字节相同。
- **Streamable HTTP 的会话语义**：rmcp 默认带会话管理——服务本身无状态（不持业务清单、不缓存），会话仅协议层；与 http-sidecar「无状态」要求不冲突（该要求管的是业务状态）。
