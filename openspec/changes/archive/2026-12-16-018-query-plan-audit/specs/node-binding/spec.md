# Spec Delta

## MODIFIED Requirements

### Requirement: 同步与异步两种调用

包 SHALL 为八个操作（check、guard、lint、format、analyze、interpret、explain、lineage）各提供同步与异步方法；`interpret` SHALL 接收 SQL 并返回 `interpretation/1`，`explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`；同一输入下同步与异步结果 SHALL 逐字节相同；异步方法 SHALL NOT 阻塞事件循环。

#### Scenario: 异步方法不阻塞事件循环

- **GIVEN** 一次较长的异步审核或计划解析与一个每毫秒触发的定时器
- **WHEN** 两边并发运行
- **THEN** 定时器的触发次数不低于只跑它自己时的九成

#### Scenario: 两种方法结果相同

- **GIVEN** 同一 SQL 或同一计划输入
- **WHEN** 分别调用同步与异步方法
- **THEN** 两份规范 JSON 逐字节相同

#### Scenario: 两种解释用途使用不同方法

- **GIVEN** 一份 SQL 与一份计划载荷
- **WHEN** 分别调用 `interpret(sql)` 与 `explain(plan)`
- **THEN** 前者返回 `interpretation/1`，后者返回 `query-plan-analysis/1`
