# Tasks

## 1. MCP 接线

- [x] 1.1 `check_memcached` 工具（inputSchema/outputSchema 复用 043 契约、外壳承载、拒绝是正常结果的语义）；验证：`mcp_stdio` 工具清单断言 18，`mcp_stdio` 与 `mcp_http` 的新工具用例和 CLI 输出逐字节一致。

## 2. HTTP 接线

- [x] 2.1 `POST /v1/memcached` 端点（与 `liannu memcached` 逐字节一致、400/200 语义照用、OpenAPI 文档同步）；验证：http 集成测试新端点用例全绿，`/v1/openapi.json` 路由比对含新路径。

## 3. 记账与验收

- [x] 3.1 `openspec validate --strict`；验证：delta 能力名 `mcp-server`、`http-sidecar` 与 proposal 一致，无错误无警告。
