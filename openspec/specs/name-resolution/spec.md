# name-resolution Specification

## Purpose

名字解析：把每条查询拆成作用域，解析每个表引用与列引用的归属；解析不了就明确标记，不猜。它是语义校验、列级权限、多表行级过滤与血缘的地基。

## Requirements

### Requirement: 每个查询块是一个作用域

引擎 SHALL 把一条语句里的每个查询块建成一个作用域，并按嵌套关系组成作用域树。查询块包括：CTE 的查询体、派生表、表达式里的子查询、集合运算的每个分支、带查询部分的增删改语句。外层作用域里的来源对内层可见，内层来源对外层不可见。

#### Scenario: 相关子查询两层作用域

- **GIVEN** 输入 `SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM returns r WHERE r.order_id = o.id)`
- **WHEN** 解析
- **THEN** 得到两个作用域：外层含来源 `o`，内层含来源 `r`，内层的父作用域是外层

#### Scenario: 内层来源对外层不可见

- **GIVEN** 输入 `SELECT r.id FROM orders o WHERE EXISTS (SELECT 1 FROM returns r)`
- **WHEN** 解析
- **THEN** 外层的 `r.id` 状态为未找到

### Requirement: 表引用归到五种来源之一

每个 FROM 项与每个表值表达式里的表引用 SHALL 归到五种之一：目录里的表、某个 CTE、派生表（指向它自己的作用域）、表函数、无法识别。CTE 只在其可见范围内被引用：后面的查询块能引用先定义的 CTE，递归 CTE 还能引用自己，前面的查询块不能引用后面的。引用与 CTE 定义是否视为同名 SHALL 按方言包的表类事实逐侧归一后判定；引用与目录条目之间是否视为同名 SHALL 在同一归一规则上合并目录 `case_sensitive` 策略。

#### Scenario: 三种来源各归其位

- **GIVEN** 目录里有表 `orders`，输入 `WITH t AS (SELECT * FROM orders) SELECT * FROM t JOIN (SELECT 1 AS x) d ON true`
- **WHEN** 解析
- **THEN** CTE 体里的 `orders` 归到目录，外层的 `t` 归到 CTE，派生表归到它自己的作用域且别名为 `d`

#### Scenario: 递归 CTE 在自己内部可见

- **GIVEN** 输入 `WITH RECURSIVE r AS (SELECT 1 AS n UNION ALL SELECT n + 1 FROM r WHERE n < 3) SELECT n FROM r`
- **WHEN** 解析
- **THEN** 第二个分支里的 `r` 归到 CTE `r`

#### Scenario: 前面的查询块不能引用后面的 CTE

- **GIVEN** 目录里没有表 `b`，输入 `WITH a AS (SELECT * FROM b), b AS (SELECT 1 AS x) SELECT * FROM a`
- **WHEN** 解析
- **THEN** `a` 的查询体里的 `b` 归为无法识别，不归到 CTE `b`

#### Scenario: 无别名的派生表得到确定的名字

- **GIVEN** 方言为 `sqlite`，输入 `SELECT x FROM (SELECT 1 AS x)`
- **WHEN** 解析两次
- **THEN** 两次解析给这个派生表的名字相同

#### Scenario: 带引号定义与大小写不同的引用按方言事实判定

- **GIVEN** 方言 `databricks`，输入 `WITH "Foo" AS (SELECT 1 AS x) SELECT * FROM foo`
- **WHEN** 解析
- **THEN** 按 Databricks 事实（带引号也折叠）`foo` 归到 CTE `"Foo"`；同输入在方言 `postgres` 下则归为无法识别（引号精确）

#### Scenario: 目录匹配感知引号

- **GIVEN** 方言 `postgres`，目录里 schema `public` 完整且只有表 `foo`，输入 `SELECT * FROM public."FOO"`
- **WHEN** 解析
- **THEN** 带引号限定引用精确比对、不归到目录表 `foo`，归为无法识别

### Requirement: 限定名按别名找来源

