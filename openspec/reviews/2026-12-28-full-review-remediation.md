# 全量评审修复轮（2026-12-28）

日期：2026-12-28。范围：整个仓库当前源码、工作区已有改动、契约、语料、各语言绑定、
Playground 与 CI 工作流，并追溯 `91c185a` 至 `0bb1c8d` 的 90 条提交记录。本轮为
全仓评审 + 直接修复闭环：确认缺陷全部修复并跑完本地门禁与各语言回放；对外契约
扩展与 CI 修改按 owner 授权执行。

## 审查结论

确认并修复的问题集中在安全判定的放行边界、数值范围与精度、并发句柄生命周期、
协议行为、映射器结构完整性以及跨入口契约一致性。另确认计划分析阈值只存在于命令行，
导致其余入口无法启用 `PLAN.003`；按 owner 要求把阈值收进共享 `PlanInput` 入参，
删除各入口临时跳过逻辑与 `expected-default.jsonl`。

结构性检查未强行套用 GoF 设计模式：已证实问题都落在明确责任点，直接修正根因或
删除重复特判比增加抽象更小、更清晰。未新增模式框架；采用显式结果类型（mapping
expand completeness）、单一共享入参、共享门禁清单等替代方案。

## 问题清单（位置 · 根因 · 修法）

### 高

1. **嵌套子查询中的敏感列可能漏拦**（`crates/liannu/src/columns.rs`、`resolve.rs`）。
   解析器未给普通表达式子查询建立独立作用域，内外同名列可能被判为歧义；列级规则
   遇到歧义直接跳过，构成安全放行缺口。修法：普通子查询建立独立作用域并保留相关
   子查询向上查找；歧义列引用按 fail-closed 拒绝。回归测试见
   `crates/liannu/tests/column_permissions.rs`、`query_understanding.rs`。
2. **工作负载超大数值比较溢出后仍可能报告通过**（`crates/liannu/src/workload.rs`）。
   `i128` 系数在数值对齐溢出时跳过阈值比较，但未设置缺口标记，最终状态仍可能是
   `PASS`。修法：溢出导致无法比较时设置缺口标记，使结果至少为 `BLOCKED`；同步
   修正十进制输入边界解析。
3. **Node/WASM 对象接口静默舍入大整数**（`crates/liannu-node/src/lib.rs`、
   `crates/liannu-wasm/src/lib.rs`）。JavaScript `number` 不能精确表示超过
   ±9,007,199,254,740,991 的整数，`JSON.parse` 会静默舍入。修法（已授权）：检测到
   不安全系数时返回 `input` 错误并提示改用 `workload_text()`；精确文本接口保持原值。

### 中

4. **Go/Java 并发关闭句柄可能释放后使用**（`go/liannu.go`、Java `Engine`/`Policy`/
   `Catalog`）。取到原生指针后立即解锁，另一线程可关闭并释放句柄。修法：读写锁与
   在途调用保护整个原生调用，关闭等待调用结束；补并发关闭测试。
5. **Go/Java 将 128 位整数缩小为 64 位**（`crates/liannu/examples/gen_go_types/core.rs`、
   `gen_java_types/core.rs` 与生成类型）。契约 `Decimal.coefficient` 为 `i128`，生成
   类型却是 `int64`/`long`。修法（已授权）：Go 使用 `big.Int`，Java 使用
   `BigInteger`，更新生成器、生成类型与回放用例。属于公开结构体字段类型变更。
6. **分享链接解压无大小上限**（`playground/src/share.ts`）。直接一次性解压 URL
   fragment，少量压缩输入可展开成极大内容耗尽浏览器资源。修法：压缩输入与解压
   结果上限均设为 2 MiB，改为分块读取，超限立即取消并拒绝。
7. **CLI 配置查找可越过用户主目录**（`crates/liannu-cli/src/lib.rs`）。显式
   `--root` 高于主目录时查找链经过主目录之外。修法：根目录在主目录之上时截断到
   主目录，补充单元测试。
8. **LSP 协议与配置行为缺陷**（`crates/liannu-lsp/src/lib.rs`、`main.rs`）。声明
   `completionProvider` 却对补全请求返回 `-32601`；未先 `shutdown` 的 `exit` 仍
   成功退出；按文件读取配置未正确继承工作区配置。修法：实现
   `textDocument/completion`（基于解析器关键字目录）；记录 shutdown 状态并按协议
   决定非零退出码；修正每文档配置继承。
