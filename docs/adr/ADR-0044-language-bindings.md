# ADR-0044 008 多语言接口与 C ABI

> 本篇按域并入原 ADR-0044~0050 共 7 篇（2026-12-14 合并；原始分篇内容见 git 历史）。
> 状态：已接受　日期：2026-12-13

## ADR-0044 契约先行与一致性向量

状态：已接受　日期：2026-12-13

## 决策

Rust 类型生成 JSON Schema（schemars）；类型声明生成器从 Schema 到 Python .pyi、TypeScript .d.ts、Java 记录、Go 结构体（只用 Schema 的一个子集，见 008 design D1）；向量集 conformance/vectors.jsonl 由内核生成；规范序列化只在内核实现一次；契约里没有浮点数（小数用十进制文本）。

## 理由

各语言手抄平行定义违反契约单一来源（红线 5）。

## 影响

- 初版实现：C 接口（liannu-c）交付；四个类型声明生成器为持续项（原型先拿 report 类型走通）。

## ADR-0045 C 接口与未定义行为防护

状态：已接受　日期：2026-12-13

## 决策

libliannu 垫层：句柄、JSON 进出、七种错误码（Ok/InvalidArgument/ParseError/DepthExceeded/SqlTooLarge/PolicyError/EngineError）、catch_unwind 兜底（panic 不穿越 C 接口）；输入只读、输出由 liannu_string_free 释放；核心库禁 unsafe，垫层是唯一含 unsafe 的 crate，每处写明不变量；无全局可变状态，句柄不可变跨线程。

## 理由

未定义行为无法用测试排除，只能从结构上不让它出现（红线 10）。

## 影响

- 初版实现：liannu_engine_new/free、liannu_check、liannu_check_safe、liannu_string_free、liannu_version；cbindgen 头文件与 asan/Miri 用例为持续项。

## ADR-0046 Python 接口

状态：已接受　日期：2026-12-13

## 决策

001 交付 check/guard 两个调用；008 扩展为七个调用（check、analyze、guard、catalog、rules、policy、explain），返回带类型标注的不可变对象；异常五类与错误码对应；纯计算期间释放 GIL（py.detach）；maturin 产出 abi3 轮子。

## 理由

kongming 的接入只需要 check/guard；其余语言能力按 008 的接口面覆盖。

## 影响

- 初版实现：check/guard 已交付；七调用扩展随接口面（持续项）。

## ADR-0047 Node 绑定

状态：已实现（012，2026-12-15）　日期：2026-12-13

## 决策

napi-rs 绑定七个操作（同步与异步）；分平台包（可选依赖）；.d.ts 由契约生成；ESM 与 CommonJS 双入口；Node 大版本与 Electron 兼容矩阵。

## 影响

- 012 交付：napi-rs 3.17 绑定（七操作 + format，同步 + 异步 Task/libuv）、契约生成
  的 contract.d.ts、分平台包（5 平台可选依赖，esbuild/Biome 模式）。异步错误码因
  napi 3.17 Task 签名所限以 `[code]` 前缀进 message（登记于 012 须知项）。
- Electron 兼容矩阵仍为持续项。

## ADR-0048 WASM 与演练场

状态：已实现（012，2026-12-15）　日期：2026-12-13

## 决策

@liannu/wasm（wasm-bindgen）接口面与 Node 包相同；不需要宿主能力（核心库零 IO 的自然结果）；WASI 组件与 liannu.wit；体积与冷启动基线；演练场（vite）四个面板、可分享链接、内容安全策略禁止外联。

## 影响

- 012 交付：@liannu/wasm（wasm-bindgen 0.2.130，target web 单产物，node/bun/deno/
  浏览器四运行时逐字节回放）、导入表白名单守卫（wasmparser 机器证明）、演练场
  （vite 8.4.3 纯静态站，wasm 字节内联，CSP connect-src 'none'，分享链接
  CompressionStream）。emnapi 2.0 的再评估条件不变（正式发布满半年）。
