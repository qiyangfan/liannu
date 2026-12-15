# Spec Delta

## Purpose

npm 包名随 scope 改名（`@liannu/*` → `@qiuyefei/*`）：scope 是包名的一部分且不可迁移，按长期伞品牌定名。行为不变，仅标识符变更。

## MODIFIED Requirements

### Requirement: 接口面与 Node 包相同

`@qiuyefei/liannu-wasm` 的方法名、参数与返回结构 SHALL 与 `@qiuyefei/liannu` 相同，调用方 SHALL 能在不改业务代码的情况下互换两者。

#### Scenario: 互换不改代码

- **GIVEN** 一段只调用 `@qiuyefei/liannu` 的同步方法的代码
- **WHEN** 把导入换成 `@qiuyefei/liannu-wasm`
- **THEN** 不改其余代码即可运行，输出逐字节相同
