# Spec Delta

## MODIFIED Requirements

### Requirement: 来源身份由调用方声明

外壳的来源身份 SHALL 由调用方显式声明：模型标识取封闭枚举（mongodb / elasticsearch / redis / milvus / memcached），产品与版本为调用方声明的目标边界。引擎 SHALL 按声明值核对契约边界；模型枚举之外的值 SHALL 拒绝。

#### Scenario: 已登记模型接受

- **GIVEN** 调用方声明模型 `mongodb`、产品 `MongoDB`、版本 `8.0`
- **WHEN** 构造外壳
- **THEN** 来源身份按声明值原样承载，引擎不推测、不改写产品与版本

#### Scenario: Memcached 声明接受

- **GIVEN** 调用方声明模型 `memcached`、产品 `Memcached`、版本 `1.6.x`
- **WHEN** 构造外壳
- **THEN** 来源身份按声明值原样承载，序列化名与产品声明逐字符保留

#### Scenario: 未登记模型拒绝

- **GIVEN** 调用方声明模型 `foo`
- **WHEN** 构造外壳
- **THEN** 构造失败并返回明确错误，不产出任何报告
