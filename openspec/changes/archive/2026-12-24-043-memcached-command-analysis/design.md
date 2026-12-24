# Design

## Context

034（Redis 命令分析）提供了完整的模型先例：独立 `pub mod`、自由函数入口、命令登记表、拦截码规则、`corpus/<kind>/` 语料族与 `<kind>_replay.rs`。Memcached 的差异集中在证据源（无机器可读命令元数据，唯一规范源是协议文档）与命令面（更小、大小写敏感、无脚本机制）。官方事实与出处见 research.md。

## Goals / Non-Goals

**Goals:**

- `memcached/` 模块：输入类型、命令登记表、三拦截码 + fail-closed、外壳化报告。
- 登记表：protocol.txt @1.6.47 快照入库作证据锚，人工甄别的静态表。
- 语料族 + CLI 子命令 + 契约 schema + envelope 语料补样，门禁全绿。

**Non-Goals:**

- 不做 value 负载分析；不收二进制协议；不做 stats 子命令全量语义；不扩 policy 契约；不做兼容品声明（15.4 派生规则一核查过：memcached 无需要声明的兼容分叉）。

## Decisions

### D1 模块与入口

`crates/liannu/src/memcached/`（内部 `pub(crate)`），门面经 `lib.rs` 暴露 `memcached::analyze(input: &MemcachedInput) -> ModelReport`——沿用 explain/workload/redis 的自由函数口径，不挂 SQL `Engine`。`MemcachedInput` 含来源声明（product、declared_version）与命令数组；解析失败走 ERROR 报告（不 panic、不拒绝产出），与 031 三态口径一致。备选挂 `Engine`——否决理由同 034 D1。

### D2 命令登记表：快照锚 + 人工甄别 + 入库

静态表 `src/memcached/commands_data.rs`，人工维护（**不建 034 式生成管线**：官方没有 commands.json 式机器可读元数据，protocol.txt 是散文文档，机械解析会比人工甄别更脆）。证据锚入库：`corpus/memcached/metadata/protocol.txt`（@1.6.47 tag 冻结快照）与 `memcached.1`（manpage，-F/-X/-A 服务端开关的出处）。每条登记含：命令名（全小写）、形态类别（storage/retrieval/keyed-arithmetic/flush/admin/keyspace-dump/meta/operator/no-op）、参数形状（arity 最小数、数值参数位、noreply 尾参）、`OfficialProtocolDocument` 等级与 protocol.txt 章节出处 URL。登记范围 = protocol.txt @1.6.47 全量命令面（文本协议 + meta 六命令 + watch/lru_crawler/slabs 等运维面），逐条甄别后冻结；`stats cachedump` 因官方只登记了形态名、没有定义参数协议，采用不约束尾参的登记形状并始终拦截；未登记 stats 子形态 fail-closed。弃用的二进制协议不登记。`memcached::command_registry_entry` 提供大小写敏感的单条查询（与 034 的大小写折叠相反，官方协议明文 "lower-case and are case-sensitive"）。


与 034 证据等级的关系：不复用 `OfficialCommandMetadata`（其定义是「版本化官方机器可读元数据」，memcached 不满足），新增 `OfficialProtocolDocument` 表示「登记依据为版本化官方协议文档逐条引用」。

### D3 拦截码与判定

四个发现码：`DESTRUCTIVE_COMMAND`（flush_all 四变体——官方确认的唯一无 key 全量失效；说明引用官方 update-time 失效语义与 `-F` 服务端开关）、`ADMIN_COMMAND`（shutdown〔默认禁用需 -A〕、cache_memlimit、verbosity、watch、slabs、lru_crawler 非 dump 形态）、`KEYSPACE_SCAN`（`stats cachedump`、`lru_crawler metadump` 与 `lru_crawler mgdump` 形态；说明引用 `-X` 官方开关与键空间泄露面）、外加 `UNKNOWN_COMMAND`（fail-closed 兜底，含大小写不符与 stats 未登记子形态——官方明示 stats 参数「随时可变」，未登记形态不猜测）。severity 全部 block（关卡口径）。

