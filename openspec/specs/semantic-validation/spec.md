# semantic-validation Specification

## Purpose

对照表结构目录的语义检查：模型写 SQL 最常犯的十五种错——表名写错、列名写错、列有歧义、分组不合法、集合运算对不上……每条检查有固定编号、默认严重度与建议；目录不完整时不乱报「不存在」；永远不改变安全判定的结论。

| 编号 | 检查什么 | 默认 | 需要目录 |
| --- | --- | --- | --- |
| SEM.001 | 表不在目录里 | 严重 | 是 |
| SEM.002 | 列不在所属表里 | 严重 | 是 |
| SEM.003 | 列有歧义 | 严重 | 是 |
| SEM.004 | 未分组的非聚合列 | 严重 | 部分 |
| SEM.005 | DISTINCT 的排序项不在选择列表（只在要求排序列必须出现在选择列表的方言里报） | 严重 | 否 |
| SEM.006 | 集合运算列数不同 | 严重 | 否 |
| SEM.007 | 集合运算同位置类型族不相容 | 警告 | 是 |
| SEM.008 | 排序或分组序号越界，或该方言不支持分组序号 | 严重 | 否 |
| SEM.009 | HAVING 引用了既非聚合也非分组的列（MySQL、ClickHouse 降为警告） | 严重 | 否 |
| SEM.010 | 比较两侧类型族不相容 | 警告 | 是 |
| SEM.011 | 聚合套聚合 | 严重 | 否 |
| SEM.012 | 已登记参数个数的函数被传错个数 | 严重 | 否 |
| SEM.013 | CTE 定义了没被引用 | 提示 | 否 |
| SEM.014 | 引用了不存在的别名 | 严重 | 否 |
| SEM.015 | ON 引用了不参与连接的来源 | 严重 | 否 |

## Requirements

### Requirement: 语义问题项沿用判定报告的问题项结构

每个语义问题项 SHALL 含 code（形如 `SEM.001`）、级别、英文 message、所属语句序号、params、位置与 suggestion，字段含义与 001 判定报告的问题项一致。级别 SHALL 只取严重、警告、提示三种之一。语义问题项 SHALL NOT 改变安全判定的 verdict。

#### Scenario: 语义问题项字段齐全

- **GIVEN** 目录里 schema `public` 标为完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 语义校验
- **THEN** 问题项 code=SEM.001、级别=严重、位置指向 `odrs`、params 含表名 odrs、suggestion 非空且为英文

#### Scenario: 语义问题不影响安全结论

- **GIVEN** 输入 `SELECT note FROM orders`，目录里表 `orders` 的列完整且没有列 `note`
- **WHEN** 带目录判定
- **THEN** verdict=PASS，语义问题项含 code=SEM.002

### Requirement: 规则清单与默认严重度固定

引擎 SHALL 实现上面清单里的十五条规则；编号与默认严重度在同一主版本内 SHALL NOT 改变。

#### Scenario: 编号都在清单内

- **GIVEN** 语义校验的全部用例
- **WHEN** 回放并收集全部问题码与级别
- **THEN** 每个问题码都在上面的清单里，级别与清单在该方言下的默认一致

### Requirement: SEM.001 表不在目录里

表引用归为「无法识别」且所在 schema 标为完整时 SHALL 报 SEM.001；schema 不完整时 SHALL NOT 报。

#### Scenario: 报表不存在

- **GIVEN** 目录里 schema `public` 标为完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 语义校验
- **THEN** 产生 SEM.001，位置指向 `odrs`

#### Scenario: schema 不完整时不报

- **GIVEN** 目录里 schema `public` 标为不完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.001

### Requirement: SEM.002 列不在所属表里

列引用状态为未找到、来源确定、且该来源的列完整时 SHALL 报 SEM.002；来源的列不完整时 SHALL NOT 报。增删改语句的目标列 SHALL 同样检查。

#### Scenario: 报列不存在

- **GIVEN** 目录里 `orders` 的列完整且只有 `id`、`amount`，输入 `SELECT note FROM orders`
- **WHEN** 语义校验
- **THEN** 产生 SEM.002，params 含表名 orders 与列名 note

#### Scenario: 列不完整时不报

- **GIVEN** 目录里 `orders` 的列标为不完整，输入 `SELECT note FROM orders`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.002

#### Scenario: 插入的目标列同样检查

- **GIVEN** 目录里 `orders` 的列完整且只有 `id`、`amount`，输入 `INSERT INTO orders (note) VALUES ('x')`
- **WHEN** 语义校验
- **THEN** 产生 SEM.002，位置指向目标列 `note`

### Requirement: SEM.003 列有歧义

