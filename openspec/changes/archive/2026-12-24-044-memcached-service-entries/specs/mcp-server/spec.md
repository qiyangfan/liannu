# Spec Delta

## MODIFIED Requirements

### Requirement: 工具清单固定且没有执行类工具

`liannu-mcp` SHALL 提供且仅提供 18 个工具：check_sql、guard_sql、lint_sql、format_sql、interpret_sql、explain_plan、lineage_sql、analyze_sql、workload_analyze、list_dialects、list_rules、get_default_policy、validate_policy、check_mongo、check_es、check_redis、check_milvus、check_memcached；SHALL NOT 提供任何执行请求、执行 SQL、访问文件或访问网络的工具。

#### Scenario: 列出工具

- **WHEN** 客户端发送 `tools/list`
- **THEN** 返回 18 个工具，每个都有 `inputSchema`、`outputSchema` 与英文 `description`；`interpret_sql` 与 `explain_plan` 的用途不同，`check_redis` 与 `check_memcached` 各自只服务自己的模型

### Requirement: 模型检查工具承载共享外壳

check_mongo、check_es、check_redis、check_milvus、check_memcached SHALL 各自只接受对应模型的请求文档与显式来源声明（产品、版本），SHALL NOT 依据负载内容猜测模型；`structuredContent` SHALL 为 `model-envelope/1` 外壳 JSON，`content` SHALL 含一段英文摘要与同一份 JSON 的文本。

#### Scenario: 与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别调用对应模型工具与同名命令行子命令（如 `check_memcached` 与 `liannu memcached --format json`）
- **THEN** 两份 JSON 逐字节相同

#### Scenario: 拦截是正常的工具结果

- **GIVEN** check_memcached 收到 `["flush_all"]`
- **WHEN** 调用
- **THEN** `isError` 为假，`structuredContent.verdict` 为 BLOCKED

#### Scenario: 跨模型负载不是工具错误

- **GIVEN** check_mongo 收到一份合法 JSON 的 Redis 命令数组
- **WHEN** 调用
- **THEN** `isError` 为假，`structuredContent` 是 verdict=ERROR 的外壳报告并含稳定错误码，不伪装为工具错误或放行

#### Scenario: 非法请求体是工具执行错误

- **GIVEN** check_mongo 收到不能解析为 JSON 的输入
- **WHEN** 调用
- **THEN** `isError` 为真，`content` 为英文说明，不含堆栈，不回显输入原文
