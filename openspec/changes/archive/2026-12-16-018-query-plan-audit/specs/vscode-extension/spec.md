# Spec Delta

## MODIFIED Requirements

### Requirement: 命令

扩展 SHALL 提供五个命令：解释 SQL（调用 `interpret` 并打开含语义报告与血缘图的 Markdown 预览）、分析查询计划（接收用户粘贴的计划载荷并调用 LSP 显式计划请求）、查看血缘、检查文件、切换方言；另有兜底命令「复制血缘图的源码」。扩展声明的最低编辑器版本 SHALL 是 1.121（Markdown 预览内置 Mermaid 支持的起始版本）。

#### Scenario: 解释语句

- **GIVEN** 光标在一条 SQL 语句上
- **WHEN** 执行「解释 SQL」
- **THEN** 打开一个 Markdown 预览，内容含 `interpretation/1` 语义报告与血缘图

#### Scenario: 分析用户提供的计划

- **GIVEN** 用户选择方言与计划格式并粘贴数据库输出
- **WHEN** 执行「分析查询计划」
- **THEN** 扩展调用 LSP 显式计划请求并展示 `query-plan-analysis/1`，不连接数据库

#### Scenario: 预览里画不出图时能拿到源码

- **WHEN** 执行「复制血缘图的源码」
- **THEN** 剪贴板里是一段可以直接渲染的 Mermaid 文本

#### Scenario: 旧版本编辑器装不上

- **GIVEN** 一个 1.121 之前的 VS Code
- **WHEN** 尝试安装扩展
- **THEN** 编辑器以版本不满足为由拒绝安装
