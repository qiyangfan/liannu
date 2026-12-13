# formatter-cli Specification

## Purpose

`liannu format`：给终端、提交前钩子、编辑器与 CI 用的格式化入口。三条铁律：不加 `--write` 不改任何文件；解析失败时原样吐回输入，不让管道里的数据丢掉；`--check` 的退出码能直接用在 CI 里。

## Requirements

### Requirement: 从标准输入读、往标准输出写

`liannu format` 不带文件参数时 SHALL 从标准输入读取，把格式化结果写到标准输出，退出码为 0。

#### Scenario: 管道用法

- **GIVEN** 方言为 `postgres`，标准输入为 `select a,b from t`
- **WHEN** 执行 `liannu format --dialect postgres`
- **THEN** 标准输出为 `SELECT a, b` 换行 `FROM t`，退出码为 0

### Requirement: 退出码

`liannu format` 的退出码 SHALL 为：0 表示格式化完成（或 `--check` 下无需改动）；1 表示 `--check` 下有文件需要改动；2 表示用法或输入错误（方言未登记、选项非法、文件读取失败）或输入解析失败。

#### Scenario: 检查模式无需改动

- **GIVEN** 一个内容已是格式化结果的文件
- **WHEN** 执行 `liannu format --check`
- **THEN** 退出码为 0

#### Scenario: 检查模式需要改动

- **GIVEN** 一个内容为 `select a,b from t` 的文件
- **WHEN** 执行 `liannu format --check`
- **THEN** 退出码为 1，标准输出含该文件名与改动差异

#### Scenario: 选项非法

- **GIVEN** 选项 `line_width` 为 10
- **WHEN** 执行 `liannu format`
- **THEN** 退出码为 2，标准错误为英文说明

### Requirement: 解析失败时原样吐回

输入解析失败时，`liannu format` SHALL 把输入逐字节原样写到标准输出，在标准错误给出解析错误，退出码为 2，SHALL NOT 输出半格式化的文本。

#### Scenario: 解析失败不丢数据

- **GIVEN** 标准输入为 `SELECT FROM WHERE`
- **WHEN** 执行 `liannu format --dialect postgres`
- **THEN** 标准输出与输入逐字节相同，退出码为 2，标准错误含解析错误

#### Scenario: 个别语句原样返回不影响退出码

- **GIVEN** 输入含两条语句，其中一条被登记为不保真
- **WHEN** 执行 `liannu format`
- **THEN** 退出码为 0，输出里该语句原样、另一条已格式化，标准错误有一行说明

### Requirement: 不加 --write 不改文件

带文件参数且不带 `--write` 时，`liannu format` SHALL 只把结果写到标准输出，SHALL NOT 修改任何文件。带 `--write` 时只改写内容发生变化的文件，原样返回的语句 SHALL 保持原样。

#### Scenario: 不改文件

- **GIVEN** 一个内容为 `select a from t` 的文件
- **WHEN** 执行 `liannu format f.sql`
- **THEN** 格式化结果出现在标准输出，文件内容不变

#### Scenario: 写回时只动有变化的文件

- **GIVEN** 两个文件，一个已是格式化结果、一个不是
- **WHEN** 执行 `liannu format --write a.sql b.sql`
- **THEN** 只有内容变化的那个文件被改写，另一个文件的修改时间不变

### Requirement: 范围格式化

给定 `--range-start` 与 `--range-end`（字节偏移）时，SHALL 只格式化与该范围有重叠的语句（整条语句格式化，含归它所有的语句间空白），范围之外的文本 SHALL 逐字节不变。

#### Scenario: 只格式化范围内的一条

- **GIVEN** 输入 `select a from t; select b from u;`，范围为第二条语句上任意一段
- **WHEN** 执行 `liannu format --range-start N --range-end M`
- **THEN** 第一条语句逐字节不变，第二条语句已格式化

#### Scenario: 范围非法

- **GIVEN** `--range-start` 大于 `--range-end`，或偏移落在多字节字符中间
- **WHEN** 执行 `liannu format`
- **THEN** 退出码为 2，不产出文本

### Requirement: 占位符声明

`--placeholder` SHALL 声明占位符写法；同一输入里声明的占位符 SHALL 原样保留（见 `formatter` 规格）。

#### Scenario: 冒号占位符

- **GIVEN** 方言为 `postgres`，`--placeholder :name`，标准输入为 `select * from users where id = :id`
- **WHEN** 执行 `liannu format`
- **THEN** 标准输出含 `:id`，退出码为 0

### Requirement: 逐语句结果的结构化输出

`--json` SHALL 输出每条语句的结果：序号、状态（已格式化或原样返回）、原文本里的起止偏移；已格式化的带替换文本，原样返回的带原因。输出 SHALL 逐字节稳定，SHALL NOT 含耗时、路径等随调用变化的字段。

#### Scenario: 结构化输出

- **GIVEN** 一条能格式化的语句与一条原样返回的语句
- **WHEN** 执行 `liannu format --json`
- **THEN** 输出为合法 JSON，两条记录的状态分别为已格式化与原样返回，重复执行输出逐字节相同
