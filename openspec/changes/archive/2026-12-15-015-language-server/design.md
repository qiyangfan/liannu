# Design

## Context

既有规格（`openspec/specs/language-server/spec.md`）已宣告七项能力、方言确定顺序、响应性（防抖 200ms、过期禁绝、乱序容忍、桌面与网页同一份逻辑）、配置重诊、零网络与 panic 不退出。009 立项时曾基于当时事实否决 `lsp-server`（顾虑线程与 stdio 绑死、网页版同一份实现）——owner 指示历史裁决不约束新决策，按 2026 现状重新裁决（见 D1）。调研核实（全部 2025-2026 现状）：lsp-server 0.10.0（2026-07-16 发布）纯同步 crossbeam 通道、6 个轻依赖、无 tokio，且 0.10 起本体不含类型库；协议事实：publishDiagnostics 原生 version 字段（3.15+）但 vscode-languageclient 的 push 路径**不做版本比对**——过期禁绝只能由服务端保证；vscode-languageclient 12.0.0、零逻辑 client 官方样例可行；rust-analyzer 的主循环纪律（50ms 合批、LatencySensitive 优先、catch_unwind）是成熟参照；内核亚毫秒判定使 200ms 是宽松预算（SQL 生态对照：sqlfluff 秒级）。

## Goals / Non-Goals

**Goals:**
- 七项能力全量交付 + 四退出条件在真实编辑器逐条过
- 协议核纯性可机器证明（wasm32 lib 编译 + 回放逐字节一致）
- 内核与既有绑定零改动；依赖图无数据库驱动与网络客户端

**Non-Goals:**
- vscode-extension 能力域完整交付（四命令/保存格式化/配置遮蔽/网页宿主）——依赖本 change 的协议核，按依赖序另行立项
- worker 线程池——判定亚毫秒，单主循环先行；压测不达标再按 rust-analyzer 形态加池（设计预留，不是本次交付物）

## Decisions

### D1 框架：按 2026 现状重新裁决——传输用 lsp-server，协议核自写

三个候选按当前证据对比（历史否决不作为论据）：

- **`lsp-server 0.10` 作传输（采纳）**：2026-07 活跃发版、6 个轻依赖、无 tokio、类型已外置。它接管的是自写最容易埋雷且**永远无法与 wasm 宿主共享**的一层（Content-Length 分帧、半包重组、握手门禁、shutdown 收口、大消息丢弃——正是四退出条件惩罚的 bug 类别）；内核亚毫秒判定使框架的调度能力毫无用武之地，只取它的传输与帧。
- **`tower-lsp-server 0.23`（拒绝）**：async-first、tokio 无条件依赖。给纯同步内核套异步运行时：每个 handler 永不 await 却背上运行时调度，「单循环串行 + 版本单调」的过期禁绝纪律在 async 语义下更难推理——运行时重量换不来收益。
- **全自写协议层（拒绝）**：分帧/握手/大消息处理这层不与 wasm 宿主共享（网页宿主走 postMessage），自写得不到「同一份实现」收益，只多出必须自行模糊测试的传输代码。

落点：单 crate `liannu-lsp`，lib = 纯协议核（消息序列 → 消息序列；文档状态机、方言确定、诊断计算调度），bin = stdio 传输（`Connection::stdio()`：reader/writer/dropper 三 IO 线程 + 自写主循环）。`lsp-server` 依赖收进 `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`（lib 的 wasm32 编译不被拖死）；类型栈 `gen-lsp-types 0.11`（两系已迁移的事实标准，lib 可用、wasm 安全）。协议核自写的理由与框架之争无关：协议回放是四退出条件的度量载体、桌面与 wasm 宿主共享处理逻辑（网页宿主是 lib 的另一个 transport 薄层，后续 change）、lib 纯性可机器证明。bin 与 lib 的关系是唯一调用点：bin 读消息 → 交 lib → 发输出，bin 内无任何判定逻辑（规格「扩展不藏逻辑」在 server 侧的同构约束）。ADR-0075 记录本次推翻与理由。

### D2 会话状态与增量同步

声明 `TextDocumentSyncOptions{openClose: true, change: Incremental}`（Full 会在高频修改下放大 IO）。lib 自持 `HashMap<uri, (version, text)>`（didOpen 全量基线、didChange 逐条 range+text、didClose 清除）；增量应用失败的兜底是请求客户端重新 didOpen——状态永远等于客户端视图是过期禁绝的前提。位置编码默认 UTF-16：内核 Span 以字节偏移为内部唯一真值，LSP 边界做 字节↔行号↔UTF-16 列 换算（每文档缓存行首索引 + 非 ASCII 段的 UTF-16 前缀表，惰性构建）。