带限定的列引用 SHALL 先在所在作用域找同名的来源（别名优先于表名），找不到再逐层向外层找。每一层恰好匹配一个来源时归属它，匹配到多个时状态为有歧义，所有层都匹配不到时状态为未找到。

#### Scenario: 限定名解析到对应来源

- **GIVEN** 输入 `SELECT o.id, c.name FROM orders o JOIN customers c ON o.customer_id = c.id`
- **WHEN** 解析
- **THEN** `o.id` 与 `o.customer_id` 归属来源 `o`，`c.name` 与 `c.id` 归属来源 `c`，无未解析项

#### Scenario: 起了别名后原表名不可用

- **GIVEN** 输入 `SELECT orders.id FROM orders o`
- **WHEN** 解析
- **THEN** `orders.id` 状态为未找到，不归属来源 `o`

#### Scenario: 相关子查询到外层找

- **GIVEN** 目录里 `customers` 有列 `region`，输入 `SELECT c.name FROM customers c WHERE EXISTS (SELECT 1 FROM orders o WHERE o.customer_id = c.id AND o.region = c.region)`
- **WHEN** 解析
- **THEN** 子查询里的 `c.id` 与 `c.region` 归属外层作用域的来源 `c`，`o.customer_id` 与 `o.region` 归属子查询作用域的来源 `o`

### Requirement: 未限定名先在本层找，再去外层找

未限定的列引用 SHALL 按固定顺序确定归属：本层恰好只有一个来源时归属该来源（目录完整且该来源确实没有这一列时，继续向外层找）；本层有多个来源时用目录判定——恰好一个来源含该列则归属它，多个来源含该列为有歧义，没有来源含该列为未找到，没有目录或有来源的列不完整时为缺目录。本层没有结论时逐层向外层重复，所有层都没有结论时为未找到。

#### Scenario: 未限定名在本层找到

- **GIVEN** 目录里 `orders` 有列 `id`，输入 `SELECT id FROM orders`
- **WHEN** 解析
- **THEN** `id` 归属来源 `orders`，状态为已归属

#### Scenario: 两张表都有同名列时判为有歧义

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，输入 `SELECT id FROM orders, customers`
- **WHEN** 解析
- **THEN** `id` 的状态为有歧义，候选来源为 `orders` 与 `customers`

#### Scenario: 本层没有这一列时到外层找到

- **GIVEN** 方言为 `postgres`，目录里 `orders` 的列完整且没有列 `region`、`customers` 有列 `region`，输入 `SELECT c.name FROM customers c WHERE EXISTS (SELECT 1 FROM orders o WHERE o.amount > 100 AND region = 'east')`
- **WHEN** 解析
- **THEN** 子查询里的 `region` 归属外层作用域的来源 `c`

#### Scenario: 找不到就是找不到

- **GIVEN** 目录里 `orders` 的列完整且没有列 `note`，输入 `SELECT note FROM orders`
- **WHEN** 解析
- **THEN** `note` 的状态为未找到，不归属任何来源

#### Scenario: 没有目录时标为缺目录而不是不存在

- **GIVEN** 不提供目录，输入 `SELECT id FROM orders`
- **WHEN** 解析
- **THEN** `id` 归属来源 `orders`，状态为缺目录，不是未找到

### Requirement: 列引用的状态只有四种

每个列引用 SHALL 恰有一个状态：`resolved`（已归属：来源确定，且列确实存在于该来源）、`ambiguous`（有歧义：多于一个来源可能提供这一列）、`not_found`（未找到：可见范围内没有来源提供这一列，且这一结论不依赖缺失的目录信息）、`catalog_missing`（缺目录：要目录信息才能判定，而目录没有提供）。

#### Scenario: 来源确定但列是否存在说不清时是缺目录

- **GIVEN** 目录里表 `orders` 的列标为不完整，输入 `SELECT note FROM orders`
- **WHEN** 解析
- **THEN** `note` 归属来源 `orders`，状态为 `catalog_missing`

### Requirement: 输出列名逐项推断

