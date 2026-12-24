# Design

## Context

036 已为四个非 SQL 模型接好 MCP 与 HTTP 服务面，形状固定：每模型一个工具/端点、同一 `model-envelope/1` 外壳、与同名 CLI 子命令逐字节一致。Memcached 是同形状的第五个接线，无新协议语义。

## Goals / Non-Goals

**Goals:**

- `check_memcached` 工具与 `/v1/memcached` 端点落位，与 `liannu memcached` 输出逐字节一致。
- `mcp_gates`、`mcp_stdio`、http 集成测试覆盖。

**Non-Goals:**

- 不动工具数量之外的一切 MCP/HTTP 语义（限速、错误码、绑定、日志红线照用）。

## Decisions

### D1 工具与端点形状

照 036：`check_memcached` 只接受 Memcached 命令数组请求文档与显式来源声明，不依据负载内容猜测模型；`structuredContent` 为外壳 JSON。HTTP 端点 `/v1/memcached` 检查完成即 200，BLOCKED/ERROR 仍是 200，非法请求体 400。

### D2 一致性同源

工具/端点测试样例与 `corpus/memcached` 语料同源（同一冻结样例集回放到三个入口），跨模型负载仍走 ERROR 报告语义（不伪装为工具错误）。

## Risks / Trade-offs

（无——纯接线，语义全部照用既有裁决。）

## Migration Plan

1. 工具 + 端点 + 集成测试 → `openspec validate --strict`。
2. 回退：移除一工具一端点，036 既有四工具四端点零触碰。

## Open Questions

（无。）