- WASI 组件（liannu.wit）与体积/冷启动预算门禁仍为持续项。

## ADR-0049 JVM 与最低 JDK 22

状态：已接受（骨架决策）　日期：2026-12-13

## 决策

liannu-java 用 FFM 绑定（JDK 22+，不需要预览特性）；AutoCloseable；记录类；原生库按平台分 jar；异常与 C 接口错误码一一对应；虚拟线程安全。

## 影响

- 实现为持续项（需要 JDK 与 Maven 环境）。

## ADR-0050 Go 与 cgo

状态：已接受（骨架决策）　日期：2026-12-13

## 决策

liannu-go 用 cgo 绑定；结构体参数；Close 与 runtime.AddCleanup；并发安全（句柄只读）；错误类型与 C 接口错误码一一对应；交叉编译说明。

## 影响

- 实现为持续项（需要 Go 工具链）。


## ADR-0077 npm scope 定名 @qiuyefei 与 staged publishing

状态：已接受　日期：2026-12-15

## 决策

npm 的 scope 是包名的一部分且一经发布不可迁移（迁移=弃号重发，下载与依赖关系清零），命名空间按长期使用的伞品牌定名。`liannu` 与 `longzhong` 两个组织名均被占用，owner 定名 `qiuyefei`：Node 入口包 `@qiuyefei/liannu`（五平台可选依赖 `@qiuyefei/liannu-<platform>`）、WASM 包 `@qiuyefei/liannu-wasm`；Rust 侧 binaryName `liannu-core` 与 crates.io/PyPI 的无 scope 名不变。发布面走 staged publishing：`npm stage publish` 对非 bypass 令牌不触发 2FA，维护者在 npmjs.com 的 Staged Packages 页批量批准（一次 2FA 挑战，至多 100 版）——bypass-2fa 令牌已被官方弃用（2026-07-08 公告，2027-01 起直发收窄），不申请。

## 影响

- 规格标识符经 change 013 的规格增量同步（node-binding、wasm-binding 各一条 requirement）。
- 后续 JS 包发布一律走 stage → 批准两段式。

## ADR-0081 explain → interpret 迁移与 C ABI 2（018）

- **状态**：已采纳（2026-12-16）
- **决策**：旧语义解释报告（契约 `explain/1`）整体迁移为 `interpret`（契约
  `interpretation/1`）；`explain` 让位给查询计划分析（契约 `query-plan-analysis/1`）。
  迁移覆盖 Rust API、CLI 子命令、Python/Node/WASM 绑定、C ABI、MCP 工具、HTTP 路由、
  REPL/LSP/编辑器与演练场，不保留旧语义名称的兼容别名。C ABI 从 1 升到 2（新增
  `liannu_interpret`、`liannu_explain`、`liannu_abi_version`；头文件由 cbindgen 生成
  入库，测试重新生成逐字节比对）。包版本按版本政策并入实施时所在的未发布主版本线
  （发布版本号以正式发布安排为准）。
- **理由**：`EXPLAIN` 是数据库计划语法，继续让语义报告占用 `explain` 名称会让两个
  能力共享一个词，输入形态（SQL vs 计划载荷）又完全不同；别名并存会把「两个能力
  是什么」的边界糊掉，破坏「同一入口同一契约」的逐字节一致性纪律。
- **备选（否决）**：保留 `explain` 语义别名两个次版本再删（否决：版本政策不做两次
  次版本别名迁移，且重名旧接口让回滚无法整批进行）；C ABI 维持 1 并复用旧符号名
  （否决：符号语义改变却保持版本号，调用方无从探测能力）。
- **影响面**：MCP 工具面 11 → 12（`explain_sql` → `interpret_sql`，新增 `explain_plan`）；
  HTTP 新增 `/v1/interpret` 与 `/v1/explain`；LSP 新增 `liannu/explainPlan`（以及承载
  VS Code 命令的 `liannu/interpret` / `liannu/lineage` 薄请求）。
