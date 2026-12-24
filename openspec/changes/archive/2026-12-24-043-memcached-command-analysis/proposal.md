# Proposal

## Why

2026-12-24 全谱系重裁（blueprint 15.4）把 Memcached 列为 P2 末位收录：KV 缓存双雄的存量对称面（Redis 已收 034），`flush_all` 与 `FLUSHALL` 同构且是唯一应用连接即可发的无 key 全量失效命令，AI 改造存量双缓存系统正是此类幻觉命令高发场景。官方调研（本变更 research.md）证实静态面为全谱系最小：行式文本协议 + meta 命令，无嵌套结构，官方无机器可读命令元数据但有单一规范源 protocol.txt。042 已把外壳扩到第五模型，本变更交付模型契约。

## What Changes

- 新增能力域 `memcached-analysis`：Memcached 命令调用的静态分析契约。输入为命令名 + 参数数组（文本协议命令行形态；meta 命令两字符码同源收录；inline/对象形态不收），目标版本冻结 Memcached 1.6.47（2026-12-12，官方首页最新稳定，协议文档与 manpage 均以该 tag 冻结）；二进制协议不收录（官方声明已弃用、不再更新）。
- 命令风险登记表：以 protocol.txt @1.6.47 为唯一规范源（官方无 commands.json 式机器可读元数据——与 034 路线的差异，见 design D2）；登记表为人工甄别的引擎内置静态表，每条标注协议文档章节出处与证据等级 `OfficialProtocolDocument`；命令名按官方协议口径**大小写敏感**（全小写），大小写不符按未登记 fail-closed。
- 规则集：无 key 全量失效（`flush_all` 四变体：裸/delay/noreply/delay+noreply）拦截、管理面（shutdown、cache_memlimit、verbosity、watch、slabs、lru_crawler 非 dump 形态）拦截、键空间枚举面（`stats cachedump`、`lru_crawler metadump` 与 `lru_crawler mgdump` 形态）拦截、未登记命令 fail-closed（含 stats 官方声明「随时可变」的未登记子形态）；get/gets/gat/gats 多 key 只报事实键数（key_count）不设阈值；拦截+放行成对。**无脚本执行面规则**（memcached 无脚本机制）与**无无过期写入规则**（存储命令 exptime 必填、内存 LRU 逐出使 Redis 034 的 NO_EXPIRY_WRITE 结构前提不成立）——两条与 034 码集的差异在 design D3 给理由。
- 报告经 031 外壳承载（042 扩变体后）：model=memcached、证据类别=静态请求；`corpus/envelope` 补 memcached 样例。
- CLI 子命令 `liannu memcached`：与核心库输出逐字节一致，退出码 0/1/2。
- 一致性语料：`corpus/memcached/` 冻结样例。

## Non-goals

- 不做 value 负载分析：存储命令的数据块不在输入形态里，`bytes` 参数只做整数形态校验，不假设其与实际负载一致（诚实边界）。
- 不收二进制协议：官方弃用声明在档（docs.memcached.org/protocols）；不拦截连接协商（连接面不是命令文本面）。
- 不做认证面分析：SASL/`-Y` 是连接级认证且默认关闭，无角色/命令级授权概念（官方定位「few authentication and no security layers」）。
- 不做 stats 子命令全量语义：官方明示「不在协议文档范围内、随时可变」——只登记裸 `stats`（放行）与官方 `-X` 开关明示的两个 dump 形态（拦截），其余子形态 fail-closed。
- 不做大键/TTL 实值/命中率判定：020 证据边界，运行事实属观测导入。
- 不内置连接协议实现：核心零 IO。
- 不加阈值类规则（不扩 policy 契约）。
- 不接 MCP/HTTP/绑定入口（见 044/045）；不接 LSP；不定发布版本号。

## Capabilities

### New Capabilities

- `memcached-analysis`: Memcached 命令静态分析契约——输入形式、命令风险登记表、规则集与拦截码、外壳承载、语料一致性。

### Modified Capabilities

- `cli`: 新增 `memcached` 子命令需求。

## Impact

- `crates/liannu`：新增 `memcached` 模块（命令登记表 + 规则；登记表为引擎内置通用默认，标协议文档证据）。
- `contracts/`、`corpus/memcached/`、`corpus/envelope/`（补 memcached 外壳样例）、`crates/liannu-cli`：同 034 口径。
- `docs/adr/`：ADR-0087 篇末增补 Memcached 契约落地记录（协议文档证据链、与 034 码集差异的两条理由）。
- AGENTS.md 门禁清单增 `memcached_replay` 行；blueprint 第 15 节基线行更新（15.4 已记裁决）。
- 依赖：042（外壳变体）先行；044/045 依赖本变更。
