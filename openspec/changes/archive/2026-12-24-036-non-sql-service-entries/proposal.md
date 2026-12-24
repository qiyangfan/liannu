# Proposal

## Why

032–035 已为四个非 SQL 模型（MongoDB、Elasticsearch、Redis、Milvus）各交付核心契约、CLI 子命令与冻结语料，但 AI 代理（MCP）与网关/平台（HTTP）两个常驻服务面还没有非 SQL 工具——这是孔明这类 AI 应用消费方最自然的接入面。四个模型的接线形状完全一致（每模型一个工具/端点、同一外壳契约、同一逐字节一致要求），集中在一个变更里写一次、评一次，避免四个模型变更各改一遍服务面契约。

## What Changes

- `mcp-server`（MODIFIED）：工具清单 13 → 17，新增 check_mongo、check_es、check_redis、check_milvus 四个工具；全部只做静态检查、不执行任何请求；拒绝是正常工具结果、用法错误才是工具错误的既有语义照用；工具 inputSchema/outputSchema 与 032–035 契约一致。
- `http-sidecar`（MODIFIED）：新增四个 POST 端点 `/v1/mongo`、`/v1/es`、`/v1/redis`、`/v1/milvus`，与对应 CLI 子命令的规范 JSON 逐字节一致；错误状态码语义（400/404/413/429/500）照用；「检查完成即 200」照用。
- 一致性验证扩展：mcp_stdio 与 http 集成测试覆盖四个新工具/端点，与 CLI 语料同源回放。

## Non-goals

- 不动 LSP：语言服务器面向 SQL 编辑面（015 口径），非 SQL 请求没有编辑器诊断场景。
- 不动 C/JVM/Go 绑定：C ABI 的接口清单是 008 既有裁决的 SQL 面；非 SQL 模型直接暴露到 C ABI 属新 ABI 裁决（跨模型 ABI 版本矩阵），而家族消费方（孔明走 Python、modou 走 check JSON 契约）与本变更的服务面已覆盖真实接入路径；需要时按 ADR 独立裁决，本变更不携带。
- 不新增清单/策略类工具：list_dialects、get_default_policy 等仍仅 SQL 面；非 SQL 模型的规则清单工具属独立裁决。
- 不做流式、批处理或异步端点：模型请求体小、判定快，既有同步语义够用，先不为假想负载扩协议。
- 不定发布版本号。

## Capabilities

### New Capabilities

（无——本变更只接线，不改行为契约；新行为全部来自 032–035 已定义的模型契约。）

### Modified Capabilities

- `mcp-server`: 工具清单 13 → 17，新增四个模型检查工具及其 schema/语义要求。
- `http-sidecar`: 新增四个模型 POST 端点及逐字节一致要求。

## Impact

- `crates/liannu-cli`（mcp 子命令实现）、`crates/liannu-server`（http 边车）：新增四工具/四端点。
- `contracts/`：四个模型工具的 inputSchema/outputSchema 复用 032–035 已生成契约，不新增平行 schema。
- 测试：`mcp_gates`、`mcp_stdio`、http 集成测试扩展。
- 依赖：031、032、033、034、035 全部先行。
