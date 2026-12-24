# Tasks

## 1. 变体与契约

- [x] 1.1 `ModelKind` 增 `Memcached` 变体（序列化名 `memcached`），枚举守卫测试：接受 memcached、未知值拒绝行为不变；验证：`cargo test --locked -p liannu` envelope 相关全绿。
- [x] 1.2 `gen_contracts` 重生成外壳 schema，`contracts_sync` 断言更新，TS/Java/Go 类型桩同源再生成；验证：`contracts_sync`、`ts_types_sync`、`java_types_sync`、`go_types_sync` 全绿。

## 2. 记账与验收

- [x] 2.1 ADR-0087 篇末增补「外壳扩到第五模型」裁决（枚举扩变体的对外契约影响与确认记录）；验证：ADR 索引可定位，不新建 ADR 文件。
- [x] 2.2 `openspec validate --strict`；验证：delta 能力名 `multi-model-envelope` 与 proposal 一致，无错误无警告。
