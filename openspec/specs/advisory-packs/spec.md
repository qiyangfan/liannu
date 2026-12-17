# advisory-packs Specification

## Purpose

七个规则包的行为契约。权威清单是 `rules.md`（216 条）；这里约定每个规则包的代表性场景、正反例的完备性，以及与家族现有规则的对应关系。

## Requirements

### Requirement: 每条规则都有正例与反例

`rules.md` 里的每条规则 SHALL 至少配三条正例（应当命中）与两条反例（不应当命中），入库为语料；审核结果 SHALL 与语料期望逐条一致。

#### Scenario: 语料覆盖全部规则

- **WHEN** 回放全部规则的语料
- **THEN** 每条规则都至少被三条正例命中、两条反例不命中，没有缺语料的规则

### Requirement: 建表规范包

DDL 包 SHALL 对建表、改表、建索引语句按 `rules.md` 第 2 节判定。

#### Scenario: 没有主键

- **GIVEN** 方言为 `mysql`，输入 `CREATE TABLE t (id INT, name VARCHAR(50))`
- **WHEN** 审核
- **THEN** 产生 DDL.001（严重）与 DDL.003（提示）

#### Scenario: 疑似明文密码列

- **GIVEN** 方言为 `mysql`，输入 `CREATE TABLE users (id INT, password VARCHAR(64))`
- **WHEN** 审核
- **THEN** 产生 DDL.016（严重）；把列名改成 `password_hash` 后不再产生

#### Scenario: 规范的建表语句不误报

- **GIVEN** 方言为 `mysql`，输入 `CREATE TABLE orders (id BIGINT NOT NULL COMMENT '主键', amount DECIMAL(10,2) NOT NULL COMMENT '金额', created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间', PRIMARY KEY (id)) COMMENT '订单'`
- **WHEN** 审核
- **THEN** 不产生 DDL.001、DDL.003、DDL.004、DDL.006、DDL.018

### Requirement: 迁移安全包

声明迁移文件范围时，MIG 包 SHALL 按 `rules.md` 第 3 节判定。

#### Scenario: 删列与删表

- **GIVEN** 方言为 `postgres`，声明迁移文件范围，输入 `DROP TABLE orders; ALTER TABLE orders ADD COLUMN status TEXT NOT NULL;`
- **WHEN** 审核
- **THEN** 产生 MIG.001（严重）与 MIG.007（严重）

#### Scenario: 带默认值的新增非空列只是警告

- **GIVEN** 方言为 `postgres`，声明迁移文件范围，输入 `ALTER TABLE orders ADD COLUMN status TEXT NOT NULL DEFAULT 'new'`
- **WHEN** 审核
- **THEN** 产生 MIG.008（警告），不产生 MIG.007

#### Scenario: 普通方式建索引

- **GIVEN** 方言为 `postgres`，声明迁移文件范围，输入 `CREATE INDEX idx_orders_id ON orders (id)`
- **WHEN** 审核
- **THEN** 产生 MIG.013（警告）

### Requirement: 性能包

PERF 包 SHALL 按 `performance-risk-audit` 规格的 39 个输出编号及触发边界判定。每条启用规则 SHALL 在一致性语料中至少有三条命中样例与两条放行样例。输出 SHALL 描述结构事实及条件，不得声称测得实际耗时或索引必然失效。已发布运行时编号 `.001`–`.004` 的含义 SHALL 保持不变；规划清单旧编号按兼容交叉表迁移。墨斗规则映射 SHALL 以真实触发语义为准，不能因编号相似而改变规则含义。

#### Scenario: 星号与前缀通配

- **GIVEN** 输入 `SELECT * FROM users WHERE name LIKE '%zh'`
- **WHEN** 审核
- **THEN** 产生 PERF.001 与 PERF.003，消息分别描述星号投影与前导通配符风险

#### Scenario: 显式列清单与前缀模式不误报

- **GIVEN** 输入 `SELECT name FROM users WHERE name LIKE 'zh%'`
- **WHEN** 审核
- **THEN** 不产生 PERF.001 或 PERF.003

#### Scenario: LIKE 转义与动态值保持保守

- **GIVEN** MySQL 输入分别为 `SELECT name FROM users WHERE name LIKE 'x%zh' ESCAPE 'x'` 与 `SELECT name FROM users WHERE name LIKE ?`
- **WHEN** 审核
- **THEN** 两者均不产生 PERF.003；已转义的通配符不是前导模式通配符，参数值未知时不推断

#### Scenario: DISTINCT 规则考虑连接基数

- **GIVEN** 完整目录证明 `users.id` 唯一，查询 `SELECT DISTINCT u.id FROM users u JOIN orders o ON o.user_id = u.id`，且 `orders.user_id` 可能匹配多行
- **WHEN** 审核
- **THEN** 不产生 PERF.016，因为单表唯一键不能证明连接结果的投影唯一

#### Scenario: 大偏移仍按配置阈值触发

- **GIVEN** 输入 `SELECT id FROM orders WHERE active = 1 ORDER BY id LIMIT 10 OFFSET 20000`
- **WHEN** 使用 PERF.010 默认阈值审核
- **THEN** 产生 PERF.010，并报告观察到的偏移量及阈值

#### Scenario: 规则映射保留输出契约

