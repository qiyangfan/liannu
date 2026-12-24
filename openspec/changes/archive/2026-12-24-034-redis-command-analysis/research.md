# Research

调研日期：2026-12-23。范围：Redis 命令静态分析契约的输入面、命令元数据证据源、风险事实与诚实边界。官方来源（redis.io / valkey.io / GitHub 官方仓库），URL 逐字保留。

## 版本冻结

- Redis OSS/CE 当前稳定：**8.12 线（8.12.2，2026-12-08）**，活跃维护线 8.12/8.10/8.8/8.6/8.4/8.2。来源：https://github.com/redis/redis/releases 、https://download.redis.io/releases/ 、https://redis.io/downloads/
- Valkey 当前稳定：**9.2.2（2026-12-09）**。来源：https://valkey.io/
- Valkey 官方兼容承诺止于 **Redis OSS ≤ 7.2**（"compatible with Redis OSS 7.2 and all earlier open-source Redis versions"）；7.4+ 双方各自演化。来源：https://valkey.io/topics/migration/ → **契约逐命令核对 Valkey 平价，不默认等同**。
- 冻结口径：契约基线 Redis 8.12；Valkey 平价注记三态（valkey_since / valkey_only / divergent）。

## 机器可读命令元数据（登记表证据源）

- redis-doc `commands.json`：https://raw.githubusercontent.com/redis/redis-doc/master/commands.json —— 370 命令快照，`since` 上限 7.2.0；redis-doc 已归档（2026-03-09），由 Redis 仓库 per-command JSON 接替：https://github.com/redis/redis/tree/unstable/src/commands （8.x 命令从补齐，同 schema）。
- 字段覆盖（/370）：summary 370、since 370、group 370、acl_categories 370、arity 370、**complexity 365**、command_flags 351、arguments 281、key_specs 193、hints 96、history 77、doc_flags 26、deprecated_since+replaced_by 21。
- Redis 8.12 登记条目的证据等级为 `OfficialCommandMetadata`：登记以 Redis 8.12.2（commit `048c952b2e2625af56ed152431a18556804a322d`）仓库的 per-command JSON 快照为依据，复杂度带按官方 complexity 字符串机械推导；来源链接固定到该 commit。该等级描述命令元数据来源，不复用 ADR-0010 面向 SQL 方言官方差分裁判的 A/B 等级。
- key_specs 官方说明：https://redis.io/docs/latest/develop/reference/key-specs/ —— 静态键抽取依据；仅 SORT 与 MIGRATE 需 COMMAND GETKEYS（`movablekeys`）。

## flags / ACL 分类学（甄别结论）

- **command flags 官方公开词表 20 个**（定义页 https://redis.io/docs/latest/commands/command/ ）：`admin`、`asking`、`blocking`、`denyoom`、`fast`、`loading`、`movablekeys`、`no_auth`、`no_async_loading`、`no_mandatory_keys`、`no_multi`、`noscript`、`pubsub`、`readonly`、`sort_for_script`、`skip_monitor`、`skip_slowlog`、`stale`、`write`、`random`（7.0 起降为 tip）。仓内版本快照还保留命令元数据中的额外 flag 值（如 `EXPERIMENTAL`、`INTERNAL`、`ONLY_SENTINEL`），生成器按原值登记；两种词表口径不同。
- **不存在 `DESTRUCTIVE` flag；`DANGEROUS` 不是 flag 而是 ACL 类别 `@dangerous`**。FLUSHALL/FLUSHDB 的 flags 仅 `["write"]`，ACL 类别 `@keyspace,@write,@slow,@dangerous`；admin flag 归 CONFIG/DEBUG/SHUTDOWN/MONITOR/SAVE/REPLICAOF 等。登记表命名不与官方术语撞名。
- tips（https://redis.io/docs/latest/develop/reference/command-tips/ ）：`nondeterministic_output`、`nondeterministic_output_order`、`request_policy`（all_nodes/all_shards/multi_shard/special——MGET/MSET/DEL 均为 multi_shard）、`response_policy`。
- ACL 类别 29 类（https://redis.io/docs/latest/operate/oss_and_stack/management/security/acl/ ）：关键定义 `@admin`（"Normal applications will never need to use these"）、`@dangerous`（"Potentially dangerous commands… FLUSHALL, MIGRATE, RESTORE, SORT, KEYS, CLIENT, DEBUG, INFO, CONFIG, SAVE, REPLICAOF"）、`@fast`（"Fast O(1) commands. May loop on the number of arguments, but not the number of elements in the key"）、`@blocking`。作次级证据交叉验证（`@admin`≈admin flag、`@fast`/`@slow`≈fast flag、`@dangerous` 无 flag 对应）。
- 弃用（doc_flags）：SLAVEOF→REPLICAOF（5.0）、SETEX/PSETEX/SETNX→SET EX/PX/NX（2.6.12）、ZRANGEBYSCORE 等→ZRANGE（6.2.0）、HMSET→HSET、GETSET→SET GET 等 21 条。

