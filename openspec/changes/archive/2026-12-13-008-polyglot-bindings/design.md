# Design

## Context

七个语言入口、一个内核。真正的设计问题不在任何一种语言，而在「怎么保证它们说的是同一件事」与
「怎么保证调用方的错误不会把进程搞崩」。

## Goals / Non-Goals

**Goals:**

- 契约只有一份：各语言的类型声明都从 Rust 类型生成，不手写第二遍。
- 所有入口跑同一套向量，输出逐字节一致；不一致就不得发布。
- 调用方传空指针、传垃圾字节、传超长输入，都得到明确的错误码，进程不崩。
- 入口层不藏逻辑（001 的红线）：不设默认值、不做兼容、不做回退。

**Non-Goals（设计层面）:**

- 不做 .NET 绑定，核心库不放 `unsafe`，不为 Java 21 提供预览特性构建（`proposal.md`）。

## Decisions

决策在 apply 阶段沉淀为 `docs/adr/ADR-0044`~`ADR-0050`。

### D1 契约先行与一致性向量（ADR-0044）

- **契约以 Rust 类型为准**：全部对外结果类型用 `serde` 序列化，用 `schemars` 1.2.3 生成 JSON Schema；
  Python 的 `.pyi`、TypeScript 的 `.d.ts`、Java 的记录类、Go 的结构体都由这份 Schema 生成
  （生成器入库，CI 检查生成结果没有手改）。
- **只用 Schema 的一个子集**：Rust 类型只用结构体、枚举（每个变体是单位变体或只带一个字段）、
  `Option<T>`、`Vec<T>`、字符串、64 位整数、布尔；Schema 里只出现 object、string、integer、boolean、
  array、enum、`$ref` 与 required。不用未标记的枚举、泛型、嵌套的 oneOf / anyOf——四种语言的
  生成器吃不下这些，或者要各写一遍特例。格式与取值范围的约束只用于校验，不参与类型生成。
- **生成器原型先行**：apply 阶段第一件事是做个原型（任务 1.2）——拿 001 的报告类型生成 Schema，
  再用原型生成器产出四种语言的类型声明，确认往返一致、四种语言的类型检查都过；过不了就收窄
  Rust 类型的写法，而不是给生成器加特例。
- **字段名就是 JSON 字段名**：各语言不做命名转换（不把 `statement_count` 改成 `statementCount`）。
  为什么：少一层映射就少一处漂移；日志、文档、跨语言调试时同一个名字指同一个东西。
- **一致性向量**：一份 `conformance/vectors.jsonl`——每行是一条「入口参数 + 期望输出的逐字节 JSON」，
  覆盖每一份契约的每条规则的至少一个场景。向量由 Rust 内核生成并入库；每个入口的测试读同一份
  文件、跑同样的输入、把输出按约定的规范序列化后逐字节比较。
- **规范序列化只有一份实现**：规范 JSON 文本由内核产出，各入口原样透传——入口的「输出」指的就是
  这份文本，这样「逐字节一致」才有确定的含义。约定：键按契约里的顺序、UTF-8、紧凑分隔符、不转义
  非 ASCII；字符串只转义必须转义的字符（双引号、反斜杠、小于 0x20 的控制字符）。
- **契约里没有浮点数**：各语言的标准库对浮点数的输出格式不一样（Python 的 `1.0`、JavaScript 的
  `1`），对控制字符的转义写法也不一样（Go 的标准库不给退格与换页用短写法）。所以数值字段全是
  整数，且不超过 2^53−1（JavaScript 的安全整数范围）；要带小数的值用十进制字符串。入口另外
  提供把结果解析成本地对象的方法，解析后的值与向量期望相等即可，不要求重新序列化后逐字节相同。
- **全入口回放是发布门禁**（`project.md` 红线 12）：Rust 库、C 接口、Python、Node、WASM、JVM、Go、
  命令行、MCP、HTTP 十个入口，任何一个不过就不得发布。

*备选*：每种语言手写一遍类型与测试——工作量翻七倍，而且一定漂移。

### D2 C 接口：JSON 进出、句柄复用、未定义行为全部接住（ADR-0045）

```
liannu_engine_new(方言, 选项) → 句柄        liannu_engine_free(句柄)
liannu_policy_new(策略文本) → 句柄           liannu_policy_free(句柄)
liannu_check(引擎, 策略, 输入, 长度) → 错误码 + 输出缓冲
liannu_guard / lint / format / analyze / explain / lineage   同上
liannu_dialects / liannu_rules / liannu_version / liannu_abi_version
liannu_string_free(缓冲)
```

- **JSON 进、JSON 出**：参数与结果都是 UTF-8 的 JSON 文本，带长度。接口只有十来个函数，结构
  稳定；契约的变化全部发生在 JSON 里，不动二进制接口。
- **句柄**：引擎与策略构造一次、反复使用（001 的并发复用契约）；句柄是不透明指针。
- **内存**：输出缓冲由 Rust 分配，调用方用 `liannu_string_free` 释放；调用方的输入只读、带长度、
  不要求以空字符结尾。
