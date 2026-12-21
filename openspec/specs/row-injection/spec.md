# row-injection Specification

## Purpose

逐表引用注入：策略里按表声明的行级规则，落实到语句里每一处对该表的引用上。非空侧的引用并进所在查询块的 WHERE，可空侧的引用包装成派生表。注入不了的拒绝，拒绝的结果里没有 SQL 文本；交出来的产物必须自己也能通过同一份策略的判定。

## Requirements

### Requirement: 每一处受保护的表引用都被过滤

语句里每一处命中行级规则的基表引用——连接两侧、子查询、CTE 体、派生表、集合运算各分支——SHALL 被注入对应的行级条件；注入条件的个数 SHALL 等于命中的引用个数。

#### Scenario: 单表查询

- **GIVEN** 方言为 `postgres`，行级规则「goods：create_by 等于主体属性 user」（值为 7），输入 `SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 结果为可执行，产物的 WHERE 为 `goods.create_by = :ds_0`

#### Scenario: 连接里的两张表各按各的规则

- **GIVEN** 行级规则「goods」与「category」都声明「create_by 等于主体属性 user」，输入 `SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id`
- **WHEN** 请求放行
- **THEN** 产物的 WHERE 为 `g.create_by = :ds_0 AND c.create_by = :ds_1`

#### Scenario: 子查询里的引用

- **GIVEN** 行级规则「goods」，输入 `SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)`
- **WHEN** 请求放行
- **THEN** 子查询的 WHERE 为 `g.id = o.goods_id AND g.create_by = :ds_0`，外层没有新增条件

#### Scenario: CTE 体内的引用

- **GIVEN** 行级规则「goods」，输入 `WITH t AS (SELECT * FROM goods) SELECT * FROM t`
- **WHEN** 请求放行
- **THEN** 条件注入在 CTE 体内，外层查询不变

#### Scenario: 派生表里的引用

- **GIVEN** 行级规则「goods」，输入 `SELECT * FROM (SELECT * FROM goods) s`
- **WHEN** 请求放行
- **THEN** 条件注入在派生表内部

#### Scenario: 集合运算的每个分支各注入一次

- **GIVEN** 行级规则「goods」，输入 `SELECT * FROM goods UNION SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 结果为可执行，两个分支各有一个注入条件，参数名依次为 `ds_0`、`ds_1`

### Requirement: 非空侧的引用并进所在查询块的 WHERE

引用在本查询块里是非空侧时，条件 SHALL 以 AND 并进本块的 WHERE；本块原有 WHERE 时，原条件 SHALL 整体加括号。

#### Scenario: 原有条件含或

- **GIVEN** 行级规则「goods」，输入 `SELECT * FROM goods WHERE price > 10 OR price < 2`
- **WHEN** 请求放行
- **THEN** 产物的 WHERE 为 `(price > 10 OR price < 2) AND goods.create_by = :ds_0`

#### Scenario: 保留侧并进 WHERE

- **GIVEN** 行级规则「goods」，输入 `SELECT * FROM goods g LEFT JOIN orders o ON o.goods_id = g.id`
- **WHEN** 请求放行
- **THEN** 条件 `g.create_by = :ds_0` 并进外层 WHERE，orders 没有被包装

### Requirement: 可空侧的引用包装成派生表

引用是左连接的右侧、右连接的左侧或全连接的任一侧时，引擎 SHALL 把这处引用包装成派生表、条件放进派生表的 WHERE，别名 SHALL 保持不变；外层 SHALL NOT 因此新增条件。

#### Scenario: 左连接的右侧

- **GIVEN** 行级规则「goods」，输入 `SELECT o.id, g.name FROM orders o LEFT JOIN goods g ON o.goods_id = g.id`
- **WHEN** 请求放行
- **THEN** 产物的连接项为 `LEFT JOIN (SELECT * FROM goods WHERE goods.create_by = :ds_0) g ON o.goods_id = g.id`，外层没有新增条件

#### Scenario: 全连接的两侧

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `SELECT * FROM goods a FULL JOIN goods b ON a.id = b.id`
- **WHEN** 请求放行
- **THEN** 两侧都被包装成派生表，各带一个注入条件

#### Scenario: 包装不改变左连接语义

- **GIVEN** 行级规则「goods」，输入 `SELECT o.id FROM orders o LEFT JOIN goods g ON o.goods_id = g.id`
- **WHEN** 在同一份数据上比较「原查询跑在预过滤视图上」与「产物跑在原表上」的结果
- **THEN** 两边结果的行数与内容相同，没有匹配货品的订单行仍然在

### Requirement: 产物复核

引擎 SHALL 对产物再判定：verdict 必须为 PASS，产物的表引用集合必须等于原查询的，注入条件个数必须等于命中的引用个数，字符串与数字字面量必须与原查询逐个相同（只放行登记过的等价规整：`E'it''s'` 写成 `E'it\'s'`、MySQL 的 `'it\'s'` 写成 `'it''s'`、`0x1F` 写成 `X'1F'`）；任何一条不满足 SHALL 按引擎错误处理，SHALL NOT 交出产物。

