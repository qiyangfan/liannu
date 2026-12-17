# Tasks

## 1. C 接口加式扩展（底座）

- [x] 1.1 `crates/liannu-c`：`liannu_policy_new(dialect, policy_json)` / `liannu_policy_free`、`liannu_catalog_new(dialect, catalog_json)` / `liannu_catalog_free`——不合法文本返回空句柄；每处 unsafe 写明不变量
- [x] 1.2 `liannu_engine_new_options(dialect, options_json)`：`{"max_depth":n|null,"max_length":n|null}`，缺省字段走 `EngineOptions::default()`；既有 `liannu_engine_new` 行为不变
- [x] 1.3 七个操作变体：`liannu_check_policy`、`liannu_guard_policy`、`liannu_format_policy`、`liannu_analyze_policy`、`liannu_interpret_policy`、`liannu_lineage_policy`（catalog 空指针=无目录）；全部经 `catch_unwind`，输出经 `liannu_string_free`
- [x] 1.4 单元/集成测试：每新函数一组正反用例（空指针、未登记方言、非法 JSON、非法 UTF-8、与 Rust 库逐字节对照）；`liannu_abi_version` 保持 2 断言
- [x] 1.5 重跑 `gen_contracts`+`gen_header`（cbindgen），`header_sync`/`contracts_sync` 绿；sanitizer 用例覆盖新入口（010 口径）

## 2. 类型生成器入库

- [x] 2.1 `crates/liannu/examples/gen_java_types.rs`：读 `contracts/*.schema.json` → `java/src/main/java/.../gen/` 记录类（七种 Schema 形态：object/string/integer/boolean/array/enum/$ref）
- [x] 2.2 `crates/liannu/examples/gen_go_types.rs`：同输入 → `go/types_gen.go` 结构体（json tag = JSON 字段名）
- [x] 2.3 `crates/liannu/tests/java_types_sync.rs` 与 `go_types_sync.rs`：重生成逐字节一致守卫（沿 `ts_types_sync` 模式）
- [x] 2.4 生成结果入库；若契约 Schema 出现子集外形态，收窄 Rust 类型写法而不是给生成器加特例

## 3. liannu-java（FFM 绑定）

- [x] 3.1 `java/` Maven 项目骨架：pom（JDK 22 release、JUnit 5、Jackson 依赖、`--enable-native-access=ALL-UNNAMED` 注入 Surefire），`LIANNU_NATIVE_LIB` 加载器（按平台挑 jar 内库 / 开发态直指 `target/release/`）
- [x] 3.2 `Engine`/`Policy`/`Catalog`（AutoCloseable，重复 close 不出错，关闭后调用得明确异常）+ FFM 下行绑定与 `Arena` 临时内存管理
- [x] 3.3 七个操作方法 + 异常层级（`LiannuException`/`LiannuInputException`/`LiannuPolicyException`，RuntimeException 系），错误码 1/5/6 映射
- [x] 3.4 一致性语料回放测试（1979 案逐字节，含策略与限额）+ 计划语料跨入口 27 案回放
- [x] 3.5 虚拟线程并发一致用例；JDK 22 与 25 各跑一遍回放（本机 Temurin 25 + CI 22/25 矩阵）
- [x] 3.6 分平台原生 jar 骨架（`liannu-java-native-<os>-<arch>`，可选依赖声明）；Maven Central 上传登记为待确认（owner 账号）——**完成口径：jar 骨架与平台装载就位；Maven Central 发布待 owner 账号（发布动作不在 019）**

## 4. liannu-go（cgo 绑定）

- [x] 4.1 `go/` 模块骨架：`go.mod`（`github.com/qiyangfan/liannu/go`，go 1.24）、cgo 头与 `LIANNU_LIB_DIR` 链接口径、`CGO_ENABLED=0` 时明确报错文案
- [x] 4.2 `NewEngine`/`NewPolicy`/`NewCatalog` + `Close` + `runtime.AddCleanup` 兜底；关闭后使用返回 `*Error{Code:"input"}`
- [x] 4.3 七个操作方法 + `*Error{Code,Message}`（input/policy/internal）+ 每类结果的 `Raw() string` 原文方法
- [x] 4.4 一致性语料回放测试 + 计划语料跨入口 27 案回放（读 `../corpus/`）
- [x] 4.5 并发一致用例（100 goroutine）；一万个引擎不 Close 的泄漏用例（AddCleanup + `runtime.GC()`）
- [x] 4.6 文档：cgo 开启与交叉编译做法、`json.Marshal` 不承诺逐字节的须知

## 5. 门禁与 CI 接线

- [x] 5.1 新工作流 `.github/workflows/jvm-go-bindings.yml`：build cdylib → JVM（JDK 22/25 矩阵）→ Go（1.24.x）；矩阵 linux-x64 + macos-arm64，Windows 记须知——**本机 macos-arm64 已实测绿；CI 首跑以工作流为证**
- [x] 5.2 AGENTS.md 门禁清单补两行（`mvn -q -f java/pom.xml test`、`cd go && go test ./...`，注明 cdylib 构建前提）
- [x] 5.3 全仓既有门禁不回退：`cargo fmt/clippy/test --locked/machete/llvm-cov/deny`、wasm32 双 check、1.98.1 workspace check、既有五入口语料回放全绿

## 6. 文档与规格收尾

- [x] 6.1 ADR-0044 域篇追记：ADR-0049（JVM/FFM，含 019 实施差异）、ADR-0050（Go/cgo）、ADR-0082（C 面 019 扩展与 c-abi 规格对账）
- [x] 6.2 README 语言矩阵与接入示例（Java 22+ 与 Go 1.24+ 各一）；`docs/versioning.md` 登记绑定面与 ABI 加式扩展语义
- [x] 6.3 CHANGELOG 未发布段记入两绑定与 C 面扩展（不写版本号）
- [x] 6.4 `openspec validate 2026-12-16-019-jvm-go-bindings --strict --no-interactive` 通过；工作树只含本变更允许的文件

## 7. 明确不做（登记即归档口径）

- [x] 7.1 .NET 绑定、JNI/JNA、purego、`liannu_lint`/`liannu_dialects`/`liannu_rules` C 函数：本变更不做，理由已在 proposal/design 登记为 Non-Goals
