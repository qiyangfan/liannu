# Spec Delta

## MODIFIED Requirements

### Requirement: 同步与异步两种调用

包 SHALL 为十三个操作（check、guard、lint、format、analyze、interpret、explain、lineage、mongo、es、redis、milvus、memcached）各提供同步与异步方法；`interpret` SHALL 接收 SQL 并返回 `interpretation/1`，`explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`，模型方法 SHALL 接收对应模型的请求文档与显式来源声明并返回 `model-envelope/1`；模型异步方法 SHALL 在线程池执行并返回与对应同步文本方法逐字节相同的规范 JSON；异步方法 SHALL NOT 阻塞事件循环。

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

#### Scenario: 模型方法返回外壳

- **GIVEN** 一份 Memcached 命令数组与来源声明
- **WHEN** 分别调用 memcached 同步与异步方法
- **THEN** 两份结果为 `model-envelope/1` 且逐字节相同

#### Scenario: 模型方法与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别经模型方法序列化与对应 CLI 子命令输出
- **THEN** 两份 JSON 逐字节相同
