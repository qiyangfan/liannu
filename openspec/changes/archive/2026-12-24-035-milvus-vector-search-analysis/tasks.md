# Tasks

## 1. 模块与规则（测试先行）

- [x] 1.1 先写失败测试：端点分派与封闭字段面（未知端点/未知字段拒绝、metric 双收注记、partition 单复数归面）、十个拦截码各一拦截一放行、filter 词法（占位/内嵌字面量/主键等值三判定）、三态映射、无质量断言边界；验证：新增测试按预期失败。
- [x] 1.2 落地 `src/milvus/`（端点分派、字段面校验、表达式词法、十规则、`MilvusFinding`、三态判定）与门面入口；验证：`cargo test --locked -p liannu` 全绿，1.1 转绿。
- [x] 1.3 外壳承载接线（model=milvus、证据类别=静态请求）；验证：外壳字段断言通过，031 外壳门禁不受影响。

## 2. 契约与语料

- [x] 2.1 `MilvusInput`/模型负载登记 `gen_contracts.rs` + `contracts_sync.rs` 断言；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 2.2 `corpus/milvus/` 冻结（C1–C8 种子甄别 + 各码成对 + 控制面族 + 默认库事实 + ERROR 样例）+ `gen_milvus_corpus.rs` + `tests/milvus_replay.rs`；验证：`cargo test --locked -p liannu --test milvus_replay` 通过。
- [x] 2.3 WASM 与依赖门禁；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过（无新增依赖）。

## 3. CLI 接线

- [x] 3.1 `liannu milvus` 子命令（文件/stdin、规范 JSON 输出、退出码 0/1/2）；验证：与核心库函数输出逐字节一致的集成断言，`--help` 文本齐全。
- [x] 3.2 AGENTS.md 门禁清单增 `milvus_replay` 行；blueprint 第 15 节路线表 P2 行向量状态改写（Milvus 已选定首契约，其余三家候选；15.1 是 2026-12-16 盘点快照不动）；验证：文档与 `openspec list` 一致。

## 4. 记账与验收

- [x] 4.1 ADR-0087 篇末增补 Milvus 契约落地 + 向量首产品选定裁决；验证：ADR 索引可定位，无新建 ADR 文件。
- [x] 4.2 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/wasm32；验证：AGENTS.md 门禁逐条记录。
- [x] 4.3 `openspec validate --strict`；验证：delta 能力名 `milvus-analysis` 与 proposal 一致，无错误无警告。
