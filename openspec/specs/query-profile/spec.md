# query-profile Specification

## Purpose

画像：给一条 SQL 画一张「体检表」——不随字面量取值变化的指纹、一组整数指标、按公开公式算出的复杂度评分、表之间的连接图、读写了哪些表。指纹供慢查询归并与去重，评分供限额与审核分流。

## Requirements

### Requirement: 指纹只随查询结构变化

引擎 SHALL 为每条语句计算指纹：把语法树规范渲染一遍——字面量换成占位符、注释丢掉、关键字小写、标识符按方言的名字语义归一——再取 BLAKE3 哈希。空白、关键字大小写、字面量取值的不同 SHALL NOT 改变指纹；表名列名、语句结构、字面量个数的不同 SHALL 改变指纹。会被数据库执行的注释（MySQL 的 `/*! … */`）在语法树里本来就是代码，SHALL 参与指纹。

#### Scenario: 空白、关键字大小写、字面量取值不影响指纹

- **GIVEN** 两条输入 `SELECT  id  FROM orders WHERE amount > 100` 与 `select id from orders where amount > 999`
- **WHEN** 计算指纹
- **THEN** 两条的指纹相同

#### Scenario: 注释不影响指纹

- **GIVEN** 两条输入 `SELECT id FROM orders` 与 `SELECT id /* 今天的数据 */ FROM orders`
- **WHEN** 计算指纹
- **THEN** 两条的指纹相同

#### Scenario: 未加引号的名字按方言折叠

- **GIVEN** 方言为 `postgres`，两条输入 `SELECT id FROM Orders` 与 `SELECT id FROM orders`
- **WHEN** 计算指纹
- **THEN** 两条的指纹相同

#### Scenario: 表名列名不同则指纹不同

- **GIVEN** 两条输入 `SELECT id FROM orders` 与 `SELECT id FROM customers`
- **WHEN** 计算指纹
- **THEN** 两条的指纹不同

#### Scenario: 结构不同则指纹不同

- **GIVEN** 两条输入 `SELECT id FROM orders WHERE amount > 100` 与 `SELECT id FROM orders WHERE amount > 100 AND status = 'paid'`
- **WHEN** 计算指纹
- **THEN** 两条的指纹不同

#### Scenario: 字面量个数不同则指纹不同

- **GIVEN** 两条输入 `SELECT id FROM orders WHERE status IN (1, 2)` 与 `SELECT id FROM orders WHERE status IN (1, 2, 3)`
- **WHEN** 计算指纹
- **THEN** 两条的指纹不同

#### Scenario: 会被执行的注释按内容参与指纹

- **GIVEN** 方言为 `mysql`，两条输入 `SELECT 1 /*! AS n */` 与 `SELECT 1`
- **WHEN** 计算指纹
- **THEN** 两条的指纹不同

### Requirement: 指纹带算法版本

指纹 SHALL 以算法版本号开头；算法在该主版本内 SHALL NOT 改变。

#### Scenario: 指纹的形态

- **GIVEN** 任意一条语句
- **WHEN** 计算指纹
- **THEN** 得到形如「版本号冒号哈希」的文本，哈希为固定长度的十六进制

### Requirement: 指标清单

画像 SHALL 给出下列整数指标，每项都 SHALL 大于或等于 0：表数、连接数（按连接类型分别计）、子查询数、派生表数、CTE 数、集合运算分支数、嵌套深度、函数调用数、不同函数数、最大 IN 列表长度、字面量数、谓词数、OR 个数、CASE 个数、窗口函数数、聚合函数数、选择项数、星号个数。口径：连接数按连接图的边数计，逗号连接也算一条边；子查询数只数表达式位置与条件子句里的子查询，FROM 里的派生表不算；嵌套深度是最深的查询块到最外层的层数，最外层为 0；谓词数按 WHERE、HAVING 与连接条件里比较类谓词的叶子计（与、或树的叶子，`IN`、`BETWEEN`、`LIKE`、`IS NULL` 各算一个）。

#### Scenario: 指标逐项可数

- **GIVEN** 输入 `SELECT c.name, COUNT(*) AS n, ROW_NUMBER() OVER (PARTITION BY c.region ORDER BY COUNT(*) DESC) AS rk FROM orders o JOIN customers c ON o.customer_id = c.id WHERE o.status IN ('paid', 'shipped') AND (o.amount > 100 OR o.amount < 5) GROUP BY c.name, c.region`
- **WHEN** 计算画像
- **THEN** 表数为 2，内连接数为 1，子查询数为 0，嵌套深度为 0，窗口函数数为 1，聚合函数数为 2，最大 IN 列表长度为 2，OR 个数为 1，星号个数为 0

#### Scenario: 嵌套深度按查询块计

- **GIVEN** 输入 `SELECT * FROM (SELECT * FROM (SELECT 1 AS x) a) b`
- **WHEN** 计算画像
- **THEN** 派生表数为 2，嵌套深度为 2

### Requirement: 复杂度评分按公开公式计算

复杂度评分 SHALL 是整数，按下面的公式计算：

