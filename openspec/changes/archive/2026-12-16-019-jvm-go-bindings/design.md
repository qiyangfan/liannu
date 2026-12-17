# Design

## Context

008 已把「契约先行、逐字节一致、入口不藏逻辑」的骨架定死（D1），并给 JVM/Go 写好了 D6/D7 与 ADR-0049/0050 的结论；但当时只落地了 C/Python/Node/WASM。018 之后底座变了三件事：C ABI 升到版本 2（interpret/explain 迁移）；c-abi 主规格停留在 008 时代未实现的富接口（ABI=1、长度前缀、`liannu_lint`/`liannu_dialects`/`liannu_rules`），与实现脱节；语料侧新增了计划语料（`corpus/plans/`，跨入口 27 案）。C 接口现状是精简面：`engine_new/check/check_safe/interpret/explain/version/abi_version`，策略跟随引擎方言、限额不可调——语料回放（用例带 policy 与 limits）在它上面跑不了，这是 019 要先补的地基。

## Goals / Non-Goals

**Goals:**

- JVM 与 Go 两入口跑同一份语料（`corpus/` + `corpus/plans/` 跨入口案），输出与冻结期望逐字节一致——conformance 规格「全入口回放一致」场景里点名的九入口全部实际可跑。
- 绑定接口面与其余绑定同构：七个操作（check/guard/format/analyze/interpret/lineage/explain），类型由契约生成，不手写第二遍。
- C 面扩展只加不减：既有调用方（.NET P/Invoke 说明、社区接入）零破坏。
- c-abi 规格与实现对账，消灭「规格描述一个不存在的接口」的债。

**Non-Goals:**

- 不做 .NET 绑定（008 既定，P/Invoke 说明已覆盖）。
- 不实现 `liannu_lint`/`liannu_dialects`/`liannu_rules` 三个 008 计划函数（方言/规则清单已有 CLI、MCP、各绑定渠道；从 c-abi 接口清单里移除即对账）。
- 不动 ABI 版本（加式扩展），不引入长度前缀传参改造。
- 不预设发布版本号；Maven Central / 平台 jar 的**发布**动作不在本变更（账号是外部依赖）。
- REPL/watch、Electron 矩阵、WASI 组件：维持 2026-12-15 拍板的不做。

## Decisions

决策在 apply 阶段沉淀为 `docs/adr/ADR-0044`（语言绑定域篇）追记：ADR-0049（JVM/FFM）与 ADR-0050（Go/cgo）按 008 冻结结论落篇并补 019 的实施差异，另追 ADR-0083（C 面 019 扩展与规格对账；编号避开 021 autofix 已占用的 0082）。

### D1 C 面扩展：句柄 + 带策略变体，全部加式（ADR-0082）

```
liannu_policy_new(dialect, policy_json)  → 句柄      liannu_policy_free(句柄)
liannu_catalog_new(dialect, catalog_json) → 句柄     liannu_catalog_free(句柄)
liannu_engine_new_options(dialect, options_json) → 句柄   （options：{"max_depth":n|null,"max_length":n|null}）
liannu_check_policy(engine, policy, sql, out)
liannu_guard_policy(engine, policy, catalog, sql, out)
liannu_format_policy(engine, policy, sql, options_json, out)
liannu_analyze_policy(engine, policy, sql, out)
liannu_interpret(engine, sql, out)【018 已有，默认策略】
liannu_interpret_policy(engine, policy, catalog, sql, out)
liannu_lineage_policy(engine, policy, sql, out)
liannu_explain(plan_input_json, out)【018 已有】
```

- **命名后缀 `_policy` 表示「接收策略句柄」**，不重载、不隐藏既有函数；`catalog` 参数传空指针表示「无目录」（内核允许 catalog 为 None）。
- **参数与返回都是 NUL 结尾 JSON**（沿 018 现状，规格对账为「与长度前缀语义等价」：JSON 文本控制字符已转义，不含裸 NUL）。
- **错误码沿用实现的七值枚举**（`0` 成功 / `1` 无效参数 / `2-4` 报告级保留码，不作失败返回 / `5` 策略错误 / `6` 内部错误），规格按此改写；`policy_json` 不合法 → 空句柄（不是 panic）；所有新入口过 `catch_unwind`。
- *备选*：把 C 面一步补到 008 D2 的完整形态（length-prefixed + lint/dialects/rules + ABI 3）——工作量大、破坏既有调用方、且那三个函数没有消费方；不取。

### D2 JVM：FFM + 记录类生成器 + 平台 jar（ADR-0049 落篇）

- **FFM（`java.lang.foreign`，JDK 22 正式）**：`Arena` 管理每次调用的临时下行参数，`Linker.downcallBind` 绑 C 函数；`Engine`/`Policy`/`Catalog` 实现 `AutoCloseable`，`close` 释放原生句柄，`IllegalStateException`（已关闭）优于崩溃。文档与测试均带 `--enable-native-access=ALL-UNNAMED`（JDK 24+ 的受限方法警告口径写进须知）。
- **记录类由契约生成**：`gen_java_types` example 读 `contracts/*.schema.json`，产出到 `java/src/main/java/.../gen/`（*Records.java 按契约分文件），CI 守卫重生成一致。Schema 子集（008 D1 的七种形态）直接映射 record + `List<T>` + `Optional` 用 nullable 引用（不用 `java.util.Optional` 字段——Jackson 反序列化友好性差，用可空引用 + 文档声明）。
- **JSON**：Jackson（反序列化到记录类、序列化不做逐字节承诺）；逐字节比较一律走 C 层返回的原文文本。
- **原生库加载**：开发/CI 用 `System.load` 指向 `target/release/` 里的 cdylib（路径经环境变量 `LIANNU_NATIVE_LIB` 注入）；分平台 jar（`liannu-java-native-linux-x86_64` 等）作为发布形态入库骨架，Maven Central 上传**待 owner 账号**（发布动作不在本变更）。
- **错误映射**：`1`→`LiannuInputException`、`5`→`LiannuPolicyException`、`6`→`LiannuException`（基类 `LiannuException extends RuntimeException`？不——用受检例外会污染 API；沿 008 表但基类为 `RuntimeException`，设计定案写进 ADR-0049）。报告级条件（解析失败/超限）不抛异常。
- **最低 JDK 22**；本机 mise Temurin 25 直接可验，CI 矩阵跑 JDK 22 与 25 两档。

