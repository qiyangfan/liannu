# Design

## Context

三个目标能力的主规格（`node-binding` / `wasm-binding` / `web-playground`）与骨架决策
（ADR-0047 / ADR-0048）在 008 定稿，动机见 proposal.md Why。 shaping 实现的仓库现状：
契约链只有 schemars→JSON Schema 一环（`gen_contracts` + `contracts_sync` 守卫），
Schema→类型声明生成器为零；事实向量集是 `corpus/expected.jsonl`（1979 条），已有
Rust / CLI / Python 三入口回放；CI 单平台无矩阵、无任何 node 作业；`crates/liannu-c`
是垫层 crate 的纪律范本（unsafe 注释、错误码表、catch_unwind）。工具链核验见 research.md：
008 钉版全部仍然最新，仅 vite 追钉 8.4.3。

## Goals / Non-Goals

**Goals:**

- 回放入口从 3 个扩到 5 个：Node 与 WASM 对同一份 corpus/ 逐字节一致。
- 一个浏览器里能玩的纯静态演练场：SQL 不出浏览器，可分享只读链接。
- 契约生成器第一环（Schema→TypeScript）落地，TS 严格模式零告警，生成物入库防手改。
- `@liannu/core` 分平台包的分发工程跑通三平台构建矩阵。

**Non-Goals:**

- proposal.md Non-goals 全部条目（Electron 矩阵、WASI 组件、体积预算门禁、其余语言生成器、
  Python 补面、JVM/Go、对外发布动作），此处不复述。

## Decisions

### D1 crate 与 npm 布局

- `crates/liannu-node`（napi-rs，crate-type `cdylib`，产物 index.node）与
  `crates/liannu-wasm`（wasm-bindgen）两个绑定 crate，只 import `liannu` 门面类型——
  绑定 crate 内出现 `sqlparser` 即违反架构门禁（`tests/architecture.rs` 延续覆盖新 crate）。
- JS 面布局按 @napi-rs/cli 3.12.0 官方脚手架：`crates/liannu-node/package.json`
  （`@liannu/core` + `napi` 配置字段），平台包目录由 `napi create-npm-dirs` 生成、
  `napi prepublish` 组装成 `@liannu/core-<platform>` 可选依赖（esbuild / Biome 模式，
  安装时只取当前平台，见 008 design D4）。仓库根 `package.json` 只做 workspaces 聚合
  （`packages/*`、`playground`）与 devDeps 钉版，不放业务代码。
- 演练场独立于包发布：`playground/`（vite 8.4.3 应用），经 workspace 协议引用
  `@liannu/wasm` 与 `@liannu/core`。
- 两个绑定 crate `rust-version = "1.98.1"`，`#![forbid(unsafe_code)]`（napi/wasm-bindgen
  宏内部实现不在此列），无 unsafe 需求——不踩 C ABI 那条红线。

### D2 JS 调用面：类型化方法 + 规范 JSON 文本透传

- 方法签名类型化：参数与结果是契约生成的 TS 类型对应的 JS 对象（经 serde 进出）；
  每个结果对象带 `toCanonicalJson(): string`，返回内核规范序列化文本。逐字节一致性断言
  只针对这份文本（与 008 design D1 的解析口径一致：解析成对象后与期望相等即可，不要求
  重新序列化逐字节相同）。规范序列化只有内核一份实现，入口透传。
- 操作集：七操作（check / analyze / guard / catalog / rules / policy / explain）之外补
  `format`（005 formatter 能力的入口暴露）。理由：web-playground 规格的第二面板
  （格式化差异）需要它；Node 与 wasm 两面包同步补齐，维持「接口面相同」的规格要求。
- 异步不引入异步运行时：异步方法用 napi-rs 的 `Task`/`AsyncTask`（`compute` 在 libuv 线程
  执行，docs.rs 原文 "Compute logic in libuv thread"）把同步调用放进线程池、返回 Promise。
  理由：红线「异步运行时只出现在常驻服务 crate」；napi 3.17.0 的 tokio 为 optional 依赖、
  默认特性不激活，`Task`/`AsyncTask` 是零运行时依赖的官方路径（验证记录见 research.md 第 4 节）。
  同步与异步两种方法结果相同（规格场景）。
- 错误映射：错误码枚举→`LiannuError`（带 `code`）用穷尽 match，通配分支拒绝——内核新增
  错误码而绑定层未映射时编译失败（「漏了就放行」交给编译器）；映射表与 C ABI 七错误码
  一致（ADR-0045），测试先写错误场景再实现。

### D3 契约 `.d.ts` 生成器（ADR-0044 口径）

- 前置：`gen_contracts` 扩面到全部 JS 面类型的 JSON Schema（七操作 + format 的结果与参数
  类型），`contracts_sync` 逐字节守卫延续——先补契约，再生成声明。
- 生成器实现为 `crates/liannu/examples/gen_ts_types.rs`（沿用 `gen_contracts` 的 example
  模式；读写 contracts/ 是 example 的权限，核心库仍零 IO）：读 `contracts/*.schema.json`
  的 schemars 子集（object / string / integer / boolean / array / enum / `$ref` / required），
  输出 TypeScript interface 与字面量联合类型；禁用子集之外的 Schema 构造（未标记枚举、
  oneOf/anyOf）遇到即拒绝——生成器 fail-closed，不吃不下就报错，不静默降级。
