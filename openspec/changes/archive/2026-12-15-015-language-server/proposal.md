# 015 语言服务器 liannu-lsp 与最小 VS Code 宿主

## Why

写 SQL 的人与让模型写 SQL 的人需要在「按下保存之前」看到红线——诊断、快速修正、格式化、悬停、大纲、语义高亮、内嵌提示都要以编辑器为入口。009 已为这条车道立项并把 `language-server` 能力域规格写进主规格，本 change 把它交付出来，验收锚定 009 的四条退出条件（诊断 200ms、50ms×200 连续修改内存 ≤2×、过期诊断禁绝、乱序容忍）在真实编辑器逐条过。mapper 面（014）的片段字节位置映射为 XML 文件诊断铺了数据接口，本 change 的协议核与文档状态机构是 LSP 后续吃进 mapper 诊断的地基。

## What Changes

- 新 crate `crates/liannu-lsp`：**纯协议核（lib）+ stdio 传输（bin）分层**——协议处理是纯函数核（消息序列进、消息序列出，无时钟无线程无 IO，wasm32 可编译作为纯性机器证明），桌面传输用 `lsp-server 0.10`（Connection::stdio 的三个 IO 线程 + 自写主循环）；类型栈 `gen-lsp-types 0.11`（lsp-server 与 tower-lsp-server 两系已迁移的事实标准）。009 立项时基于当时事实否决过 `lsp-server`；按 2026 现状重新裁决（0.10 活跃发版、无 tokio、类型已外置），**采纳为桌面 stdio 传输与 JSON-RPC 帧层**——取舍依据是当前证据而非历史裁决（历史裁决不约束新决策，ADR-0075 记录推翻与理由）。协议核仍自写且纯，理由独立于框架之争：协议回放是四退出条件的度量载体、桌面与 wasm 宿主共享处理逻辑、lib 纯性可机器证明
- 七项能力按既有规格全量交付：诊断（版本化发布、200ms 防抖、过期禁绝）、快速修正（安全修正给编辑、不安全修正给命令）、格式化（全文与范围、拿不准的语句不动）、悬停（函数类别与是否被禁、规则说明）、大纲（语句为符号、CTE 为子符号）、语义高亮（full 模式、不声明 delta）、内嵌提示（复杂度评分与档位，不声明 resolve）
- 会话纪律：didChange 增量同步（服务端自持 uri→(版本, 文本) 状态）、只对最新版本计算、publishDiagnostics 恒带 version、清空推空数组、$/cancelRequest 收下且每请求恰一条响应、panic 不退出（内部错误诊断 + 继续）
- 方言确定顺序按规格：首行 `-- liannu:dialect=` 声明 → `.liannu.yaml` 路径规则 → 语言标识对照表 → 配置默认方言；都定不了只发「未配置方言」诊断；`.liannu.yaml` 保存后全量重发已打开文档的诊断
- 最小 VS Code 宿主（009 2.1）：`vscode-liannu` 扩展薄壳——零判定逻辑，`vscode-languageclient 12` 拉起 stdio server，`contributes.languages`（sql）+ 设置项（`liannu-lsp.server.path` 覆盖、方言配置经 configurationSection 热转发），二进制随 vsix 打包、本地 `vsce package` 安装，不进市场
- 退出条件度量入基准：协议回放（同一消息序列经库接口与桌面二进制输出逐字节一致）、100KB 文档 200ms 内发布新诊断、50ms×200 连续修改内存 ≤2× 基线、过期诊断禁绝与乱序容忍的对抗测试
- ADR-0075 追加 `docs/adr/ADR-0051-dev-tools.md` 篇末（框架精化、线程模型、诊断版本化、宿主分发）

## Capabilities

### New Capabilities

（无——能力域都已存在，本 change 不开新域。）

### Modified Capabilities

- `language-server`：新增 4 条 requirement（编辑会话资源界、协议核纯性与 wasm32 可编译、诊断版本化与取消容忍、服务器生命周期）——既有 requirement 全部按原文实现，不改任何既有行为
- `config-file`：新增 1 条 requirement（`dialects` 键：按路径匹配的方言规则——语言服务器规格的方言确定顺序第 2 位需要它在配置里落键；未知键报错红线不变）

## Impact

- 新 crate `crates/liannu-lsp`（lib=纯协议核 + bin=stdio 传输；`lsp-server` 依赖按 `cfg(not(target_arch = "wasm32"))` 收进 bin 侧，lib 的 wasm32 编译检查是纯性的机器证明并进 CI）
- 新目录 `editors/vscode/`（扩展工程：manifest + client + 打包脚本）；扩展产物不入 crates.io/npm 发布面（市场已拍板不做，本地 vsix 即交付形态）
- 契约无新增（LSP 是协议面，不是 JSON Schema 契约面）；内核、绑定、既有语料零改动
- 基准文档 `docs/benchmarks.md` 增 LSP 会话纪律节（退出条件度量与复现命令）
- 新增依赖：`lsp-server 0.10`（仅 bin 侧）、`gen-lsp-types 0.11`、`vscode-languageclient 12`（扩展侧 devDependencies）——依赖图无数据库驱动与网络客户端（规格红线，架构测试守护）

## Non-goals

- **vscode-extension 能力域的完整交付（四个命令、保存时格式化、配置遮蔽提示、网页版 WASM 宿主）**：属另一能力域，依赖本 change 交付的协议核与文档状态机，按依赖序单独立项实现——本 change 的宿主只做「验证四退出条件所需的最小壳」（携带并启动 server、sql 文件触发、设置转发）
- **OGNL/模板类文件的诊断**：XML 文件诊断等 014 的 mapper 面经后续接线进入 LSP，本 change 不含
- **编辑器专属插件（Neovim/Helix 等）**：语言服务器是标准协议，任何支持 LSP 的编辑器直接接（009 既定）
