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


## ADR-0083 C 面加式扩展与 c-abi 规格对账（019）

- **决策**：C 接口加式扩展——策略/目录/引擎选项句柄（`liannu_policy_new/free`、
  `liannu_catalog_new/free`、`liannu_engine_new_options`）与六个带句柄操作变体
  （`liannu_check_policy`、`liannu_guard_policy`、`liannu_format_engine`、
  `liannu_analyze_policy`、`liannu_interpret_policy`、`liannu_lineage_policy`）。
  既有签名零改动，`liannu_abi_version()` 保持 2（加式扩展不升版本；破坏性迁移
  才升，018 是 1→2 的先例）。guard 不接收目录（内核 guard 无目录参数）；
  format 不接收策略（排版与策略无关）——008 设计 D2 的函数名按实际内核形状
  落位（`liannu_lint`/`liannu_dialects`/`liannu_rules` 三个无消费方的函数从
  接口清单移除，方言/规则清单走 CLI/MCP/绑定渠道）。
- **规格对账**：c-abi 主规格曾停在 008 时代未实现的富接口（ABI=1、长度前缀
  输入、上列三个函数）。019 按 018 后的真实接口面改写：NUL 结尾 JSON 输入
  （与长度前缀语义等价：JSON 控制字符已转义，文本内无裸 NUL）、实际错误码集
  （0 成功 / 1 无效参数 / 2-4 报告级保留不作失败码 / 5 策略 / 6 内部）。
- **JSON 字节化**：修法与位置的行列→字节换算只走 engine 字符表（坑册 #27）。

## ADR-0084 liannu-java：FFM、最低 JDK 22（019，落篇 008 D6）

- **FFM（`java.lang.foreign`，JDK 22 正式）**：`Linker.downcallHandle` + 每调用
  `Arena.ofConfined`；句柄句柄类（Engine/Policy/Catalog）实现 AutoCloseable，
  close 释放原生句柄，重复 close 无害，已关闭使用抛 `LiannuInputException`。
  文档与测试带 `--enable-native-access=ALL-UNNAMED`（受限方法显式开启）。
- **接口面**：七个操作 check/guard/format/analyze/interpret/lineage/explain，
  一律返回内核原样 JSON 文本（规范序列化只有内核一份）；结构化形态由调用方
  按契约解析（生成器产出的 `LiannuTypes` 嵌套 record/enum 可直接吃）。
- **异常层级**：1→`LiannuInputException`、5→`LiannuPolicyException`、6→
  `LiannuException`（RuntimeException 系；判定/审核本身不因输入内容抛异常）。
- **类型生成器**：`gen_java_types`（schema 子集 → 单文件嵌套 record/enum；
  枚举常量名净化 + @JsonProperty 保留原名；oneOf/anyOf 联合 → 原始 JSON Map，
  多分支联合的分派语义属运行时形态）。产物入库，java_types_sync 守卫逐字节。
- **主代码零第三方依赖**；测试侧 Jackson + JUnit（test scope）。
- **分发**：开发/CI 用 `LIANNU_NATIVE_LIB` 指向 target/release 的 cdylib；
  分平台 jar（`liannu-java-native-<os>-<arch>`）为发布形态，Maven Central 上传
  需 owner 账号（发布动作不在 019）。实测：JDK 25（Temurin）本机全绿。
  **JDK 口径（2026-12-25 收敛，owner 定）**：需要 JDK 22+（FFM 正式化的平台硬下限，
  JEP 454 落在 22），官方支持只认 LTS 25，CI 矩阵只测 25；22 能跑不承诺、17/21
  明确不支持（17 的 FFM 是孵化器 API 与正式版不同源，21 需 `--enable-preview`
  且 API 有漂移，库不携带预览要求分发；jar 未发布，无既有消费者锁死旧版）。
  FFM 陷阱登记：canonicalLayouts 键名因 JDK 而异
  （pointer/void*，回退链取用）；返回指针段长度为 0，读前须 reinterpret；
  MethodHandle 变长调用用 invokeWithArguments（描述符参数个数必须与 C 函数
  精确一致——差一个参数 FFM 会静默丢弃尾参，排障靠 C 侧日志）。

## ADR-0085 liannu-go：cgo、契约生成结构体、AddCleanup 兜底（019，落篇 008 D7）

- **cgo**：头文件直接 `#include "liannu.h"`（CFLAGS 指向入库头），LDFLAGS 链
  target/release 的 cdylib；最低 Go 1.24（`runtime.AddCleanup`）。cgo 关闭时
  `cgone.go`（!cgo build tag）在 init 里给出明确英文提示。
- **结构体由契约生成**：`gen_go_types`（schema 子集 → struct，字段名 PascalCase
  + Go 关键字下划线逃逸，json tag 保留原名；可空字段指针 + omitempty；枚举 →
  命名 string + 常量；联合 → `json.RawMessage`）。产物入库，go_types_sync 守卫。
- **Raw() 口径**：各操作返回泛型 `Result[T]{raw}`，`Raw()` 为内核原样 JSON
  （逐字节比较唯一口径），`Decode()` 解析到生成结构体（值相等即可；
  `json.Marshal` 重新序列化不保证逐字节——Go 标准库转义 < > &）。
- **资源释放**：显式 Close（mutex 防重入）+ `runtime.AddCleanup` 挂在 Go 包装
  对象上兜底；Close 调 cleanup.Stop() 解除挂接（否则双重释放）。
- **错误**：`*Error{Code,Message}`，code ∈ {input, policy, internal} 对齐 C 码。
- **并发**：句柄不可变；100 goroutine 一致性用例过。Windows cgo（mingw）矩阵
  首期不进 CI（须知，spec/代码不需改动即可后补）。
