# jvm-binding Specification

## Purpose

JVM 绑定（`liannu-java`）：用 Java 的外部函数与内存接口（FFM）调 C 接口；记录类由契约生成；原生库按平台分 jar。最低 JDK 22，不需要开预览特性。

## Requirements

### Requirement: 最低 JDK 22，不需要预览特性

`liannu-java` SHALL 能在 JDK 22 及以上运行，SHALL NOT 要求 `--enable-preview`。

#### Scenario: 不开预览特性也能跑

- **GIVEN** JDK 22 与 JDK 的最新长期支持版
- **WHEN** 不加任何 JVM 参数运行一致性向量
- **THEN** 都能运行，输出逐字节一致

### Requirement: 接口面与资源释放

包 SHALL 提供 `Engine`、`Policy`（均实现 `AutoCloseable`）与八个操作的方法；旧语义报告通过 `interpret` 返回 `interpretation/1`，计划分析通过 `explain` 接收计划输入并返回 `query-plan-analysis/1`；返回值 SHALL 为由契约生成的不可变记录类；`close` SHALL 释放原生句柄，重复调用 `close` SHALL NOT 出错。

#### Scenario: 试用完即释放

- **WHEN** 以试用资源的方式构造引擎、调用判定、退出代码块后再次使用该引擎
- **THEN** 判定结果正确；退出后再次使用得到明确的「已关闭」错误，而不是崩溃

#### Scenario: 两类分析方法使用不同契约

- **GIVEN** 一份 SQL 输入与一份合法的已标记查询计划
- **WHEN** 分别调用 `interpret` 与 `explain`
- **THEN** 得到的记录类分别对应 `interpretation/1` 与 `query-plan-analysis/1`

### Requirement: 原生库按平台分发

原生库 SHALL 按平台拆成可选依赖的 jar；加载时 SHALL 按当前平台与架构选择；找不到对应平台时 SHALL 给出指明平台与架构的英文错误。

#### Scenario: 平台不匹配

- **GIVEN** 一个没有登记原生库的平台与架构组合
- **WHEN** 构造引擎
- **THEN** 抛出带平台与架构说明的错误，不是 `UnsatisfiedLinkError`

### Requirement: 线程安全

同一 `Engine` 与 `Policy` 被多线程并发使用时，结果 SHALL 与单线程逐字节一致。

#### Scenario: 多线程一致

- **GIVEN** 一个引擎、一个策略与一组输入
- **WHEN** 用虚拟线程并发判定全部输入
- **THEN** 每个输入的结果与单线程逐字节相同

### Requirement: 异常与 C 接口的错误码一一对应

输入错误、策略错误、非法 UTF-8、输入超限、引擎内部错误 SHALL 分别抛出 `LiannuInputException`、`LiannuPolicyException`、`LiannuEncodingException`、`LiannuLimitException`、`LiannuException`，对应关系见 `design.md` D2 的对照表；判定、审核、放行本身 SHALL NOT 因输入内容而抛异常（SQL 超过引擎的输入上限是一份 verdict=ERROR 的结果，不抛异常）。

#### Scenario: 未登记方言

- **WHEN** 以方言 `db2` 构造引擎
- **THEN** 抛出 `LiannuInputException`

### Requirement: 输出与向量一致

JVM 入口跑向量集的输出 SHALL 与期望逐字节相同。

#### Scenario: 向量回放

- **WHEN** 在 JVM 入口回放向量集
- **THEN** 全部逐字节一致
