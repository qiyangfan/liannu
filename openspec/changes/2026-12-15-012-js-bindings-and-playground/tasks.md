# Tasks

任务按展示价值排序：wasm 绑定与演练场先行（可玩 demo 最先成型），契约生成器在 napi 之前
（napi 的声明文件依赖它），分平台包与 CI 收尾。

## 1. WASM 绑定（@liannu/wasm）

- [x] 1.1 `crates/liannu-wasm` 骨架：wasm-bindgen 0.2.130 + wasm-pack 0.15.1（`--target web`），
  `Engine::new(方言)` + `check` 最小闭环（结果含 `toCanonicalJson()`），`rust-version 1.98.1`、
  `#![forbid(unsafe_code)]`；验证：`cargo check -p liannu-wasm --target wasm32-unknown-unknown`
  与本机 wasm-pack build 产物在 Node 24 下冒烟调用一次判定
- [x] 1.2 七操作 + format 全量暴露（同步方法，参数/结果经 serde 进出）；验证：对每个操作
  各写一条 Rust 侧 wasm-pack test（`wasm-pack test --node`），断言结果对象字段与内核 Report
  等类型一致
- [x] 1.3 错误映射（测试先行）：先写错误场景失败用例（非法 UTF-8、策略错误、方言未登记），
  再实现错误码→`LiannuError(code)` 穷尽 match（无通分放置行分支）；验证：`wasm-pack test
  --node` 全部错误场景命中，对照 ADR-0045 七错误码表逐项核对
- [x] 1.4 导入表白名单守卫：用 `wasmparser` 写测试断言 wasm 模块导入段仅 wasm-bindgen 胶水，
  出现时钟/随机/文件/网络/环境导入即失败；验证：`cargo test -p liannu-wasm` 守卫测试通过，
  且人为加入一个禁用导入的对抗构建能让测试变红（对抗用例随手记录）
- [x] 1.5 Node 回放：`packages/wasm` 测试读 `corpus/`（同 `python/tests/test_replay.py` 的
  读法），1979 条 `toCanonicalJson()` 与 `expected.jsonl` 逐字节断言；验证：`node --test`
  回放全绿，耗时登记
- [x] 1.6 Deno 与 Bun 回放（2026-12-15 实测）：bun 1.4.5 全绿（1979 条 72ms）、deno 2.9.9 全绿（154ms，--no-check：deno 的 tcs 啃不动 wasm-bindgen 生成的 d.ts，须知项）；版本号登记见本行与最终报告；验证：同一测试文件两运行时逐字节通过
- [x] 1.7 浏览器回放：playwright-core（钉版）驱动 headless Chromium 对 `playground` preview
  页面注入同一份向量执行；验证：本机全量回放绿，耗时实测登记（超 5 分钟按 design 降级并留实测数据）

## 2. 演练场（playground/）

- [x] 2.1 vite 8.4.3 脚手架 + workspace 引用 `@liannu/wasm`：编辑器（CodeMirror 6）+
  方言下拉 + 策略编辑区 + `check` 结果注入第一面板；验证：`npm run build` 成功，本机
  preview 手动跑通一次判定（截图记录）
- [x] 2.2 四面板补全：格式化差异（format 前后 diff）、解释（explain）、血缘（SVG 自绘，
  不引图库）；验证：对一条含 CTE 的样例 SQL，四面板内容与 CLI 同命令输出一致（人工比对登记）
- [x] 2.3 示例集同源：构建期脚本从 `corpus/cases` 抽代表样例生成 `examples.ts`（含来源 id），
  守卫测试断言示例 id ⊆ corpus id 集合；验证：守卫测试通过，且手改 `examples.ts` 塞入
  corpus 外 id 时测试变红
- [x] 2.4 可分享只读链接：状态（SQL/方言/策略）编码进 URL fragment
  （base64url + 原生 CompressionStream），加载时还原；验证：编码→还原往返测试（vitest）
  全绿，分享链接在新标签页打开复现同一结果
- [x] 2.5 CSP 校验：生产构建产物静态分析（dist 内外链 URL 即失败）+ `connect-src 'none'`
  响应头/meta 检查 + preview 冒烟；验证：校验脚本进入 CI 前本机全绿，开发模式不受影响
  （HMR 正常）

## 3. 契约 `.d.ts` 生成器

- [x] 3.1 `gen_contracts` 扩面：全部 JS 面类型（七操作 + format 的结果与参数、Engine 选项、
  方言清单）补齐 JSON Schema，`contracts_sync` 逐字节守卫延续；验证：`cargo run -p liannu
  --example gen_contracts` 重新生成后 `cargo test -p liannu --test contracts_sync` 绿，
  缺失类型清单清零
- [x] 3.2 Schema→TS 生成器 `gen_ts_types.rs`（example 模式）：schemars 子集→interface 与
  字面量联合类型，子集外构造（oneOf/anyOf/未标记枚举）拒绝并报错；验证：对全部契约文件
  生成成功，构造一个含 oneOf 的对抗 Schema 确认生成器报错不吃下
- [x] 3.3 生成物入库与共用：`packages/core/index.d.ts` 与 `packages/wasm/index.d.ts` 同源
  生成，`ts_types_sync` 守卫测试（重生成逐字节比对）；验证：`cargo test --test ts_types_sync`
  绿，手改入库声明时测试变红
