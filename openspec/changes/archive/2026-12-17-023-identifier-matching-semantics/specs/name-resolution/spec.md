# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
