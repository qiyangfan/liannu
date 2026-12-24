# Design

## Context

四个模型（032–035）各交付了核心函数、CLI 子命令与冻结语料；服务面接线形状四模型完全一致。两个入口各有成熟模式：MCP 用 rmcp `#[tool]` 宏 + 参数结构体派生 JsonSchema（现 13 个工具）；HTTP 边车用 axum 按路由注册（现 5 个 POST + 2 个 GET）。既有 spec 与实现存在两处枚举漂移，见 D3/D4。

## Goals / Non-Goals

**Goals:**

- MCP 四工具 + HTTP 四端点，全部复用 032–035 契约 schema，零平行定义。
- stdio/HTTP 集成测试覆盖四工具/四端点与 CLI 的逐字节一致。
- 修正 mcp-server spec 的工具枚举漂移。

**Non-Goals:**

- 不做模型规则清单/策略类工具（list_rules 等仍 SQL 面）；不做流式/批处理端点；不动 C/JVM/Go/LSP（proposal 已述理由）。

## Decisions

### D1 每模型一个工具/端点，不按负载猜模型

沿用 020 design 决策 7：工具/端点即模型身份（check_mongo/check_es/check_redis/check_milvus；/v1/mongo /v1/es /v1/redis /v1/milvus），各自只调用该模型的唯一核心函数；来源声明（product/declared_version）是显式参数。跨模型负载（如给 check_mongo 喂 Redis 数组）按该模型契约的 ERROR 报告返回（isError 假 / HTTP 200），不猜模型、不是工具错误。

### D2 schema 复用与限额

工具 inputSchema/outputSchema 直接引用 032–035 生成的契约（模型输入 schema + model-envelope/1 schema），生成管线零新类型；输入上限沿用 MCP 64 KiB 与 HTTP 413 语义——四个模型的请求文档都是小 JSON，无例外理由。限速/并发语义原样继承。

### D3 修正 mcp-server spec 枚举漂移

现行 spec「12 个工具」清单缺 workload_analyze（019 已实现但未同步 spec）。本变更的 MODIFIED 需求以实现现状 + 本变更新增为准（17 个），一次性对齐；不另开 spec 修复变更（同一需求正要被本变更改写，顺带修正避免两次评审同一文本）。

### D4 http-sidecar 的 spec/实现漂移只记录不修

实现现有 5 个 POST（check/analyze/interpret/explain/workload）+ health/ready，spec 写「八个 POST」（guard/lint/format/lineage 无路由）。这是 019 前后遗留的漂移，与四模型端点无关——本变更只 ADDED 模型端点需求，不改写八个 POST 的既有需求文本，漂移本身记入变更验收记录并上报 owner 裁决（可能方向：实现补齐四端点，或 spec 收窄枚举，属独立裁决）。

### D5 测试

`mcp_stdio.rs`：handshake 工具数断言改 17 + 四工具各取一条语料向量做 byte-parity（与 CLI 同源）；`mcp_http.rs` 四工具冒烟；liannu-server 内联集成测试增四端点（与 CLI 逐字节一致、BLOCKED 200、跨模型 ERROR 200、非法 JSON 400）。语料向量直接复用 032–035 的 corpus/mongo|es|redis|milvus cases（同源不复制）。

## Risks / Trade-offs

- [四工具 schema 引用同一份契约，模型契约改动牵连服务面] → 单一来源正是目的：schema 由类型生成，改动经 contracts_sync 守卫自动暴露。
- [限速与输入上限对模型请求不合适] → 先沿用（64 KiB 远大于任何合理模型请求）；不合适属后续裁决，不在本变更猜。

## Migration Plan

1. MCP 四工具 + 测试 → HTTP 四端点 + 测试 → 门禁 → validate。
2. 回退：移除工具/端点注册即回到 032–035 状态，核心零触碰。

## Open Questions

（无。）