- **GIVEN** 输入 `SELECT id FROM users` 与 `UPDATE users SET active = 0`
- **WHEN** 审核
- **THEN** 分别产生 PERF.039 与 PERF.040；不把 SELECT 无 WHERE 或 DML 无 WHERE 错报为 PERF.001 或 PERF.002

#### Scenario: NOT IN 的列表里有空值

- **GIVEN** 输入 `SELECT * FROM t WHERE a NOT IN (1, NULL)`
- **WHEN** 审核
- **THEN** 产生 PERF.019，级别为严重，消息说明该谓词在 WHERE 中不会为真

#### Scenario: 正向 IN 里多余的空值

- **GIVEN** 输入 `SELECT * FROM t WHERE a IN (1, NULL)`
- **WHEN** 审核
- **THEN** 产生 PERF.019，级别为提示，消息不得声称该条件恒不为真

#### Scenario: 深分页且结果不确定

- **GIVEN** 输入 `SELECT id FROM orders WHERE a = 1 LIMIT 10 OFFSET 20000`
- **WHEN** 使用默认阈值审核
- **THEN** 产生 PERF.010 与 PERF.011

#### Scenario: 墨斗规则的示例逐条命中对应编号

- **GIVEN** 墨斗 26 条规则各自测试里最短的触发示例
- **WHEN** 以方言 `mysql` 审核
- **THEN** 每条示例命中按 `research.md` 兼容交叉表确定的连弩编号；编号相似但语义不同的规则不互相替代

#### Scenario: IN 列表 NULL 按三值语义区分

- **GIVEN** 分别输入 `SELECT id FROM t WHERE id IN (NULL)`、`SELECT id FROM t WHERE id NOT IN (1, NULL)` 与 `SELECT id FROM t WHERE id IN (1, NULL)`
- **WHEN** 审核
- **THEN** 前两种报告永不为真的条件，最后一种只报告 NULL 成员的语义提示；级别与语料定义一致

### Requirement: 风格包

STY 包 SHALL 按 `rules.md` 第 5 节判定；风格类问题项的级别 SHALL NOT 高于提示。

#### Scenario: 空格与计数写法

- **GIVEN** 输入 `SELECT id,name FROM orders WHERE amount>10`
- **WHEN** 审核
- **THEN** 产生 STY.005（逗号后缺空格）与 STY.009（比较运算符两侧没有空格），级别都是提示

#### Scenario: COUNT(1)

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders`
- **WHEN** 审核
- **THEN** 产生 STY.013

### Requirement: 分析口径包

ANA 包 SHALL 按 `rules.md` 第 6 节判定；依赖角色的规则在目录没有角色标签时 SHALL 不触发。

#### Scenario: 计数遇到一对多连接不去重

- **GIVEN** 目录里 `rental` 标为事件表（主键 rental_id）、`payment` 标为金额表且外键指向 `rental.rental_id`，输入 `SELECT COUNT(*) FROM rental r JOIN payment p ON p.rental_id = r.rental_id`
- **WHEN** 审核
- **THEN** 产生 ANA.001，params 含事件表名 rental

#### Scenario: 标识列与描述列做等值连接

- **GIVEN** 输入 `SELECT COUNT(*) FROM products p JOIN category_translation c ON p.product_id = c.product_category_name`
- **WHEN** 审核
- **THEN** 产生 ANA.003，位置指向连接条件

#### Scenario: 外连接被降级

- **GIVEN** 输入 `SELECT o.id, c.name FROM orders o LEFT JOIN customers c ON o.customer_id = c.id WHERE c.region = 'east'`
- **WHEN** 审核
- **THEN** 产生 ANA.009，建议把条件移到连接条件里

#### Scenario: 集合运算列名错位

- **GIVEN** 输入 `SELECT id, amount FROM a UNION ALL SELECT amount, id FROM b`
- **WHEN** 审核
- **THEN** 产生 ANA.011 两处

#### Scenario: 没有角色标签时不触发

- **GIVEN** 目录里 `rental` 与 `payment` 都没有角色标签，输入同第一条场景
- **WHEN** 审核
- **THEN** 不产生 ANA.001

### Requirement: 语义包并入框架

SEM 包 SHALL 与 003 的 `semantic-validation` 契约一致，并 SHALL 能按包启停、按条调级。

#### Scenario: 语义规则可调级

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，策略把 SEM.003 调成提示，输入 `SELECT id FROM orders, customers`
- **WHEN** 审核
- **THEN** 产生 SEM.003，级别为提示

#### Scenario: 方言决定语义规则的级别

- **GIVEN** 输入 `SELECT customer_id FROM orders GROUP BY customer_id HAVING status = 'paid'`
- **WHEN** 分别以方言 `postgres` 与 `mysql` 审核
- **THEN** 前者产生 SEM.009（严重），后者产生 SEM.009（警告）

### Requirement: 不适用方言下不跑

元数据标了方言依赖的规则，在不适用的方言下 SHALL 不参与审核；`liannu rules --dialect <方言>` SHALL 只列出该方言下生效的规则。

#### Scenario: 只对 PostgreSQL 有意义的规则

- **GIVEN** 输入 `CREATE TABLE t (id SERIAL PRIMARY KEY)`
- **WHEN** 以方言 `postgres` 与 `sqlite` 分别审核
- **THEN** 前者产生 DDL.020，后者不产生
