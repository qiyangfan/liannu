# formatter-options Specification

## Purpose

格式化器的选项集合定义：八个选项（keyword_case、indent、indent_style、line_width、comma_position、layout、lines_between_statements、newline）的合法取值、固定默认值与校验规则。未知选项与越界取值一律被拒（与策略文件同一口径）。选项只影响排版输出，不影响任何判定结果；不提供标识符大小写选项——改标识符大小写会改变大小写敏感方言下的引用目标（ADR-0033）。

## Requirements

### Requirement: 选项集合与默认值

格式化选项 SHALL 恰为下表八项，默认值在同一主版本内 SHALL NOT 改变。

| 选项 | 取值 | 默认 |
| --- | --- | --- |
| `keyword_case` | `upper`、`lower`、`preserve` | `upper` |
| `indent` | 1 到 8 | 2 |
| `indent_style` | `space`、`tab` | `space` |
| `line_width` | 20 到 1000 | 80 |
| `comma_position` | `trailing`、`leading` | `trailing` |
| `layout` | `adaptive`、`expanded` | `adaptive` |
| `lines_between_statements` | 0 到 5 | 1 |
| `newline` | `lf`、`crlf`、`auto` | `lf` |

#### Scenario: 不传选项即默认值

- **GIVEN** 不提供任何选项
- **WHEN** 格式化 `select a,b from t`
- **THEN** 输出为 `SELECT a, b` 换行 `FROM t`，缩进为空格，换行符为 LF

### Requirement: 未知选项与越界取值被拒

选项里出现不在清单内的名字、或取值超出清单范围时，格式化 SHALL 返回输入错误并指明是哪个选项，SHALL NOT 产出任何文本。

#### Scenario: 未知选项被拒

- **GIVEN** 选项里含 `align_columns: true`
- **WHEN** 格式化
- **THEN** 返回输入错误并指明选项名 align_columns，不产出文本

#### Scenario: 越界被拒

- **GIVEN** `indent` 为 0，或 `line_width` 为 10
- **WHEN** 格式化
- **THEN** 返回输入错误并指明选项名与允许范围

### Requirement: 关键字大小写

`keyword_case` SHALL 只作用于关键字位置的词；`preserve` SHALL 保持输入里的大小写。

#### Scenario: 小写关键字

- **GIVEN** `keyword_case` 为 `lower`，输入 `SELECT a FROM t`
- **WHEN** 格式化
- **THEN** 输出为 `select a` 换行 `from t`

#### Scenario: 保持原样

- **GIVEN** `keyword_case` 为 `preserve`，输入 `Select a From t`
- **WHEN** 格式化
- **THEN** 输出为 `Select a` 换行 `From t`

### Requirement: 逗号位置

`comma_position` 为 `leading` 时，断开的列表里逗号 SHALL 移到下一行的行首；为 `trailing` 时留在上一行的行尾。没断开的列表不受影响。该要求适用于 SELECT 投影列表与 WITH CTE 列表。

#### Scenario: 行首逗号

- **GIVEN** 行宽 28，`comma_position` 为 `leading`，输入 `SELECT id, customer_id, amount FROM t`
- **WHEN** 格式化
- **THEN** 输出为 `SELECT`、缩进 2 格的 `id`、缩进 2 格的 `, customer_id`、缩进 2 格的 `, amount`、`FROM t` 共五行

#### Scenario: 行尾逗号

- **GIVEN** 同上输入与行宽，`comma_position` 为 `trailing`
- **WHEN** 格式化
- **THEN** 输出为 `SELECT`、`id,`、`customer_id,`、`amount`、`FROM t` 共五行，中间三行缩进 2 格

#### Scenario: WITH 列表断开时行首逗号

- **GIVEN** 方言为 `postgres`、行宽 30、`comma_position` 为 `leading`，输入 `WITH a AS (SELECT 1), b AS (SELECT 2) SELECT 1`
- **WHEN** 格式化
- **THEN** WITH 列表在 CTE 项之间断开，第二个 CTE 所在行的首个非空白字符为逗号，两个短 CTE 体仍保持紧凑

#### Scenario: WITH 列表断开时行尾逗号

- **GIVEN** 同上输入与行宽，`comma_position` 为 `trailing`
- **WHEN** 格式化
- **THEN** 第一个 CTE 所在行以逗号结尾，第二个 CTE 从下一行开始，两个 CTE 的输入顺序不变

### Requirement: 换行符

`newline` 为 `lf` 或 `crlf` 时，格式化器生成的语句文本与语句间分隔符 SHALL 统一使用所选换行符；为 `auto` 时，SHALL 使用输入中最先出现的 LF 或 CRLF 类型，输入没有换行符时用 LF。原样返回语句内部 SHALL 保留输入字节，不受换行选项改写。

#### Scenario: 显式 LF 只约束生成内容

- **GIVEN** `newline` 为 `lf`，输入含可格式化语句与原样返回语句，且原样返回语句内部使用 CRLF
- **WHEN** 格式化
- **THEN** 格式化语句与语句间分隔符使用 LF，原样返回语句内部的 CRLF 字节保持不变

#### Scenario: 显式 CRLF 用于生成内容

- **GIVEN** `newline` 为 `crlf`，输入含可格式化语句
- **WHEN** 格式化
- **THEN** 格式化语句与语句间分隔符中的换行均为 CRLF

#### Scenario: Auto 跟随输入的首个 CRLF

- **GIVEN** `newline` 为 `auto`，输入中最先出现的换行符是 CRLF，后续还出现 LF
- **WHEN** 格式化
- **THEN** 格式化语句与语句间分隔符全部使用 CRLF

#### Scenario: Auto 跟随输入的首个 LF

- **GIVEN** `newline` 为 `auto`，输入中最先出现的换行符是 LF，后续还出现 CRLF
- **WHEN** 格式化
- **THEN** 格式化语句与语句间分隔符全部使用 LF

#### Scenario: Auto 输入没有换行符时使用 LF

- **GIVEN** `newline` 为 `auto`，输入不含 LF 或 CRLF
- **WHEN** 格式化
- **THEN** 格式化语句与语句间分隔符使用 LF

#### Scenario: Auto 不改写原样返回语句

- **GIVEN** `newline` 为 `auto`，输入首个换行符是 LF，且一条原样返回语句内部含 CRLF
- **WHEN** 格式化
- **THEN** 生成内容使用 LF，原样返回语句内部仍与输入逐字节相同

### Requirement: 语句之间的空行

相邻两条语句之间 SHALL 恰有 `lines_between_statements` 个空行。

#### Scenario: 默认一个空行

- **GIVEN** 输入 `SELECT 1; SELECT 2;`
- **WHEN** 格式化
- **THEN** 两条语句之间恰有一个空行

### Requirement: 选项不进判定报告

格式化选项 SHALL NOT 出现在判定报告里，也 SHALL NOT 改变判定报告的任何字段。

#### Scenario: 换选项报告不变

- **GIVEN** 同一输入，一次用默认选项格式化、一次把行宽改为 40 并格式化
- **WHEN** 比较前后两次判定报告
- **THEN** 两份报告逐字节相同