引擎 SHALL 为每个作用域推断输出列：带别名的选择项取别名；没有别名的直接列引用取列名（`a.b.c` 取 `c`）；其余表达式记为未命名，由位置标识。CTE 带列名表时以列名表为准；集合运算的输出列名取第一个分支。

#### Scenario: 表达式取别名、裸列取列名、其余未命名

- **GIVEN** 输入 `SELECT amount * 2 AS double_amount, id, amount + 1 FROM orders`
- **WHEN** 解析
- **THEN** 输出列名依次为 `double_amount`、`id`、未命名

#### Scenario: CTE 列名表优先

- **GIVEN** 输入 `WITH t (a, b) AS (SELECT 1, 2) SELECT a, b FROM t`
- **WHEN** 解析
- **THEN** CTE `t` 的输出列名为 `a`、`b`，外层的 `a` 与 `b` 归属 CTE `t`

#### Scenario: 集合运算取第一个分支的名字

- **GIVEN** 输入 `SELECT id AS n FROM orders UNION SELECT customer_id FROM customers`
- **WHEN** 解析
- **THEN** 输出列名为 `n`

### Requirement: 星号按来源展开

目录在时，`SELECT *` 与 `t.*` SHALL 按来源顺序展开为具体的列；目录不在时 SHALL 标为未展开，SHALL NOT 推断列。

#### Scenario: 有目录时展开

- **GIVEN** 目录里 `orders` 有列 `id`、`customer_id`、`amount`，输入 `SELECT * FROM orders`
- **WHEN** 解析
- **THEN** 输出列依次为 `id`、`customer_id`、`amount`

#### Scenario: 限定星号只展开那一张表

- **GIVEN** 目录里 `orders` 有列 `id`、`customer_id`，`customers` 有列 `id`、`name`，输入 `SELECT c.* FROM orders o JOIN customers c ON true`
- **WHEN** 解析
- **THEN** 输出列为 `id`、`name`，均归属来源 `c`

#### Scenario: 没有目录时不展开

- **GIVEN** 不提供目录，输入 `SELECT * FROM orders`
- **WHEN** 解析
- **THEN** 星号标为未展开，输出列清单里有一项明确写着未展开

### Requirement: 排序里的名字先看输出别名

排序子句里的未限定名字 SHALL 先与输出列名比对：恰好匹配一个输出列时解析为该输出列；匹配到多个时为有歧义；没有匹配时按普通列引用解析。名字同时是来源列与输出列名时，按方言语义事实决定优先级（PostgreSQL 取输出列）。

#### Scenario: 排序项先看输出别名

- **GIVEN** 输入 `SELECT amount * 2 AS double_amount FROM orders ORDER BY double_amount`
- **WHEN** 解析
- **THEN** `double_amount` 解析为输出列的别名

#### Scenario: PostgreSQL 的分组子句支持输出别名

- **GIVEN** 方言为 `postgres`，输入 `SELECT amount * 2 AS double_amount FROM orders GROUP BY double_amount`
- **WHEN** 解析
- **THEN** `double_amount` 解析为输出列的别名，源列为 `orders.amount`

#### Scenario: 名字同时是来源列与输出别名时分组取输入列

- **GIVEN** 方言为 `postgres`，目录里 `orders` 有列 `customer_id`，输入 `SELECT amount * 2 AS customer_id FROM orders GROUP BY customer_id`
- **WHEN** 解析
- **THEN** 分组子句里的 `customer_id` 解析为来源列 `orders.customer_id`，不是输出别名

#### Scenario: PostgreSQL 的筛选子句看不到输出别名

- **GIVEN** 方言为 `postgres`，目录里 `orders` 的列完整且只有 `id`、`amount`，输入 `SELECT amount * 2 AS double_amount FROM orders WHERE double_amount > 10`
- **WHEN** 解析
- **THEN** `double_amount` 的状态为未找到，不归属任何来源

#### Scenario: 看得到别名的方言先看输出别名

