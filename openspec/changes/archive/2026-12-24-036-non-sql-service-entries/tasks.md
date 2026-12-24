# Tasks

## 1. MCP 四工具

- [x] 1.1 `check_mongo`/`check_es`/`check_redis`/`check_milvus` 注册（rmcp `#[tool]`，inputSchema/outputSchema 引用 032–035 契约，来源声明为显式参数）；验证：`tools/list` 返回 17 个工具且各 schema 校验通过。
- [x] 1.2 `mcp_stdio.rs` 工具数断言改 17 + 四工具各取一条同源语料向量做与 CLI 的逐字节一致断言；`mcp_http.rs` 四工具冒烟；验证：`cargo test --locked -p liannu-cli --test mcp_stdio --test mcp_http` 通过。
- [x] 1.3 跨模型负载（ERROR 报告 isError 假）与非法 JSON（工具错误）语义断言；验证：新增测试通过。

## 2. HTTP 四端点

- [x] 2.1 `/v1/mongo`、`/v1/es`、`/v1/redis`、`/v1/milvus` 路由注册（axum，调用各模型唯一核心函数）；验证：四端点与对应 CLI 子命令逐字节一致的集成测试。
- [x] 2.2 BLOCKED 仍 200、跨模型负载 ERROR 200、非法 JSON 400、请求体超限 413 断言；验证：liannu-server 集成测试通过。

## 3. 验收

- [x] 3.1 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/mcp_gates；验证：AGENTS.md 门禁逐条记录。
- [x] 3.2 `openspec validate --strict`；验证：delta 与 proposal 的 `mcp-server`、`http-sidecar` 能力名一致，无错误无警告。
- [x] 3.3 记录 http-sidecar「八个 POST」spec 与实现（5 POST）的既有漂移，上报 owner 裁决（不在本变更修）；验证：验收记录含该发现。
