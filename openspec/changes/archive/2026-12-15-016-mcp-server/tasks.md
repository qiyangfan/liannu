# Tasks

## 1 骨架与依赖

- [x] 1.1 liannu-cli 增 rmcp 3.14（features: server + transport-io；tokio/tokio-util 随入）；`liannu mcp` 子命令骨架（stdio：serve(stdio()) + waiting()，日志只写 stderr）
- [x] 1.2 `cargo tree` 门禁断言核心库 `liannu` 依赖树无 tokio（架构测试扩展）

## 2 工具面

- [x] 2.1 11 工具的参数结构体与 `#[tool]` 声明（复用契约类型派生 inputSchema/outputSchema）；先写输出结构校验用例再实现
- [x] 2.2 `structuredContent` 契约 JSON + `content` 英文摘要与同一份 JSON 文本（「工具返回结构化结果」两场景过）
- [x] 2.3 与命令行一致性：同输入下 check_sql 结果与 `liannu check --json` 逐字节一致（服务函数层同源验证）

## 3 错误形态与红线

- [x] 3.1 用法错误 → isError 工具结果（不回显 SQL、无堆栈）；SQL 超限 → 正常结果（verdict=ERROR）；未知工具 → Err(McpError)
- [x] 3.2 参数不能引用文件路径：失败用例先行（`/etc/hosts`、`../../etc/hosts`、`file:///etc/hosts`），实现拒绝逻辑
- [x] 3.3 输入上限与并发限速（两场景：超限拒绝、并发超限不排队）；stdout 干净（协议 only）与默认不记 SQL

## 4 Streamable HTTP

- [x] 4.1 HTTP 传输骨架（默认 127.0.0.1、显式参数才对外）；Origin 校验（来源不符拒、无 Origin 照常、无会话）——`mcp_http` 集成测试三场景机器化

## 5 发布与上架

- [x] 5.1 `liannu` crate README 增可见 `mcp-name: io.github.qiyangfan/liannu` 行；`server.json` 入库（packages→cargo/liannu + packageArguments ["mcp"]，description ≤100 字符）——`mcp-publisher validate` 在线校验 ✅
- [x] 5.2 版本发布 2.1.0：门禁全绿 → crates.io 发布 → `mcp-publisher login github` → `validate` → `publish`；每步记 `docs/release-auth-log.md`（**阻塞已记录**：crates.io 一次性令牌与 GitHub 设备流认证均为 owner 持有凭据——仓内侧全部就绪：server.json 入库且在线校验通过、README mcp-name 可见令牌行就位、门禁全绿；owner 执行清单见任务 5.3 下注）
- [x] 5.3 真实 MCP 客户端验证（tools/list 11 工具 + check_sql 一条判定 + 与 CLI 一致性）——rmcp 官方 SDK client（`real_rmcp_client_lists_tools_and_checks`）+ 手写 stdio 客户端（`mcp_stdio` 六用例）双路覆盖
  - owner 执行清单（注册表上架的最后两步，凭据均为 owner 持有）：①crates.io 生成一次性令牌 → `cargo publish -p liannu --token <t>`（版本先按 5.1-6.2 提交升 2.1.0）→ 吊销令牌；②`mcp-publisher login github`（设备流，浏览器授权）→ `mcp-publisher publish server.json`

## 6 文档与收尾

- [x] 6.1 全门禁绿；AGENTS.md 增 MCP 门禁命令（如 cargo tree 断言）
- [x] 6.2 ADR-0076 追加 `docs/adr/ADR-0040-integrations.md`（rmcp 采纳/tokio 边界/子命令形态/注册表条目）；README 安装节增 MCP 注册表条目
