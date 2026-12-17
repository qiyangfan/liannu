# interpretation Specification

## Purpose

把 SQL 判定、语义、画像与血缘汇成可读的解释报告；此能力承接原 `explain` 语义报告，公开操作名改为 `interpret`，与数据库查询计划分析分离。

## Requirements

### Requirement: 解释报告汇齐四块内容

`interpret` 报告 SHALL 含结论与原因、语义、画像和血缘四块；结论项逐个列出问题位置、编号与建议标识，语义列出未解析或有歧义引用，画像给出复杂度评分、档位与主要指标，血缘给出文字版或图。

#### Scenario: 被拦截的语句

- **GIVEN** 输入 `SELECT pg_sleep(10)`
- **WHEN** 生成解释报告
- **THEN** 结论写明被拦截，原因列出禁止函数 `pg_sleep` 及其位置与建议

#### Scenario: 带语义问题的语句

- **GIVEN** 目录里 schema `public` 标为完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 生成解释报告
- **THEN** 语义一节列出表 `odrs` 不在目录里，带编号 `SEM.001` 与位置

#### Scenario: 带血缘的查询

- **GIVEN** 输入 `WITH t AS (SELECT id, amount * 2 AS d FROM orders) SELECT d FROM t`
- **WHEN** 生成解释报告
- **THEN** 血缘一节说明输出列 `d` 来自 `orders.amount`，经过了变换

### Requirement: 解释报告保持四种输出

`interpret` SHALL 支持文字、JSON、Markdown、Mermaid 四种输出；JSON 为规范形态并带 `interpretation/1` 契约版本，其余形态由同一报告生成。

#### Scenario: 四种形态同源

- **GIVEN** 同一输入、策略与目录
- **WHEN** 分别输出四种形态
- **THEN** 文字、Markdown、Mermaid 都由同一份 JSON 生成；同一形态重复输出逐字节相同

#### Scenario: 输出参数非法被拒

- **GIVEN** 输出形态指定为一个不认识的名字
- **WHEN** 生成解释报告
- **THEN** 返回输入错误，不产出任何文本

### Requirement: 每句话都对应一个编号

文字与 Markdown 形态里的每一条说明 SHALL 对应问题码、规则编号、指标名或血缘列标识；说明 SHALL 引用 JSON 形态里的同一标识。

#### Scenario: 说明与编号一一对应

- **GIVEN** 任意一条产生问题项的输入
- **WHEN** 生成文字与 JSON 两种形态
- **THEN** 文字里出现的每个问题编号都在 JSON 里存在，JSON 里的每个问题项都在文字里有对应的一条说明

### Requirement: 通过也要说得出理由

结论为通过时，解释报告 SHALL 写明依据：本次启用了哪些检查、哪些检查因为没有目录而没有执行。

#### Scenario: 通过的解释

- **GIVEN** 不提供目录，输入 `SELECT 1`
- **WHEN** 生成解释报告
- **THEN** 结论写明通过且没有问题项，并列出因缺目录而未执行的检查

### Requirement: 结构化解释不含自然语言

文字、Markdown 与 Mermaid SHALL 支持中英两种语言；JSON SHALL 只含编号、参数与结构化数据，不含自然语言句子。JSON 问题项 SHALL 与判定报告、语义问题按编号和位置一一对应。

#### Scenario: 切换语言

- **GIVEN** 同一输入，分别以中文与英文生成文字形态
- **WHEN** 比较两种输出
- **THEN** 两条说明的问题编号相同、语言不同

#### Scenario: JSON 不含自然语言

- **WHEN** 检查任意输入的 JSON 形态
- **THEN** 问题项只有编号、参数、位置与建议标识，没有成句文案

### Requirement: 不出现含糊措辞

解释文字 SHALL NOT 出现「可能」「大概」「也许」这类含糊词；说不清的地方 SHALL 直接写「未解析」并给出原因。

#### Scenario: 未解析直说

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，输入 `SELECT id FROM orders, customers`
- **WHEN** 生成中文文字形态
- **THEN** 文字里写明列 `id` 有歧义，全文不含「可能」「大概」「也许」

### Requirement: 解释不改变判定

生成解释报告 SHALL NOT 改变判定报告的任何字段，SHALL NOT 访问文件、网络、环境变量或进程。

#### Scenario: 解释前后判定一致

- **GIVEN** 任意输入
- **WHEN** 先判定、再调用 `interpret`、再判定
- **THEN** 前后两份判定报告逐字节相同

### Requirement: 旧语义操作改名且不提供别名

旧语义解释操作 SHALL 统一以 `interpret` 暴露，契约版本 SHALL 为 `interpretation/1`；公开 API、CLI 与服务 SHALL NOT 保留语义解释用途的 `explain` 别名。

#### Scenario: 调用语义解释

- **GIVEN** 一个可分析的 SQL 输入
- **WHEN** 调用 `interpret`
- **THEN** 返回 `interpretation/1`，不尝试把 SQL 当作计划载荷

#### Scenario: 语义解释旧名称移除

- **GIVEN** 调用方使用旧的语义 `explain` API 名称
- **WHEN** 使用本变更后的主版本
- **THEN** 旧名称不可调用，迁移目标为 `interpret`
