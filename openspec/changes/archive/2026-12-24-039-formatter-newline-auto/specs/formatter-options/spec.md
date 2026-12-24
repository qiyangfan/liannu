# Spec Delta

## MODIFIED Requirements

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
