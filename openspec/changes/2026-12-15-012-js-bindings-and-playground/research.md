# Research

## 1. 工具链版本核验（2026-12-15，registry 实时查询）

008 归档时钉的版本逐一经 npm registry 与 crates.io API 核验：

| 工具 | 008 钉版 | 当前最新（2026-12-15 查询） | 结论 |
| --- | --- | --- | --- |
| @napi-rs/cli | 3.12.0 | 3.12.0 | 精确最新，继承 |
| wasm-bindgen | 0.2.130 | 0.2.130 | 精确最新，继承 |
| wasm-pack | 0.15.1 | 0.15.1 | 精确最新，继承 |
| cargo-component | 0.21.1 | 0.21.1 | 精确最新（WASI 为 Non-goal，仅备查） |
| vite | 8.4.2 | 8.4.3 | 落后一个 patch，本 change 改钉 8.4.3 |

结论：008 的选型调研无过期项，本 change 不重新选型，只做 vite 的 patch 追钉。

## 2. 仓库现状盘点（2026-12-15，只读）

- **契约链现状**：schemars→JSON Schema 一环已落地（`crates/liannu/examples/gen_contracts.rs`
  产出 `contracts/report.schema.json` 与 `contracts/policy.schema.json`，生成物入库；
  `crates/liannu/tests/contracts_sync.rs` 重新生成逐字节比对防手改）。Schema→类型声明生成器
  全仓零实现（grep `.d.ts|.pyi|typescript|cbindgen` 于 crates/、python/ 零命中）。
  七操作结果类型的 JSON Schema 未齐备——`.d.ts` 生成器开工前先扩 `gen_contracts` 覆盖面。
- **一致性向量现状**：`conformance/vectors.jsonl` 不存在（conformance-vectors 规格的目标形态）；
  事实向量集是 `corpus/expected.jsonl`（1979 条，`{"id": ..., "expected": "<规范序列化报告 JSON>"}`），
  现有 Rust 库（`crates/liannu/tests/corpus_replay.rs`）、CLI（`crates/liannu-cli/tests/cli.rs`）、
  Python（`python/tests/test_replay.py`）三入口回放。Node/WASM 回放接同一份 corpus/。
- **Python 入口模板**：`crates/liannu-python/src/lib.rs` 暴露 `PyEngine`（new/check/guard）+
  模块级 `dialects()/default_policy_doc()/self_check()/cli_main()`；三类异常 `create_exception!`；
  pyproject 走 maturin、abi3-py39、module `liannu._liannu`。napi 侧的类与方法布局照此对齐
  （七操作为 Node 面的规格要求，Python 只有两个操作是 008 持续项，见 proposal Non-goals）。
- **垫层 crate 参考**：`crates/liannu-c`（cdylib+staticlib，29 处 unsafe 全带 SAFETY 注释，
  模块头集中列五条不变量，catch_unwind 兜 panic）。liannu-node / liannu-wasm 不含 unsafe，
  遵守核心库 `#![forbid(unsafe_code)]` 的 crate 级纪律（napi/wasm-bindgen 自身宏内部除外）。
- **CI 现状**：`ci.yml` 三作业（gates / coverage / min-rust）全部 ubuntu-latest 单平台无矩阵；
  唯一 wasm 相关作业是 `cargo check -p liannu --target wasm32-unknown-unknown`（零 IO 证明）。
  无任何 node/napi 作业。分平台包需要新增三平台构建矩阵——公开仓 runner 免费，动作钉 SHA
  按工程基线（ADR-0070）。
- **规格就绪度**：`openspec/specs/node-binding`（6 requirement）、`wasm-binding`（7）、
  `web-playground`（6）场景全部含可测验收（接口面互换、四运行时逐字节、导入表白名单、
  CSP `connect-src 'none'`、URL fragment 分享链接、向量回放）。
- **openspec 惯例**：change 目录 `YYYY-MM-DD-NNN-能力域名`、编号全局递增（本 change 012）；
  归档前 spec deltas sync、ADR 更新，归档后维护 blueprint.md（config.yaml operations.archive）。

## 3. 已否决路线（继承 008 结论，不重开）

- `@napi-rs/wasm-runtime`（emnapi 核心 2.0 测试版、版本区间钉死）：008 design D5 已否决，
  等 emnapi 2.0 正式发布满半年再评估，结论届时写进 ADR-0048。本 change 直接用 wasm-bindgen
  独立薄绑定层。
- WASI 组件路线（cargo-component / wit-bindgen 0.64.1 未到 1.0）：Non-goal（见 proposal），
  待独立 change。

## 4. 承重断言验证（2026-12-15，design 关键前提逐条落证）

| 断言 | 证据 | 结论 |
| --- | --- | --- |
| napi crate 与 MSRV 1.98.1 兼容 | crates.io：napi 3.17.0 `rust_version = 1.88`（wasm-bindgen 0.2.130 = 1.81） | ✅ 两者均低于 1.98.1 |
| 异步可不引入异步运行时 | crates.io 依赖表：napi 3.17.0 的 tokio 为 **optional**（仅 `tokio_rt`/`async-runtime` 特性激活）；docs.rs：`Task` trait `compute` 文档原文 "Compute logic in libuv thread"，`bindgen_prelude::AsyncTask<T: Task>` 走 libuv 线程池 | ✅ 用 `Task`/`AsyncTask` + 默认特性即零异步运行时；红线守住 |
| `--target web` 四运行时可加载 | wasm-bindgen 官方 Deployment 指南 + 实例包（@blazediff/core-wasm）同款模式：glue 默认导出 `init(input)` 收 URL/字节，浏览器/Node/Deno/Bun 通用 | ✅ 单产物成立，D4 无需双 target |
| ESM/CJS 双入口 | napi.rs 官方 Integrations 文档（CommonJS、ESM、bundler、Electron、serverless 各有加载路径）+ v3 配置可出双入口，`package.json` exports map（require/import 条件） | ✅ 机制成立，具体字段在任务 4.5 落地 |

**勘误登记**：design D2 初稿写了「TaskBuilder」——napi 3.17.0 的 crate 根与文档均无此类型，
正确的运行时无关异步路径是 `bindgen_prelude` 的 `Task`/`AsyncTask`；design 与 tasks 已就地更正。
另注：napi 3.17.0 有三个非可选依赖（bitflags、ctor、futures、libc 等）随库进入绑定 crate，
`futures` 是执行器无关的 trait 库、不是异步运行时，不触红线。