- **错误码固定七种**：成功、输入错误、策略错误、非法 UTF-8、空指针、输入超限、内部错误；英文
  说明放在输出参数里。它们与各语言异常的对应关系：

  | 错误码 | Python | JVM | Node 与 Go 的错误码 |
  | --- | --- | --- | --- |
  | 输入错误 | `LiannuInputError` | `LiannuInputException` | `input` |
  | 策略错误 | `LiannuPolicyError` | `LiannuPolicyException` | `policy` |
  | 非法 UTF-8 | `LiannuEncodingError`（`LiannuInputError` 的子类） | `LiannuEncodingException`（`LiannuInputException` 的子类） | `encoding` |
  | 空指针 | 不会出现（传 `None` 按输入错误抛） | 不会出现（传 `null` 按输入错误抛） | 不会出现 |
  | 输入超限 | `LiannuLimitError`（`LiannuError` 的子类） | `LiannuLimitException` | `limit` |
  | 内部错误 | `LiannuError` | `LiannuException` | `internal` |

  Python 的异常都直接或间接继承 `LiannuError`，`LiannuError` 继承 `Exception`；不继承 `ValueError`、
  `RuntimeError` 这类具体的内建异常，免得被 `except ValueError` 之类误吞。Node 与 Go 各只有一个带
  `code` 的错误类型，靠 `code` 区分。
- **「输入超限」与 SQL_TOO_LARGE 是两回事**：「输入超限」是接口层的硬上限——传进来的 JSON 文本
  超过 16 MiB（默认，可调；够放下 1 MiB 的 SQL 经 JSON 转义后的最坏情况，再加一份内联的目录），
  接口直接拒绝，不进内核。SQL 超过引擎配置的输入上限（默认 64 KiB）是内核的一份判定报告
  （verdict=ERROR，code=SQL_TOO_LARGE），不算错误。
- **panic 不穿越**：每个入口函数都包 `catch_unwind`，panic 变成「内部错误」；动态库里不用
  panic 即中止的设置，否则接不住。
- **没有全局可变状态**：同一进程里两个不同方言的引擎互不影响；核心库继续 `forbid(unsafe_code)`，
  `unsafe` 只出现在 C 接口的垫层里。
- **头文件由 cbindgen 0.29.4 生成并入库**；接口版本号 `liannu_abi_version()` 为 1。
- **验证**：sanitizer（地址、未定义行为）与 Miri 下跑全部 C 接口用例（010）。

*备选*：带结构体的富接口——性能好一点，但接口面大、每个字段都是 ABI 承诺，契约一变就要升 ABI；
解析 SQL 本身的耗时远大于 JSON 的序列化，不值得。

### D3 Python：PyO3 加 abi3，类型由契约生成（ADR-0046）

- 包名沿用 `liannu`；001 的接口不变，新接口挂在同一个包里。
- **abi3**：一套轮子覆盖同一大版本内的多个解释器版本；自由线程构建另有轮子。
- **释放全局解释器锁**：判定、审核这些纯计算在释放锁的状态下进行，别的 Python 线程不被阻塞。
- **类型提示**：`.pyi` 由契约生成；pyright 与 mypy 的严格模式零告警是门禁。
- **异常**：`LiannuError` 为基类（继承 `Exception`），`LiannuInputError`、`LiannuPolicyError`、
  `LiannuEncodingError`、`LiannuLimitError` 为子类，与 C 接口的错误码一一对应（对照表见 D2）；
  不继承 `ValueError`、`RuntimeError` 这类具体的内建异常，避免被 `except ValueError` 之类误吞。
- **入口不藏逻辑**：读文件、读环境变量这类便利函数放在入口层，只做「读出来、原样交给内核」。

### D4 Node：napi-rs、分平台包、同步与异步（ADR-0047）

- `@liannu/core` 是入口包，原生部分拆成按平台的可选依赖（`@liannu/core-darwin-arm64` 一类），
  安装时只下载当前平台的那一份（esbuild、Biome 的做法）。
- 同步方法给小输入，异步方法在线程池里跑、不阻塞事件循环；两种方法结果相同。
- `.d.ts` 由契约生成；同时提供 ESM 与 CommonJS 两种入口。
- 错误是带 `code` 的 `LiannuError`，与 C 接口的错误码一一对应。
- N-API 是稳定接口，同一份原生模块在 Node 的多个大版本与 Electron 里可用。

### D5 WASM 与网页演练场（ADR-0048）

- `@liannu/wasm` 的接口面与 `@liannu/core` 相同（演练场可以互换），在浏览器、Node、Deno、Bun
  里都能用。
- **工具链定为 wasm-bindgen 0.2.130 加 wasm-pack 0.15.1**：`@liannu/wasm` 是单独的一层薄绑定，
  `.d.ts` 同样由契约生成。比较过的做法：napi-rs 官方的 `@napi-rs/wasm-runtime`（1.3.0）能把同一份
  napi-rs 代码编成 WASM 在浏览器里跑，少维护一层绑定；但它的说明文档显示它依赖的 emnapi 核心
  2.0 还在测试版、版本区间钉得很死（2026-12-13 读它的仓库说明，见 `research.md` 1），现在押上去
  风险大。等 emnapi 2.0 正式发布满半年再评估换过去，换不换的理由写进 ADR-0048。
