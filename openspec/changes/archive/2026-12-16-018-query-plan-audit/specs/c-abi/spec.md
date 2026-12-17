# Spec Delta

## MODIFIED Requirements

### Requirement: 接口清单与版本

C 接口 SHALL 提供下列函数：`liannu_engine_new`、`liannu_engine_free`、`liannu_policy_new`、`liannu_policy_free`、`liannu_check`、`liannu_guard`、`liannu_lint`、`liannu_format`、`liannu_analyze`、`liannu_interpret`、`liannu_explain`、`liannu_lineage`、`liannu_dialects`、`liannu_rules`、`liannu_version`、`liannu_abi_version`、`liannu_string_free`；`liannu_interpret` SHALL 返回 `interpretation/1`，`liannu_explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`；`liannu_abi_version` SHALL 返回 2；头文件 SHALL 由 cbindgen 生成并入库。

#### Scenario: 头文件与生成结果一致

- **WHEN** 重新生成头文件并与入库的头文件比较
- **THEN** 逐字节相同且 ABI 版本为 2

#### Scenario: 两个操作返回独立契约

- **GIVEN** 分别传入合法 SQL 分析参数与合法计划分析参数
- **WHEN** 调用 `liannu_interpret` 与 `liannu_explain`
- **THEN** 两者分别返回 `interpretation/1` 与 `query-plan-analysis/1` 的规范 JSON