- **GIVEN** 方言为 `duckdb`，输入同上一条场景
- **WHEN** 解析
- **THEN** `double_amount` 解析为输出列的别名，源列为 `orders.amount`

#### Scenario: ClickHouse 的分组子句取输出别名

- **GIVEN** 方言为 `clickhouse`，目录里 `t` 有列 `x`、`y`，输入 `SELECT x AS y FROM t GROUP BY y`
- **WHEN** 解析
- **THEN** 分组子句里的 `y` 解析为输出列的别名，源列为 `t.x`

#### Scenario: BigQuery 的分组子句取输出别名

- **GIVEN** 方言为 `bigquery`，目录里 `t` 有列 `x`、`y`，输入 `SELECT x AS y FROM t GROUP BY y`
- **WHEN** 解析
- **THEN** 分组子句里的 `y` 解析为输出列的别名，源列为 `t.x`

### Requirement: 分组与筛选子句里的名字按方言语义事实解析

分组子句里的未限定名字 SHALL 先按来源列解析、找不到时再看输出别名；名字同时是来源列与输出列名时、以及筛选子句（WHERE、HAVING）里能否引用输出别名，SHALL 按方言语义事实处理。事实没有核实的方言，SHALL 按「筛选子句看不到别名、分组取输入列」处理并在归属表里标注。

#### Scenario: 同名时先按来源列解析

- **GIVEN** 方言为 `postgres`，输入 `SELECT x AS y, y AS z FROM t GROUP BY y`
- **WHEN** 解析
- **THEN** 分组子句里的 `y` 解析为来源列 `t.y`，不是输出别名

#### Scenario: 筛选子句里的别名随方言而定

- **GIVEN** 输入 `SELECT x + 1 AS s FROM t WHERE s > 1`
- **WHEN** 分别在方言 `duckdb` 与 `postgres` 下解析
- **THEN** DuckDB 下 `s` 解析为输出别名（源列 `t.x`）；PostgreSQL 下 `s` 不按输出别名解析，记为未找到

#### Scenario: 事实没有核实的方言按保守口径

- **GIVEN** 一种方言语义事实表里没有登记这条事实的方言
- **WHEN** 解析一条筛选子句里引用了输出别名的查询
- **THEN** 筛选子句里的别名不解析，分组子句按来源列优先，归属表里标明「按默认口径」

### Requirement: 序号引用按位置解析

排序与分组子句里的整数常量 SHALL 按位置解析到对应的选择项，越界时记为未找到。

#### Scenario: 序号解析到对应选择项

- **GIVEN** 输入 `SELECT id, amount * 2 AS double_amount FROM orders ORDER BY 2`
- **WHEN** 解析
- **THEN** `2` 解析到第二个选择项，源列为 `orders.amount`

#### Scenario: 序号越界

- **GIVEN** 输入 `SELECT id, amount FROM orders ORDER BY 3`
- **WHEN** 解析
- **THEN** `3` 记为未找到

### Requirement: 合并列不作有歧义

`USING` 连接与 `NATURAL` 连接产生的合并列，未限定写法 SHALL 解析为合并列，来源记为参与合并的全部来源；带限定的写法 SHALL 归属各自的来源。

#### Scenario: 合并列的两种写法

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `customer_id`，输入 `SELECT customer_id, o.amount FROM orders o JOIN customers c USING (customer_id)`
- **WHEN** 解析
- **THEN** 未限定的 `customer_id` 解析为合并列，状态为已归属；`o.amount` 归属来源 `o`

### Requirement: 归属表带位置且顺序稳定

归属表 SHALL 按语法树的先序遍历排序，每个列引用带位置（与 001 判定报告的位置结构相同）。同一引擎版本、同一方言、同一输入与目录下，归属表 SHALL 逐字节稳定。

#### Scenario: 结果顺序稳定

- **GIVEN** 同一方言、输入与目录
- **WHEN** 解析两次
- **THEN** 两次的归属表逐字节相同

#### Scenario: 位置可定位

