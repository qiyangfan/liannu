# explain Specification

## Purpose

解释报告：把一次判定的结果汇成一份人能读的说明——结论为什么是这样、哪些名字没解析出来、这条查询有多复杂、数据从哪里来到哪里去。给评审、工单、模型自愈和排查用。

## Requirements

### Requirement: 解释报告汇齐四块内容

解释报告 SHALL 含四块：结论与原因（逐个问题项的位置、编号、建议）、语义（归属不了的列引用与有歧义的列）、画像（复杂度评分、档位与主要指标）、血缘（文字版或图）。

#### Scenario: 被拦截的语句

- **GIVEN** 输入 `SELECT pg_sleep(10)`
- **WHEN** 生成解释
- **THEN** 结论写明被拦截，原因列出禁止函数 pg_sleep 及其位置与建议

#### Scenario: 带语义问题的语句

- **GIVEN** 目录里 schema `public` 标为完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 生成解释
- **THEN** 语义一节列出表 odrs 不在目录里，带编号 SEM.001 与位置

#### Scenario: 带血缘的查询

- **GIVEN** 输入 `WITH t AS (SELECT id, amount * 2 AS d FROM orders) SELECT d FROM t`
- **WHEN** 生成解释
- **THEN** 血缘一节说明输出列 d 来自 orders.amount，经过了变换

### Requirement: 四种输出

解释报告 SHALL 能输出四种形态：文字（给终端，支持颜色）、JSON（规范形态，带契约版本号，其余三种都由它生成）、Markdown（贴进工单与评审）、Mermaid（单图）。

#### Scenario: 四种形态同源

- **GIVEN** 同一输入、策略与目录
- **WHEN** 分别输出四种形态
- **THEN** 文字、Markdown、Mermaid 都由同一份 JSON 生成；同一形态重复输出逐字节相同

#### Scenario: 输出参数非法被拒

- **GIVEN** 输出形态指定为一个不认识的名字
- **WHEN** 生成解释
- **THEN** 返回输入错误，不产出任何文本

### Requirement: 每句话都对应一个编号

文字与 Markdown 形态里的每一条说明 SHALL 对应一个可核对的标识：问题码、规则编号、指标名或血缘里的列。说明 SHALL 引用 JSON 形态里的同一标识。

#### Scenario: 说明与编号一一对应

- **GIVEN** 任意一条产生问题项的输入
- **WHEN** 生成文字与 JSON 两种形态
- **THEN** 文字里出现的每个问题编号都在 JSON 里存在，JSON 里的每个问题项都在文字里有对应的一条说明

### Requirement: 通过也要说得出理由

结论为通过时，解释 SHALL 写明依据：本次启用了哪些检查、哪些检查因为没有目录而没有执行。

#### Scenario: 通过的解释

- **GIVEN** 不提供目录，输入 `SELECT 1`
- **WHEN** 生成解释
- **THEN** 结论写明通过且没有问题项，并列出因缺目录而未执行的检查

### Requirement: 文字版可双语，结构版不含自然语言

文字、Markdown 与 Mermaid 形态 SHALL 支持中英两种语言，由文案目录提供（009）；JSON 形态 SHALL 只含编号、参数与结构化数据，SHALL NOT 含自然语言句子。JSON 里的问题项是瘦身形态（编号、级别、参数、位置、建议的标识），SHALL 与判定报告、审核结果里的问题项按编号和位置一一对应；英文的说明与建议句子只在文字形态里由文案目录渲染。

#### Scenario: 切换语言

- **GIVEN** 同一输入，分别以中文与英文生成文字形态
- **THEN** 两条说明的编号相同、语言不同

#### Scenario: JSON 不含自然语言

- **WHEN** 检查任意输入的 JSON 形态
- **THEN** 问题项只有编号、参数、位置与建议的标识，没有成句的文案

### Requirement: 不出现含糊措辞

解释文字 SHALL NOT 出现「可能」「大概」「也许」这类含糊词；说不清的地方 SHALL 直接写「未解析」并给出原因。

#### Scenario: 未解析直说

- **GIVEN** 目录里 `orders` 与 `customers` 都有列 `id`，输入 `SELECT id FROM orders, customers`
- **WHEN** 生成中文文字形态
- **THEN** 文字里写明列 id 有歧义，全文不含「可能」「大概」「也许」

### Requirement: 解释不改变判定

生成解释 SHALL NOT 改变判定报告的任何字段，SHALL NOT 访问文件、网络、环境变量或进程。

#### Scenario: 解释前后判定一致

- **GIVEN** 任意输入
- **WHEN** 先判定、再生成解释、再判定
- **THEN** 前后两份判定报告逐字节相同
