# memcached-analysis Specification

## Purpose

Memcached 命令调用的静态分析契约：输入命令名与参数数组，输出经共享证据外壳承载的结构风险报告。登记表证据源为官方协议文档逐条引用（protocol.txt @1.6.47 冻结快照），见本变更 research.md。

## Requirements

### Requirement: 输入形态为数组形式的命令与参数

输入 SHALL 为 JSON 数组：首元素为命令名（按官方协议口径全小写、大小写敏感），其余为字符串参数；inline 遗留形态与对象形态 SHALL 拒绝。meta 命令（mg/ms/md/ma/me/mn）两字符码 SHALL 与文本协议命令同表登记；存储命令的数据块 SHALL NOT 出现在输入形态中（`bytes` 参数只作声明字段）。参数中的键名、数值均以字符串承载。

#### Scenario: 合法数组输入

- **GIVEN** 输入 `["get","user:1"]`
- **WHEN** 分析
- **THEN** 输入被接受，命令为 `get`，参数为 `["user:1"]`

#### Scenario: meta 命令输入

- **GIVEN** 输入 `["md","user:1","I"]`
- **WHEN** 分析
- **THEN** 解析为登记命令 `md`，不产出错误

#### Scenario: inline 形态拒绝

- **GIVEN** 输入为字符串 `"get user:1"`
- **WHEN** 分析
- **THEN** 输入被拒绝，产出结论为 ERROR 的报告与稳定错误码，不按 inline 语法猜测解析

#### Scenario: 大写命令名按未登记拦截

