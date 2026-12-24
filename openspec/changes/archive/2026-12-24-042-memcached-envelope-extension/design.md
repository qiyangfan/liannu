# Design

## Context

031 外壳已承载四个模型（mongodb / elasticsearch / redis / milvus），`ModelKind` 是封闭枚举、JSON Schema 由 Rust 类型派生生成入库、枚举外值 fail-closed 拒绝。加第五个变体是纯类型面扩展：外壳字段、门禁、三态语义都不动。收录决策与契约影响已在 2026-12-24 重裁中由 owner 确认（blueprint 15.4）。

## Goals / Non-Goals

**Goals:**

- 枚举变体 + 序列化名落位，契约与类型桩同源再生成，守卫测试全绿。
- 保持枚举外值拒绝行为逐字节不变（既有对抗用例不动）。

**Non-Goals:**

- 不定义 Memcached 负载形态与语料（043）；不动入口（044/045）；不新增外壳字段或门禁。

## Decisions

### D1 变体与序列化名

`ModelKind` 增 `Memcached` 变体；serde 沿用 `rename_all = "snake_case"`，序列化名即 `memcached`；展示名 `Memcached`。所有对 `ModelKind` 的穷尽匹配由编译器兜底（红线 4：漏了就放行的位置交给编译器），新变体加入后全 workspace 编译即暴露漏配点。

### D2 契约与类型桩再生成

`gen_contracts.rs` 重生成外壳 JSON Schema（含 `model` 枚举新值）；`contracts_sync`、`ts_types_sync`、`java_types_sync`、`go_types_sync` 四个守卫验证类型与 schema 一致。生成物入库，不手改。

### D3 语料时点

`corpus/envelope` 的 memcached 样例随 043 落地（负载形态必须先由模型契约定义，外壳语料不留占位负载）。本变更的守卫是：枚举接受 memcached、未知值仍拒绝、schema 与 Rust 类型一致。

## Risks / Trade-offs

- [下游枚举穷尽匹配的 Rust 消费方需要适配新变体] → 封闭枚举扩变体本就是编译期可见的破坏；modou 等下游走 JSON 契约面（字符串枚举），schema 重生成即同步；发布按主版本纪律（对外契约变化已确认）。
- [外壳语料在本变更后短暂不含 memcached] → 043 依赖本变更且同一批落地，语料缺样例的时间窗不进入任何发布。

## Migration Plan

1. 变体 + 契约再生成 + 守卫测试 → `openspec validate --strict`。
2. 043/044/045 依赖本变更依次落地。
3. 回退：删除变体与再生成产物，四模型零触碰。

## Open Questions

（无。）
