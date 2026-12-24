# http-sidecar Specification

## Purpose

HTTP 边车（`liannu-server`）：无状态的检查服务，给网关与平台团队用。接口与命令行一一对应，自带接口说明与健康检查，暴露监控指标。没有执行接口，不依赖数据库驱动，默认只绑定本机。

## Requirements

### Requirement: 接口与命令行一一对应

`/v1/check`、`/v1/guard`、`/v1/lint`、`/v1/format`、`/v1/analyze`、`/v1/interpret`、`/v1/explain`、`/v1/lineage` 八个 POST 接口 SHALL 与对应命令行操作的规范 JSON 逐字节一致；`/v1/interpret` 返回 `interpretation/1`，`/v1/explain` 返回 `query-plan-analysis/1`；`GET /v1/dialects` 与 `GET /v1/rules` SHALL 返回清单。

#### Scenario: 检查接口与命令行一致

- **GIVEN** 同一条 SQL、方言与策略
- **WHEN** 分别调用 `POST /v1/check` 与 `liannu check --format json`
- **THEN** 两份 JSON 逐字节相同

#### Scenario: explain 计划接口与命令行一致

- **GIVEN** 同一方言、计划格式、版本元数据与计划载荷
- **WHEN** 分别调用 `POST /v1/explain` 与 `liannu explain --format json`
- **THEN** 两份 `query-plan-analysis/1` JSON 逐字节相同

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

### Requirement: 检查完成即 200，结论是拦截也是 200

只要检查完成，SHALL 返回 200 与结果 JSON；结论为 BLOCKED 或 ERROR 时 SHALL 仍是 200。

#### Scenario: 被拦截仍是 200

- **GIVEN** 请求体是 `DELETE FROM t`
- **WHEN** 调用 `POST /v1/check`
- **THEN** 状态码为 200，响应体的 verdict 为 BLOCKED

#### Scenario: SQL 超限但请求体没超限

- **GIVEN** 一条 65 KiB 的 SQL 装在不到 1 MiB 的请求体里
- **WHEN** 调用 `POST /v1/check`
- **THEN** 状态码为 200，响应体的 verdict 为 ERROR、问题项的 code 为 SQL_TOO_LARGE

### Requirement: 错误状态码

请求体不是合法 JSON 或字段不合法 SHALL 返回 400；策略或目录名字未登记、路径不存在 SHALL 返回 404；方法不支持 SHALL 返回 405；请求体超过上限（默认 1 MiB）SHALL 返回 413（这是传输层的上限；SQL 超过引擎的输入上限不在这里，见上一条）；超过限速 SHALL 返回 429；内部错误 SHALL 返回 500 且响应体不含内部细节。错误响应体 SHALL 为英文说明与稳定的错误码。

#### Scenario: 请求体超限

- **GIVEN** 一个 2 MiB 的请求体
- **WHEN** 调用 `POST /v1/check`
- **THEN** 状态码为 413

#### Scenario: 策略名未登记

- **GIVEN** 请求体里的策略名为 `nope`
- **WHEN** 调用 `POST /v1/check`
- **THEN** 状态码为 404

#### Scenario: 方法不支持

- **WHEN** 以 GET 调用 `/v1/check`
- **THEN** 状态码为 405

### Requirement: 没有执行接口

服务 SHALL NOT 提供任何执行 SQL 的接口；未登记的路径 SHALL 返回 404。

#### Scenario: 执行接口不存在

- **WHEN** 调用 `POST /v1/execute`
- **THEN** 状态码为 404

### Requirement: 接口说明由代码生成且完整

`GET /v1/openapi.json` SHALL 返回合法的 OpenAPI 3.1 文档，覆盖全部已登记路径与状态码。

#### Scenario: 文档与路由一致

- **WHEN** 读取 `/v1/openapi.json` 并与服务实际登记的路由比对
- **THEN** 路径集合相同，文档通过 OpenAPI 3.1 的结构校验

### Requirement: 健康检查与就绪检查

`GET /healthz` SHALL 在进程存活时返回 200；`GET /readyz` SHALL 在配置加载完成后返回 200，配置加载失败时返回 503。

#### Scenario: 配置非法时未就绪

- **GIVEN** 启动时登记了一份非法的策略文件
- **WHEN** 调用 `GET /readyz`
- **THEN** 状态码为 503

### Requirement: 监控指标

`GET /metrics` SHALL 返回 Prometheus 文本格式的指标：按路径与状态码的请求计数、耗时分布、输入大小分布、结论计数；标签与指标名里 SHALL NOT 出现 SQL 文本、主体属性或策略内容。

#### Scenario: 指标随请求增长

- **GIVEN** 已有若干次调用
- **WHEN** 读取 `/metrics`
- **THEN** 是合法的 Prometheus 文本，含 `liannu_requests_total` 且各项计数之和等于已处理的请求数；全文不含任何一次调用的 SQL 文本

### Requirement: 无状态

服务 SHALL NOT 使用会话、Cookie 或缓存；同一请求重复发送，响应 SHALL 逐字节相同。

#### Scenario: 两次请求一致

- **WHEN** 发送同一请求两次
- **THEN** 两次的响应体逐字节相同，响应里没有 Set-Cookie

### Requirement: 默认只绑定本机，不依赖数据库驱动

不带绑定参数时 SHALL 只监听 127.0.0.1；依赖图 SHALL NOT 含数据库驱动。

#### Scenario: 默认绑定本机

- **WHEN** 不带绑定参数启动并查看监听地址
- **THEN** 只有 127.0.0.1 上的监听

### Requirement: 日志不含请求体

访问日志 SHALL 记录路径、状态码、耗时与请求编号，SHALL NOT 记录请求体、SQL 文本、主体属性或策略内容；日志文本 SHALL 为英文。

#### Scenario: 日志里没有 SQL

- **GIVEN** 一条含手机号的 SQL
- **WHEN** 调用后检查访问日志
- **THEN** 日志里有路径与状态码，没有这段 SQL 与手机号

### Requirement: explain 路由只处理计划输入

`POST /v1/explain` SHALL 要求请求体带方言、计划格式标识、必要版本元数据与计划载荷；SHALL NOT 连接数据库、访问文件或执行 SQL。

#### Scenario: 计划风险作为结果返回

- **GIVEN** 合法的请求 JSON 含有明确扫描风险的计划
- **WHEN** 调用 `POST /v1/explain`
- **THEN** 返回 HTTP 200 与 `status=BLOCKED` 的计划报告，不返回 SQL 安全拦截结论

#### Scenario: 无效请求 JSON

- **GIVEN** 请求体不是合法 JSON 或缺少必需的 dialect/format 字段
- **WHEN** 调用 `POST /v1/explain`
- **THEN** 返回 HTTP 400 与稳定英文错误码，不输出 PASS 报告

#### Scenario: 计划格式解析失败

- **GIVEN** 合法请求 JSON 中的计划格式损坏或超限
- **WHEN** 调用 `POST /v1/explain`
- **THEN** 返回 HTTP 200 与 `status=ERROR` 的 `query-plan-analysis/1` 报告