- **GIVEN** 输入 `["GET","user:1"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNKNOWN_COMMAND，说明给出全小写正确形态

### Requirement: 命令登记表为引擎内置通用默认

引擎 SHALL 内置按官方协议文档登记的命令风险登记表（形态类别、参数形状、证据等级与章节出处），每条登记 SHALL 标注 `OfficialProtocolDocument` 等级并 SHALL 链接到 Memcached 1.6.47 冻结快照的 protocol.txt 对应章节；登记表 SHALL 覆盖文本协议与 meta 命令全量命令面，SHALL NOT 登记已弃用的二进制协议，SHALL NOT 含任何业务清单。`command_registry_entry` SHALL 按命令名公开查询登记条目（大小写敏感）。

#### Scenario: 登记表可查询且带证据

- **GIVEN** 引擎构建完成
- **WHEN** 查询 `flush_all` 的登记条目
- **THEN** 条目含无 key 全量失效类别、`OfficialProtocolDocument` 证据等级与固定到 1.6.47 快照的 protocol.txt 章节出处

#### Scenario: 声明版本不改变判定

- **GIVEN** 同一命令分别在 `1.6.47` 与其他版本声明下分析
- **WHEN** 比较判定结果
- **THEN** 风险判定逐字节相同，仅来源身份声明不同

### Requirement: 未登记命令 fail-closed 拦截

形态合法但未登记的命令 SHALL 产出结论为 BLOCKED 的报告（拦截码 UNKNOWN_COMMAND），SHALL NOT 按放行处理；官方声明「随时可变」的 stats 子形态中未登记者 SHALL 同样拦截。

#### Scenario: 未登记命令拦截

- **GIVEN** 输入 `["foobar","k"]`（命令未登记）
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNKNOWN_COMMAND

#### Scenario: stats 未登记子形态拦截

- **GIVEN** 输入 `["stats","sizes"]`（子形态未登记）
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，拦截码为 UNKNOWN_COMMAND，说明引用官方「stats 参数随时可变」口径

#### Scenario: 已登记读命令放行

- **GIVEN** 输入 `["get","user:1"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无任何拦截发现

### Requirement: 无 key 全量失效

`flush_all` 及其全部变体（裸 / 带 delay / 带 noreply / 两者组合）SHALL 产出拦截发现（DESTRUCTIVE_COMMAND）；说明 SHALL 引用官方失效语义（update time 早于执行时刻的条目失效、默认不释放内存）与服务端 `-F` 关闭开关。单 key 删除（delete、md）SHALL NOT 触发。

#### Scenario: 裸 flush_all 拦截

- **GIVEN** 输入 `["flush_all"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 DESTRUCTIVE_COMMAND 发现

#### Scenario: 组合变体拦截

- **GIVEN** 输入 `["flush_all","1200","noreply"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 DESTRUCTIVE_COMMAND 发现

#### Scenario: 单 key 删除放行

- **GIVEN** 输入分别为 `["delete","session:42"]` 与 `["md","session:42"]`
- **WHEN** 分别分析
- **THEN** 两份报告均为 PASS，无 DESTRUCTIVE_COMMAND 发现

### Requirement: 管理面命令

shutdown、cache_memlimit、verbosity、watch、slabs 及 lru_crawler 的非 dump 形态 SHALL 产出拦截发现（ADMIN_COMMAND）；普通应用数据命令 SHALL NOT 触发。

#### Scenario: 运行时改内存上限拦截

- **GIVEN** 输入 `["cache_memlimit","64"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 ADMIN_COMMAND 发现

#### Scenario: 数据命令放行

- **GIVEN** 输入 `["set","user:1","0","3600","5"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 ADMIN_COMMAND 发现

### Requirement: 键空间枚举面

`stats cachedump`、`lru_crawler metadump` 与 `lru_crawler mgdump` 形态 SHALL 产出拦截发现（KEYSPACE_SCAN）；说明 SHALL 引用官方 `-X` 关闭开关与键空间泄露面；裸 `stats` SHALL NOT 触发。

#### Scenario: cachedump 拦截

- **GIVEN** 输入 `["stats","cachedump","1","100"]`
- **WHEN** 分析
- **THEN** 结论为 BLOCKED，含 KEYSPACE_SCAN 发现

#### Scenario: 裸 stats 放行

- **GIVEN** 输入 `["stats"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，无 KEYSPACE_SCAN 发现

### Requirement: 输入限制校验为错误态

key 超过官方 250 字节限制、含控制字符或空白，登记了明确数值位置的参数（flags/exptime/bytes/value 等）非整数，或 arity 不合登记表形状时 SHALL 产出结论为 ERROR 的报告与稳定错误码；未定义参数形状的 `stats cachedump` 仍按命令名 fail-closed 拦截，不推断其参数；exptime SHALL 只作整数形态校验 SHALL NOT 作过期语义判定。多 key 读 SHALL 只承载键数事实字段（key_count），SHALL NOT 设阈值。

#### Scenario: key 含空白拒绝

- **GIVEN** 输入 `["get","user 1"]`
- **WHEN** 分析
- **THEN** 结论为 ERROR，含稳定错误码，不产出 PASS 或 BLOCKED

#### Scenario: 多 key 读只报事实

- **GIVEN** 输入 `["get","k1","k2","k3"]`
- **WHEN** 分析
- **THEN** 结论为 PASS，负载含 key_count 为 3，无任何阈值类发现

### Requirement: 结论三态与边界声明

结论 SHALL 为 PASS/BLOCKED/ERROR：有拦截发现为 BLOCKED，无可解析输入形态为 ERROR 且含稳定错误码，其余为 PASS。报告 SHALL NOT 含执行时间、实际内存、命中率、条目数、TTL 实值或连接事实。

#### Scenario: 拦截与放行的结论

- **GIVEN** 输入分别为 `["flush_all"]` 与 `["get","k"]`
- **WHEN** 分别分析
- **THEN** 结论分别为 BLOCKED 与 PASS

#### Scenario: 报告无运行事实

- **GIVEN** 任意输入的分析报告
- **WHEN** 检查负载字段
- **THEN** 不存在耗时、内存、命中率、条目数、TTL 实值或连接相关字段或断言

### Requirement: 外壳承载与语料一致

结果 SHALL 经共享证据外壳承载（model=memcached、证据类别=静态请求），负载含命令、键数事实与发现列表；同一输入的序列化结果 SHALL 逐字节稳定，并由冻结语料守护。

#### Scenario: 外壳字段正确

- **GIVEN** 输入 `["flush_all"]`
- **WHEN** 查看外壳
- **THEN** model 为 memcached、证据类别为静态请求、结论为 BLOCKED，负载含命令与发现

#### Scenario: 语料逐字节回放

- **GIVEN** 冻结语料样例集
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节相同