### D3 Go：cgo + 结构体生成器 + AddCleanup 兜底（ADR-0050 落篇）

- 模块目录 `go/`，`go.mod` 模块路径 `github.com/qiyangfan/liannu/go`；`#cgo` 直连 cdylib（`LIANNU_LIB_DIR` 环境变量 → `#cgo LDFLAGS` 由 go:generate 生成或文档写明 `CGO_CFLAGS`/`CGO_LDFLAGS_ALLOW` 注入法）。
- **结构体由契约生成**：`gen_go_types` example 产出 `go/types_gen.go`（结构体 + json tag 与 JSON 字段名一致）；每类结果带 `Raw() string`（C 层原文），`json.Marshal` 重新序列化不承诺逐字节（Go 标准库转义 `<`/`>`/`&`，文档写明）。
- **资源**：显式 `Close()`（`sync.Mutex` 防重入）+ `runtime.AddCleanup` 兜底（Go ≥ 1.24）；`Close` 后调用返回 `*liannu.Error{Code:"input", Message:"engine is closed"}`。
- **错误**：`*Error{Code, Message string}`，`Code ∈ {input, policy, internal}` 对齐 D1 错误码。
- **cgo 纪律**：C 字符串一律 `C.CString`/`C.GoString` 换界；句柄是 `unsafe.Pointer` 只在绑定层出现，不泄漏到生成类型；单测覆盖 sanitizer 口径（`go test -c` 后 dylib 侧由 cargo 侧 sanitizer 覆盖，Go 侧做泄漏计数用例）。

### D4 语料回放与并发用例

- JVM：JUnit 5 + Maven Surefire；回放 `corpus/cases/*.jsonl` + `corpus/expected.jsonl`（1979 案，经 `liannu_check_policy`）与 `corpus/plans/cases.jsonl` 跨入口 27 案（经 `liannu_explain`，与 `crates/liannu-node/test/replay.test.mjs` 同清单口径：带 `plan003_ratio_min` 的 4 案排除）；虚拟线程并发用例（`Executors.newVirtualThreadPerTaskExecutor`）跑同一批输入，断言与串行逐字节一致。
- Go：`go test`；同一份语料（读仓库相对路径 `../corpus/`）；100 goroutine 并发用例；一万个引擎不 Close 的泄漏计数用例（句柄释放计数由 AddCleanup 触发——测试给足 GC 机会 `runtime.GC()`）。
- 语料路径与装载逻辑不做第二份实现：两端各自读同一批 JSONL 文件（装载是入口层便利，不违反「入口不藏逻辑」——不设默认值、不做回退）。

### D5 CI 与门禁接线

- 新工作流 `.github/workflows/jvm-go-bindings.yml`：job 步骤 = checkout → rust toolchain → `cargo build -p liannu-c --release` → setup-java（Temurin 22 与 25 两档矩阵）→ `mvn test`；setup-go 1.24.x → `go test ./...`（矩阵 linux-x64 + macos-arm64；Windows cgo 需 mingw，记须知不阻塞）。
- AGENTS.md 门禁清单补两行：`mvn -q -f java/pom.xml test`（前提 `cargo build -p liannu-c --release`）与 `go test ./...`（go/ 目录，前提同上）。
- 全仓门禁不回退：`cargo test --locked` 新增 `java_types_sync`/`go_types_sync` 守卫（沿 `ts_types_sync` 模式）；`header_sync` 因 C 面扩展自然更新。

## Risks / Trade-offs

- [FFM 受限方法在 JDK 24+ 无 `--enable-native-access` 时告警/拒绝] → 文档与测试都带该参数；行为写进须知，不算缺陷。
- [平台 jar 骨入入库但 Maven Central 未上传] → 本变更交付「可从源码构建并跑通一切」的形态；发布是 owner 授权后的独立动作（release-engineering 口径）。
- [cgo 把交叉编译复杂度带给 Go 使用方] → 008 已权衡（purego 备选被拒：运行时找库分发更复杂）；文档写清 `CGO_ENABLED=1` 与交叉编译做法。
- [生成器吃不下 Schema 超集] → 契约 Schema 若出现子集外形态，`contracts_sync` 先红；修法是收窄 Rust 类型写法，不给生成器加特例（008 D1 原则）。
- [两份语料装载逻辑漂移] → 回放期望以冻结 JSONL 为唯一事实；CI 双入口同批跑，漂移当场红。
- [C 垫层 unsafe 面增大] → 沿 010 口径：逐处 Safety 注释、sanitizer/Miri 用例覆盖新入口；垫层代码量仍控制在几百行。