列引用状态为有歧义时 SHALL 报 SEM.003，params SHALL 含全部候选来源。

#### Scenario: 同名列不限定

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，输入 `SELECT id FROM orders, customers`
- **WHEN** 语义校验
- **THEN** 产生 SEM.003，params 含候选来源 orders 与 customers

### Requirement: SEM.004 未分组的非聚合列

有分组或聚合函数的查询里，选择列表或 HAVING 中既不在分组列表里、也不在聚合函数的参数里、也不函数依赖于分组列的裸列引用 SHALL 报 SEM.004。函数依赖按方言的能力档位判定：不支持的方言一律不算函数依赖；只认本表主键的方言（PostgreSQL）在分组列包含来源表的主键时 SHALL NOT 报；还穿过连接等值与派生表的方言（MySQL）在这两种情形下也 SHALL NOT 报。方言允许未分组列取任意值时（SQLite、MySQL 宽松模式），级别降为警告。

#### Scenario: 报未分组列

- **GIVEN** 输入 `SELECT customer_id, status, SUM(amount) FROM orders GROUP BY customer_id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.004，位置指向 `status`

#### Scenario: 主键函数依赖不报

- **GIVEN** 方言为 `postgres`，目录里 `orders` 的主键是 `id`，输入 `SELECT id, customer_id, COUNT(*) FROM orders GROUP BY id`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.004

#### Scenario: 宽松方言降为警告

- **GIVEN** 方言为 `sqlite`，输入 `SELECT customer_id, status, SUM(amount) FROM orders GROUP BY customer_id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.004，级别为警告

#### Scenario: 不支持函数依赖的方言照样报