- **目标与导入表**：编到 wasm32-unknown-unknown，不带 WASI。导入表里允许出现的只有绑定生成器的
  胶水函数（抛异常、创建字符串、共享内存这几样），没有时钟、随机数、文件、网络、环境变量——内核
  零 IO，本来就用不上。这条是机器可查的（`wasm-binding` 规格）。
- **演练场是纯静态站**：编辑器、方言选择、策略编辑，四个面板——判定结论与问题、格式化差异、
  解释报告、血缘图。全部计算在浏览器里完成，**SQL 不出浏览器**；内容安全策略禁止任何外联。
- **示例集与一致性语料同源**：演练场里的例子直接读一致性语料，演示与测试不会各说各话。
- **WASI 组件接口**：同一份内核再编译成 WASI 组件，用 WIT 描述接口（`liannu.wit`），给插件宿主
  与边缘运行时用。wit-bindgen 还是 0.64.1、没到 1.0，接口按 0.x 的稳定部分写。
- 体积与冷启动耗时立项时量一次，作为 010 的预算基线，之后只许降不许升。

### D6 JVM：FFM，最低 JDK 22（ADR-0049）

- **选择 FFM**（`java.lang.foreign`）：JDK 22 起正式。Java 21 里它是预览特性，要开
  `--enable-preview`——对一个库的使用者是负担，不做。
- **接口**：`Engine`、`Policy` 实现 `AutoCloseable`；方法返回由契约生成的记录类；句柄在 `close`
  时释放，arena 管理临时内存。
- **原生库分发**：按平台的 jar（`liannu-java-native-linux-x86_64` 一类）作为可选依赖，加载时按
  当前平台挑；找不到对应平台时给出明确的英文错误，而不是 `UnsatisfiedLinkError`。
- **对家族的影响**：家族的 Java 服务在 Java 21 上，接入要走 Python 绑定、MCP 或 HTTP 边车，
  或者升级到 JDK 22 以上。记入须知项。

- **本机能验**：mise 管理的 Temurin 25（长期支持版）已装在本机，JDK 22 以上的要求不用等持续
  集成就能验；验收时 JDK 22 与 JDK 25 各跑一遍向量。

*备选*：JNI 手写——样板代码多、每一处都是 `unsafe` 级别的风险。*备选*：JNA——反射调用，每次
调用的开销大，类型映射靠约定。*备选*：同时支持 Java 21（预览）——两套构建、两套测试，收益只是
照顾一个迟早要升级的版本。

### D7 Go：cgo、结构体由契约生成、资源由运行时清理兜底（ADR-0050）

- `liannu-go`：`NewEngine(dialect)`、`NewPolicy(text)`、各操作的方法；结构体由契约生成。每个结果
  类型有一个返回内核原样 JSON 文本的方法；`json.Marshal` 重新序列化不保证逐字节相同（Go 的
  标准库会转义 `<`、`>`、`&`），文档写明要逐字节文本就用那个方法。
- **资源释放**：显式 `Close`；没调也不漏——Go 1.24 起的 `runtime.AddCleanup` 在对象被回收时释放
  原生句柄。最低 Go 版本因此定为 1.24。
- **构建要求**：需要 cgo（`CGO_ENABLED=1`），文档写明交叉编译的做法。
- 错误是 `*liannu.Error`（带 `Code` 与 `Message`），与 C 接口的错误码一一对应。

*备选*：purego（不开 cgo、运行时动态加载动态库）——用户不用开 cgo，但要在运行环境里找到动态库，
分发反而更复杂。

### 行为变化登记（相对 001）

| 项 | 001 | 本变更 |
| --- | --- | --- |
| 入口 | Rust 库、命令行、Python（v1 门面） | 新增 C 接口、Python 新接口、Node、WASM、JVM、Go、演练场 |
| 门禁 | 一致性语料回放 | 加一条全入口回放：十个入口逐字节一致 |

## 风险与权衡

- [JVM 门槛把家族的 Java 21 服务挡在外面] → 文档写清三条替代路径；JDK 22 以上是大势，不为一个
  版本维护两套实现。
- [WASM 体积大、冷启动慢] → 内核不带任何 IO 与正则依赖；按方言裁剪的构建（只带需要的方言包）
  作为选项；预算进 010 的基准。
- [C 接口的垫层是全部入口里唯一有 `unsafe` 的地方] → 垫层代码量控制在几百行内、逐行评审；
  sanitizer 与 Miri 下跑全部用例。
- [生成器的维护成本] → 生成器只做「Schema 到类型声明」这一件事，不做序列化逻辑；序列化统一走
  JSON 文本，各语言用自带的 JSON 库。

## Migration Plan

- 未发布，无迁移。001 的 Python v1 门面保持不变，新接口是纯新增。
