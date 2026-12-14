# Proposal: 008-polyglot-bindings（多语言绑定）

## Why

家族用的是 Python（孔明、墨斗），服务端有 Java，工具链有 Node 与 Go，演示要能在浏览器里跑。内核只有
一个（Rust），但「能用」意味着每种语言的开发者拿到的都是地道的东西：Python 有类型提示、Java 有
记录类、Go 有结构体、TypeScript 有声明文件——而且七种语言的行为必须一模一样。

这一块最容易出的事故不是「写不出来」，是「写出来以后各自漂移」：某个入口多做了一个默认值、某个
入口把字段名改成了驼峰、某个入口在出错时多吞了一类错误。所以本变更的第一等公民不是任何一种语言
的代码，而是**一份所有入口共同遵守的契约与一套所有入口都要跑的向量**。

## What Changes

- **契约先行与一致性向量**：全部对外契约以 Rust 类型为准，各语言的类型声明由它生成；一份共享的
  向量集，每个入口都要跑，输出逐字节一致（ADR-0044）。
- **C 接口**（`libliannu`）：JSON 进、JSON 出，带不透明句柄；全部入口包 `catch_unwind`，空指针、
  非法 UTF-8、超长输入都有明确错误码；核心库继续禁止 `unsafe`（ADR-0045）。
- **Python**（`liannu`）：PyO3 加 abi3，一套轮子覆盖多个解释器版本；类型提示由契约生成；长耗时
  计算期间释放全局解释器锁（ADR-0046）。
- **Node**（`@liannu/core`）：napi-rs；分平台的可选依赖；同步与异步两种调用；声明文件由契约生成
  （ADR-0047）。
- **WASM 与网页演练场**（`@liannu/wasm`）：同一套接口在浏览器、Node、Deno、Bun 里都能用；
  一个纯静态的演练场，全部计算在浏览器里完成，SQL 不出浏览器；另给一个 WASI 组件接口
  （ADR-0048）。
- **JVM**（`liannu-java`）：用 Java 的外部函数与内存接口（FFM，JDK 22 起正式）；记录类由契约生成；
  原生库按平台分 jar 包（ADR-0049）。
- **Go**（`liannu-go`）：cgo 封装；结构体由契约生成；资源由 `Close` 与运行时清理释放（ADR-0050）。

## Non-goals

- **不做 .NET 绑定**：理由：立项机器上没有 .NET 工具链，写出来也无法验证；C 接口是公开的，
  P/Invoke 的路是通的，文档写明做法。
- **不让任何入口藏逻辑**：入口层只做三件事——读参数、调内核、把结果翻译成本地类型。默认值、
  兼容、回退一律不做。理由：001 的红线「入口不藏逻辑」。
- **不在核心库里放任何 `unsafe`**：`unsafe` 只出现在 C 接口的垫层里，由静态检查守住。
- **不为 Java 21 提供预览特性的构建**：FFM 在 Java 21 里是预览特性，要开 `--enable-preview`，
  对库的使用者是负担。理由：见 `design.md` D6；家族的 Java 21 服务可以经 Python 绑定、MCP 或
  HTTP 边车接入。

## Capabilities

### New Capabilities

- `conformance-vectors`: 契约先行、向量集、所有入口逐字节一致的门禁。
- `c-abi`: C 接口的函数、错误码、内存与线程约定。
- `python-api`: Python 的接口面与类型提示、异常、轮子。
- `node-binding`: Node 包的接口面、平台包、同步与异步调用。
- `wasm-binding`: WASM 包与 WASI 组件接口。
- `web-playground`: 浏览器演练场。
- `jvm-binding`: JVM 的接口面、原生库分发、最低 JDK 版本。
- `go-binding`: Go 模块的接口面、资源释放、构建要求。

### MODIFIED Requirements to Existing Capabilities

- `python-binding`：接口面从 check、guard 扩成七个调用；001 的两个调用与字段不变。
- `conformance`：全入口回放扩到全部绑定与协议表面，并覆盖一致性向量。

## Impact

- **新增产物**：`libliannu`（动态库与头文件）、`liannu` 轮子、`@liannu/core` 与平台包、
  `@liannu/wasm`、演练场静态站、`liannu-java` 与平台 jar、`liannu-go` 模块。
- **对 001**：Python 包在 001 的接口（check、guard）之外新增全部接口；001 的两个调用与字段不变。
  接口面覆盖 003–006 的能力，所以本变更排在它们之后。
- **对 010**：全部入口纳入「全入口回放」门禁；C 接口在 sanitizer 与 Miri 下测试。
- **对外动作**（发布到 PyPI、npm、Maven Central、Go 模块代理）需要 owner 明确授权，见 `011`。
- **学习收益**：跨语言的未定义行为防护、abi3 与 N-API 的稳定性设计、WASM 的体积与启动优化、
  Java FFM、Go 的 cgo 与资源清理（`blueprint.md` 学习地图）。
