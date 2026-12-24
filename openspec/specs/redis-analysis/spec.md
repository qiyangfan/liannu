# Redis Analysis Specification

## Purpose

Redis 命令调用的静态分析契约：输入命令名与参数数组，输出经共享证据外壳承载的结构风险报告。规则证据源为官方命令元数据（flags、复杂度、ACL 类别），见本变更 research.md。

## Requirements

### Requirement: 输入形态为数组形式的命令与参数

输入 SHALL 为 JSON 数组：首元素为命令名（大小写不敏感，按官方登记归一），其余为字符串参数；inline 遗留形态与对象形态 SHALL 拒绝。参数中的键名、数值均以字符串承载（RESP bulk string 口径）。负 arity 折算为剩余参数最小数时 SHALL 饱和到零，SHALL NOT 因容器子命令全名词数超过 arity 而 panic 或错误拒绝。

#### Scenario: 合法数组输入

- **GIVEN** 输入 `["GET","user:1"]`
- **WHEN** 分析
- **THEN** 输入被接受，命令归一为 `GET`，参数为 `["user:1"]`

#### Scenario: 容器子命令负 arity 不产生负参数下限

- **GIVEN** 输入 `["COMMAND","COMMAND"]`
- **WHEN** 分析
- **THEN** 解析为登记命令 `COMMAND COMMAND`，不产出 ARITY_MISMATCH 错误

#### Scenario: inline 形态拒绝

- **GIVEN** 输入为字符串 `"GET user:1"`
- **WHEN** 分析
- **THEN** 输入被拒绝，产出结论为 ERROR 的报告与稳定错误码，不按 inline 语法猜测解析

### Requirement: 命令登记表为引擎内置通用默认

引擎 SHALL 内置按官方元数据登记的命令风险登记表（command flags、官方复杂度类别、ACL 类别交叉注记），每条登记 SHALL 标注证据等级与官方来源；`OfficialCommandMetadata` SHALL 表示登记条目以版本化官方命令元数据为依据（复杂度带由官方 complexity 字符串机械推导），官方来源 SHALL 链接到对应 Redis 8.12 per-command JSON 文件。`command_registry_entry` SHALL 按命令名公开查询登记条目。登记表 SHALL NOT 含任何业务清单。Valkey 差异注记 SHALL 只作展示，SHALL NOT 参与判定。

#### Scenario: 登记表可查询且带证据

- **GIVEN** 引擎构建完成
- **WHEN** 查询 `KEYS` 的登记条目
- **THEN** 条目含阻塞全库扫描类别、`@dangerous` ACL 注记、`OfficialCommandMetadata` 证据等级与固定到 Redis 8.12 的官方 JSON 来源 URL

#### Scenario: Valkey 注记不影响判定

- **GIVEN** 同一命令分别在 Redis 与 Valkey 声明下分析
- **WHEN** 比较判定结果
- **THEN** 风险判定逐字节相同，仅来源身份声明不同

### Requirement: 未登记命令 fail-closed 拦截

形态合法但未登记的命令 SHALL 产出结论为 BLOCKED 的报告（拦截码 UNKNOWN_COMMAND），SHALL NOT 按放行处理。

#### Scenario: 未登记命令拦截

- **GIVEN** 输入 `["FOOBAR","k"]`（命令未登记）
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNKNOWN_COMMAND

#### Scenario: 已登记读命令放行

