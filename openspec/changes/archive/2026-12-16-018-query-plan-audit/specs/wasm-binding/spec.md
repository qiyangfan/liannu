# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面与 Node 包相同

`@qiuyefei/liannu-wasm` 的方法名、参数与返回结构 SHALL 与 `@qiuyefei/liannu` 相同，包含八个操作；旧语义解释通过 `interpret` 返回 `interpretation/1`，计划分析通过 `explain` 接收计划输入并返回 `query-plan-analysis/1`。调用方 SHALL 能在不改业务代码的情况下互换两者，结果逐字节相同。

#### Scenario: 互换不改代码

- **GIVEN** 一段只调用 `@qiuyefei/liannu` 同步方法的代码
- **WHEN** 把导入换成 `@qiuyefei/liannu-wasm`
- **THEN** 不改其余代码即可运行，输出逐字节相同

#### Scenario: WASI 操作清单同步

- **GIVEN** WASI 组件的 WIT 接口和生成的绑定
- **WHEN** 对照 Rust API 操作清单
- **THEN** `interpret` 与 `explain` 都在组件接口中，且参数和结果契约分别匹配 `interpretation/1` 与 `query-plan-analysis/1`
