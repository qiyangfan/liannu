# repl-and-watch Specification

## Purpose

交互式终端与文件监视：`liannu repl` 让人粘贴一条 SQL 就立刻看到判定、解释、格式化与血缘；`liannu watch` 在文件变化时只重新审核变化的文件。两者都不执行 SQL。

## Requirements

### Requirement: 交互式终端的基本流程

`liannu repl` SHALL 启动一个交互式终端：以冒号开头的行是命令，其余输入按分号结束拼成一条语句，结束后立刻显示结论与问题项。

#### Scenario: 粘贴一条语句

- **WHEN** 启动 `liannu repl`，先输入 `:dialect postgres`，再输入 `DELETE FROM t;`
- **THEN** 输出被拦截与 BLOCKED_ROOT，并标明问题项的位置

#### Scenario: 多行语句

- **WHEN** 分三行输入 `SELECT a`、`FROM t`、`WHERE a = 1;`
- **THEN** 前两行只显示续行提示，第三行之后显示判定结果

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

### Requirement: 终端不执行 SQL

`liannu repl` SHALL NOT 执行任何 SQL，SHALL NOT 连接任何数据库；SHALL NOT 提供执行类命令。

#### Scenario: 没有执行命令

- **WHEN** 输入 `:help`
- **THEN** 列出的命令里没有执行类命令

### Requirement: 历史记录默认只在内存里

命令与语句的历史默认 SHALL 只保存在内存里；写入文件 SHALL 需要显式参数。

#### Scenario: 退出后不留历史文件

- **WHEN** 退出 `liannu repl`
- **THEN** 用户目录下没有新写入的历史文件

### Requirement: 文件监视只处理变化的文件

`liannu watch` SHALL 在文件变化时只重新审核发生变化的文件；一阵连续保存 SHALL 只处理最后一次；文件被删除时 SHALL 撤掉它的结果。

#### Scenario: 改一个文件

- **GIVEN** 监视一个有十个 SQL 文件的目录
- **WHEN** 修改其中一个文件
- **THEN** 只输出该文件的审核结果

#### Scenario: 连续保存去抖

- **WHEN** 在 100 毫秒内保存同一文件五次
- **THEN** 只输出一次结果，且与最后一次保存的内容对应

### Requirement: 文件监视的退出码

`liannu watch` 运行期间 SHALL 持续运行；收到中断信号时 SHALL 以 130 退出。

#### Scenario: 中断

- **WHEN** 发送中断信号
- **THEN** 进程退出，退出码为 130
