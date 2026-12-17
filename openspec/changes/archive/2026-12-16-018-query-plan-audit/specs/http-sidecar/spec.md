# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