#### Scenario: 产物再判定一致

- **GIVEN** 行级规则「goods」，输入 `SELECT count(*) FROM goods g JOIN dept d ON d.id = g.dept_id`
- **WHEN** 请求放行并对产物再判定
- **THEN** 产物的 verdict=PASS，表引用集合与原查询相同，含一个注入条件

#### Scenario: 字面量逐个保留

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `SELECT * FROM goods WHERE note = 'it''s' AND price = 0.50 AND id = $1`
- **WHEN** 请求放行
- **THEN** 产物的 SQL 含 `'it''s'`、`0.50`、`$1` 三个原样的片段，并带注入条件

### Requirement: 仍然拒绝的形态

下列输入 SHALL 被拒绝，报告含 code=SCOPE_NOT_APPLIED 的问题项，结果中没有任何 SQL 文本：多条语句（原因 MULTI_STATEMENT）；不可包装的表形态（ONLY、TABLESAMPLE、PIVOT）落在可空侧（原因 UNSUPPORTED_TABLE_FORM）；目录里标为视图、读得到受保护的数据却没有对应规则的对象（原因 VIEW_WITHOUT_RULE）；只给过滤条件而定位不到主表（原因 MAIN_TABLE_NOT_FOUND）。

#### Scenario: 多条语句被拒

- **GIVEN** 输入 `SELECT 1; SELECT * FROM goods`，行级规则「goods」
- **WHEN** 请求放行
- **THEN** 结果为拒绝，params 的原因为 MULTI_STATEMENT，结果中没有任何 SQL 文本

#### Scenario: 没有规则的视图被拒

- **GIVEN** 目录里 `v_goods` 标为视图，行级规则只有「goods」，输入 `SELECT * FROM v_goods`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，params 的原因为 VIEW_WITHOUT_RULE

#### Scenario: 不可包装形态落在可空侧被拒

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `SELECT * FROM orders o LEFT JOIN ONLY goods g ON o.goods_id = g.id`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，params 的原因为 UNSUPPORTED_TABLE_FORM

#### Scenario: 只给过滤条件而定位不到主表被拒

- **GIVEN** 过滤条件为「列 create_by 等于 1 个值」，输入 `SELECT * FROM goods UNION SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，params 的原因为 MAIN_TABLE_NOT_FOUND，结果中没有任何 SQL 文本

### Requirement: 判定不通过的输入不放行

输入的判定结果不是 PASS 时，放行结果 SHALL 为拒绝，报告 SHALL 与直接判定的报告逐字节相同。

#### Scenario: 写语句被拒

- **GIVEN** 输入 `DELETE FROM goods`，行级规则「goods」
- **WHEN** 请求放行
- **THEN** 结果为拒绝，报告与直接判定逐字节相同，不产出任何 SQL 文本

#### Scenario: TABLE 简写解析失败被拒

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `TABLE goods`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，报告与直接判定逐字节相同（解析失败，verdict=ERROR），不产出任何 SQL 文本

### Requirement: 不受保护的表不动

没有命中任何行级规则、也不是目录里标为视图的表引用，SHALL 保持原样；语句里没有任何受保护的引用时，放行结果 SHALL 不含注入条件。VALUES 根语句在判定防火墙处按非只读根拦截（报告与直接判定逐字节相同），不进入注入路径（只给过滤条件的路径见 `guard-cli`：定位不到主表而拒绝）。

#### Scenario: 只读不受保护的表

- **GIVEN** 行级规则只有「goods」，输入 `SELECT * FROM orders`
- **WHEN** 请求放行
- **THEN** 结果为可执行，产物不含注入条件，SQL 与输入等价

#### Scenario: 表函数不再是拒绝理由

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `SELECT * FROM generate_series(1, 3) g`
- **WHEN** 请求放行
- **THEN** 结果为可执行

#### Scenario: VALUES 根语句按判定防火墙拦截

- **GIVEN** 方言为 `postgres`，行级规则「goods」，输入 `VALUES (1), (2)`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，报告与对同一输入的直接判定逐字节相同（verdict=BLOCKED），不产出任何 SQL 文本

### Requirement: 行级规则不依赖目录

行级规则按表名匹配；调用方不提供目录时，行级注入 SHALL 照常工作。

#### Scenario: 没有目录也能注入

- **GIVEN** 不提供目录，行级规则「goods」，输入 `SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 结果为可执行，产物含注入条件

### Requirement: 重复放行互不叠加且逐字节稳定

同一输入、策略与主体属性下，多次放行的产物 SHALL 逐字节相同，每次 SHALL 只注入一遍条件。

#### Scenario: 两次放行产物相同

- **GIVEN** 同一输入、策略与主体属性
- **WHEN** 连续请求放行两次
- **THEN** 两次的执行计划逐字节相同，各只含一份注入条件