- **GIVEN** 方言为 `duckdb`，目录里 `orders` 的主键是 `id`，输入 `SELECT id, customer_id, COUNT(*) FROM orders GROUP BY id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.004，位置指向 `customer_id`

#### Scenario: MySQL 的函数依赖穿过派生表

- **GIVEN** 方言为 `mysql`，目录里 `orders` 的主键是 `id`，输入 `SELECT s.id, s.customer_id FROM (SELECT id, customer_id FROM orders) s GROUP BY s.id`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.004；方言换成 `postgres` 则产生 SEM.004

#### Scenario: 聚合函数里的列不算未分组

- **GIVEN** 输入 `SELECT customer_id, SUM(amount), MAX(status) FROM orders GROUP BY customer_id`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.004

### Requirement: SEM.005 DISTINCT 的排序项不在选择列表

`SELECT DISTINCT` 查询的排序子句里出现不在选择列表里的列引用，且方言要求排序列必须出现在选择列表时，SHALL 报 SEM.005；方言不要求时 SHALL NOT 报。

#### Scenario: 报排序列不在选择列表

- **GIVEN** 方言为 `postgres`，输入 `SELECT DISTINCT customer_id FROM orders ORDER BY amount`
- **WHEN** 语义校验
- **THEN** 产生 SEM.005，位置指向排序项 `amount`

#### Scenario: 排序列在选择列表里不报

- **GIVEN** 方言为 `postgres`，输入 `SELECT DISTINCT customer_id, amount FROM orders ORDER BY amount`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.005

#### Scenario: 不要求排序列出现在选择列表的方言不报

- **GIVEN** 方言为 `duckdb`，输入 `SELECT DISTINCT customer_id FROM orders ORDER BY amount`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.005

### Requirement: SEM.006 集合运算列数不同

集合运算相邻两个分支的输出列数不同时 SHALL 报 SEM.006；`INSERT … SELECT …` 的选择列表列数与目标列数不同时 SHALL 同样报，params SHALL 含两边的列数。INSERT 不带目标列清单时，目标列数只有目录在且目标表的列完整才知道，这时没有目录 SHALL 不判。

#### Scenario: 两个分支列数不同

- **GIVEN** 输入 `SELECT id, amount FROM orders UNION SELECT id FROM customers`
- **WHEN** 语义校验
- **THEN** 产生 SEM.006，params 含列数 2 与 1

#### Scenario: 插入的列数对不上

- **GIVEN** 输入 `INSERT INTO orders (id) SELECT id, amount FROM customers`
- **WHEN** 语义校验
- **THEN** 产生 SEM.006，params 含列数 1 与 2

### Requirement: SEM.007 集合运算同位置类型族不相容

目录在、且集合运算相邻两个分支同一位置的输出列类型族不同（数值、文本、时间、布尔、其他五族之一对另一族）时 SHALL 报 SEM.007。

#### Scenario: 文本对数值

- **GIVEN** 目录里 `orders.note` 是文本、`customers.id` 是数值，输入 `SELECT note FROM orders UNION SELECT id FROM customers`
- **WHEN** 语义校验
- **THEN** 产生 SEM.007，位置指向第二个分支的 `id`

#### Scenario: 类型族相同不报

- **GIVEN** 目录里 `orders.id` 与 `customers.id` 都是数值，输入 `SELECT id FROM orders UNION SELECT id FROM customers`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.007

### Requirement: SEM.008 排序或分组序号越界

排序或分组子句里的序号大于选择列表的项数时 SHALL 报 SEM.008。

#### Scenario: 排序序号越界

- **GIVEN** 输入 `SELECT id, amount FROM orders ORDER BY 3`
- **WHEN** 语义校验
- **THEN** 产生 SEM.008，位置指向 `3`

#### Scenario: 序号在范围内不报

- **GIVEN** 输入 `SELECT id, amount FROM orders ORDER BY 2 DESC`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.008

#### Scenario: 不支持分组序号的方言

- **GIVEN** 方言为 `mssql`，输入 `SELECT id, amount FROM orders GROUP BY 1`
- **WHEN** 语义校验
- **THEN** 产生 SEM.008，params 指明该方言不支持分组序号

### Requirement: SEM.009 HAVING 引用了既非聚合也非分组的列

HAVING 子句里既不在分组列表里、也不在聚合函数参数里、也不函数依赖于分组列的裸列引用 SHALL 报 SEM.009。数据库不拒绝这种写法的方言（MySQL、ClickHouse，取值来自组内任意一行）SHALL 以警告级报。

#### Scenario: 报 HAVING 里的非分组列

- **GIVEN** 输入 `SELECT customer_id FROM orders GROUP BY customer_id HAVING status = 'paid'`
- **WHEN** 语义校验
- **THEN** 产生 SEM.009，位置指向 `status`

#### Scenario: HAVING 里的聚合不报

- **GIVEN** 输入 `SELECT customer_id FROM orders GROUP BY customer_id HAVING SUM(amount) > 100`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.009

#### Scenario: 数据库不拒绝的方言降为警告

- **GIVEN** 输入 `SELECT customer_id FROM orders GROUP BY customer_id HAVING status = 'paid'`
- **WHEN** 分别以方言 `postgres` 与 `mysql` 语义校验
- **THEN** 前者产生 SEM.009（严重），后者产生 SEM.009（警告）

### Requirement: SEM.010 比较两侧类型族不相容

目录在、且比较运算两侧都是已知的列类型族且不同时 SHALL 报 SEM.010；任一侧类型未知时 SHALL NOT 报。

#### Scenario: 数值列直接和文本列比较

- **GIVEN** 目录里 `orders.amount` 是数值、`customers.name` 是文本，输入 `SELECT 1 FROM orders o JOIN customers c ON o.amount = c.name`
- **WHEN** 语义校验
- **THEN** 产生 SEM.010，位置指向 `o.amount = c.name`

#### Scenario: 类型未知不报

- **GIVEN** 不提供目录，输入 `SELECT 1 FROM orders o JOIN customers c ON o.amount = c.name`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.010

### Requirement: SEM.011 聚合套聚合

聚合函数的参数里直接或间接出现另一个聚合函数时 SHALL 报 SEM.011。

#### Scenario: 聚合套聚合

- **GIVEN** 输入 `SELECT customer_id, SUM(MAX(amount)) FROM orders GROUP BY customer_id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.011，位置指向 `SUM(MAX(amount))`

### Requirement: SEM.012 函数参数个数不对

函数在方言的参数个数登记表里、且调用时的参数个数不在登记的最少到最多之间时 SHALL 报 SEM.012。不在登记表里的函数 SHALL NOT 报。

#### Scenario: 报参数个数不对

- **GIVEN** 方言为 `mysql`，输入 `SELECT SUBSTRING_INDEX(name, ',') FROM customers`
- **WHEN** 语义校验
- **THEN** 产生 SEM.012，params 含函数名 substring_index、登记的最少与最多个数 3、实际个数 2

#### Scenario: 参数个数在范围内不报

- **GIVEN** 方言为 `mysql`，输入 `SELECT SUBSTRING_INDEX(name, ',', 1) FROM customers`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.012

#### Scenario: 没登记的函数不报

- **GIVEN** 输入 `SELECT some_extension_function(1, 2, 3)`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.012

### Requirement: SEM.013 CTE 定义了没被引用

WITH 子句里定义、但在同一条语句里没有任何引用的 CTE SHALL 报 SEM.013。

#### Scenario: 报没被引用的 CTE

