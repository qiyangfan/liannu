# 全量评审修复轮（2026-12-26）

日期：2026-12-26。范围：wt/bindings 合入 main（379a90d）之后工作树上的 45 文件变更集
（+1598/−919）连同其触发的全仓复查。本轮为变更集评审模式 + 修复闭环：识别 8 项真实
缺陷/风险，全部修复并验收。

## 审查结论

绑定层合入后的工作树存在两处「LSP 私有副本偏离内核」类缺陷（quickfix 机械改写、
函数禁用判定各自为政）与一处「五模型信封管线五处复制」的结构性重复，均已按根因
修复：判定逻辑收敛回内核单点，LSP/CLI/Python/MCP 只做调用。修复后 72 个测试目标
全绿，覆盖率 87.42%（下限 71），对外契约除两条记入须知项的统一化外零变化。

## 问题清单（三要素）

1. **缺陷**｜`crates/liannu-lsp/src/lib.rs`（原 `mechanical_count_fix`）｜quickfix
   在 LSP 里私有一套 COUNT(1)→COUNT(*) 机械改写，与内核 autofix 语义脱钩：内核
   判定不安全的不改，LSP 却照改。｜删除私有实现，代码动作改由内核
   `advisory.fix` 驱动（`FixCategory::Safe` 过滤、`fix.replacement`、字节偏移
   取代行号估算）。
2. **缺陷**｜`crates/liannu-lsp/src/lib.rs` hover 判定（原私有 `forbids` 逻辑）｜
   函数禁用判定在 LSP 里复刻了一份 Policy 语义（Deny/Strict 两臂 + 大小写折叠），
   策略语义演进时必然漂移。｜`Policy` 新增公开方法 `forbids_function(&self,
   name: &str) -> bool`（`crates/liannu/src/policy.rs:828`，内部转调
   `forbid_func`），LSP 一行委托。
3. **风险**｜CLI（`crates/liannu-cli/src/lib.rs:1482`）与 LSP
   （`crates/liannu-lsp/src/lib.rs:261`）各自解析首行方言声明，两处实现已出现
   行为差（空声明 CLI 视同无声明、LSP 报错）。｜内核单点 `Dialect::from_first_line`
   （`crates/liannu/src/dialect/mod.rs:150`），两入口共用；空声明统一按报错
   （须知项 ①）。
4. **风险**｜`crates/liannu-cli/src/lib.rs`（原 `parse_policy_test_dialect`）｜
   只剩一个调用方的测试辅助函数，随 `from_first_line` 收敛后成为死代码。｜删除。
5. **缺陷**｜`crates/liannu/src/envelope/mod.rs` 五模型入口 + Python 门面五入口 +
   MCP｜mongo/es/redis/memcached/milvus 各自 `parse_input` + `analyze` 两步序列在
   三个绑定层重复五遍，输入闸门顺序靠约定不靠类型。｜内核新增
   `envelope::analyze_model`（`crates/liannu/src/envelope/mod.rs:619`，配套
   `gate_input`/`InputGateError`/`verdict_for`，:309/:319/:335），Python 门面
   （`crates/liannu-python/src/lib.rs:345` 起）与 MCP `check_model` 全部改走单点。
6. **风险**｜`crates/liannu/src/engine.rs`｜引擎查找表构造逻辑内联在 engine.rs，
   CLI/server 各自重建。｜下沉 `engine_table()`（`crates/liannu/src/engine.rs:58`，
   返回 `BTreeMap<String, Engine>`），调用方一行获取。
7. **风险**｜`crates/liannu-cli/src/lib.rs:1110`｜`read_bounded_bytes` 私有，
   server/LSP 无法复用有界读取，各有裸读路径隐患。｜转 `pub`；仓内有界读取统一
   走此函数。
8. **缺陷**｜`crates/liannu/src/mongo/mod.rs:570/:664`｜`as_int` 名不副实：实现按
   Extended JSON v2 语义接受 int/long/Int32/Int64 全谱。｜改名 `as_extended_int`。
9. **缺陷**｜`crates/liannu/src/redis/mod.rs:502`｜destructive 判定靠手抄名单，
   与官方元数据无对账渠道，漏登记即漏拦截。｜命令元数据走生成登记表
   `crates/liannu/src/redis/commands_data.rs`（生成物，来源 Redis 8.12 官方
   per-command JSON；`cargo run -p liannu --example gen_redis_commands` 重生成），
   `entry.destructive` 即判定数据单点。

附带同批入库（非缺陷，结构性收敛）：`advisory.rs` 以 `RuleRun`/`RuleRunCtx`
（:107/:111）+ `run_sem/run_cnt/run_sty/run_mig`（:2714 起）+ `implemented()`
方法（:149）替代 `IMPLEMENTED_RULES` 白名单常量——实现状态改为结构事实（有 run
臂即已实现），#38 轮「白名单虚标 10 条」一类缺陷从根因消除；16 方言包补
`client_delimiter_directive`/`dml_limit_supported` 两布尔事实
（`crates/liannu/src/dialect/pack.rs:203/:206`，缺省 false）;server 错误体统一
`coded_error` 带 `code` 字段（`crates/liannu-server/src/main.rs:361/:364`，
须知项 ②）；`lineage_stage` 下沉 `crates/liannu/src/lineage.rs:274`
（`engine.rs:935` 委托）；`.github/workflows/jvm-go-bindings.yml` 注释日期勘误
（JDK 22 停更实为 2024-09-17）。

## 须知项（自行裁决的行为统一）

1. 首行方言声明空声明（`-- liannu:dialect=`）原 CLI 视同无声明、LSP 报错；统一为
   两入口均报错。影响面：CLI 老脚本传空声明会从「静默继续」变报错；纠正方式 =
   补齐方言名。
2. server 错误响应体统一增加 `code` 字段（测试只钉状态码与错误码，客户端兼容）。
3. 方言名大小写不敏感（`Dialect::from_name` 折叠比较）沿用 #38 轮既定口径。

## 验收证据（2026-12-26 实测）

fmt --check 过；clippy --all-targets -D warnings 零警告；`cargo test --locked`
72 target 全绿；llvm-cov 87.42%（--fail-under-lines 71）；machete/deny 过；
liannu 与 liannu-lsp lib 在 wasm32-unknown-unknown 编译过；语料回放
（corpus/envelope/autofix/workload/mongo/es/redis/milvus/memcached/mapper/
contracts_sync/ts_types_sync）逐字节一致。`git diff --stat` 45 文件无混入。
