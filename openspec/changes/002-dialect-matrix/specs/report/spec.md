# Spec Delta

## Purpose

报告新增证据等级字段；其余字段与码表不变。

## MODIFIED Requirements

### Requirement: 报告的顶层字段

报告 SHALL 含 contract_version、engine_version、dialect、dialect_tier、dialect_evidence、verdict、code、reason、statement_count、statements、main_table、tables 与 findings。statements 每项 SHALL 含序号、类型与是否只读；main_table 取不到时 SHALL 为空值。

#### Scenario: 放行报告的字段

- **GIVEN** 方言为 `postgres`，输入 `SELECT 1`
- **WHEN** 判定
- **THEN** dialect 为 `postgres`，dialect_tier 为 `certified`，dialect_evidence 为 `A`，statement_count 为 1，statements 含一项（序号 0、类型 query、只读），main_table 为空，tables 为空，findings 为空

#### Scenario: 多表查询的语句与表引用

- **GIVEN** 输入 `SELECT * FROM a JOIN b ON a.id = b.id`
- **WHEN** 判定
- **THEN** statement_count 为 1，statements 含一项只读查询，tables 含 a 与 b，main_table 为 a