## 风险事实与官方依据（规则集骨架）

| 事实 | 官方依据（逐字要点） | 来源 |
| --- | --- | --- |
| 全库阻塞扫描 | KEYS "O(N) with N being the number of keys in the database"；"Don't use KEYS in your regular application code… consider using SCAN or sets" | https://redis.io/docs/latest/commands/keys/ |
| 增量游标对照 | SCAN "can be used in production without the downside of commands like KEYS or SMEMBERS"；COUNT "just a hint"，默认 10；MATCH/TYPE "applied after elements are retrieved"；终止保证仅当集合规模有界；元素可能重复/缺失 | https://redis.io/docs/latest/commands/scan/ |
| 无界集合读 | SMEMBERS "O(N) where N is the set cardinality"（SCAN 页点名可与 KEYS 同类阻塞）；LRANGE "O(S+N)"（0/-1 全量）；HGETALL "O(N)… reply is twice the size of the hash"；ZRANGE "O(log(N)+M)"；GETRANGE/BITCOUNT "O(N)"；SINTER "O(N*M) worst case"；SUNION/SDIFF "O(N) total"；SPOP 无 count O(1)、带 count O(N)；SORT "O(N+M*log(M))" 且 `@dangerous`；ZUNION/ZINTER 服务端物化 | 各命令页（redis.io/docs/latest/commands/） |
| 破坏性 | FLUSHALL "Delete all the keys… This command never fails"（ASYNC/SYNC；异步只删调用时已存在键）；DEL 同步阻塞 "O(N) number of keys"（UNLINK 后台回收对照）；SWAPDB `@dangerous`；CLUSTER RESET "may execute a FLUSHALL as a side effect" | https://redis.io/docs/latest/commands/flushall/ 、https://redis.io/docs/latest/commands/unlink/ |
| 管理面 | CONFIG GET/SET "reconfigure the server at run time"（admin）；MONITOR "streams back all commands… can reduce the throughput by more than 50%"；SHUTDOWN/DEBUG/SAVE/REPLICAOF/CLIENT/LATENCY/ACL LOG 均 admin+`@dangerous` | 各命令页 |
| 阻塞等待 | WAIT/WAITAOF "blocks the current client until…"；"A timeout of 0 means to block forever" | https://redis.io/docs/latest/commands/wait/ |
| 脚本执行面 | EVAL "Depends on the script that is executed"；脚本可调用任意未 noscript 命令；EVAL_RO 只读变体（"Write commands are not allowed from read-only scripts"）；FUNCTION LOAD 装载库；脚本键访问纪律（"Scripts should never access keys with programmatically-generated names"） | https://redis.io/docs/latest/commands/eval/ 、https://redis.io/docs/latest/commands/eval-ro/ |
| 无过期写入 | SET 选项清单 EX/PX/EXAT/PXAT/NX/XX/KEEPTTL/GET；"Any previous time to live associated with the key is discarded on successful SET"；SETRANGE 大偏移 "can block the server for some time"（512MB 上限）；APPEND 无修剪通道 | https://redis.io/docs/latest/commands/set/ 、https://redis.io/docs/latest/commands/setrange/ |
| 批量扇出 | MGET/MSET "O(N) number of keys"；tips `request_policy:multi_shard`；key_specs 使键数静态可数；pipeline 是客户端技术不是命令（"the server will be forced to queue the replies"） | https://redis.io/docs/latest/develop/using-commands/pipelining |
| 键模式不可达 | "Commands that operate on an entire database or the whole keyspace, and therefore take no key arguments, are not limited by key patterns… such as FLUSHALL, FLUSHDB, and SWAPDB" | ACL 管理页同上 |

