# Spec Delta

## Purpose

npm 包名随 scope 改名（`@liannu/*` → `@qiuyefei/*`）：scope 是包名的一部分且不可迁移，按长期伞品牌定名。行为不变，仅标识符变更。

## MODIFIED Requirements

### Requirement: 包结构与安装

`@qiuyefei/liannu` SHALL 是入口包；原生模块 SHALL 拆成按平台的可选依赖；安装时 SHALL 只下载当前平台的那一份；不支持的平台上 SHALL 给出明确的英文错误。

#### Scenario: 安装后可调用

- **WHEN** 在受支持的平台上安装 `@qiuyefei/liannu` 并导入
- **THEN** 导入成功，依赖里只多出当前平台的一个包