- **GIVEN** 输入 `["SCARD","followers:1"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无任何拦截发现

### Requirement: 全库扫描与增量游标

KEYS 及同类全键空间阻塞扫描 SHALL 产出拦截发现（KEYSPACE_SCAN），说明 SHALL 引用官方「不要在常规应用代码使用」口径；SCAN 增量游标 SHALL NOT 触发该发现。

#### Scenario: KEYS 拦截

- **GIVEN** 输入 `["KEYS","*"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 KEYSPACE_SCAN 发现

#### Scenario: SCAN 放行

- **GIVEN** 输入 `["SCAN","0","MATCH","user:*","COUNT","100"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 KEYSPACE_SCAN 发现

### Requirement: 无界集合读

官方复杂度以键内元素数为变量的读命令（SMEMBERS、HGETALL、LRANGE/ZRANGE/ZREVRANGE/GETRANGE 全区间，含 BYSCORE/BYLEX 正反向边界、BITCOUNT 全键、SINTER/SUNION/SDIFF、带 count 的 SPOP、SORT、ZUNION/ZINTER）SHALL 产出拦截发现（UNBOUNDED_READ）；同一命令的定界形态（LRANGE 指定区间、HMGET 指定字段、SCARD 等计数命令、SCAN 游标）SHALL NOT 触发。

#### Scenario: 全区间列表读拦截

- **GIVEN** 输入 `["LRANGE","feed:9","0","-1"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 UNBOUNDED_READ 发现

#### Scenario: 定界列表读放行

- **GIVEN** 输入 `["LRANGE","feed:9","0","49"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 UNBOUNDED_READ 发现

#### Scenario: 反向排序集全范围拦截

- **GIVEN** 输入分别为 `["ZRANGE","z","+inf","-inf","BYSCORE","REV"]` 与 `["ZREVRANGEBYSCORE","z","+inf","-inf"]`
- **WHEN** 分别分析
- **THEN** 两份报告都含 UNBOUNDED_READ 发现

#### Scenario: 反向字典序全范围拦截

- **GIVEN** 输入分别为 `["ZRANGE","z","+","-","BYLEX","REV"]` 与 `["ZREVRANGEBYLEX","z","+","-"]`
- **WHEN** 分别分析
- **THEN** 两份报告都含 UNBOUNDED_READ 发现

### Requirement: 破坏性命令

FLUSHALL、FLUSHDB、SWAPDB、SFLUSH、TRIMSLOTS 及含清空副作用的命令形态 SHALL 产出拦截发现（DESTRUCTIVE_COMMAND）；说明 SHALL 对全库命令注明 ACL `@dangerous` 与「键模式不可达」语义，对 SFLUSH/TRIMSLOTS 注明请求 slot 范围内删除键。单键 DEL/UNLINK SHALL NOT 触发（写面事实随报告承载，不做权限判定）。

#### Scenario: FLUSHALL 拦截

- **GIVEN** 输入 `["FLUSHALL","ASYNC"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 DESTRUCTIVE_COMMAND 发现

#### Scenario: slot 范围删除拦截

- **GIVEN** 输入 `["SFLUSH","0","16383"]` 或 `["TRIMSLOTS","RANGES","1","0","16383"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 DESTRUCTIVE_COMMAND 发现，说明限定到请求 slot 范围

#### Scenario: 单键删除放行

- **GIVEN** 输入 `["DEL","session:42"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 DESTRUCTIVE_COMMAND 发现

### Requirement: 管理面命令

登记为 admin（CONFIG、SHUTDOWN、DEBUG、MONITOR、SAVE、BGSAVE、REPLICAOF、CLIENT 管理、LATENCY、ACL 管理等）的命令 SHALL 产出拦截发现（ADMIN_COMMAND）；普通应用数据命令 SHALL NOT 触发。

#### Scenario: CONFIG SET 拦截

- **GIVEN** 输入 `["CONFIG","SET","maxmemory","0"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 ADMIN_COMMAND 发现

#### Scenario: 数据命令放行

- **GIVEN** 输入 `["GET","cache:user:42"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 ADMIN_COMMAND 发现

### Requirement: 脚本执行面

EVAL、EVALSHA、EVAL_RO、EVALSHA_RO、FCALL、FCALL_RO、FUNCTION LOAD SHALL 产出拦截发现（SCRIPT_EXECUTION）；说明 SHALL 明示脚本体不做语义分析，词法观察（长度、`redis.call` 出现）只作事实承载。

#### Scenario: EVAL 拦截

- **GIVEN** 输入 `["EVAL","return redis.call('GET',KEYS[1])","1","k"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 SCRIPT_EXECUTION 发现，说明不含对脚本语义的任何断言

#### Scenario: 非脚本命令放行

- **GIVEN** 输入 `["MGET","k1","k2"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 SCRIPT_EXECUTION 发现

### Requirement: 无过期写入

SET 未提供 EX/PX/EXAT/PXAT 其中一种明确过期时间 SHALL 产出拦截发现（NO_EXPIRY_WRITE），包括 KEEPTTL：它只在键已有 TTL 时保留该 TTL，静态分析无法证明键已有 TTL。说明 SHALL 采用 no-expiry-given 口径并注明成功 SET 在未使用 KEEPTTL 时会清除既有 TTL；带明确过期时间的 SET SHALL NOT 触发。

#### Scenario: 无过期 SET 拦截

- **GIVEN** 输入 `["SET","cache:page:42","<html>…</html>"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 NO_EXPIRY_WRITE 发现

#### Scenario: 带过期 SET 放行

- **GIVEN** 输入 `["SET","session:42","v","EX","3600"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 NO_EXPIRY_WRITE 发现

### Requirement: 结论三态与边界声明

结论 SHALL 为 PASS/BLOCKED/ERROR：有拦截发现为 BLOCKED，无可解析输入形态为 ERROR 且含稳定错误码，其余为 PASS。报告 SHALL NOT 含执行时间、实际内存、键大小、元素数、TTL 实值、热度或 SCAN 完整性断言。

#### Scenario: 拦截与放行的结论

- **GIVEN** 输入分别为 `["KEYS","*"]` 与 `["GET","k"]`
- **WHEN** 分别分析
- **THEN** 结论分别为 BLOCKED 与 PASS

#### Scenario: 报告无运行事实

- **GIVEN** 任意输入的分析报告
- **WHEN** 检查负载字段
- **THEN** 不存在耗时、内存、键大小、TTL 实值、热度或 SCAN 完整性相关字段或断言

### Requirement: 外壳承载与语料一致

结果 SHALL 经共享证据外壳承载（model=redis、证据类别=静态请求），负载含命令、键数事实与发现列表；同一输入的序列化结果 SHALL 逐字节稳定，并由冻结语料守护。

#### Scenario: 外壳字段正确

- **GIVEN** 输入 `["KEYS","*"]`
- **WHEN** 查看外壳
- **THEN** model 为 redis、证据类别为静态请求、结论为 BLOCKED，负载含命令与发现

#### Scenario: 语料逐字节回放

- **GIVEN** 冻结语料样例集
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节相同
