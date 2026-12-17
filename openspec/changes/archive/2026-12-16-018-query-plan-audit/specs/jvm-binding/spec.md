# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面与资源释放

包 SHALL 提供 `Engine`、`Policy`（均实现 `AutoCloseable`）与八个操作的方法；旧语义报告通过 `interpret` 返回 `interpretation/1`，计划分析通过 `explain` 接收计划输入并返回 `query-plan-analysis/1`；返回值 SHALL 为由契约生成的不可变记录类；`close` SHALL 释放原生句柄，重复调用 `close` SHALL NOT 出错。

#### Scenario: 试用完即释放

- **WHEN** 以试用资源的方式构造引擎、调用判定、退出代码块后再次使用该引擎
- **THEN** 判定结果正确；退出后再次使用得到明确的「已关闭」错误，而不是崩溃

#### Scenario: 两类分析方法使用不同契约

- **GIVEN** 一份 SQL 输入与一份合法的已标记查询计划
- **WHEN** 分别调用 `interpret` 与 `explain`
- **THEN** 得到的记录类分别对应 `interpretation/1` 与 `query-plan-analysis/1`