- 产物 `packages/core/index.d.ts` 与 `packages/wasm/index.d.ts` 同源共用一份生成结果；
  CI 加 `ts_types_sync` 守卫测试（重生成逐字节比对，同 `contracts_sync` 模式）；
  `tsc --noEmit --strict` 零告警是门禁。
- napi cli 自带的 d.ts 生成只作开发期参考，不入库——入库的声明必须来自契约。

### D4 WASM 绑定与四运行时

- `--target web` 单产物：glue 为纯 ESM，`init()` 显式接收 wasm 字节，浏览器原生加载、
  Node ≥22 / Deno / Bun 以各自方式读文件后传入。备选 bundler+nodejs 双 target 各出一份
  glue——两份胶水两份测试面且绑死打包器，弃。
- 初始化后的调用面与 `@liannu/core` 同名同签名（wasm 内存内计算，方法同步）；演练场经
  本地门面模块（一行 re-export）在两包间互换，「互换不改代码」落在调用代码不动。
- 导入表白名单机器校验：CI 用 `wasmparser` 断言导入段只有 wasm-bindgen 胶水（异常、字符串、
  内存），出现时钟/随机/文件/网络/环境导入即失败（wasm-binding 规格的可测验收）。
- 四运行时回放同一份 corpus/：node / deno / bun 直接跑；浏览器经 playwright-core（钉版）
  驱动 headless Chromium 对 preview 构建全量回放（纯计算可承受；实测数据进任务登记，
  超作业预算再按实测降级为固定种子抽样并留记录）。

### D5 演练场

- vite 8.4.3 + 原生 TS，无 UI 框架；编辑器 CodeMirror 6（可打包、无 CDN 依赖）。
- 四面板数据源：判定（check Report）、格式化差异（format 前后 diff）、解释（explain）、
  血缘（lineage 结果自绘 SVG，不引图库）。
- 示例集同源：构建期脚本从 corpus/cases 抽取代表样例生成 `examples.ts`（含来源 id 注释），
  守卫测试断言示例 id ⊆ corpus id 集合——演示与测试不说两套话（ADR-0048）。
- 分享链接：状态编码进 URL fragment（`#s=<base64url>`），压缩用原生
  `CompressionStream('deflate-raw')`——零依赖且 fragment 不发服务器；还原走
  `DecompressionStream`，不支持的浏览器给出明确英文错误。
- CSP 只约束生产构建：`connect-src 'none'`、`script-src 'self'`、无第三方资源，
  校验方式为 dist 产物静态分析（外链 URL 即失败）+ preview 冒烟；开发模式 HMR 需要
  websocket，不套这条 CSP——校验对象是发布产物，不是开发环境。

### D6 CI 扩面（ADR-0070 基线延续）

- `ci.yml` 新增：`js-gates`（tsc 严格、JS 测试、ts_types_sync）；`napi-build` 矩阵
  （ubuntu / macos / windows 三平台构建 + 产物 artifact，动作全量钉 SHA）；`wasm`（构建、
  导入表白名单、四运行时回放，deno/bun/playwright 钉版安装）；`playground`（构建 + CSP
  校验）。既有 gates / coverage / min-rust / supply-chain 不动。
- 一致性门禁增补进 AGENTS.md：Node 与 WASM 回放命令与既有三条门禁并列。
- Rust 侧新依赖（napi、wasm-bindgen、wasmparser）进 workspace `Cargo.lock`，machete /
  deny 照常扫描新 crate。

## Risks / Trade-offs

- [三平台 CI 首次点亮成本（.node 产物各 OS 的加载差异）] → 本机先验 macOS arm64（已有
  abi3 wheel 先例），CI 矩阵逐台开启，失败平台单独诊断不阻塞其余。
- [浏览器全量 1979 条回放耗时不可预判] → 任务里先实测登记；超出作业预算才降级为固定
  种子抽样，降级本身带实测数据，不留拍脑袋的抽样率。
- [wasm 体积失控拖慢演练场首屏] → 预算门禁是 Non-goal，但 wasm-pack 自带 wasm-opt +
  release profile 先压；体积数字随任务登记，作为将来 010 基线的输入。
- [napi 3 与 wasm-bindgen 的宏生成代码触发 clippy 新 lint] → 绑定 crate 若需 lint 豁免，
  逐条写理由入 crate 内注释，不放 workspace 级全局豁免。
- [corpus 回放逻辑在 JS 侧重写造成三份漂移] → Node/WASM 回放测试复刻
  `python/tests/test_replay.py` 的同构逻辑（同一读法、同一断言），差异只允许在语言语法层。

## Migration Plan

纯新增面，无存量迁移；回退 = change 不合入。发布顺序：包与 CI 就绪后，npm publish 按
`docs/release-auth-log.md` 惯例单独请批 owner（011 清单第 9 步），文档站渠道（第 7 步）
承载演练场上线，两者都在本 change 交付物之后、不阻塞合入。

## Open Questions

无阻塞项。浏览器回放耗时与 wasm 体积两项按任务内的实测数据落地，不影响规格、路径与任务拆分。
