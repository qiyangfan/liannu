# Tasks

## 1. 模块与规则（测试先行）

- [x] 1.1 先写失败测试：EJ v2 类型面（canonical/relaxed/未知 `$` 标签拒绝）、十个拦截码各一拦截一放行、运算符键放行对抗样例、三态映射、报告无计划断言；验证：新增测试按预期失败。
- [x] 1.2 落地 `src/mongo/`（校验层、`MongoRequest` 归一、阶段类别登记表、九条分析规则与未知命令拒绝兜底、`MongoFinding`、三态判定）与门面入口；验证：`cargo test --locked -p liannu` 全绿，1.1 转绿。
- [x] 1.3 外壳承载接线（model=mongodb、证据类别=静态请求）；验证：外壳字段断言通过，031 外壳门禁不受影响。

## 2. 契约与语料

- [x] 2.1 `MongoInput`/模型负载登记 `gen_contracts.rs` + `contracts_sync.rs` 断言；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 2.2 research 十条种子甄别入库 + `corpus/mongo/` 冻结（十码各一拦截一放行、对抗样例、EJ 类型面、两类 ERROR）+ `gen_mongo_corpus.rs` + `tests/mongo_replay.rs`；验证：`cargo test --locked -p liannu --test mongo_replay` 通过。
- [x] 2.3 WASM 与依赖门禁；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过（无新增依赖）。

## 3. CLI 接线

- [x] 3.1 `liannu mongo` 子命令（文件/stdin、规范 JSON 输出、退出码 0/1/2）；验证：与核心库函数输出逐字节一致的集成断言，`--help` 文本齐全。
- [x] 3.2 AGENTS.md 门禁清单增 `mongo_replay` 行；blueprint 第 15 节 MongoDB 状态更新；验证：文档与 `openspec list` 一致。

## 4. 记账与验收

- [x] 4.1 ADR-0087 篇末增补 Mongo 契约落地裁决（含运算符键零上报口径）；验证：ADR 索引可定位，无新建 ADR 文件。
- [x] 4.2 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/wasm32；验证：AGENTS.md 门禁逐条记录。
- [x] 4.3 `openspec validate --strict`；验证：delta 能力名 `mongodb-analysis` 与 proposal 一致，无错误无警告。