- **GIVEN** 输入两行文本，第二行是 `SELECT note FROM orders`
- **WHEN** 解析
- **THEN** `note` 的位置起点的行号为 2，终点不含其后内容

### Requirement: 名字比较按方言事实与目录事实

解析时名字的比较 SHALL 只依据方言包的标识符匹配语义事实与调用方目录策略（按轴取更严格者）：每个名字按其自身引号形态走对应轴——未引号轴按方言事实折小写、折大写或精确，引号轴按方言事实折叠或精确——归一化后精确比较。比较 SHALL 仅折叠 ASCII 字母（KP-05 口径），非 ASCII 字符 SHALL 精确比对。

#### Scenario: 未加引号的名字在 PostgreSQL 下折叠

- **GIVEN** 方言为 `postgres`，目录里有表 `Orders`（未加引号），输入 `SELECT id FROM orders`
- **WHEN** 解析
- **THEN** `orders` 归到目录里的 `Orders`

#### Scenario: 加引号的名字按原文

- **GIVEN** 方言为 `postgres`，目录里 schema `public` 标为完整且只有表 `orders`，输入 `SELECT id FROM "Orders"`
- **WHEN** 解析
- **THEN** `"Orders"` 的表引用归为无法识别

#### Scenario: 加引号的名字在引号折叠方言按折叠比对

- **GIVEN** 方言为 `sqlite`，目录里有表 `Orders`，输入 `SELECT id FROM "ORDERS"`
- **WHEN** 解析
- **THEN** `"ORDERS"` 按 SQLite 事实（引号也折叠）归到目录表 `Orders`

### Requirement: 标识符匹配语义是方言事实

标识符（表/CTE/别名/列）的匹配口径 SHALL 由方言包的「标识符匹配语义」事实决定：每方言 SHALL 按对象类（表类含 CTE 与别名；列类）声明未引号匹配（折小写 / 折大写 / 精确）与带引号匹配（折叠 / 精确）。名称解析、目录匹配与画像 SHALL 使用同一个共享匹配函数执行该事实，SHALL NOT 各自私设比较算法。目录 `case_sensitive` 策略 SHALL 仅作用于 SQL 标识符与目录 canonical 名的比较，并与方言事实按轴取更严格者（任一方精确即精确）；CTE 与别名 SHALL 只使用方言事实，不读取目录策略。折叠 SHALL 仅作用于 ASCII 字母，方向按方言事实（折小写或折大写）；非 ASCII 字符 SHALL 精确比对。比较 SHALL 逐侧执行：每个名字先按其自身的引号形态走对应轴（带引号走引号轴、未引号走未引号轴）归一，再以归一化结果精确比较——SHALL NOT 因任一侧带引号就把整个比较整体切到引号轴；目录里的登记名（schema/表/列）是数据库的 canonical 名，SHALL 按原文参与比较。

#### Scenario: 同一条查询上名称解析与画像不打架

- **GIVEN** 方言 `postgres`，输入 `WITH "Foo" AS (SELECT 1 AS x) SELECT * FROM foo`
- **WHEN** 分别计算血缘与画像
- **THEN** 名称解析与画像对 `foo` 是否为 CTE `Foo` 的判定结论一致（按方言事实为精确比对、不匹配），血缘的表级来源与画像的读写集合同口径

#### Scenario: 带引号 CTE 引用按方言事实折叠匹配

- **GIVEN** 方言 `sqlite`，输入 `WITH foo AS (SELECT 1 AS x) SELECT * FROM "FOO"`
- **WHEN** 解析
- **THEN** `"FOO"` 按 SQLite 事实（带引号也折叠）归到 CTE `foo`

#### Scenario: 带引号表引用按方言事实精确比对

- **GIVEN** 方言 `postgres`，目录里 schema `public` 完整且只有表 `foo`
- **WHEN** 输入 `SELECT * FROM "Foo"` 进行语义校验
- **THEN** 带引号引用精确比对、不匹配 `foo`，产生「表不在目录里」的问题项（真实 PostgreSQL 报关系不存在）

