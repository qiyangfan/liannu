# Tasks

## 1. 绑定实现

- [x] 1.1 PyEngine 新增 analyze/lineage/catalog/format 四方法（镜像 napi 同名实现）+ 门面包装 + 两份 `.pyi` 桩；验证：pytest 增四方法与对应 CLI 子命令逐字节一致断言，全绿。

## 2. 记账与验收

- [x] 2.1 `openspec validate --strict`；验证：delta 能力名 `python-api`、`python-binding` 与 proposal 一致，无错误无警告。
