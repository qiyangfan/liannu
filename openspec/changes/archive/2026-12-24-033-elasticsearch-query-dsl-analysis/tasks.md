# Tasks

## 1. 模块与规则（测试先行）

- [x] 1.1 先写失败测试：封闭字段面（未知顶层字段/未知查询类型/未知聚合类型拒绝）、九个拦截码各一拦截一放行、三态映射、hedging 措辞断言（不得出现 is slow / will be expensive）、目标清单不判越权；验证：新增测试按预期失败。
- [x] 1.2 落地 `src/es/`（字段面枚举校验、九规则、`EsFinding`、三态判定）与门面入口；验证：`cargo test --locked -p liannu` 全绿，1.1 转绿。
- [x] 1.3 外壳承载接线（model=elasticsearch、证据类别=静态请求）；验证：外壳字段断言通过，031 外壳门禁不受影响。

## 2. 契约与语料

- [x] 2.1 `EsInput`/模型负载登记 `gen_contracts.rs` + `contracts_sync.rs` 断言；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 2.2 `corpus/es/` 冻结（research 八条种子 + 九码成对 + 未知字段/未知类型 ERROR + targets 样例）+ `gen_es_corpus.rs` + `tests/es_replay.rs`；验证：`cargo test --locked -p liannu --test es_replay` 通过。
- [x] 2.3 WASM 与依赖门禁；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过（无新增依赖）。

## 3. CLI 接线

- [x] 3.1 `liannu es` 子命令（文件/stdin、规范 JSON 输出、退出码 0/1/2）；验证：与核心库函数输出逐字节一致的集成断言，`--help` 文本齐全。
- [x] 3.2 AGENTS.md 门禁清单增 `es_replay` 行；blueprint 第 15 节 Elasticsearch 状态更新；验证：文档与 `openspec list` 一致。

## 4. 记账与验收

- [x] 4.1 ADR-0087 篇末增补 ES 契约落地裁决（含封闭字段面与 hedging 纪律）；验证：ADR 索引可定位，无新建 ADR 文件。
- [x] 4.2 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/wasm32；验证：AGENTS.md 门禁逐条记录。
- [x] 4.3 `openspec validate --strict`；验证：delta 能力名 `elasticsearch-analysis` 与 proposal 一致，无错误无警告。
