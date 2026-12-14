# execution-limits Specification

## Purpose

执行限额：模型写的查询可能扫全表。行数上限、超时、只读事务按 002 的执行语法表落到 SQL 与前后置语句上，复杂度上限用 003 的评分；落不了实的明说由驱动兜底，要求强制而方言做不到时拒绝。放行的产物是一份执行计划。

## Requirements

### Requirement: 行数上限落到 SQL

生效策略含行数上限且方言支持行数限制语法时，产物的 SQL SHALL 带不超过该上限的行数限制：只看最外层查询已有的行数限制，取两者较小（子查询里的行数限制不动）；有偏移时保留偏移。

#### Scenario: 没有行数限制的查询

- **GIVEN** 方言为 `postgres`，行数上限 1000，输入 `SELECT * FROM orders`
- **WHEN** 请求放行
- **THEN** 产物的 SQL 以 `LIMIT 1000` 结尾，执行计划的取数上限为 1000

#### Scenario: 已有更小的限制保持不变

- **GIVEN** 同上，输入 `SELECT * FROM orders LIMIT 200`
- **WHEN** 请求放行
- **THEN** 产物仍为 `LIMIT 200`，取数上限为 200

#### Scenario: 已有更大的限制被压低

- **GIVEN** 同上，输入 `SELECT * FROM orders LIMIT 5000 OFFSET 20`
- **WHEN** 请求放行
- **THEN** 产物为 `LIMIT 1000 OFFSET 20`

#### Scenario: 子查询里的限制不动

- **GIVEN** 同上，输入 `SELECT * FROM (SELECT * FROM orders LIMIT 10) t`
- **WHEN** 请求放行
- **THEN** 产物为 `SELECT * FROM (SELECT * FROM orders LIMIT 10) t LIMIT 1000`，子查询原样保留

### Requirement: 方言没有对应语法时如实标明

方言在执行语法表里没有行数限制、超时或只读事务的语法时，执行计划 SHALL 把对应项标为 `driver`（由驱动落实）或 `unsupported`，SHALL NOT 生成该方言不存在的语法。策略要求全部由数据库侧强制时，上述任一项为 `driver` 或 `unsupported` SHALL 导致拒绝，问题项 code=LIMIT_NOT_ENFORCED，params 的原因为 UNSUPPORTED。

#### Scenario: 只能由驱动落实

- **GIVEN** 某方言在执行语法表里超时标为「仅驱动」，策略的超时为 5000 毫秒，不要求强制
- **WHEN** 请求放行
- **THEN** 结果为可执行，执行计划的超时项标为 `driver`、超时毫秒数为 5000，前置语句里没有该方言不存在的语法

#### Scenario: 要求强制而方言做不到

- **GIVEN** 同上，策略要求全部由数据库侧强制
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=LIMIT_NOT_ENFORCED，params 的原因为 UNSUPPORTED

### Requirement: 只读事务与超时按方言实例化

策略要求只读事务与超时时，执行计划的前置与后置语句 SHALL 按 002 的执行语法表生成，SHALL NOT 含任何其他语句。

#### Scenario: PostgreSQL 的前后置语句

- **GIVEN** 方言为 `postgres`，超时 5000 毫秒，要求只读事务，输入 `SELECT * FROM orders`
- **WHEN** 请求放行
- **THEN** 前置语句依次为 `BEGIN READ ONLY` 与 `SET LOCAL statement_timeout = 5000`，后置语句为 `ROLLBACK`

### Requirement: 复杂度上限

003 的复杂度评分超过策略上限时，引擎 SHALL 拦截，问题项 code=LIMIT_NOT_ENFORCED，params 含评分、上限与原因 COMPLEXITY；引擎 SHALL NOT 改写查询去降低复杂度。

#### Scenario: 评分超限被拒

- **GIVEN** 方言为 `postgres`，复杂度上限 3，输入一条评分为 4 的查询（1 + 1 个连接 + 2 × 1 个子查询）
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=LIMIT_NOT_ENFORCED，params 含评分 4 与上限 3

### Requirement: 最大 IN 列表长度

语句的最大 IN 列表长度超过策略上限时，引擎 SHALL 拦截，问题项 code=LIMIT_NOT_ENFORCED，params 含实际长度、上限与原因 IN_LIST。

#### Scenario: IN 列表超限被拒

- **GIVEN** 最大 IN 列表长度为 3，输入 `SELECT * FROM orders WHERE id IN (1, 2, 3, 4)`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=LIMIT_NOT_ENFORCED，params 含实际长度 4 与上限 3

### Requirement: 执行计划的字段

执行计划 SHALL 含 plan_version、sql、params、pre、post、max_rows、timeout_ms、row_limit_by、timeout_by、read_only_by、injected、sql_digest、policy_digest；序列化 SHALL 逐字节稳定，SHALL NOT 含耗时、路径等随调用变化的字段。

#### Scenario: 字段齐全且稳定

- **GIVEN** 行数上限 1000、超时 5000 毫秒，行级规则「goods」，输入 `SELECT * FROM goods`
- **WHEN** 连续请求放行两次并序列化
- **THEN** 两次输出逐字节相同；injected 的行级条件个数为 1；sql_digest 是产物 SQL 的摘要，policy_digest 是生效策略的摘要

#### Scenario: 摘要随内容变化

- **GIVEN** 同一输入
- **WHEN** 分别以行数上限 1000 与 2000 请求放行
- **THEN** 两次的 sql_digest 不同，policy_digest 也不同

### Requirement: 执行计划里的 SQL 必须自己能过判定

执行计划的 sql 字段 SHALL 通过同一份生效策略的判定（verdict=PASS）；行级注入与限额 SHALL 同时生效、互不影响。

#### Scenario: 注入与限额同时生效

- **GIVEN** 方言为 `postgres`，行级规则「goods」，行数上限 1000，输入 `SELECT * FROM goods ORDER BY id LIMIT 5000`
- **WHEN** 请求放行并对产物的 SQL 再判定
- **THEN** 产物的 SQL 含一个注入条件、ORDER BY 与 `LIMIT 1000`，再判定 verdict=PASS

### Requirement: 引擎不执行执行计划

引擎 SHALL 只产出执行计划的文本；执行 SHALL 由调用方或 007 的驱动封装完成，核心库在产出过程中 SHALL NOT 访问网络、文件、环境变量或进程。

#### Scenario: 无 IO 接口引用

- **GIVEN** `auth/` 与 `plan/` 模块全部源码
- **WHEN** 执行 001 约定的静态检查
- **THEN** 不出现对文件、网络、环境变量、进程接口的引用
