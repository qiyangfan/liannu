# 调研事实库（009-editor-and-cli，2026-12-12）

> 口径：**实测**（版本号来自 crates.io 与 npm 的接口查询）、**报告值**（调研员查仓库与官方文档后
> 报告，带链接，主会话未逐条复核）、**已知公开做法**（apply 阶段核实并补链接）、**已核实**
> （主会话 2026-12-13 向官方接口查询或读官方说明）。

## 1. 语言服务器协议的 Rust 实现（报告值与实测版本）

| 实现 | 版本 | 状态 |
| --- | --- | --- |
| tower-lsp | 0.20.0 | 上游自 2023-08 起没有发布（停更） |
| tower-lsp-server（社区分支） | 0.23.0 | 社区在维护 |
| lsp-server 加 lsp-types | 0.10.0、0.97.0 | rust-analyzer 使用的组合，随 rust-analyzer 持续维护 |
| async-lsp | 0.2.4 | 基于 Tokio 的异步实现 |

两个库各自依赖什么（已核实，2026-12-13 查 crates.io）：`lsp-server` 0.10.0 依赖 crossbeam-channel、
log、serde、serde_json，自身用的是操作系统的线程与标准输入输出，编不成 WASM；`lsp-types` 0.97.0
只依赖 bitflags、fluent-uri、serde、serde_json、serde_repr，是纯数据类型，WASM 里能用。
这决定了 `design.md` D1 的选型。

## 2. 其他依赖（实测）

| 用途 | 依赖 | 版本 |
| --- | --- | --- |
| 命令行参数解析与补全 | clap、clap_complete | 4.6.10、4.6.12 |
| 配置文件的 YAML 解析 | serde-saphyr（2026-12-13 改选，理由见表下） | 3.0.0 |
| 它底下的 YAML 解析器 | saphyr | 0.4.1 |
| 备选 | serde_norway（社区接手 serde_yaml 的分支，近两年没有新版本）、serde_yml | 0.9.42、0.0.13 |
| 交互式终端的行编辑 | rustyline | 19.0.0 |
| 文件监视 | notify | 9.0.0 |
| 扩展打包与客户端 | `@vscode/vsce`、vscode-languageclient | 4.1.1、12.0.0 |

版本核对与改选（已核实，2026-12-13 向 crates.io 的接口查询）：serde_norway 0.9.42 虽然仍是它的
最新版，但最后一次发布是 2024-12-21，近两年没有新版本。同一位置上活跃的是 serde-saphyr：3.0.0
在 2026-12-06 发布，半年内发了五个版本，说明里强调「不 panic 的解析」与「清楚的报错」。配置文件
来自用户的仓库，解析它不许 panic、报错要指得出位置，所以改选 serde-saphyr；serde_norway 留作
备选（apply 阶段如果 serde-saphyr 缺需要的能力再换回去）。其余版本号（tower-lsp 0.20.0、
tower-lsp-server 0.23.0、lsp-server 0.10.0、lsp-types 0.97.0、async-lsp 0.2.4、clap 4.6.10、
clap_complete 4.6.12、rustyline 19.0.0、notify 9.0.0、vscode-languageclient 12.0.0）都仍是最新。

要点（报告值）：serde_yaml 0.9.34 已标记为不再维护（已核实：crates.io 上的最新版就是标了
deprecated 的 0.9.34，2024-03-25 发布）。社区接手的分支不止一个，选 serde_norway
的理由是它保持了 serde_yaml 的接口、版本号延续；serde_yml 的版本号（0.0.x）与来源在 apply 阶段
核实后再决定是否列为备选。

## 3. 先例（报告值与已知公开做法）

- **rust-analyzer 的扩展**：扩展本身很薄，只负责下载或携带并启动语言服务器；不同平台的安装包里
  带各自平台的服务器二进制。
- **VS Code 的 Markdown 预览**内置了对 Mermaid 图的支持——解释报告里的血缘图可以直接用 Markdown
  预览展示，扩展不必自己画图。**已核实（2026-12-13 读 1.121 的发布说明）**：1.121 在 2026-05-20
  发布，把 Matt Bierner 的 Markdown Preview Mermaid Support 扩展并进了编辑器，成了一个内置扩展
  （原文：「We've merged Matt Bierner's Markdown Preview Mermaid Support extension into VS Code as
  a new built-in extension called Mermaid Markdown Features」）；渲染出来的图支持平移缩放，右键能
  复制图的源码。另有一条已知的坑：还装着那个旧扩展时，升级到 1.121 后图渲染不出来，要卸掉旧扩展
  （搜索结果里的编辑器问题单，未逐字核对）。
- **语言服务器协议的通用能力**：诊断（带问题码、严重度、标签、相关位置、跳转文档的链接）、
  代码操作（快速修正）、格式化（全文与范围）、悬停、文档符号、语义高亮、内嵌提示、请求取消。
- **补全与手册**：clap 生态里生成 shell 补全的是 clap_complete；生成手册页的工具在 apply 阶段
  核实选型。

## 4. 本机没有、需要 apply 阶段核实的

- lsp-server 0.10.0 对请求取消与多根工作区的支持方式。
- 生成手册页（roff 格式）的 crate 选型。
- VS Code 的 Mermaid 支持起始版本已核实（1.121，第 3 节）；「扩展生成的预览内容能不能用内置的
  Mermaid 渲染」仍在 apply 阶段用原型验证。
- 协议分发层的原型能不能在真实编辑器与浏览器里各走通三件事（`design.md` D1、任务 1.0）。
- VS Code 网页版扩展运行 WASM 的限制（能不能加载 `@liannu/wasm`，文件系统怎么访问）。
