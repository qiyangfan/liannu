# Spec Delta

## ADDED Requirements

### Requirement: SQL analyze 保持 SQL 专属入口

现有 `analyze` SHALL 按调用方选择的 SQL 方言和 SQL 契约处理输入；SHALL NOT 自动识别、分派或套用 MongoDB、Elasticsearch、Redis、向量或其他非 SQL 模型的分析规则。非 SQL 分析 SHALL 使用显式选择模型的独立契约与结果类型。

#### Scenario: SQL 入口收到非 SQL 请求

- **GIVEN** 调用方将 MongoDB 文档请求或 Elasticsearch Query DSL 提交给指定 SQL 方言的 `analyze`
- **WHEN** 执行 SQL 分析
- **THEN** 结果只遵循该 SQL 方言的现有 SQL 分析契约，不产生非 SQL 模型的分析结论

#### Scenario: 调用独立模型分析

- **GIVEN** 调用方请求分析已纳入支持范围的非 SQL 模型
- **WHEN** 执行该请求的分析
- **THEN** 使用该模型自己的输入与结果契约，不改变 SQL `analyze` 的语义或输出
