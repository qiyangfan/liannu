# Spec Delta

## ADDED Requirements

### Requirement: WITH 列表与 CTE 体按宽度排版

格式化器 SHALL 按 `line_width` 对 WITH 列表和 CTE 查询体自适应断行：内容放得下时保持紧凑，放不下时在 CTE 项与查询子句的安全边界断开；括号、列表顺序、词令牌与语法树 SHALL 保持不变。

#### Scenario: 短 CTE 体保持紧凑

- **GIVEN** 方言为 `postgres`、行宽 80，输入 `WITH recent_orders AS (SELECT order_id FROM orders) SELECT order_id FROM recent_orders`
- **WHEN** 格式化
- **THEN** CTE 查询体仍与 `WITH recent_orders AS (` 位于同一行，括号完整，输出语法树与输入相同

#### Scenario: 超宽 CTE 体在安全边界折行

- **GIVEN** 方言为 `postgres`、行宽 40，输入 `WITH c AS (SELECT order_id, customer_id, total FROM orders WHERE status = 'active') SELECT order_id FROM c`
- **WHEN** 格式化
- **THEN** CTE 体断为多行，投影项和查询子句按可断边界排版，`FROM orders` 与 `WHERE status = 'active'` 不再挤在包含全部投影项的超宽行中，括号完整且输出语法树与输入相同

#### Scenario: 多个 CTE 按原顺序折行

- **GIVEN** 方言为 `postgres`、行宽 30，输入 `WITH a AS (SELECT 1), b AS (SELECT 2) SELECT 1`
- **WHEN** 格式化
- **THEN** WITH 列表在 CTE 项之间断行，各 CTE 按输入顺序保留，重新格式化的结果逐字节相同
