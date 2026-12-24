# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面与 Node 包相同

`@qiuyefei/liannu-wasm` 的方法名、参数与返回结构 SHALL 与 `@qiuyefei/liannu` 相同，包含十二个操作（check、guard、lint、format、analyze、interpret、explain、lineage、mongo、es、redis、milvus）；旧语义解释通过 `interpret` 返回 `interpretation/1`，计划分析通过 `explain` 接收计划输入并返回 `query-plan-analysis/1`，模型方法 SHALL 接收对应模型的请求文档与显式来源声明并返回 `model-envelope/1`。调用方 SHALL 能在不改业务代码的情况下互换两者，结果逐字节相同。

#### Scenario: 互换不改代码

- **GIVEN** 一段只调用 `@qiuyefei/liannu` 同步方法的代码
- **WHEN** 把导入换成 `@qiuyefei/liannu-wasm`
- **THEN** 不改其余代码即可运行，输出逐字节相同

#### Scenario: 模型方法在四运行时一致

- **GIVEN** 一致性语料中的模型向量（四模型各至少一条）
- **WHEN** 在浏览器、Node、Deno、Bun 四个运行时回放
- **THEN** 全部运行且输出逐字节相同

#### Scenario: WASI 操作清单同步

- **GIVEN** WASI 组件接口已裁决不做，且 Node 包公开十二个操作
- **WHEN** 对照 wasm-bindgen 包的方法清单与 Node 包
- **THEN** 两个包的方法清单一致；不生成 WIT 或 WASI 组件接口

## REMOVED Requirements

### Requirement: WASI 组件接口

WASI 组件与 WIT 接口不在 wasm-bindgen 包范围内；ADR-0070 已裁决不做此组件。

### Requirement: 体积与冷启动有预算

WASI 组件的体积与冷启动预算随该组件一并取消；wasm-bindgen 包仍由既有构建与导入表门禁覆盖。
