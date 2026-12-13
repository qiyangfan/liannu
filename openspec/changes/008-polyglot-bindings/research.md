# 调研事实库（008-polyglot-bindings，2026-12-12）

> 口径：**实测**（版本号来自 crates.io、PyPI、npm 的接口查询；本机工具链版本）、**报告值**
> （调研员查官方文档后报告，带链接，主会话未逐条复核）、**已知公开事实**（apply 阶段核实并补链接）、
> **已核实**（主会话 2026-12-13 向官方接口查询或读官方说明）。

## 1. 依赖与工具链（实测）

| 用途 | 依赖或工具 | 版本 |
| --- | --- | --- |
| Python 绑定 | pyo3（abi3，一套轮子覆盖多个解释器版本） | 0.30.1 |
| Python 打包 | maturin | 1.16.0 |
| Python 类型检查与测试 | pyright、mypy、ruff、pytest | 1.1.414、2.4.1、0.17.7、9.2.0 |
| Node 绑定 | napi、napi-derive、napi-build | 3.17.0、3.8.0、2.7.0 |
| Node 侧工具 | `@napi-rs/cli`、`@napi-rs/wasm-runtime`（浏览器与 wasm 回退用的运行时） | 3.12.0、1.3.0 |
| 演练场 | vite、typescript | 8.4.2、7.0.2 |
| WASM | wasm-bindgen、wasm-pack、serde-wasm-bindgen、console_error_panic_hook | 0.2.130、0.15.1、0.6.5、0.1.7 |
| WASI 组件接口 | wit-bindgen、cargo-component、wasm-tools | 0.64.1（还不是 1.0）、0.21.1、1.264.0 |
| C 头文件生成 | cbindgen | 0.29.4（仍在维护） |
| 本机工具链 | Java（Corretto）、Go、Node、Bun | 21、1.27.5、24、1.4 |
| 本机没有 | .NET 工具链 | — |
| 本机另有 | mise 管理的 Temurin（长期支持版） | 25.0.4 |

版本核对（已核实，2026-12-13 向 crates.io 与 npm 的接口查询）：pyo3 0.30.1、napi 3.17.0、
`@napi-rs/cli` 3.12.0、`@napi-rs/wasm-runtime` 1.3.0、wasm-bindgen 0.2.130、wasm-pack 0.15.1、
wit-bindgen 0.64.1、cbindgen 0.29.4、schemars 1.2.3 都仍是最新。

## 2. 平台与语言的稳定性约定（已知公开事实，apply 阶段核实）

- **Python 的 abi3**：限定在稳定的应用二进制接口上构建的扩展模块，可以在同一大版本内的多个小版本
  之间通用——一套轮子覆盖 3.x 的多个版本，也支持自由线程（去掉全局解释器锁）的构建。
- **Node 的 N-API**：Node 的稳定接口，同一份原生模块可以在 Node 的多个大版本与 Electron 里使用。
  业界先例（esbuild、Biome）把原生模块按平台拆成可选依赖，安装时只下载当前平台的那一份
  （报告值）。
- **WASM**：同一个包可以在浏览器、Node、Deno、Bun 里加载；`@napi-rs/wasm-runtime` 给 napi-rs 的
  包提供 wasm 回退。**已核实（2026-12-13，读 napi-rs 仓库里它的说明）**：它的作用是给 napi-rs 的
  原生模块提供 WASM 版的运行时与浏览器的补齐代码；说明里写明它依赖的 emnapi 核心 2.0 的版本区间
  「故意钉得很死」、只在几个测试版之间通用。所以现在不用它，理由见 `design.md` D5。
- **Java 的外部函数与内存接口（FFM）**：JDK 22 起正式（JEP 454）；JDK 21 里是预览特性
  （JEP 442），要加 `--enable-preview`（报告值，带 OpenJDK 的链接）。家族的服务目前用 Java 21。
- **Go 与 cgo**：调用 C 要开启 cgo（`CGO_ENABLED=1`），交叉编译要对应平台的 C 工具链；Go 1.24 起
  有 `runtime.AddCleanup`，可以在对象被回收时释放原生资源。
- **跨语言的未定义行为**：Rust 的 panic 穿过外部函数接口是未定义行为，边界上必须接住；空指针、
  长度与指针不符、非法 UTF-8 是这类绑定的三类经典事故。

## 3. 本机没有、需要 apply 阶段核实的

- pyo3 0.30.1 的 abi3 支持到哪个最低的 Python 小版本；自由线程构建（`cp313t` 一类标签）的轮子
  在 maturin 1.16.0 里怎么产出。
- napi 3.17.0 的异步任务接口与 Electron 的兼容矩阵。
- wasm 目标的体积与冷启动耗时（立项时先量一次，作为 010 里的预算基线）。
- Java FFM 在 JDK 22 到 25 各版本的接口差异；jextract 是否可用来自动生成绑定（还是手写十几处
  `Linker` 调用更划算——C 接口只有十来个函数）。
- Go 交叉编译带 cgo 的模块的最省事做法（zig 作为 C 编译器、或各平台的容器）。
