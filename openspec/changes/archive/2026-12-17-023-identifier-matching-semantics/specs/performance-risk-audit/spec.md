# Spec Delta

## MODIFIED Requirements

### Requirement: 基础查询形态规则

PERF.001–.006、.008–.010 SHALL 分别检查星号投影、无行数上限查询、LIKE 前导通配符、谓词列函数或运算、超阈值 IN 列表、负向谓词、已知类型族不匹配、随机排序及超阈值常量 OFFSET。PERF.003 SHALL 只分析静态字符串字面量，并按已知方言、字符串转义和 `ESCAPE` 语义确认首个有效字符为未转义的 `%` 或 `_` 后触发；动态表达式、参数或无法确定转义语义时 SHALL NOT 推断命中。PERF.008 的目录表、目录列与 SQL 列 SHALL 使用与语义校验一致的共享标识符匹配口径；列不在目录时 SHALL 跳过，SHALL NOT 用私有折叠匹配读取类型。目录缺失时不判 `.008`。未映射的方言语法 SHALL 不触发。

#### Scenario: 前导通配符仅报告索引风险

- **GIVEN** 输入 `SELECT name FROM users WHERE name LIKE '%zh'`
- **WHEN** 分析
- **THEN** 产生 PERF.003，消息说明前缀型索引可能不适用，不断言所有索引均不可用

#### Scenario: 转义通配符不触发前导通配规则

- **GIVEN** 输入 `SELECT name FROM users WHERE name LIKE 'x%zh' ESCAPE 'x'`
- **WHEN** 分析
- **THEN** 不产生 PERF.003，因为首个 `%` 按显式转义字符解释为字面字符

#### Scenario: 动态 LIKE 模式不猜测

- **GIVEN** MySQL 输入 `SELECT name FROM users WHERE name LIKE ?`
- **WHEN** 分析
- **THEN** 不产生 PERF.003，因为模式值不在静态 SQL 输入中

#### Scenario: NULL 条件不被笼统说成无法使用索引

- **GIVEN** 完整目录列出 `users.name` 的索引，输入 `SELECT name FROM users WHERE name IS NULL`
- **WHEN** 分析
- **THEN** 不产生“IS NULL 不能使用索引”的性能断言

#### Scenario: 精确列方言不在列缺失后误读类型

- **GIVEN** 方言 `clickhouse`，目录含 canonical 表 `Foo` 与列 `ID String`，输入 `SELECT * FROM Foo WHERE id = 1`
- **WHEN** 分析
- **THEN** 不产生 PERF.008，`skipped_rules` 列出 PERF.008 与 `columns_complete`

### Requirement: 结果、谓词与连接形态规则

PERF.011–.019 SHALL 分别检查无排序分页、方言支持的 DML 行数限制、混合 JOIN 写法、无条件连接、去重型 UNION、目录可证明多余的 DISTINCT、COUNT(列) 的 NULL 语义、目录确认缺少的 NULL 谓词索引，以及 IN/NOT IN 的 NULL 真值语义。PERF.016 SHALL 仅对无 JOIN、集合运算或聚合的单基表查询，在完整目录按列类标识符匹配证明投影包含完整主键或全非空唯一键时触发；多表查询或目录无法证明唯一性时 SHALL NOT 推断 DISTINCT 可省。

#### Scenario: 连接条件缺失暴露结构风险

- **GIVEN** 输入 `SELECT a.id FROM a CROSS JOIN b`
- **WHEN** 分析
- **THEN** 产生 PERF.014，并说明该连接会形成候选行组合；不建议自动删除 CROSS JOIN

#### Scenario: 多表查询不误报冗余去重

- **GIVEN** 完整目录证明 `users.id` 唯一，查询 `SELECT DISTINCT u.id FROM users u JOIN orders o ON o.user_id = u.id`，且 `orders.user_id` 可能匹配多行
- **WHEN** 分析
- **THEN** 不产生 PERF.016，因为单表唯一键不能证明连接结果的投影唯一

### Requirement: 子查询、排序与写入形态规则

PERF.020–.030 SHALL 分别检查子查询深度、投影相关子查询、多列等值 OR、连接键索引、HAVING 非聚合条件、无分区窗口、可证明的恒真/恒假条件、INSERT 列清单、方言 upsert、无界排序及 DISTINCT 与 ORDER BY 组合。

#### Scenario: 子查询深度按配置阈值判定

- **GIVEN** 子查询嵌套深度为 4，PERF.020 阈值为 3
- **WHEN** 分析
- **THEN** 产生 PERF.020，并将深度作为结构代理量报告

#### Scenario: PostgreSQL 投影相关性按引号别名精确匹配

- **GIVEN** 方言 `postgres`，外层表别名为 `"Foo"`，投影子查询引用 `"foo".id`
- **WHEN** 分析
- **THEN** 引号内大小写不同的名字不匹配，且不产生 PERF.021

#### Scenario: SQLite 投影相关性按方言折叠匹配

- **GIVEN** 方言 `sqlite`，外层表别名为 `"Foo"`，投影子查询引用 `"foo".id`
- **WHEN** 分析
- **THEN** 按 SQLite 方言事实匹配该别名，并产生 PERF.021
