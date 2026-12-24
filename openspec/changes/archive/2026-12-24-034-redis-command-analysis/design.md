# Design

## Context

核心库已有两个非 SQL 文本分析先例可抄：`explain`（query-plan-analysis/1）与 `workload`（workload-analysis/1）——独立 `pub mod`、自由函数入口、`parse_input` 边界校验、自己的报告类型（只嵌 `contract_version`）、自己的语料族（`corpus/<kind>/{cases,expected}.jsonl` + `gen_<kind>_corpus.rs` + `<kind>_replay.rs`）。Redis 侧的官方元数据证据源与规则骨架见 research.md。`serde_json` 已是核心库依赖；登记表是静态代码表，运行时零 IO。

## Goals / Non-Goals

**Goals:**

- `redis/` 模块：输入类型、命令登记表、六条规则、外壳化报告。
- 登记表生成管线：从官方 commands.json（≤7.2 快照）+ 8.x per-command JSON 生成静态表，人工甄别后入库。
- 语料族 + CLI 子命令 + 契约 schema，门禁全绿。

**Non-Goals:**

- 不做 Lua 语义分析（只报执行面与词法事实）；不做大键/热键/TTL 实值判定（运行时观测）；不扩 policy 契约（无阈值类规则）；不做 Valkey 判定分支（注记只展示）。

## Decisions

### D1 模块与入口

`crates/liannu/src/redis/`（内部 `pub(crate)`），门面经 `lib.rs` 暴露 `redis` 模块与入口函数 `redis::analyze(input: &RedisInput) -> ModelReport`——沿用 explain/workload 的自由函数口径，不挂到 SQL `Engine`。`RedisInput` 含来源声明（product、declared_version）与命令数组；`parse` 失败走 ERROR 报告（不 panic、不拒绝产出），与 031 三态口径一致。

备选：挂 `Engine` 方法——否决：`Engine` 是 SQL 方言专属（构造即绑方言），非 SQL 先例（explain/workload）均为自由函数。

### D2 命令登记表：生成 + 甄别 + 入库

静态表 `src/redis/commands_data.rs`，由 `examples/gen_redis_commands.rs` 生成：消费随仓冻结的官方元数据快照（commands.json ≤7.2 + 8.x per-command JSON 增补，存 `corpus/redis/metadata/` 作生成输入，生成物入库、快照入库），每条登记含：命令名、arity、flags（官方 20 个）、复杂度类别（fast=O(1) 常数级 / scaled=以元素数为变量 / unspecified）、ACL 类别注记（@admin/@dangerous/@slow/@blocking）、`OfficialCommandMetadata` 等级与固定到 Redis 8.12 per-command JSON 的来源 URL。该等级表示登记依据为版本化官方机器可读元数据，复杂度带按 complexity 推导；不复用 ADR-0010 SQL 方言 A/B 级。`redis::command_registry_entry` 提供大小写不敏感的单条查询。生成后人工甄别再冻结（同 mapper 语料重生成纪律）；`DESTRUCTIVE`/`DANGEROUS` 撞名禁用，破坏性类别自命名。

规则判定优先读登记表类别与官方复杂度；少数需要参数形状的规则（区间端点、SET 过期选项、脚本命令和破坏性管理命令）按显式命令语义分支。新增登记命令可复用元数据类别，新增形状语义则需增加对应规则用例。

### D3 拦截码与判定

六个拦截码：`KEYSPACE_SCAN`、`UNBOUNDED_READ`、`DESTRUCTIVE_COMMAND`、`ADMIN_COMMAND`、`SCRIPT_EXECUTION`、`NO_EXPIRY_WRITE`，外加 `UNKNOWN_COMMAND`（fail-closed 兜底）。severity 全部 block（关卡口径）；模型 finding 类型自定义（`RedisFinding`，code 为封闭枚举，message 渲染英文、含官方口径措辞），不复用 SQL `Finding`（其 `Code` 是 SQL 固定码表）。无阈值类规则：UNBOUNDED_READ 只按官方复杂度类别与区间/选项形态判定（`LRANGE 0 -1` 形态可静态判定），键数扇出只作事实字段（`key_count`），不设上限。

### D4 输入编码与命令解析

输入 JSON 数组 → `RedisInput`；命令名 ASCII 大小写折叠归一；参数一律字符串（数值参数也是 RESP bulk string）。arity 校验用登记表 arity 字段（负数=最小个数）；arity 不合 → ERROR 报告（稳定错误码 ARITY_MISMATCH）。inline/对象形态 → ERROR（稳定错误码 INPUT_FORMAT）。

### D5 语料

`corpus/redis/{cases.jsonl,expected.jsonl}` + `examples/gen_redis_corpus.rs` + `tests/redis_replay.rs`（逐字节比对 `to_canonical_json`）；期望只嵌 `contract_version`（"model-envelope/1" + 模型负载契约标识），不嵌引擎版本。语料覆盖：六码各一拦截一放行 + UNKNOWN_COMMAND + 两类 ERROR + Valkey 声明不改变判定的对照样例。

### D6 CLI 与契约

CLI 子命令 `redis`（`Command` enum 增变体 + `run_redis`）：文件或 stdin 读入，输出外壳规范 JSON，退出码 0（PASS）/1（BLOCKED 或 ERROR）/2（用法错误）——沿用 check 语义。契约：`RedisInput`/`ModelReport` 登记 `gen_contracts.rs`，`contracts_sync.rs` 增断言；JS/Python 类型桩在 037 接线时补（本变更不跨 ABI）。

### D7 记账

ADR-0087 篇末增补：Redis 契约落地（输入形态、登记表证据链、六码边界、Valkey 三态注记口径）；AGENTS.md 门禁清单增 `redis_replay` 行；blueprint 第 15 节 Redis 状态更新。

## Risks / Trade-offs

- [登记表漏登 8.x 新命令] → fail-closed 兜底（UNKNOWN_COMMAND 拦截），漏登不会放行；生成管线可重跑甄别。
- [UNBOUNDED_READ 对合法大集合读误拦] → 关卡哲学（AI 生成的无界读默认拒绝）+ 报告给出定界改写建议（LRANGE 区间/HMGET 字段/SCAN 游标）；调用方按需绕开（走自己的客户端直连不经关卡）。
- [SET 无 TTL 对非缓存键误拦] → 同上；NO_EXPIRY_WRITE 的 message 写明这是缓存无界增长的结构事实而非必然缺陷。
- [flags/ACL 快照漂移] → 快照文件入库 + 来源与版本标注 + 重生成管线，登记表可复现。

## Migration Plan

1. 模块 + 登记表生成 + 六规则（测试先行）→ 语料冻结 → CLI → schema → 门禁 → validate。
2. 036/037 接线 MCP/HTTP/绑定（各自变更）。
3. 回退：新增模块整体下线，SQL 主干零触碰。

## Open Questions

（无——输入形态、码表、语料口径均已定。）
