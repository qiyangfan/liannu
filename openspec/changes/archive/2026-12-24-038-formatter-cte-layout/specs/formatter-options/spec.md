# Spec Delta

## MODIFIED Requirements

### Requirement: 逗号位置

`comma_position` 为 `leading` 时，断开的列表里逗号 SHALL 移到下一行的行首；为 `trailing` 时留在上一行的行尾。没断开的列表不受影响。该要求适用于 SELECT 投影列表与 WITH CTE 列表。

#### Scenario: 行首逗号

- **GIVEN** 行宽 28，`comma_position` 为 `leading`，输入 `SELECT id, customer_id, amount FROM t`
- **WHEN** 格式化
- **THEN** 输出为 `SELECT`、缩进 2 格的 `id`、缩进 2 格的 `, customer_id`、缩进 2 格的 `, amount`、`FROM t` 共五行

#### Scenario: 行尾逗号

- **GIVEN** 同上输入与行宽，`comma_position` 为 `trailing`
- **WHEN** 格式化
- **THEN** 输出为 `SELECT`、`id,`、`customer_id,`、`amount`、`FROM t` 共五行，中间三行缩进 2 格

#### Scenario: WITH 列表断开时行首逗号

- **GIVEN** 方言为 `postgres`、行宽 30、`comma_position` 为 `leading`，输入 `WITH a AS (SELECT 1), b AS (SELECT 2) SELECT 1`
- **WHEN** 格式化
- **THEN** WITH 列表在 CTE 项之间断开，第二个 CTE 所在行的首个非空白字符为逗号，两个短 CTE 体仍保持紧凑

#### Scenario: WITH 列表断开时行尾逗号

- **GIVEN** 同上输入与行宽，`comma_position` 为 `trailing`
- **WHEN** 格式化
- **THEN** 第一个 CTE 所在行以逗号结尾，第二个 CTE 从下一行开始，两个 CTE 的输入顺序不变
