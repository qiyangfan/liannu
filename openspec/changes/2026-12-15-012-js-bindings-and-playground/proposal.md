# Proposal

## Why

本仓的定位是求职与秀肌肉的作品项目（`openspec/project.md` 背景节口径）：范围判据是「该不该有、
能不能秀出水平、能不能学到东西」。011 发布清单走完五步后，仓库对外宣称「一个内核、多个入口、
逐字节一致」（ADR-0044），但语言入口只有 Python 一个落地，第三个人类可感知的入口不存在；
作品集缺一个「浏览器里打开就能玩」的展示物。008 归档时 Node/WASM 的骨架决策（ADR-0047/0048）、
主规格（node-binding / wasm-binding / web-playground）与钉版工具链全部就绪，实现层是纯增量：
开工前置成本为零，本 change 把「契约一份、十入口」从规格主张变成可演示的事实。

## What Changes

- 新增 `crates/liannu-node`（napi-rs 绑定 crate）：七个操作（check / analyze / guard / catalog /
  rules / policy / explain）的同步与异步方法，包名 `@liannu/core`，原生部分按平台拆可选依赖
  包（esbuild / Biome 同款模式，见 008 design D4）。错误为带 `code` 的 `LiannuError`，与 C ABI
  错误码一一对应（ADR-0045 错误码表）。
- 新增 `@liannu/wasm`（wasm-bindgen 0.2.130 + wasm-pack 0.15.1）：接口面与 `@liannu/core` 相同
  （演练场可互换），编到 wasm32-unknown-unknown，导入表只允许绑定胶水函数；浏览器、Node、
  Deno、Bun 四运行时逐字节一致（ADR-0048，emnapi 路线维持 008 的否决结论）。
- 新增契约 `.d.ts` 生成器：从 `contracts/*.schema.json` 生成 TypeScript 声明（schemars Schema
  子集→TS），补齐七操作结果类型缺失的 JSON Schema（`gen_contracts` 扩面，`contracts_sync` 守卫
  延续）；生成物入库、CI 比对防手改（ADR-0044 契约先行口径；008 任务 1.2 的 TypeScript 一项）。
- 新增网页演练场（vite 8.4.3，纯静态站）：编辑器 + 方言/策略选择 + 四面板（判定结论与问题、
  格式化差异、解释报告、血缘图）+ 可分享只读链接（URL fragment），CSP `connect-src 'none'`，
  SQL 不出浏览器；示例集与一致性语料同源（ADR-0048）。
- Node 与 WASM 入口接入一致性回放：读同一份 `corpus/`（cases + expected.jsonl，1979 条），
  与 Rust 库、CLI、Python 三入口同源断言；「新入口与命令行输出逐字节一致」场景落地。
- CI 扩面：napi 三平台构建矩阵（ubuntu / macos / windows）、wasm 构建与四运行时测试、演练场
  构建验证、Node 回放测试；动作按工程基线钉 SHA（ADR-0070）。

## Non-goals（不做什么）

- **Electron 兼容矩阵（008 任务 4.4）**：本 change 不交付，保持 008 持续项口径。理由：它在
  展示价值排序里位于分平台包之后，需要 CI 常驻 Electron 安装与多版本矩阵，收益集中在特定
  桌面集成场景；napi 的 N-API 稳定性承诺（ADR-0047）本身已覆盖其技术前提。
- **WASI 组件与 `liannu.wit`（008 任务 5.3）**：理由：cargo-component / wit-bindgen 是独立
  工具链，接口承诺面（WIT）值得独立成篇评审；wasm32-unknown-unknown 的核心绑定先行，组件层
  在其上追加不动已交付面。
- **体积与冷启动预算门禁（008 任务 5.4）**：理由：预算基线属 assurance 域（见 010），需要
  独立的基线环境与口径；本 change 交付的产物是其测量对象，测量在包成型后才有意义。
- **`.pyi` / Java / Go 生成器（008 任务 1.2 其余三项）**：理由：本 change 只交付 Node 契约
  需要的 TypeScript 生成器；其余语言生成器随各自绑定车道交付（见 008）。
- **Python 七调用扩展（008 任务 3.1）与五类异常（3.3）**：理由：一个 change 一个能力域，
  Python 补面不属于 JS 切片；引用写成「见 008」。
- **JVM / Go 绑定车道（008 任务 6 / 7 组）**：理由：作品集价值排序判其暂不投入（无可玩产物、
  受众窄、各需一整套工具链环境）；本 change 不引用、不预留其任务。
- **演练场对外上线与 npm publish**：对外发布动作，需 owner 授权后按 `docs/release-auth-log.md`
  留痕执行；本 change 交付可构建、CI 可验的产物，发布动作走 011 发布清单（第 7 步渠道决策、
  第 9 步 npm 上架）。

## Capabilities

### New Capabilities

无。三个目标能力的主规格已在 008 归档时定稿并同步（`node-binding`、`wasm-binding`、
`web-playground`），本 change 是对既有 requirement 的实现交付。

### Modified Capabilities

无。本 change 不新增、不变更任何 requirement（`.openspec.yaml` 设 `skip_specs: true`）：
系统行为向既有规格收敛，规格文件零改动。未随本 change 交付的三个 requirement（Electron
兼容矩阵、WASI 组件接口、体积与冷启动预算）维持 008 归档时的持续项口径，不构成规格变更。

## Impact

- 新增代码：`crates/liannu-node`（napi 绑定）、`crates/liannu-wasm`（wasm-bindgen 绑定）、
  `.d.ts` 生成器（随 `gen_contracts` 扩面）、`playground/`（vite 应用，命名以 design 为准）。
- 新增文件面：npm 工作区布局（根 `package.json` 或绑定 crate 内，见 design）、平台包清单、
  TypeScript 声明生成物入库。
- CI：`ci.yml` 新增 napi 矩阵、wasm 四运行时与 playground 构建作业；公开仓 runner 用量上升。
- 门禁：一致性回放入口从 3 个扩到 5 个（+Node、+WASM）；`AGENTS.md` 门禁命令随之增补。
- 依赖：新增 napi（@napi-rs/cli 3.12.0）、wasm-bindgen 0.2.130 / wasm-pack 0.15.1、
  vite 8.4.3（全部经 2026-12-15 注册表核验为当前最新或等效钉版，见 research.md）。
- 发布：011 清单第 9 步（npm）解除阻塞；`@liannu/core` / 平台包 / `@liannu/wasm` 为发布对象，
  publish 动作按授权留痕惯例单独请批。
