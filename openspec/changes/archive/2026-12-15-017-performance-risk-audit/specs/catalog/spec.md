## ADDED Requirements

### Requirement: 目录提供可标记完整性的索引清单

目录中的每张表 SHALL 能提供有序索引定义与 `indexes_complete` 标记。索引定义 SHALL 表达索引名、唯一性、可选索引方法及有序 key parts；key parts SHALL 区分普通列与表达式，并保留可能影响匹配性的前缀信息。`indexes_complete` 缺省 SHALL 为 `false`。解析不了或未建模的索引形态 SHALL 使受影响表的索引完整性为 `false`，SHALL NOT 静默丢弃后仍标记完整。

#### Scenario: 旧目录 JSON 仍可读取

- **GIVEN** 一份未包含索引字段的有效目录 JSON
- **WHEN** 构造目录
- **THEN** 构造成功，索引集合为空且 `indexes_complete=false`

#### Scenario: 完整索引清单可用于审核

- **GIVEN** 一张表 `orders` 声明完整索引清单，含唯一索引 `orders_pk(id)` 和普通索引 `orders_customer(customer_id)`
- **WHEN** 构造目录并执行性能审核
- **THEN** 两个索引的 key 顺序与唯一性可供规则使用，目录序列化确定

#### Scenario: 不支持的索引表达式降低完整性

- **GIVEN** DDL 含目录构造器无法表达的索引形态
- **WHEN** 从 DDL 构造目录
- **THEN** 受影响表标记 `indexes_complete=false`，相关索引审核规则进入 `skipped_rules`

#### Scenario: 分片合并取更保守的完整性

- **GIVEN** 两份同名表目录，一份 `indexes_complete=true`，另一份为 `false`
- **WHEN** 合并目录
- **THEN** 合并后 `indexes_complete=false`，索引不会被误认为完整

### Requirement: 索引事实只用于审核，不改变安全判定

索引清单 SHALL 只供依赖它的审核规则与分析结果使用。加入索引元数据可以改变目录摘要和依赖目录的审核项，但 SHALL NOT 因此改变 `report.verdict` 或 `report.findings`。

#### Scenario: 索引目录不影响放行结论

- **GIVEN** 同一 SQL 与策略，一次不带目录，一次带含完整索引清单的目录
- **WHEN** 判定并分析
- **THEN** 两次 `report.verdict` 与 `report.findings` 相同，advisories 可因索引事实不同而变化
