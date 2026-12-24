# Spec Delta

## MODIFIED Requirements

### Requirement: 模型检查端点与命令行一致

`/v1/mongo`、`/v1/es`、`/v1/redis`、`/v1/milvus`、`/v1/memcached` 五个 POST 接口 SHALL 与对应命令行子命令（`liannu mongo`、`liannu es`、`liannu redis`、`liannu milvus`、`liannu memcached`）的规范 JSON 逐字节一致；请求体 SHALL 为对应模型的请求文档与来源声明；模型间 SHALL NOT 依据负载内容猜测归属。

#### Scenario: 端点与命令行一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别调用对应 POST 端点与同名命令行子命令
- **THEN** 两份 JSON 逐字节相同

#### Scenario: 被拦截仍是 200

- **GIVEN** 请求体为 `["flush_all"]` 与 memcached 来源声明
- **WHEN** 调用 `POST /v1/memcached`
- **THEN** 状态码为 200，响应体 verdict 为 BLOCKED

#### Scenario: 形合法但跨模型负载是 ERROR 报告

- **GIVEN** 请求体为合法 JSON 的 Redis 命令数组，调用 `POST /v1/mongo`
- **WHEN** 处理
- **THEN** 状态码为 200，响应体 verdict 为 ERROR 且含稳定错误码

#### Scenario: 非法请求体 400

- **GIVEN** 请求体不是合法 JSON 或来源声明字段不合法
- **WHEN** 调用任一模型端点
- **THEN** 状态码为 400，响应体为英文说明与稳定错误码