与 034 码集的两条差异及理由：① 无 `SCRIPT_EXECUTION`——memcached 无脚本机制，规则对象不存在；② 无 `NO_EXPIRY_WRITE`——存储命令 exptime 是必填参数且 0=永不过期是合法形态，但 memcached 是内存 LRU 缓存（写满逐出），Redis「持久存储无界增长」的结构前提不成立，硬搬会制造假风险。多 key 读（get/gets/gat/gats）同 034 MGET 口径：只报 `key_count` 事实字段，不设上限。

### D4 输入编码与命令解析

输入 JSON 数组 → `MemcachedInput`；命令名**大小写敏感**（官方口径），未登记即 UNKNOWN_COMMAND；参数一律字符串（数值参数也是协议文本）。arity 校验用登记表形状（不合 → ERROR 稳定错误码 ARITY_MISMATCH）；inline/对象形态 → ERROR（INPUT_FORMAT）；key 违反官方限制（>250 字节、含控制字符或空白）与登记了明确数值位置的参数非整数 → ERROR（INPUT_MALFORMED）；`stats cachedump` 的尾参形状不由协议文档定义，故只按命令名识别并拦截，不推断其参数语义；exptime 只做整数形态校验，不做过期语义范围判定（负值=立即过期是协议合法形态，静态不建模）；`bytes` 只做整数形态校验（数据块不在输入里）。


### D5 语料

`corpus/memcached/{cases.jsonl,expected.jsonl}` + `examples/gen_memcached_corpus.rs` + `tests/memcached_replay.rs`（逐字节比对）；期望只嵌 `contract_version`，不嵌引擎版本。覆盖：三码各拦截+放行成对（flush_all 至少裸与 delay+noreply 两变体）、UNKNOWN_COMMAND（含大小写不符、stats 未登记子形态）、三类 ERROR、meta 对照（md 单 key 放行、mn 放行、ms 形态）、声明版本不改变判定对照。另在 `corpus/envelope` 补 memcached 外壳样例（042 D3 留的时点）。

### D6 CLI 与契约

CLI 子命令 `memcached`（文件或 stdin，规范 JSON 输出，退出码 0/1/2 同 check 语义）；`MemcachedInput`/模型负载登记 `gen_contracts.rs`，`contracts_sync.rs` 增断言；JS/Python 类型桩在 045 接线时补（本变更不跨 ABI）。

### D7 记账

ADR-0087 篇末增补：Memcached 契约落地（协议文档证据链、与 034 码集差异两条理由、大小写敏感口径）；AGENTS.md 门禁清单增 `memcached_replay` 行；blueprint 第 15 节基线行更新（裁决记录已在 15.4）。

## Risks / Trade-offs

- [登记表漏登新命令] → UNKNOWN_COMMAND fail-closed 兜底，漏登不会放行；1.6.x 升级走 tag diff 重甄别（快照入库可复现）。
- [stats 子形态漂移] → 官方明示「随时可变」：只按形态登记官方 `-X` 开关明示的两个 dump 形态，其余 fail-closed，漂移方向是更严不是更松。
- [大小写敏感对调用方更严] → 服务端对大写命令本就回 ERROR，拦截是与服务端一致口径而非新增约束；报告 message 给出全小写正确形态。
- [flush_all 对运维脚本误拦] → 关卡哲学（AI 生成的全量失效默认拒绝）+ message 注明 `-F` 服务端关闭与放行路径由调用方策略面决定。

## Migration Plan

1. 快照入库 + 登记表 + 三规则（测试先行）→ 语料冻结 → envelope 样例 → CLI → schema → 门禁 → validate。
2. 044/045 接线 MCP/HTTP/绑定（各自变更）。
3. 回退：新增模块整体下线，SQL 主干与既有四模型零触碰。

## Open Questions

（无——输入形态、码表、语料口径、证据链均已定。）
