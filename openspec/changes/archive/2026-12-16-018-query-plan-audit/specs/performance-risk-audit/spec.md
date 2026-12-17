# Spec Delta

## ADDED Requirements

### Requirement: 静态与计划证据保持分层

静态 `PERF.*` 审核与计划 `PLAN.*` 分析 SHALL 分别保留输入来源、契约与发现编号；调用方可以独立调用两者，SHALL NOT 将计划发现并入 `advisories`、`PERF.*`、安全 `findings` 或 `report.verdict`。

#### Scenario: 没有计划时照常进行静态审核

- **GIVEN** 一条 SQL 与现有策略、目录，但没有执行计划载荷
- **WHEN** 运行静态性能审核
- **THEN** 只按现有规则输出 `PERF.*`，不产生计划结论

#### Scenario: 计划发现不改静态审核结果

- **GIVEN** 同一条 SQL 的静态审核结果与一个命中 `PLAN.001` 的调用方计划
- **WHEN** 分别运行静态审核与计划分析
- **THEN** 静态 `advisories` 与 `report.verdict` 保持原值，计划发现只出现在 `query-plan-analysis/1`

#### Scenario: 两类发现不合并为慢 SQL 布尔值

- **GIVEN** 一条 SQL 同时命中静态 `PERF.*` 与计划 `PLAN.*`
- **WHEN** 分别生成两个结果
- **THEN** 输出各自证据与编号，不产出“慢 SQL”布尔断言
