# lineage Specification

## Purpose

血缘：这条语句读了哪些表、写了哪些表；每个输出列来自哪些源列、经过了什么加工。给审计、迁移复核、模型改写前后对照用。说不清的地方如实写未知。

## Requirements

### Requirement: 表级血缘

每条语句 SHALL 给出读到的表与写到的表，每张表带 schema、原始写法与别名清单。CTE 是语句内部的结构，SHALL NOT 计入读到的表；表函数与表值表达式 SHALL 计入并标明种类。

#### Scenario: 读写各归各

- **GIVEN** 输入 `WITH t AS (SELECT * FROM orders) INSERT INTO report (id) SELECT id FROM t`
- **WHEN** 计算血缘
- **THEN** 读到的表含 orders，不含 t；写到的表含 report

#### Scenario: 只读查询没有写

- **GIVEN** 输入 `SELECT * FROM sales.orders o JOIN customers c ON o.customer_id = c.id`
- **WHEN** 计算血缘
- **THEN** 读到的表含 `sales.orders` 与 `customers`，写到的表为空，别名清单含 `o` 与 `c`

#### Scenario: 表函数计入并标明

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM generate_series(1, 10) AS g`
- **WHEN** 计算血缘
- **THEN** 读到的表含一项表函数 `generate_series`，标明种类为表函数

#### Scenario: 改表语句写到的表

- **GIVEN** 输入 `ALTER TABLE orders ADD COLUMN note TEXT`
- **WHEN** 计算血缘
- **THEN** 写到的表含 orders，读到的表为空

### Requirement: 每个输出列都有源列清单

查询语句的每个输出列 SHALL 给出源列清单，每项含表、列与关系。关系 SHALL 取五种之一：直通（输出就是源列本身）、变换（源列参与了表达式、函数或条件分支）、聚合（源列在聚合函数里）、常量（输出不含任何源列）、未知（缺目录或星号没展开，说不清）。

#### Scenario: 四种关系各一例

- **GIVEN** 输入 `SELECT o.id, o.amount * 2 AS double_amount, 'x' AS tag, UPPER(c.name) FROM orders o JOIN customers c ON o.customer_id = c.id`
- **WHEN** 计算血缘
- **THEN** `id` 的源列为 orders.id（直通）；`double_amount` 的源列为 orders.amount（变换）；`tag` 的关系为常量、源列清单为空；第四个输出列的源列为 customers.name（变换）

#### Scenario: 聚合

- **GIVEN** 输入 `SELECT customer_id, SUM(amount) FROM orders GROUP BY customer_id`
- **WHEN** 计算血缘
- **THEN** `customer_id` 的源列为 orders.customer_id（直通）；第二列的源列为 orders.amount（聚合）

#### Scenario: 条件分支

- **GIVEN** 输入 `SELECT CASE WHEN amount > 100 THEN amount ELSE 0 END AS capped FROM orders`
- **WHEN** 计算血缘
- **THEN** `capped` 的源列为 orders.amount（变换）

#### Scenario: 窗口函数

- **GIVEN** 输入 `SELECT id, RANK() OVER (PARTITION BY customer_id ORDER BY amount DESC) AS rk FROM orders`
- **WHEN** 计算血缘
- **THEN** `rk` 的源列为 orders.customer_id 与 orders.amount（变换）

### Requirement: 源列穿过 CTE、派生表与子查询

血缘 SHALL 沿作用域树向下追踪：输出列来自 CTE 或派生表时，SHALL 继续进入它的定义，直到落到目录里的表或外部表为止。中途的每一跳 SHALL 可回溯到对应的作用域。

#### Scenario: 穿过 CTE

- **GIVEN** 输入 `WITH t AS (SELECT id, amount * 2 AS double_amount FROM orders) SELECT double_amount FROM t`
- **WHEN** 计算血缘
- **THEN** 输出列 `double_amount` 的源列为 orders.amount（变换）

#### Scenario: 穿过两层派生表

- **GIVEN** 输入 `SELECT n FROM (SELECT n FROM (SELECT id + 1 AS n FROM orders) a) b`
- **WHEN** 计算血缘
- **THEN** 输出列 `n` 的源列为 orders.id（变换）

#### Scenario: 标量子查询

- **GIVEN** 输入 `SELECT c.name, (SELECT SUM(o.amount) FROM orders o WHERE o.customer_id = c.id) AS total FROM customers c`
- **WHEN** 计算血缘
- **THEN** `total` 的源列为 orders.amount（聚合）与 customers.id（变换）；`name` 的源列为 customers.name（直通）

### Requirement: 集合运算按位置取并集

集合运算的输出列 SHALL 按位置取各分支源列的并集。

#### Scenario: 两个分支的并集

- **GIVEN** 输入 `SELECT id, amount FROM orders UNION ALL SELECT id, amount FROM archived_orders`
- **WHEN** 计算血缘
- **THEN** 第二个输出列的源列为 orders.amount 与 archived_orders.amount，关系均为直通

### Requirement: 说不清时如实标未知

缺目录、星号没展开或列引用未解析时，血缘 SHALL 把对应的源列标为未知并写明原因，SHALL NOT 猜测来源，也 SHALL NOT 因缺目录而拒绝输出。

#### Scenario: 星号没展开

- **GIVEN** 不提供目录，输入 `WITH t AS (SELECT * FROM orders) SELECT * FROM t`
- **WHEN** 计算血缘
- **THEN** 输出列标为未知，原因为星号未展开；读到的表仍含 orders

#### Scenario: 有歧义的列

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，输入 `SELECT id FROM orders, customers`
- **WHEN** 计算血缘
- **THEN** 输出列 `id` 标为未知，原因为列有歧义

### Requirement: 增删改语句的血缘

`INSERT … SELECT` SHALL 按位置给出目标列的源列；`INSERT … VALUES` 的目标列关系为常量（字面量）或变换（表达式，源列只能来自语句里的子查询）；`UPDATE` SHALL 给出每个被赋值列的源列，并给出 WHERE 条件里引用的列；`MERGE` SHALL 给出目标列的源列。

#### Scenario: 插入来自查询

- **GIVEN** 输入 `INSERT INTO report (id, total) SELECT customer_id, SUM(amount) FROM orders GROUP BY customer_id`
- **WHEN** 计算血缘
- **THEN** 目标列 `id` 的源列为 orders.customer_id（直通）；目标列 `total` 的源列为 orders.amount（聚合）

#### Scenario: 更新的赋值与条件

- **GIVEN** 输入 `UPDATE orders SET amount = amount * 2 WHERE status = 'paid'`
- **WHEN** 计算血缘
- **THEN** 目标列 `amount` 的源列为 orders.amount（变换）；条件引用的列含 orders.status

#### Scenario: 合并

- **GIVEN** 方言为 `postgres`，输入 `MERGE INTO orders o USING staged_orders s ON o.id = s.id WHEN MATCHED THEN UPDATE SET amount = s.amount`
- **WHEN** 计算血缘
- **THEN** 目标列 `amount` 的源列为 staged_orders.amount（直通）

### Requirement: 三种输出

血缘 SHALL 能输出三种形态：连弩自己的 JSON（规范形态，带契约版本号，另两种都由它生成）、对齐 OpenLineage 列级血缘 facet 的 JSON、Mermaid 图。

#### Scenario: 自有 JSON 带版本号

- **GIVEN** 任意一条查询
- **WHEN** 输出自有 JSON
- **THEN** 含非空的契约版本号，解析回来后逐字段等于内部结果

#### Scenario: OpenLineage 形态

- **GIVEN** 输入 `SELECT o.id, c.name FROM orders o JOIN customers c ON o.customer_id = c.id`
- **WHEN** 输出 OpenLineage 列级血缘
- **THEN** 得到一份结构合法的 JSON，每个输出列对应一组输入字段（命名空间、数据集名、字段名），集合里不含源列为空的输出列

#### Scenario: Mermaid 图

- **GIVEN** 同上输入
- **WHEN** 输出 Mermaid
- **THEN** 得到一张合法的有向图，源列节点指向输出列节点，重复输出逐字节相同

### Requirement: 血缘差异

给定两条语句，引擎 SHALL 逐个输出列比较源列集合，给出新增、删除、不变三类；读到的表与写到的表 SHALL 另行比较增删。

#### Scenario: 换了数据来源

- **GIVEN** 第一条语句 `SELECT id, amount FROM orders`，第二条语句 `SELECT id, amount FROM archived_orders`
- **WHEN** 比较血缘
- **THEN** 两个输出列的源列都算新增（archived_orders）与删除（orders）；读到的表新增 archived_orders、删除 orders

#### Scenario: 没变化就是没变化

- **GIVEN** 同一条语句与自己比较
- **WHEN** 比较血缘
- **THEN** 全部输出列为不变，读写的表没有增删

#### Scenario: 输出列按名字对齐

- **GIVEN** 第一条语句 `SELECT id, amount FROM orders`，第二条语句 `SELECT id FROM orders`
- **WHEN** 比较血缘
- **THEN** `id` 为不变；`amount` 为删除

### Requirement: 结果确定

同一引擎版本、同一方言、同一输入与目录下，血缘的三种输出 SHALL 逐字节稳定，源列清单 SHALL 按确定的顺序排列。

#### Scenario: 重复计算一致

- **GIVEN** 同一方言、输入与目录
- **WHEN** 计算血缘三次
- **THEN** 三次的输出逐字节相同
