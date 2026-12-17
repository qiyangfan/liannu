# Spec Delta

## REMOVED Requirements

### Requirement: 解释报告汇齐四块内容

**Reason**: `explain` 名称改用于数据库查询计划分析，旧语义报告迁入 `interpretation`。
**Migration**: 将旧语义解释调用改为 `interpret`，见新能力 `interpretation`。

#### Scenario: 旧语义报告改用 interpret

- **WHEN** 调用方请求判定、语义、画像与血缘说明
- **THEN** 使用 `interpret` 获取该报告

### Requirement: 四种输出

**Reason**: 四种呈现形态属于旧语义解释报告，不能与数据库计划结果共用 `explain` 契约。
**Migration**: 继续通过 `interpret` 获取文字、JSON、Markdown 与 Mermaid。

#### Scenario: 语义报告格式迁移

- **WHEN** 调用方请求旧报告的任一种呈现形态
- **THEN** 通过 `interpret` 选择该呈现形态

### Requirement: 每句话都对应一个编号

**Reason**: 该要求约束旧语义报告的文案与结构，不约束计划分析报告。
**Migration**: 旧语义报告继续按 `interpretation` 规格对应编号；计划发现按 `PLAN.*` 编号。

#### Scenario: 语义说明查编号

- **WHEN** 调用方检查旧语义报告里的说明
- **THEN** 使用 `interpretation` 报告中的同一标识核对

### Requirement: 通过也要说得出理由

**Reason**: 通过理由是旧语义解释报告的行为，现由 `interpretation` 能力承接。
**Migration**: 将旧语义解释调用改为 `interpret`。

#### Scenario: 通过理由迁移

- **WHEN** 调用方需要查看 SQL 判定通过的原因
- **THEN** 调用 `interpret`，不调用计划分析

### Requirement: 文字版可双语，结构版不含自然语言

**Reason**: 文案规则属于旧语义报告，计划分析使用独立的结构化事实契约。
**Migration**: 旧报告按 `interpretation/1`；计划按 `query-plan-analysis/1`。

#### Scenario: 结构化报告分开

- **WHEN** 调用方分别请求语义解释与计划分析
- **THEN** 得到两个不同契约版本的 JSON

### Requirement: 不出现含糊措辞

**Reason**: 该规则约束旧语义解释的文字，不适用于计划分析的来源事实字段。
**Migration**: 旧语义解释使用 `interpret`；计划分析使用 `explain`。

#### Scenario: 语义解释使用新名称

- **WHEN** 调用方请求未解析引用的说明
- **THEN** 使用 `interpret` 获得旧语义报告

### Requirement: 解释不改变判定

**Reason**: 旧语义说明操作改名为 `interpret`；计划分析的独立安全边界由 `query-plan-analysis` 定义。
**Migration**: 使用 `interpret` 获取语义报告，使用 `explain` 分析调用方提供的数据库计划。

#### Scenario: 计划分析使用新契约

- **WHEN** 调用方提交数据库计划产物
- **THEN** `explain` 返回 `query-plan-analysis/1`，不返回旧语义解释报告
