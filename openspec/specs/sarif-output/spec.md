# sarif-output Specification

## Purpose

输出格式：文字、JSON、SARIF 2.1.0、GitHub Actions 工作流命令。SARIF 是给 GitHub、GitLab 与编辑器看的通用格式（静态分析结果交换格式）；告警身份要稳定——语句换了行号，同一条告警还是同一条。

## Requirements

### Requirement: 四种输出格式

审核与统一分析 SHALL 支持四种输出：文字（终端，带颜色）、JSON、SARIF 2.1.0、GitHub Actions 工作流命令；不认识的格式名 SHALL 返回用法错误。

#### Scenario: 不认识的格式被拒

- **GIVEN** `--format` 为 `yaml`
- **WHEN** 审核
- **THEN** 退出码为 2，标准错误为英文说明

### Requirement: SARIF 合法且带规则元数据

SARIF 输出 SHALL 能通过官方 2.1.0 schema 的校验；`runs[0].tool.driver.rules` SHALL 含全部被引用规则的编号、说明与默认级别；每条结果 SHALL 带规则编号、级别、位置与消息。

#### Scenario: 通过官方 schema 校验

- **GIVEN** 任意产生审核问题项的输入
- **WHEN** 以 SARIF 格式审核，并用官方 schema 校验输出
- **THEN** 校验通过，规则清单里有每条被引用的规则

#### Scenario: 级别映射

- **GIVEN** 同时有拦截、严重、警告、提示四级问题项的输入
- **WHEN** 以 SARIF 格式输出
- **THEN** 拦截与严重映射为 error，警告映射为 warning，提示映射为 note

### Requirement: 告警身份稳定

每条 SARIF 结果 SHALL 带 `partialFingerprints`，键含规则编号与语句指纹（003 的指纹）；语句在文件里换了行号，SHALL NOT 改变它的指纹。

#### Scenario: 换行号指纹不变

- **GIVEN** 一条语句，一次在第 1 行、一次前面加了 10 个空行
- **WHEN** 以 SARIF 格式审核
- **THEN** 两次结果的 `partialFingerprints` 相同，行号不同

### Requirement: GitHub Actions 工作流命令

以工作流命令格式输出时，每条问题项 SHALL 是一行 `::error`、`::warning` 或 `::notice` 命令，带文件、行、列与规则编号；消息里的 `%`、回车与换行 SHALL 被转义。

#### Scenario: 工作流命令

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders`，文件名 `q.sql`
- **WHEN** 以工作流命令格式审核
- **THEN** 标准输出含一行 `::notice file=q.sql,line=1::` 开头、含 STY.013 的命令

### Requirement: 输出确定

同一输入下四种格式的输出 SHALL 逐字节稳定；顺序 SHALL 先按文件路径、再按语句序号、再按规则编号、最后按位置。

#### Scenario: 重复输出一致

- **GIVEN** 同一输入与两个文件
- **WHEN** 以 SARIF 格式审核两次
- **THEN** 两次输出逐字节相同
