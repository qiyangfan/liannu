# Spec Delta

## MODIFIED Requirements

### Requirement: 工具清单固定且没有执行类工具

`liannu-mcp` SHALL 提供且仅提供 12 个工具：check_sql、guard_sql、lint_sql、format_sql、interpret_sql、explain_plan、lineage_sql、analyze_sql、list_dialects、list_rules、get_default_policy、validate_policy；SHALL NOT 提供任何执行 SQL、访问文件或访问网络的工具。

#### Scenario: 列出工具

- **WHEN** 客户端发送 `tools/list`
- **THEN** 返回 12 个工具，每个都有 `inputSchema`、`outputSchema` 与英文 `description`；`interpret_sql` 与 `explain_plan` 的用途不同

## ADDED Requirements

### Requirement: explain_plan 只分析调用方提供的计划

`explain_plan` SHALL 接收显式方言、计划格式标识、必要版本信息与内联计划载荷，返回 `query-plan-analysis/1`；SHALL NOT 接收文件路径或执行、获取计划的请求。

#### Scenario: 分析计划

- **GIVEN** 计划载荷标明 `postgres`、受支持格式版本与 JSON 计划
- **WHEN** 调用 `explain_plan`
- **THEN** `structuredContent` 是合法的 `query-plan-analysis/1`，`content` 含同一份 JSON 的文本

#### Scenario: 分析状态为 BLOCKED

- **GIVEN** 有效计划命中一个计划风险
- **WHEN** 调用 `explain_plan`
- **THEN** `isError` 为假，`structuredContent.status` 为 BLOCKED，结果说明这是复核状态而非安全拦截

#### Scenario: 不支持的计划格式

- **GIVEN** 方言与格式版本没有受支持的解析轮廓
- **WHEN** 调用 `explain_plan`
- **THEN** `isError` 为假，`structuredContent.status` 为 ERROR，含稳定错误码且不伪装为无发现的 PASS
