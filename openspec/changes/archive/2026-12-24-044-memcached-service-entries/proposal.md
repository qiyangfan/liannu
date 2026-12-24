# Proposal

## Why

043 已交付 Memcached 模型契约与 CLI 子命令，AI 代理（MCP）与网关/平台（HTTP）两个常驻服务面还没有 memcached 工具——这是 AI 应用消费方最自然的接入面。单模型的接线形状与 036 完全一致（一个工具、一个端点、同一外壳契约、同一逐字节一致要求），独立成变更保持「每模型一个批次」可评可回退。

## What Changes

- `mcp-server`（MODIFIED）：工具清单 17 → 18，新增 `check_memcached`；只做静态检查、不执行任何请求；拒绝是正常工具结果、用法错误才是工具错误的既有语义照用；工具 inputSchema/outputSchema 与 043 契约一致。
- `http-sidecar`（MODIFIED）：新增 POST `/v1/memcached` 端点，与 `liannu memcached` 子命令的规范 JSON 逐字节一致；错误状态码语义（400/404/413/429/500）与「检查完成即 200」照用。
- 一致性验证扩展：`mcp_stdio` 与 http 集成测试覆盖新工具/端点，与 CLI 语料同源回放。

## Non-goals

- 不动 LSP（015 口径：非 SQL 请求没有编辑器诊断场景）。
- 不动 C/JVM/Go 绑定（036 既有裁决照用：非 SQL 模型直接暴露到 C ABI 属新 ABI 裁决，本变更不携带）。
- 不新增清单/策略类工具；不做流式、批处理或异步端点。
- 不定发布版本号。

## Capabilities

### New Capabilities

（无——本变更只接线，不改行为契约；新行为全部来自 043 已定义的模型契约。）

### Modified Capabilities

- `mcp-server`: 工具清单 17 → 18，新增 memcached 检查工具。
- `http-sidecar`: 新增 memcached POST 端点及逐字节一致要求。

## Impact

- `crates/liannu-cli`（mcp 子命令实现）、`crates/liannu-server`（http 边车）：新增一工具/一端点。
- `contracts/`：inputSchema/outputSchema 复用 043 已生成契约，不新增平行 schema。
- 测试：`mcp_gates`、`mcp_stdio`、http 集成测试扩展。
- 依赖：042、043 先行；与 045 无相互依赖（服务面与绑定面独立接线）。
