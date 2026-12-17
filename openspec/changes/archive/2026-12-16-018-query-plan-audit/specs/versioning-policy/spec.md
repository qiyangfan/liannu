# Spec Delta

## ADDED Requirements

### Requirement: 语义解释与计划分析契约独立版本

原 `explain/1` 语义报告 SHALL 迁移为 `interpretation/1`；计划分析 SHALL 使用新的 `query-plan-analysis/1`；静态审核继续使用 `advisory/1`。三份契约 SHALL 独立演进，SHALL NOT 互相复用契约名或字段含义。

#### Scenario: 检查三个契约版本

- **WHEN** 查看语义解释、计划分析与静态审核结果
- **THEN** 契约版本分别为 `interpretation/1`、`query-plan-analysis/1`、`advisory/1`

#### Scenario: 静态与计划字段不混用

- **GIVEN** 一份同时需要静态审核与计划分析的查询
- **WHEN** 分别读取两个结果
- **THEN** 静态发现只在 `advisory/1` 中，计划发现只在 `query-plan-analysis/1` 中

### Requirement: 公开 explain 重命名按破坏性变更发布

将旧语义 `explain` 改名为 `interpret`、把 `explain` 用于计划分析 SHALL 不提供旧语义名称的兼容别名；C ABI SHALL 从 1 升至 2；整仓包 SHALL 在下一个尚未发布的主版本发布。

#### Scenario: 实施时确认主版本目标

- **GIVEN** 本变更准备进入实施与发布阶段
- **WHEN** 确认整仓包的发布版本
- **THEN** 依据正式发布记录与项目版本政策确定主版本号，不从未发布的计划推定具体版本

#### Scenario: 旧语义名称不保留

- **GIVEN** 调用方使用旧的语义 `explain` API、命令或工具名
- **WHEN** 升级到包含本变更的主版本
- **THEN** 旧名称不可调用，迁移文档将其映射到 `interpret`