9. **mapper include 不完整仍标记已完整分析，且占位符扫描呈平方级耗时**
   （`crates/liannu-mapper/src/expand.rs`、`lib.rs`、`tokens.rs`）。缺失或循环
   include 只报错跳过，完整性没有传回语句；占位符扫描每字符重查全部区间。修法：
   展开结果显式携带完整性状态，缺失/循环时语句和文件标记未完整分析；扫描改为
   顺序线性游标；更新冻结语料期望。
10. **C 工作负载接口空输出指针返回成功**（`crates/liannu-c/src/lib.rs`）。
    `emit_ok` 空指针直接返回 `Ok`。修法：拒绝空 `out_report` 并返回参数错误。
11. **Node 包类型入口指向不存在的文件**（`crates/liannu-node/package.json`）。
    `types` 与发布清单写 `index.d.ts`，实际生成 `binding.d.ts`。修法：统一指向
    `binding.d.ts`，回放测试核对清单与构建命令一致。
12. **HTTP OpenAPI 未描述工作负载请求字段**（`crates/liannu-server/src/main.rs`）。
    请求 schema 留作通用 `object`。修法：登记与解析器一致的 workload 请求 schema
    并补 OpenAPI 输出检查。
13. **契约同步测试未核对全部生成 Schema**（`crates/liannu/tests/contracts_sync.rs`）。
    只逐字节比较部分文件。修法：覆盖生成器产出的全部 Schema，并核对磁盘文件集合
    与生成清单一致。
14. **带阈值的计划语料被所有非 Rust 入口跳过**（`corpus/plans/`、各绑定回放）。
    修法：`PlanInput` 增加 `plan003_ratio_min: Option<u32>`，从 `PlanOptions` 删除；
    CLI/MCP 将参数写入共享入参，HTTP、LSP、C 与各语言绑定读取同一 JSON 信封；删除
    `expected-default.jsonl` 与各入口跳过逻辑，四条阈值语料由全部入口逐字节回放。
15. **性能回退脚本发现基准缺失仍返回成功**（`scripts/bench_regression.py`）。
    修法：候选缺少基线基准时返回非零退出码，新增 Python 单元测试。
16. **CLI 显式方言优先级、配置格式校验和 Python 类型桩**（工作区已有改动复核）。
    显式 `--dialect` 优先于文件头声明；配置数值字段增加范围校验并同步配置契约；
    Python 顶层类型桩补齐公开默认值常量与同步检查。

### 发布与文档

17. **发布流程漏跑 JS/JVM/Go 门禁且部分 Action 使用可变标签**
    （`.github/workflows/release.yml`、`js-bindings.yml`、`jvm-go-bindings.yml`）。
    修法（已授权）：绑定工作流提供 `workflow_call`，发布上传依赖这些门禁；引用
    固定到已核实提交 SHA。
18. **项目要求的模糊测试、变异测试、Miri 与 Kani 未进入自动门禁**
    （新增 `.github/workflows/assurance.yml`、`scripts/kani-gate.sh`、
    `scripts/mutant_score.py`，接入 `gates.yml`）。修法（已授权）：新增每日调度与
    主门禁可调用的安全验证工作流，覆盖五个 fuzz 目标、Miri 回放、Kani 证明、
    改动变异评分与夜间全量变异分片计分。
19. **文档/规格描述已移除能力**（`README.md`、多份 `openspec/specs/*.md`）。
    移除 `dialect_tier` 保留说法、实验档开关描述与旧 schema 白名单口径，与 4.0.0
    实际行为及共享阈值入参对齐。

## 须知项

- 已获授权实施三处对外行为/契约变更：Node/WASM 对象接口拒绝不安全整数；
  Go/Java 128 位系数类型改为大整数；修改 GitHub Actions 工作流。
- 阈值字段使用 `u32`，所有绑定语言可精确表示；`PlanOptions` 不再承载阈值。
- JSON 输出确定性、精确文本接口与普通输入行为保持兼容。
- 改动仅保留在工作树时未执行提交或推送；本轮收官按 owner 指令归档并推送。

## 验收证据（2026-12-28 实测）

- `cargo fmt --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、
  `cargo test --locked --workspace`、`cargo llvm-cov --workspace --summary-only
  --fail-under-lines 71`（87.79%）、`cargo machete`、`cargo deny check`、WASM 目标
  编译检查全部通过。
- Python 重新构建 wheel 后 `PYTHONPATH=python pytest -q python/tests`（2188 项）、
  Node 回放（71 项）、WASM Node/Bun/Deno 回放（各 63 项）、Chromium 浏览器回放
  （2 项）、Go `go test -race ./...`、Java Maven 测试、Playground 测试（7 项）通过。
- 安全门禁：Kani 430 项检查 0 失败；Miri 通过；模糊测试快速运行 2827 次无崩溃；
  `actionlint` 与工作流 YAML 解析通过。