#### Scenario: 目录策略与方言事实取更严格者

- **GIVEN** 方言 `mysql`（列类事实：折叠），调用方目录声明 `case_sensitive = true`，表 `orders` 与列 `id` 均在目录中
- **WHEN** 输入 `SELECT ID FROM ORDERS` 进行语义校验
- **THEN** 表与列引用按更严格方向精确比对，得到与声明一致的口径（不因方言事实放松）

#### Scenario: 折叠方向按方言事实

- **GIVEN** 方言 `oracle`，目录里有表 `EMP`
- **WHEN** 输入 `SELECT * FROM emp` 解析
- **THEN** 未引号引用按 Oracle 事实折大写比对、归到目录表 `EMP`

#### Scenario: 带引号定义与未引号同拼写引用不命中

- **GIVEN** 方言 `postgres`，目录里有表 `foo`，输入 `WITH "FOO" AS (SELECT 1 AS x) SELECT x FROM FOO`
- **WHEN** 解析
- **THEN** 未引号 `FOO` 先折叠为 `foo`，与带引号定义原文 `"FOO"` 精确比对不命中，引用归到目录表 `foo`（真实 PostgreSQL 对未引号引用先折叠，同判不命中）

#### Scenario: 未引号定义与带引号同拼写引用命中

- **GIVEN** 方言 `postgres`，输入 `WITH Foo AS (SELECT 1 AS x) SELECT "foo" FROM "foo"`
- **WHEN** 解析
- **THEN** 带引号 `"foo"` 与未引号定义折叠后的名字比对命中、归到 CTE（真实 PostgreSQL 把未引号定义名折叠存储，同拼写带引号引用命中）

#### Scenario: 带引号定义与大小写不同的带引号引用不命中

- **GIVEN** 方言 `postgres`，输入 `WITH foo AS (SELECT 1 AS x) SELECT * FROM "FOO"`
- **WHEN** 解析
- **THEN** `"FOO"` 按原文与定义比对不命中、归为无法识别的表引用（真实 PostgreSQL 同判）

#### Scenario: 目录保留 PostgreSQL 对象的规范拼写

- **GIVEN** 方言 `postgres`，目录里 schema `public` 完整且只有表 `Foo`，输入 `SELECT * FROM public."Foo"`
- **WHEN** 解析
- **THEN** 带引号 `"Foo"` 按原文精确比对、归到目录表 `Foo`

#### Scenario: 未引号引用不命中大小写混合的规范名

- **GIVEN** 方言 `postgres`，目录里 schema `public` 完整且只有表 `Foo`，输入 `SELECT * FROM public.foo`
- **WHEN** 解析
- **THEN** 未引号 `foo` 折叠为 `foo`、与规范名 `Foo` 精确比对不命中，产生「表不在目录里」的问题项（真实 PostgreSQL 同判）

#### Scenario: DDL 登记名按方言 canonical 化

- **GIVEN** 方言 `postgres`，输入 DDL `CREATE TABLE Foo (Bar INT)`
- **WHEN** `build_from_ddl` 生成目录并用 `SELECT * FROM foo` 查询
- **THEN** 目录登记为 `foo`/`bar`，未引号引用命中；带引号 `"Foo"` 不命中未引号 canonical 名

### Requirement: 归属表只在被请求时出现，解析失败时不出现

判定报告的 `resolved` 段 SHALL 只在调用方请求解析时出现。输入解析失败或超过深度上限时，引擎 SHALL NOT 输出归属表。

#### Scenario: 不请求时没有归属表

- **GIVEN** 方言为 `postgres`，输入 `SELECT id FROM orders`
- **WHEN** 不请求解析，判定
- **THEN** 报告不含 `resolved` 段

#### Scenario: 解析失败时没有归属表

- **GIVEN** 输入 `SELECT FROM WHERE`
- **WHEN** 请求解析并判定
- **THEN** verdict=ERROR，报告不含 `resolved` 段
