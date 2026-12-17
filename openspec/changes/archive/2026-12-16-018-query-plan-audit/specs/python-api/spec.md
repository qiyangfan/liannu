# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面覆盖全部能力

Python 包 SHALL 提供引擎、策略、目录、主体属性的构造；check、guard、lint、format、analyze、interpret、explain、lineage 八个调用；dialects、rules 两个清单函数。`interpret` 接收 SQL 判定输入并返回 `interpretation/1`；`explain` 接收显式方言、格式版本与计划载荷并返回 `query-plan-analysis/1`。结果 SHALL 为带类型标注的不可变对象。

#### Scenario: 七个调用各有返回对象

- **WHEN** 对同一引擎分别调用 check、guard、lint、format、analyze、interpret、lineage 七个操作
- **THEN** 得到七种不同的结果对象，字段与各自契约一致

#### Scenario: 放行返回执行计划

- **GIVEN** 方言为 `postgres`，策略含行级规则「goods：create_by 等于主体属性 user」与行数上限 1000，主体属性 user 为 7
- **WHEN** 调用 guard，输入 `SELECT * FROM goods`
- **THEN** 结果为可执行，含执行计划（参数 `ds_0` 的值为 7、取数上限 1000）

#### Scenario: interpret 返回旧语义报告

- **GIVEN** SQL 为 `SELECT 1`
- **WHEN** 调用 `interpret`
- **THEN** 返回 `interpretation/1`，含原语义解释字段

#### Scenario: explain 返回计划报告

- **GIVEN** PostgreSQL 方言、已登记 JSON 格式标识与一份有效计划载荷
- **WHEN** 调用 `explain`
- **THEN** 返回 `query-plan-analysis/1`，不连接数据库

### Requirement: 纯计算期间不占解释器锁

八个调用在内核计算期间 SHALL 释放全局解释器锁；多线程并发调用的结果 SHALL 与单线程逐字节一致。

#### Scenario: 并发不被阻塞

- **GIVEN** 一个线程在做一次较长的审核或计划解析，另一个线程每隔一毫秒计数
- **WHEN** 两线程并发运行
- **THEN** 计数线程的计数不低于只跑它自己时的九成
