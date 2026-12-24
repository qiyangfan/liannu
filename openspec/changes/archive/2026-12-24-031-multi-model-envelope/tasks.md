# Tasks

## 1. 外壳类型（测试先行）

- [x] 1.1 先写失败测试：来源身份登记接受/未登记模型拒绝、未知字段拒绝、未知证据类别拒绝、时间窗区间倒置拒绝、三态封闭取值、静态请求类别禁运运行事实字段；验证：新增测试按预期失败。
- [x] 1.2 落地 `crates/liannu/src/envelope/`（D2 字段清单，声明顺序即序列化顺序）并在 `lib.rs` 门面暴露；验证：`cargo test --locked -p liannu` 全绿，1.1 用例转绿。
- [x] 1.3 字段白名单架构测试：枚举外壳字段断言与 D2 清单一致，新增字段即红；验证：临时加字段复红、移除复绿。
- [x] 1.4 fail-closed 文案：未知字段/未知枚举错误文本英文并指明未知项；验证：断言文本内容。

## 2. 契约与语料

- [x] 2.1 外壳 JSON Schema 纳入 `contracts/` 生成管线（`gen_contracts.rs` 增登记 + `contracts_sync.rs` 增类型断言）并入库；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 2.2 冻结语料 `corpus/envelope/`：五类字段取值组合、时间窗两态、三态各一例、两类拒绝样例，接入一致性回放；期望文件只嵌 `contract_version` 不嵌引擎版本（随 workload/plans 口径）；验证：`cargo test --locked -p liannu --test envelope_replay` 通过，并跑 `ts_types_sync` 确认 JS 侧不受影响。
- [x] 2.3 WASM 与依赖门禁：外壳不新增依赖、可 wasm32 编译；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过。

## 3. 记账与验收

- [x] 3.1 ADR-0087 篇末增补：外壳白名单（D2）、负载单一挂载点、fail-closed 口径、模型枚举登记流程；验证：`docs/adr/README.md` 索引可定位，无新建 ADR 文件。
- [x] 3.2 blueprint 第 15 节实现快照更新：外壳落地、032–035 已立项未实现；验证：与 `openspec list` 状态一致。
- [x] 3.3 全门禁：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、覆盖率下限 71；验证：AGENTS.md 门禁清单逐条通过并记录。
- [x] 3.4 `openspec validate --change 031-multi-model-envelope --strict`；验证：delta 能力名 `multi-model-envelope` 与 proposal 一致，无错误无警告。
