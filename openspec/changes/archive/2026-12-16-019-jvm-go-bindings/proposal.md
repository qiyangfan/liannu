# Proposal

## Why

十入口愿景（blueprint：Rust 库 / C 接口 / Python / Node / WASM / **JVM / Go** / 命令行 / MCP / HTTP / LSP）里 JVM 与 Go 两个绑定是 008 立项、设计已冻结（D6/D7、ADR-0049/0050）却从未实现的两块。翻转条件「作品集偏 Java/Go 岗」于 2026-12-16 成立（owner 本职是 Java 工程师，Java 是大厂后端第一主力、Go 是热门第二方向），且底座刚刚齐备：018 把 C ABI 升到版本 2（interpret/explain 迁移完成）、全部契约与逐字节回放语料就位——现在补齐两入口，恰好完成「一个内核、多个入口逐字节一致」的闭环。

## What Changes

- **C 接口加式扩展**（底座）：新增策略/目录句柄（`liannu_policy_new/free`、`liannu_catalog_new/free`）、引擎选项构造（`liannu_engine_new_options`，max_depth/max_length）与七个操作的带策略/带目录变体（`liannu_check_policy`、`liannu_guard_policy`、`liannu_format_policy`、`liannu_analyze_policy`、`liannu_interpret_policy`、`liannu_lineage_policy`；`liannu_explain` 已存在）；现有函数签名一律不动，`liannu_abi_version()` 保持返回 2（只加不减，非破坏性）。
- **c-abi 规格对账（MODIFIED）**：主规格仍描述 008 时代未实现的富接口（ABI 版本 1、长度前缀输入、`liannu_lint`/`liannu_dialects`/`liannu_rules` 等）——按 018 后的真实接口面改写：NUL 结尾 JSON 输入、实际错误码集、版本 2 与加式扩展语义。
- **`liannu-java`（JVM 绑定，FFM）**：`java.lang.foreign`（最低 JDK 22，不开预览特性），`Engine`/`Policy`/`Catalog` 实现 `AutoCloseable`，结果类型为由契约生成的不可变记录类，异常层级与 C 错误码一一对应，多线程逐字节一致。
- **`liannu-go`（Go 绑定，cgo）**：`NewEngine`/`NewPolicy`/`NewCatalog` + 七个操作方法，结构体由契约生成，每类结果带「原文 JSON」方法；显式 `Close` + `runtime.AddCleanup` 兜底（最低 Go 1.24）；`*liannu.Error` 带错误码。
- **类型生成器入库**：`gen_java_types`（Schema → Java 记录类）与 `gen_go_types`（Schema → Go 结构体）两个 Rust example，产出入库，CI 同步守卫（沿 `gen_ts_types`/`header_sync` 模式）。
- **全入口回放门禁接入两入口**：JVM 与 Go 各自回放一致性语料（`corpus/` 1979 案，带 policy 与 limits）与计划语料跨入口 27 案（`corpus/plans/`），输出与冻结期望逐字节一致；并发一致性用例（虚拟线程 / goroutine）。
- **CI 与门禁**：新增 `jvm-go-bindings` 工作流（构建 cdylib → JVM/Go 测试矩阵）；AGENTS.md 门禁清单补两行入口命令。
- **文档**：ADR-0049/0050 在语言绑定域篇落篇 + 追记 ADR-0082（C 面 019 扩展与规格对账）；README 语言矩阵、`docs/versioning.md` 登记绑定面；CHANGELOG 记入未发布段（**不预设版本号**）。
- 非目标（沿 008 既定）：.NET 绑定不做；JNI/JNA 不做（FFM 既定）；Go purego 不做；`liannu_lint`/`liannu_dialects`/`liannu_rules` 三个 C 函数不在本变更范围（规格对账时从接口清单移除，方言清单走 CLI/MCP/绑定面已有渠道）；REPL/watch 不做；不预设发布版本号。

## Capabilities

### New Capabilities

（无——`jvm-binding` 与 `go-binding` 能力已随 008 归档同步进主规格，本变更是实现与既有需求的修订。）

### Modified Capabilities

- `c-abi`: 「接口清单与版本」「参数与结果都是 JSON 文本」「错误码固定七种」三条 requirement 对账到 018 后的真实接口面，并纳入 019 的加式扩展（策略/目录/选项句柄与七个操作的带策略变体）；版本语义改为「破坏性迁移升版本（当前 2），加式扩展不升」。
- `jvm-binding`: 「接口面与资源释放」枚举 018 命名下的七个操作（判定/放行/格式化/静态审核/解释/血缘/计划分析）并纳入 `Catalog`；「异常与 C 接口的错误码一一对应」对齐实际错误码集；「输出与向量一致」改为回放一致性语料 + 计划语料（向量集 `conformance/vectors.jsonl` 尚未生成，回放门禁以冻结语料为准）。
- `go-binding`: 同 `jvm-binding` 的三处对齐（接口面枚举、错误码对齐、语料回放口径）。

## Impact

- **代码**：`crates/liannu-c`（垫层扩展，unsafe 面增大，逐处不变量注释 + sanitizer/Miri 口径沿 010）；新增顶层 `java/`（Maven 项目 `liannu-java`）与 `go/`（Go 模块 `liannu-go`）；`crates/liannu/examples/` 两个新生成器；`crates/liannu/tests/` 两个同步守卫。
- **构建/CI**：JVM 测试需先 `cargo build -p liannu-c --release` 产 dylib（沿 import_guard 依赖 wasm-pack 产物的先例）；Go 测试需 cgo + 同一 dylib；新工作流 `jvm-go-bindings.yml`；现有工作流不受影响（C 面纯加式，`header_sync`/`contracts_sync`/`ts_types_sync` 照常）。
- **发布面**：`liannu-java` 平台 jar 上 Maven Central 需要 owner 账号（外部依赖，**待确认**；未授权前产物只入库不发平台）；`liannu-go` 按仓库路径引用，无注册表动作。版本号不预设，按 `docs/versioning.md` 与发布安排。
- **门禁**：全入口回放从「登记九入口」变为「实际可跑十入口」（JVM/Go 补齐后，.NET 走 P/Invoke 说明不由本仓实现）。
