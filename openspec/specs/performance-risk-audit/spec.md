# performance-risk-audit Specification

## Purpose

定义静态 SQL 风险审核的边界、规则编号、输入依赖与输出。PERF 规则只依据语句结构模型、画像与调用方目录产出可复核线索，逐条带命中与放行场景；审核项只进 `advisories`，不判断真实耗时，也不改变判定结论。

## Requirements

### Requirement: 性能审核只输出静态线索

性能规则 SHALL 只根据输入 SQL 的结构模型、现有画像、审核选项和调用方提供的目录产生审核项。审核 SHALL NOT 连接数据库、执行 SQL、读取执行计划或把结构代理量解释为实际耗时、计划成本或“慢/不慢”结论。审核项 SHALL 只进入 `advisories`，SHALL NOT 改变 `report.verdict` 或 `report.findings`。

#### Scenario: 命中风险不影响安全结论

- **GIVEN** 输入 `SELECT * FROM orders`
- **WHEN** 分析
- **THEN** `advisories` 含 PERF.001，`report.verdict` 与不启用审核时相同

#### Scenario: 不输出实测耗时

- **GIVEN** 任意可解析 SQL
- **WHEN** 分析
- **THEN** 输出不含运行耗时、执行计划、预计耗时、“慢 SQL”布尔结论或推测的成本单位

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

PERF.011–.019 SHALL 分别检查无排序分页、方言支持的 DML 行数限制、混合 JOIN 写法、无条件连接、去重型 UNION、目录可证明多余的 DISTINCT、COUNT(列) 的 NULL 语义、目录确认缺少的 NULL 谓词索引，以及 IN/NOT IN 的 NULL 真值语义。PERF.016 SHALL 仅对无 JOIN、集合运算或聚合的单基表查询，在完整目录证明投影包含完整主键或全非空唯一键时触发；多表查询或目录无法证明唯一性时 SHALL NOT 推断 DISTINCT 可省。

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

### Requirement: 目录、复杂度与写操作规则

PERF.031–.040 SHALL 分别检查完整目录中的连接类型族、复杂度分数、分页键唯一性、未在其他子句使用的连接表、方言行锁、超阈值批量 INSERT、结构相同的重复子查询、基表数、最外层 SELECT 无 WHERE 及无 WHERE 的 UPDATE/DELETE。依赖缺失时 SHALL 逐条跳过，不得根据缺少的目录事实猜测命中。

#### Scenario: 无 WHERE 的写操作使用兼容编号

- **GIVEN** 输入 `UPDATE users SET active = 0`
- **WHEN** 分析
- **THEN** 产生 PERF.040，且不改变 `report.verdict`

### Requirement: 风险消息限定结论范围

任何 PERF 触发 SHALL NOT 自动推出索引必然失效、全表扫描、必然慢或可安全改写，也 SHALL NOT 输出“慢 SQL”布尔结论或把告警数称为实测慢查询数。`.011`、`.012`、`.013`、`.017`、`.019`、`.024`、`.026`、`.027`、`.028`、`.030`、`.033`、`.035`、`.040` 主要报告确定性、正确性、操作边界、可维护性、写入范围或并发风险，SHALL NOT 计作慢 SQL 检出；`.039` 只报告无 WHERE 结构，不得表述为全表扫描或实测慢查询。

#### Scenario: 无索引断言越界

- **GIVEN** 输入命中一个性能启发式规则
- **WHEN** 审核
- **THEN** message 只陈述规则观测事实与条件，不声称数据库必然不使用索引

### Requirement: 性能规则阈值可配置

PERF.005、PERF.010、PERF.020、PERF.032、PERF.036、PERF.038 SHALL 从审核选项的强类型阈值表读取非负整数；阈值枚举的序列化名称 SHALL 对应规则编号。未指定时 SHALL 使用默认值：100、10000、3、15、1000、10。仅当观察值严格大于阈值时触发。反序列化 SHALL 拒绝未知阈值键与负数。

#### Scenario: 越过默认 IN 阈值

- **GIVEN** 一个含 101 个元素的 IN 列表，未设置阈值
- **WHEN** 审核
- **THEN** 产生 PERF.005，params 含观察到的元素数与阈值 100

#### Scenario: 覆盖分页阈值

- **GIVEN** OFFSET 为 5001，审核选项把 PERF.010 阈值设为 5000
- **WHEN** 审核
- **THEN** 产生 PERF.010，params 含 OFFSET 5001 与阈值 5000

#### Scenario: 等于阈值不触发