- [x] 3.4 TS 严格模式门禁：`tsc --noEmit --strict` 对两包声明与其上的测试代码零告警；
  验证：命令全绿并进入 CI `js-gates` 作业定义

## 4. napi 绑定（@liannu/core）

- [x] 4.1 `crates/liannu-node` 骨架：@napi-rs/cli 3.12.0 脚手架、`@liannu/core` 包名与
  napi 配置、根 `package.json` workspaces 聚合；本机 macos arm64 构建 + Node 24 冒烟一次
  `check`；验证：冒烟通过，产物 .node 由 npm 包正确加载
- [x] 4.2 七操作 + format 全量暴露（同步方法），签名与 wasm 面同名同形；验证：JS 测试对
  每操作断言结果字段一致，且同一输入下与 `@liannu/wasm` 输出逐字节相同（互换冒烟）
- [x] 4.3 异步方法：`Task`/`AsyncTask`（libuv 线程池）版全部操作（不启用 tokio 特性，守红线），
  同步与异步结果相同；验证：JS 测试并发跑同步/异步断言相等，事件循环不被阻塞（定时器抖动断言）
- [x] 4.4 错误映射（测试先行）：先写失败用例再实现，错误码→`LiannuError(code)` 穷尽 match
  与 C ABI 表一致；验证：错误场景 JS 测试全绿，内核临时加一个未映射码确认编译失败（对抗验证随手记录）
- [x] 4.5 ESM 与 CommonJS 双入口：两模块格式各自加载成功且行为一致；验证：node --test
  分别从 `import` 与 `require` 路径跑同一组冒烟
- [x] 4.6 Node 回放：读同一份 `corpus/`，1979 条逐字节断言；验证：`node --test` 全绿，
  耗时登记，与 wasm 面共用测试逻辑（差异只在导入源）

## 5. 分平台包与 CI

- [x] 5.1 平台包组装（2026-12-15）：`napi create-npm-dirs` 产出 5 平台包（darwin-arm64/darwin-x64/linux-x64-gnu/linux-arm64-gnu/win32-x64-msvc，cpu/os 元数据齐备）；主包 optionalDependencies 补齐；本机 darwin-arm64 平台包独立 require 冒烟通过（判定 PASS）；验证：npm/darwin-arm64/liannu-core.darwin-arm64.node 实载
- [x] 5.2 CI `napi-build` 矩阵：ubuntu/macos/windows 三平台 release 构建 + artifact 上传，动作全量钉 SHA（checkout v7/rust-cache v2/setup-node v4/upload-artifact v4，SHA 经 GitHub API 实时核验）；验证：YAML 解析通过（python yaml.safe_load），真实 CI 绿灯待推送授权（待确认）
- [x] 5.3 CI `js-gates`/`browser-replay` 作业整合：契约同步、导入表守卫、node/bun/deno 回放（bun 1.2.23、deno 2.9.9 钉版）、napi 回放、tsc 严格门禁、playground 构建+CSP、浏览器回放（chromium）；AGENTS.md 门禁命令增补（Node/WASM 两条）；验证：YAML 解析通过；CI 实际绿灯待推送授权
- [x] 5.4 README 安装段：@liannu/core / @liannu/wasm 用法与同步/异步示例，示例代码经 packages/tsconfig 严格模式类型检查；如实标注「npm 上架进行中（发布清单第 9 步）」；验证：示例类型与生成的契约声明一致
## 6. 收尾

- [x] 6.1 全门禁回归（2026-12-15 实测）：fmt ✓、clippy -D ✓、workspace 测试 ✓（27 个目标全 ok）、machete ✓、deny ✓、llvm-cov lines 72.16%（下限 71，较 71.31% 只升不降）✓、wasm32 check ✓、contracts_sync/ts_types_sync/import_guard ✓、四运行时回放 ✓、tsc 严格 ✓、playground build+CSP ✓；验证：门禁命令清单逐条登记结果
- [x] 6.2 ADR 更新：ADR-0047/0048 状态改为「已实现（012，2026-12-15）」，交付范围与持续项余量登记；验证：docs/adr/ADR-0044-language-bindings.md 内引用可 grep 命中
- [x] 6.3 实测登记（2026-12-15）：wasm 产物 wasm-opt 前后 6,070,009 → 5,314,581 字节（命令 wasm-pack build，元数据含 bulk-memory 等 6 特性 flag）；演练场 dist：JS 9,637,952 字节（gzip 2,839,335，wasm 内联 base64）+ 同源 wasm 资产 6,889,176 字节（胶水默认路径残留，未运行时引用）；回放耗时：node 114ms / bun 72ms / deno 154ms / Chromium 83ms / napi 103ms（各 1979 条，复现命令见各 test 文件）；验证：数字均由上述命令现场产出
## Workflow follow-up

- npm publish（`@liannu/core` + 平台包 + `@liannu/wasm`）：对外发布动作，owner 授权后按
  `docs/release-auth-log.md` 留痕执行（011 清单第 9 步）。
- 演练场上线渠道（011 第 7 步文档站）：归档后随发布清单推进。
- 归档：spec deltas 无（skip_specs），归档时核对主规格零改动、ADR 已更新、blueprint.md
  状态登记。
