## MODIFIED Requirements

### Requirement: 规则清单是权威来源

内置规则 SHALL 恰为 217 条（七个规则包），编号唯一；PERF 包 SHALL 有 39 个输出编号。规则清单与 `liannu rules` 导出 SHALL 逐条一致。PERF 旧规划编号与已发布注册表编号的交叉表 SHALL 作为规则清单迁移说明维护；不得改变已发布 `.001`–`.004` 的注册表含义。

#### Scenario: 导出与清单一致

- **WHEN** 执行 `liannu rules --json` 并与现行规则清单逐条比对
- **THEN** 条数为 217，编号、规则包、默认级别、依赖、修正类别与说明一致，PERF 输出编号为 39 个

### Requirement: 规则的元数据

每条规则 SHALL 有编号、规则包、默认级别、目录依赖、列完整性依赖、索引完整性依赖、修正类别与说明；缺少的依赖 SHALL 在 `skipped_rules` 中用稳定原因值逐条列出。未声明目录依赖的规则 SHALL 不因目录缺失而跳过。

#### Scenario: 元数据齐全

- **WHEN** 检查任意一条规则的元数据
- **THEN** 编号、规则包、默认级别、依赖、修正类别与说明非空；依赖输入缺位时有稳定的 skipped 原因

#### Scenario: PERF 索引依赖出现在规则清单

- **GIVEN** 检查 PERF.023 的导出元数据
- **WHEN** 查看 `liannu rules --json`
- **THEN** 结果声明目录与完整索引依赖，缺少该输入时审核结果能列出对应 skipped 原因

### Requirement: 审核问题项的结构与顺序

审核问题项 SHALL 含规则编号、级别、英文 message、语句序号、params、可选位置与 suggestion。新增位置字段 SHALL 使用已有起止位置语义；取不到可信范围时省略。顺序 SHALL 先按语句序号、再按规则编号、最后按位置。

#### Scenario: 性能告警带可信位置

- **GIVEN** 输入 `SELECT * FROM users`
- **WHEN** 审核
- **THEN** PERF.001 含指向星号的可选位置、观测事实与复核建议；取不到可信位置时不输出伪造位置

#### Scenario: 顺序确定

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders WHERE amount>10 ORDER BY 1`
- **WHEN** 审核两次
- **THEN** 问题项按语句序号、规则编号与位置排序，重复输出逐字节相同

### Requirement: 阈值在策略

性能规则的阈值 SHALL 从审核选项的强类型阈值枚举读取，枚举的序列化名称对应规则编号；缺省时 SHALL 使用对应规则清单中的整数默认值。反序列化 SHALL 拒绝未知阈值键与负值；审核选项只影响审核项，不影响判定报告。

#### Scenario: 改阈值

- **GIVEN** 输入含 150 个整数字面量的 IN 列表，PERF.005 默认阈值为 100
- **WHEN** 分别用默认值与 PERF.005 阈值 200 审核
- **THEN** 默认值产生 PERF.005，阈值 200 时不产生

#### Scenario: 审核阈值不影响安全报告

- **GIVEN** 同一 SQL 与策略，分别以 PERF.010 默认阈值和覆盖阈值审核
- **WHEN** 执行分析
- **THEN** advisories 按阈值变化，`report.verdict` 与 `report.findings` 保持不变