- **GIVEN** OFFSET 等于阈值 10000
- **WHEN** 审核
- **THEN** 不产生 PERF.010

### Requirement: 目录缺失或不完整时逐条跳过

PERF.008、PERF.016、PERF.018、PERF.023、PERF.031、PERF.033 SHALL 只在其依赖的目录信息完整时判定。依赖缺失时 SHALL 不产生对应问题项，并在 `skipped_rules` 中逐条写明规则与缺失输入；SHALL NOT 把未提供或不完整的索引清单当作“没有索引”。

#### Scenario: 未提供索引完整性信息

- **GIVEN** 目录含表 `orders`，但未声明索引清单完整，输入 `SELECT * FROM orders o JOIN users u ON o.user_id = u.id`
- **WHEN** 审核
- **THEN** 不根据目录缺项产生 PERF.023，`skipped_rules` 明确列出 PERF.023 与 `indexes_complete`

#### Scenario: 完整目录确认没有连接键索引

- **GIVEN** `orders` 与 `users` 的索引清单均完整且没有覆盖 `user_id` / `id` 的索引，输入同前
- **WHEN** 审核
- **THEN** 产生 PERF.023，params 指明表、列及其连接关系

#### Scenario: 完整目录列出连接键索引

- **GIVEN** 完整目录含 `orders(user_id)` 索引，输入同前
- **WHEN** 审核
- **THEN** 不产生指称 `orders.user_id` 缺少索引的 PERF.023

### Requirement: 性能审核编号兼容

本变更 SHALL 保持 `v2.0.0` 注册表中 PERF.001–PERF.004 的含义。输出编号 SHALL 共 39 个；`.002` 继续表示查询没有行数上限。归档规划清单的旧编号映射 SHALL 与 `research.md` 的交叉表一致，并随公开规则清单提供。

#### Scenario: 保留已发布编号语义

- **GIVEN** 输入 `SELECT * FROM users WHERE name LIKE '%x' AND lower(email) = 'x'`
- **WHEN** 使用完整审核
- **THEN** SELECT 星号产生 PERF.001，LIKE 前导通配符产生 PERF.003，列上函数产生 PERF.004；不把这些语义输出为归档清单中的旧编号

#### Scenario: 规划清单里无 WHERE 的编号有迁移目标

- **GIVEN** 输入 `SELECT id FROM users`
- **WHEN** 分析
- **THEN** 产生 PERF.039；执行 `UPDATE users SET active = 0` 时产生 PERF.040

### Requirement: 告警位置和顺序确定

性能审核项在结构模型能提供可信源码范围时 SHALL 含 `location`；取不到可信范围时 SHALL 省略。params SHALL 至少包含触发阈值或规则直接观测到的结构值。输出 SHALL 按语句序号、规则编号、位置确定排序；相同输入、方言、目录和审核选项 SHALL 序列化为相同字节。

#### Scenario: 位置指向实际触发结构

- **GIVEN** 输入 `SELECT * FROM users`
- **WHEN** 分析
- **THEN** PERF.001 的位置指向投影星号；若无法可靠定位则省略 `location`

#### Scenario: 重复分析输出稳定

- **GIVEN** 同一输入、方言、目录与审核选项
- **WHEN** 分析并序列化两次
- **THEN** `advisories` 与 `skipped_rules` 字节一致

### Requirement: 静态与计划证据保持分层

静态 `PERF.*` 审核与计划 `PLAN.*` 分析 SHALL 分别保留输入来源、契约与发现编号；调用方可以独立调用两者，SHALL NOT 将计划发现并入 `advisories`、`PERF.*`、安全 `findings` 或 `report.verdict`。

#### Scenario: 没有计划时照常进行静态审核

- **GIVEN** 一条 SQL 与现有策略、目录，但没有执行计划载荷
- **WHEN** 运行静态性能审核
- **THEN** 只按现有规则输出 `PERF.*`，不产生计划结论

#### Scenario: 计划发现不改静态审核结果

- **GIVEN** 同一条 SQL 的静态审核结果与一个命中 `PLAN.001` 的调用方计划
- **WHEN** 分别运行静态审核与计划分析
- **THEN** 静态 `advisories` 与 `report.verdict` 保持原值，计划发现只出现在 `query-plan-analysis/1`

#### Scenario: 两类发现不合并为慢 SQL 布尔值

- **GIVEN** 一条 SQL 同时命中静态 `PERF.*` 与计划 `PLAN.*`
- **WHEN** 分别生成两个结果
- **THEN** 输出各自证据与编号，不产出“慢 SQL”布尔断言
