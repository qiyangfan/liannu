# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面与资源释放

`liannu-go` SHALL 提供 `NewEngine`、`NewPolicy` 与八个操作的方法：Check、Guard、Lint、Format、Analyze、Interpret、Explain、Lineage；`Interpret` SHALL 返回 `interpretation/1`，`Explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`。`Engine` 与 `Policy` SHALL 实现 `Close`，并在被回收时由运行时清理释放原生句柄。

#### Scenario: 不调 Close 也不漏

- **GIVEN** 循环构造一万个引擎并丢弃，不调用 `Close`
- **WHEN** 运行结束后在地址 sanitizer 下检查
- **THEN** 没有内存泄漏报告

#### Scenario: 关闭后使用

- **WHEN** 调用 `Close` 之后再调用该引擎的方法
- **THEN** 返回指明「已关闭」的错误，进程不崩

#### Scenario: 语义与计划方法返回不同契约

- **GIVEN** 一份 SQL 与一份合法的已标记数据库计划载荷
- **WHEN** 分别调用 `Interpret` 与 `Explain`
- **THEN** 返回类型分别对应 `interpretation/1` 与 `query-plan-analysis/1`