```
评分 = 1
     + 连接数
     + 2 × 子查询数
     + CTE 数 + 派生表数
     + 集合运算分支数
     + 窗口函数数
     + 嵌套深度 ÷ 2（向下取整）
     + 最大 IN 列表长度 ÷ 100（向下取整）
```

#### Scenario: 简单查询

- **GIVEN** 输入 `SELECT c.name, SUM(o.amount) FROM orders o JOIN customers c ON o.customer_id = c.id WHERE EXISTS (SELECT 1 FROM returns r WHERE r.order_id = o.id) GROUP BY c.name`
- **WHEN** 计算评分
- **THEN** 评分为 4（1 + 1 个连接 + 2 × 1 个子查询）

#### Scenario: 较复杂的查询

- **GIVEN** 输入 `WITH t AS (SELECT id, RANK() OVER (ORDER BY amount) AS rk FROM orders) SELECT a.id, t.rk FROM a JOIN b ON a.id = b.id JOIN c ON b.id = c.id CROSS JOIN t`
- **WHEN** 计算评分
- **THEN** 评分为 6（1 + 3 个连接 + 1 个 CTE + 1 个窗口函数；子查询、派生表、集合运算分支均为 0，嵌套深度 1 不足 2 折成 0，IN 列表为 0）

### Requirement: 复杂度档位与可调阈值

评分 SHALL 映射到三档：低（小于 5）、中（5 到 14）、高（大于或等于 15）。三档的分界 SHALL 可在策略里调整；默认分界在同一主版本内 SHALL NOT 改变。

#### Scenario: 档位分界

- **GIVEN** 评分分别为 4、5、14、15
- **WHEN** 映射档位
- **THEN** 依次为低、中、中、高

#### Scenario: 调整分界

- **GIVEN** 策略把中档起点设为 3
- **WHEN** 对评分 4 的语句映射档位
- **THEN** 档位为中

### Requirement: 连接图

画像 SHALL 给出连接图：节点是表，边带左右两表、连接类型，以及等值连接时相等的列对（各带所属表）。没有连接条件的笛卡尔积 SHALL 单独标出。

#### Scenario: 等值连接的列对

- **GIVEN** 输入 `SELECT * FROM orders o JOIN customers c ON o.customer_id = c.id LEFT JOIN regions r ON c.region_id = r.id`
- **WHEN** 计算连接图
- **THEN** 有两条边：orders 到 customers（内连接，列对 o.customer_id 与 c.id）、customers 到 regions（左连接，列对 c.region_id 与 r.id）

#### Scenario: 笛卡尔积单独标出

- **GIVEN** 输入 `SELECT * FROM orders, customers`
- **WHEN** 计算连接图
- **THEN** 有一条无条件的边，标为笛卡尔积

### Requirement: 读写集合

画像 SHALL 给出读到的表与写到的表；读集合口径与血缘一致，写到的表 SHALL 覆盖数据修改与结构变更的目标表（多目标形态全量收集，非表对象不收）。画像对 CTE 的判定 SHALL 使用与名称解析相同的表类方言事实，SHALL NOT 私设折叠或引号口径，也 SHALL NOT 随目录或策略变化。

#### Scenario: 读写集合与血缘一致

- **GIVEN** 输入 `INSERT INTO report SELECT * FROM staging`
- **WHEN** 计算画像与血缘
- **THEN** 画像的读写集合与血缘的表级血缘相同

#### Scenario: 带引号 CTE 定义上与血缘同口径

- **GIVEN** 方言 `postgres`，输入 `WITH "Foo" AS (SELECT 1 AS x) SELECT * FROM foo`
- **WHEN** 计算画像与血缘
- **THEN** 画像对 `foo` 的 CTE 判定与血缘一致（按标识符匹配语义精确比对、不匹配，`foo` 计入读集合）；不带引号的 CTE 定义与引用（`WITH foo AS … SELECT * FROM FOO`）则两边都按折叠口径判为 CTE、不计入读集合

#### Scenario: 目录大小写策略不改变 CTE 画像

- **GIVEN** 方言 `postgres`，输入 `WITH foo AS (SELECT 1 AS id) SELECT id FROM FOO`
- **AND** 分别提供 `case_sensitive = true` 与 `case_sensitive = false` 的目录
- **WHEN** 计算名称解析与画像
- **THEN** 两种目录策略下，`FOO` 都按 PostgreSQL 表类方言事实匹配 CTE，画像读集合相同

### Requirement: 画像不依赖目录与策略

画像的指纹、指标、评分与连接图 SHALL 只由语句与方言决定；带不带目录、换不换策略，结果 SHALL 逐字节相同。

#### Scenario: 换目录换策略画像不变

- **GIVEN** 同一输入，一次不带目录与默认策略，一次带目录与另一份策略
- **WHEN** 计算画像
- **THEN** 两次的画像逐字节相同

### Requirement: 结果确定

同一引擎版本、同一方言、同一输入下，画像 SHALL 逐字节稳定。

#### Scenario: 重复计算一致

- **GIVEN** 同一方言与输入
- **WHEN** 计算画像三次
- **THEN** 三次的输出逐字节相同