- **GIVEN** 输入 `WITH t AS (SELECT 1 AS x), u AS (SELECT 2 AS y) SELECT * FROM t`
- **WHEN** 语义校验
- **THEN** 产生 SEM.013，位置指向 CTE 名字 `u`

#### Scenario: 被引用的不报

- **GIVEN** 输入 `WITH t AS (SELECT 1 AS x) SELECT * FROM t`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.013

### Requirement: SEM.014 引用了不存在的别名

带限定的列引用在可见的各层作用域里都找不到同名来源时 SHALL 报 SEM.014。

#### Scenario: 别名不存在

- **GIVEN** 输入 `SELECT x.id FROM orders o`
- **WHEN** 语义校验
- **THEN** 产生 SEM.014，params 含别名 x

### Requirement: SEM.015 ON 引用了不参与连接的来源

连接条件里引用了既不属于该连接两侧、也不属于外层作用域的来源时 SHALL 报 SEM.015。

#### Scenario: 引用了后面才出现的表

- **GIVEN** 输入 `SELECT * FROM a JOIN b ON a.id = c.id JOIN c ON c.id = a.id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.015，位置指向第一个连接条件里的 `c.id`

#### Scenario: 引用外层来源不报

- **GIVEN** 输入 `SELECT * FROM customers c WHERE EXISTS (SELECT * FROM orders o JOIN returns r ON o.id = r.order_id AND o.customer_id = c.id)`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.015

### Requirement: 方言语义事实表带证据等级

引擎 SHALL 内置一张方言语义事实表（`research.md` 4 是立项时的实测矩阵）：输出别名在每个子句里的可见性与同名时的优先级、函数依赖的能力档位、序号可不可用、未分组列与 DISTINCT 排序项管不管。每格 SHALL 带证据等级；没有核实的格 SHALL 按严格处理，并在结果里标注这是未核实的事实。

#### Scenario: 未核实的事实按严格处理并标注

- **GIVEN** 某个方言的「分组子句能否引用输出别名」没有核实，输入 `SELECT amount * 2 AS double_amount FROM orders GROUP BY double_amount`，目录里 `orders` 没有列 `double_amount`
- **WHEN** 解析并做语义校验
- **THEN** `double_amount` 的状态为未找到，产生 SEM.002，问题项的 params 里标明依据的事实未核实

### Requirement: 需要目录的规则没有目录时不触发

没有目录时，引擎 SHALL NOT 产生 SEM.001、SEM.002、SEM.003、SEM.007、SEM.010，SHALL NOT 把缺目录报成「不存在」；不需要目录的规则照常工作。

#### Scenario: 没有目录时只跑不依赖目录的规则

- **GIVEN** 不提供目录，输入 `SELECT SUM(MAX(amount)) FROM (SELECT 1 AS amount) t JOIN (SELECT 1 AS id) u ON t.amount = v.id JOIN (SELECT 1 AS id) v ON true`
- **WHEN** 语义校验
- **THEN** 产生 SEM.011 与 SEM.015，不产生 SEM.001、SEM.002、SEM.003、SEM.007、SEM.010

### Requirement: 规则可以停用与调级

策略 SHALL 能停用单条规则或把它的级别在严重、警告、提示之间调整；停用的规则 SHALL 不产生任何问题项。

#### Scenario: 停用提示级规则

- **GIVEN** 策略停用 SEM.013，输入 `WITH t AS (SELECT 1 AS x), u AS (SELECT 2 AS y) SELECT * FROM t`
- **WHEN** 语义校验
- **THEN** 不产生 SEM.013

#### Scenario: 调级后级别生效

- **GIVEN** 策略把 SEM.003 调为警告，输入 `SELECT id FROM orders, customers`，目录里两张表都有列 `id`
- **WHEN** 语义校验
- **THEN** 产生 SEM.003，级别为警告

### Requirement: 正确的查询不产生语义问题项

对与目录一致、且经官方裁判确认合法的查询，语义校验 SHALL 不产生任何问题项。

#### Scenario: 合法且与目录一致的查询零问题项

- **GIVEN** 九种有官方裁判的方言各自的合法查询语料与配套目录
- **WHEN** 语义校验
- **THEN** 问题项为空

### Requirement: 问题项顺序确定

语义问题项 SHALL 先按语句序号、再按规则编号、最后按位置排序，同一输入下逐字节稳定。

#### Scenario: 多条规则的顺序

- **GIVEN** 输入 `SELECT x.id FROM (SELECT SUM(MAX(amount)) FROM orders) t JOIN u ON u.id = v.id JOIN v ON true`
- **WHEN** 语义校验
- **THEN** 问题项依次为 SEM.011、SEM.014、SEM.015
