## MODIFIED Requirements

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
