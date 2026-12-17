# Spec Delta

## MODIFIED Requirements

### Requirement: 终端里的命令

`liannu repl` SHALL 提供：`:dialect`、`:policy`、`:catalog`、`:principal`（设置主体属性）、`:guard`、`:interpret`、`:explain`、`:format`、`:lineage`、`:help`、`:quit`。除 `:explain` 外，这些命令 SHALL 使用最近输入的 SQL；`:explain` SHALL 使用调用方声明方言、格式与版本后粘贴的计划块，直到 `:end-explain` 标记结束。

#### Scenario: 解释与血缘

- **GIVEN** 已输入一条带 CTE 的查询
- **WHEN** 输入 `:interpret`，再输入 `:lineage`
- **THEN** 分别得到 `interpretation/1` 文字版与血缘 Mermaid 图

#### Scenario: 分析粘贴的查询计划

- **GIVEN** 在 REPL 设置方言与受支持的计划格式
- **WHEN** 输入 `:explain`，粘贴计划载荷并以 `:end-explain` 结束
- **THEN** 得到 `query-plan-analysis/1`，且 REPL 不连接数据库或运行 SQL

#### Scenario: 放行

- **WHEN** 依次输入 `:policy policy.yaml`、`:principal tenant=7`、`:guard`
- **THEN** 得到执行计划的文字展示；被拒时得到判定报告，不含 SQL 文本
