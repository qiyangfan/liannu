# Proposal

## Why

ADR-0087（020）把 Redis/Valkey 命令列为 P2 独立邻接路线：缓存与会话访问是 AI 应用高频数据面，命令的时间复杂度与危险类别可静态判定（KEYS 全库阻塞、无界集合读、EVAL 脚本执行、FLUSHALL 破坏性），官方命令元数据（flags、ACL 类别）提供了证据骨架。031 外壳已交付，本变更接入第三个模型契约。

## What Changes

- 新增能力域 `redis-analysis`：Redis 命令调用的静态分析契约。输入为命令名 + 参数数组（RESP 数组文本形式，如 `["GET","user:1"]`；inline 遗留形态不收），目标版本冻结 Redis 8.12，Valkey（9.2）按逐命令平价甄别（官方兼容承诺止于 Redis OSS ≤ 7.2，不默认等同）。
- 命令风险登记表：以官方机器可读元数据为证据源——redis-doc `commands.json`（370 命令快照，冻结在 ≤7.2）加 Redis 仓库 per-command JSON 补齐 8.x；证据字段为 command flags（`admin`/`blocking`/`noscript`/`write`/`readonly`/`denyoom`/`fast`/`movablekeys` 等官方 20 个）+ 官方复杂度字符串 + key_specs，ACL 类别（`@admin`/`@dangerous`/`@slow`/`@fast` 等 29 类）作交叉验证次级证据；注意 `DESTRUCTIVE` 不是官方 flag、`@dangerous` 是 ACL 类别，登记表命名不撞名。登记表为引擎内置通用默认清单（同 SQL 侧「引擎内置的只有通用默认」红线口径），标证据等级。
- 规则集：阻塞全库扫描（KEYS vs SCAN 增量语义）、无界集合读（SMEMBERS/LRANGE 0 -1/HGETALL 等，按官方复杂度）、破坏性命令（FLUSHALL/FLUSHDB/DEL 多键）、管理面（CONFIG/CLUSTER/SHUTDOWN/MONITOR）、脚本执行面（EVAL/EVALSHA/FCALL，脚本体不做静态分析——诚实边界）、无过期写入（SET 无 TTL 选项——缓存无界增长结构事实）、批量扇出（MGET/MSET 键数只报事实不设阈值）；拦截+放行成对。
- 报告经 031 外壳承载：model=redis、证据类别=静态请求。
- CLI 子命令 `liannu redis`：与核心库输出逐字节一致，退出码 0/1/2。
- 一致性语料：`corpus/redis/` 冻结样例。

## Non-goals

- 不做大键/热键/内存判定：键的实际字节数、元素数、TTL 值、访问频率都不在静态请求里（020 证据边界：这些结论必须来自导入观测，完整度一并展示）；观测导入属后续独立变更。
- 不做 Lua 脚本体分析：脚本可调用任意命令，静态词法分析会制造假安心；EVAL 只报「脚本执行面存在」，脚本体语义分析属独立裁决。
- 不做 SLOWLOG/键空间扫描导入：证据类别不同（运行记录/观测），由后续独立变更立项。
- 不内置连接协议实现：核心零 IO，RESP 只是输入文本形式的定义。
- 不做集群拓扑判定（CLUSTER 子命令只按管理面分类报事实）。
- 不加阈值类规则（不触碰 policy 能力域）：MGET 键数只报事实，上限归调用方策略面（本变更不扩 policy 契约）。
- 不接 MCP/HTTP/绑定入口（见 036/037）；不接 LSP；不定发布版本号。

## Capabilities

### New Capabilities

- `redis-analysis`: Redis 命令静态分析契约——输入形式、命令风险登记表、规则集与拦截码、外壳承载、语料一致性。

### Modified Capabilities

- `cli`: 新增 `redis` 子命令需求。

## Impact

- `crates/liannu`：新增 `redis` 模块（命令登记表 + 规则；登记表为引擎内置通用默认，标官方证据）。
- `contracts/`、`corpus/redis/`、`crates/liannu-cli`：同 032 口径。
- `docs/adr/`：ADR-0087 篇末增补 Redis 契约落地记录（登记表证据源、Valkey 边界声明）。
- 依赖：031（外壳）先行；036/037 依赖本变更。