## 静态不可声称（诚实边界）

1. 执行时间：SLOWLOG 只测服务器执行段，"does not include I/O operations"；静态侧无任何时间事实。来源：https://redis.io/docs/latest/commands/slowlog-get/
2. 实际内存/key 大小/元素数：复杂度里的 N/M 是变量不是值；`--bigkeys`、`MEMORY USAGE`、`OBJECT IDLETIME/FREQ` 全是运行时观测。
3. TTL 实际值：静态只有"是否给了过期选项"；KEEPTTL 与覆盖清 TTL 使「无过期」≠「永不过期」，措辞固定为 no-expiry-given。
4. SCAN 完整性：只引官方保证（持续存在元素必返回、可能重复、中途增删未定义），不声称"扫了全库"。
5. 脚本语义：只报执行面与最小词法事实（体长、`redis.call`/`KEYS`/`ARGV` 出现与否），不声称"脚本不会写库"。
6. pipeline 非命令，不产命令级事实。

## 输入契约

- 请求形态："A client sends a request to the Redis server as an array of strings. The array's contents are the command and its arguments"。来源：https://redis.io/docs/latest/develop/reference/protocol-spec/
- RESP2/RESP3 请求侧编码相同（"both RESP2 and RESP3 clients can invoke all core commands"）；inline commands 属遗留形态，契约只收数组形态。

## Valkey 平价甄别

- Valkey 命令页 424 个，redis-doc 快照 370 个差集 missing=0（Valkey 文档集是 ≤7.2 集合的严格超集）。来源：https://valkey.io/commands/
- 54 个差异命令须逐条甄别：Valkey 特有（ACL SETROLE 族、HOTKEYS、COMMANDLOG、DELEX、INCRX、MSETEX、DELIFEQ、概率哈希 PH* 族、CLUSTER slot 迁移族等）与双方较新命令（HEXPIRE 家族、HGETEX/HGETDEL/HSETEX、XACKDEL/XDELEX 等）分开标注归属。
- 边界声明："Redis Community Edition (CE) version 7.4 and later produce data files that are not compatible with Valkey"。来源：https://valkey.io/topics/migration/

## 语料种子（RESP 数组形态，8 条，拦截+放行成对覆盖）

```text
["KEYS","*"]                                    拦（全库阻塞扫描） / ["SCAN","0","MATCH","user:*","COUNT","100"]  放
["SMEMBERS","followers:123"]                    拦（无界集合读）   / ["SCARD","followers:123"]                     放
["LRANGE","feed:9","0","-1"]                    拦                / ["LRANGE","feed:9","0","49"]                   放
["HGETALL","user:1:profile"]                    拦                / ["HMGET","user:1:profile","name","email"]      放
["FLUSHALL","ASYNC"]                            拦（破坏性）       / ["DEL","session:42"]（单键）                    放（write 事实）
["SET","cache:page:42","<html>…"]               拦（无过期）       / ["SET","session:42","v","EX","3600"]           放
["EVAL","return redis.call('GET',KEYS[1])","1","k"] 拦（脚本面）   / ["EVAL_RO","return redis.call('GET',KEYS[1])","1","k"] 仍拦但事实不同
["CONFIG","SET","maxmemory","0"]                拦（管理面）       / ["TYPE","user:1"]                              放
```

## 调研限制

- commands.json 冻结在 ≤7.2：8.x 新命令（含 Redis 8 内置模块域 ACL 类别 json/search/tdigest/cms/bloom/cuckoo/topk/timeseries/array）须从 per-command JSON 补齐后再进登记表；生成器产出入库须人工甄别（同 mapper 语料重生成纪律）。
- 未实测任何服务器；全部事实为文档口径。
- Valkey 差异命令的平价甄别在实现期逐条做（54 条清单已列），本变更冻结 Redis 侧判定，Valkey 注记不参与判定。
