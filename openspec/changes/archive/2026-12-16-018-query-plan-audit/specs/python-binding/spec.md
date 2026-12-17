# Spec Delta

## MODIFIED Requirements

### Requirement: Python 接口与契约一一对应

Python 包 SHALL 提供 `python-api` 规定的接口：引擎、策略、目录、主体属性的构造，check、guard、lint、format、analyze、interpret、explain、lineage 八个调用，以及 dialects、rules 两个清单函数。`interpret` SHALL 返回 `interpretation/1`；`explain` SHALL 接收调用方提供的计划并返回 `query-plan-analysis/1`。返回值 SHALL 为带类型标注的不可变对象；guard 的放行结果 SHALL 只有可执行与拒绝两种，拒绝结果 SHALL NOT 携带 SQL 文本。

#### Scenario: 判定返回契约对象

- **GIVEN** 已构造的引擎与策略，策略含保留前缀 `sys_`
- **WHEN** 调用 check，输入 `SELECT * FROM sys_user`
- **THEN** 返回对象的 verdict 为 BLOCKED，findings 中至少一项的 code 为 RESERVED_TABLE

#### Scenario: 放行返回 PASS

- **GIVEN** 已构造的引擎与策略
- **WHEN** 调用 check，输入 `SELECT 1`
- **THEN** 返回对象的 verdict 为 PASS，findings 为空

#### Scenario: 报告对象带方言与档位

- **GIVEN** 判定方言为 `postgres`
- **WHEN** 构造报告对象
- **THEN** 对象携带 dialect 与 dialect_tier（弃用政策保留字段）

#### Scenario: 报告对象带方言与证据等级

- **GIVEN** 以方言 `mysql` 构造的引擎
- **WHEN** 调用 check
- **THEN** 返回对象的 dialect 为 `mysql`，dialect_tier 为 `certified`，dialect_evidence 为 `A`

#### Scenario: 带行级过滤放行的两种结果

- **GIVEN** 已构造的引擎与策略，过滤为「列 create_by 等于 1 个值」
- **WHEN** 分别以 `SELECT * FROM goods` 与 `SELECT * FROM goods UNION SELECT * FROM goods` 调用 guard
- **THEN** 前者的结果为可执行且含执行计划，后者为拒绝、verdict 为 BLOCKED、findings 含 `SCOPE_NOT_APPLIED`，且不含 SQL 文本

#### Scenario: interpret 返回原语义报告

- **GIVEN** 一个可解析的 SQL 输入
- **WHEN** 调用 `interpret`
- **THEN** 返回的契约版本为 `interpretation/1`

#### Scenario: explain 接收计划载荷

- **GIVEN** 计划输入标记 `dialect=postgres`、受支持格式版本与合法载荷
- **WHEN** 调用 `explain`
- **THEN** 返回的契约版本为 `query-plan-analysis/1`，不执行或连接数据库

### Requirement: 判定期间不占用解释器锁

八个调用的计算期间 SHALL NOT 持有 Python 解释器锁，使多线程调用得以并行。

#### Scenario: 多线程判定确实并行

- **GIVEN** 8 个线程，各自对一批耗时约 5 毫秒的输入（SQL 或计划解析）重复调用 20 次
- **WHEN** 并发运行，并读取包内置的「同时在判定中的最大线程数」计数器（仅测试构建提供）
- **THEN** 计数器不小于 2——若计算期间持有解释器锁，该计数器恒为 1