### D3 诊断管线与版本化

防抖 200ms（规格字面：修改后防抖再计算），到期只对最新版本计算并发布。publishDiagnostics **恒带 version**；替换语义 = 同 uri 全量替换、清空推空数组、禁增量补丁式推送——vscode-languageclient 不做版本比对，过期禁绝的唯一保证 = 主循环串行 + 版本单调（lib 内不并发计算诊断）。$/cancelRequest 收下不中断计算（亚毫秒无中断价值），每请求仍恰一条响应（被取消路径回 RequestCancelled 或正常结果——协议允许）。panic 容忍：请求处理包 catch_unwind → 发布「内部错误」诊断并继续（规格「出错不退出」）。

**已知张力（记录不遮掩）**：防抖 200ms 与「100KB 文档 200ms 内发布新诊断」按字面实现时，延迟测点不同（前者从末次修改起算、后者从防抖到期起算）。本 change 按字面实现（200ms 防抖、计算亚毫秒）；若实测手感过钝，调窗口常数是纯参数改动——但「防抖 200 毫秒」是规格 SHALL，任何改动必须先改规格，不静默偏离。

### D4 七项能力的实现来源

全部映射内核既有输出：诊断 = check 的 findings（severity 映射：拦截/严重→错误、警告→警告、提示→信息；data 含规则编号与语句指纹，来源 `liannu`，附规则文档链接）；快速修正 = finding 的 suggestion（安全类给 TextEdit、不安全类给 Command）；格式化 = `format_sql` 全文与范围（拿不准的语句零编辑）；悬停 = 函数登记表（类别/是否被当前策略禁止）+ 规则码说明；大纲 = 语句列表（每语句一个符号、CTE 子符号，来自内核 statements/血缘）；语义高亮 = sqlparser 词法面分类关键字/标识符/字符串/注释/数字/函数，full 模式（不声明 delta，合规）、多行 token 允许；内嵌提示 = 每语句复杂度评分与档位（内核 profile），不声明 resolve、一次给全。

### D5 退出条件的度量

- ①200ms：100KB 文档基准（协议回放计时，010 基准机器口径，命令入 benchmarks.md）
- ②内存 ≤2×：50ms×200 增量修改的回放前后 RSS 对拍（脚本化，入 benchmarks.md）
- ③过期禁绝：对抗测试——修改后立即断言旧版本诊断不再出现（版本单调 + 全量替换的协议层证明）
- ④乱序容忍：混排重复请求/未知方法/未初始化请求的消息序列回放——不 panic、每请求恰一条应答、未知方法回「方法不支持」（既有规格 scenario 的机器化）
- 回放语料：协议消息序列 fixtures（lib 与桌面二进制逐字节一致，同时是网页宿主的地基）

### D6 生命周期与退出路径

shutdown → exit → 显式 drop `Connection` 并 join IO 线程（调研实锤：不 drop 即僵尸进程，rust-analyzer #22521）；stdio 断裂按「进程退出」处理（crossbeam 死接收者 panic 语义预先收口：主循环对 send 失败与 channel 断开做显式退出而非裸 panic）；初始化期只接受 initialize（lsp-server 门禁），启动期不做任何阻塞工作（避免客户端判挂死）。

### D7 最小宿主

`editors/vscode/`：`vscode-languageclient 12` + documentSelector `sql`；manifest 声明 `contributes.languages` 与 `liannu-lsp.*` 配置（server.path 覆盖、方言）；配置热转发走 `synchronize.configurationSection`（client 源码核实自动发 didChangeConfiguration），启动参数走 initializationOptions；二进制随 vsix 打包（开发态指向 target/debug），`vsce package` 本地产出 + `code --install-extension` 文档化；扩展代码零判定逻辑（架构测试扫描）。不进市场（已拍板）。

### D8 风险与权衡

- **防抖 200ms 的手感**（D3 张力）——按规格字面实现，调参须先改规格。
- **crossbeam 语义坑**：死接收者 panic、Connection 不 drop 僵尸——生命周期路径显式化（D6），对抗测试覆盖。
- **UTF-16 列换算**：SQL 含非 ASCII（中文注释/字符串）时列偏移易错——边界层单测覆盖（字节↔UTF-16 双向）。
- **语义高亮词法面**：sqlparser tokenizer 与内核方言包的标识符口径须对齐，否则高亮与判定不一致——用方言包的 token 分类做单一来源，不手写关键词表。
