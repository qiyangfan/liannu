# lint-cli Specification

## Purpose

`liannu lint`、`liannu analyze`、`liannu rules`：给人、给提交前钩子、给 CI 用的审核入口。审核的退出码只看审核结果，分析的退出码只看安全结论。

## Requirements

### Requirement: liannu lint 读文件或标准输入

`liannu lint` 不带文件参数时 SHALL 从标准输入读取；带文件参数时逐个读取并审核。

#### Scenario: 管道用法

- **GIVEN** 方言为 `postgres`，标准输入为 `SELECT * FROM t`
- **WHEN** 执行 `liannu lint --dialect postgres`
- **THEN** 退出码为 1，输出含 PERF.001 与 PERF.003

### Requirement: lint 的退出码

`liannu lint` 的退出码 SHALL 为：0 没有达到失败线的问题项；1 有；2 用法错误（方言未登记、选项非法、文件读取失败、基线非法）。

#### Scenario: 没有问题项

- **GIVEN** 标准输入为 `SELECT id FROM orders WHERE id = 1 ORDER BY id LIMIT 10;`
- **WHEN** 执行 `liannu lint --dialect postgres`
- **THEN** 退出码为 0

#### Scenario: 解析失败判失败

- **GIVEN** 标准输入为 `SELECT FROM WHERE`
- **WHEN** 执行 `liannu lint --dialect postgres`
- **THEN** 退出码为 1，输出含 PARSE_ERROR

### Requirement: 失败线可配

`--fail-on` SHALL 取 error、warning、hint 之一，默认 warning；只有级别不低于失败线的问题项才让退出码为 1。

#### Scenario: 只在严重级失败

- **GIVEN** 标准输入为 `SELECT * FROM t`
- **WHEN** 执行 `liannu lint --dialect postgres --fail-on error`
- **THEN** 退出码为 0，输出仍列出全部警告与提示

### Requirement: 方言的两种给法

方言 SHALL 能以 `--dialect` 给出，或以文件首行的注释 `-- liannu:dialect=<方言>` 声明；两处都有且不一致时 SHALL 返回用法错误。

#### Scenario: 文件首行声明方言

- **GIVEN** 文件首行为 `-- liannu:dialect=mysql`，第二行为用反引号引用表名的查询
- **WHEN** 不带 `--dialect` 执行 `liannu lint`
- **THEN** 按 MySQL 方言审核，退出码不是 2

#### Scenario: 两处不一致

- **GIVEN** 文件首行声明 `postgres`，命令行给 `--dialect mysql`
- **WHEN** 执行 `liannu lint`
- **THEN** 退出码为 2

#### Scenario: 两处都没给

- **GIVEN** 文件首行没有声明，命令行也没有 `--dialect`
- **WHEN** 执行 `liannu lint`
- **THEN** 退出码为 2，标准错误为英文说明

### Requirement: 迁移文件范围

`--profile migration` SHALL 启用迁移安全包；不带时该包不参与。

#### Scenario: 迁移文件

- **GIVEN** 文件内容为 `DROP TABLE orders;`
- **WHEN** 分别带与不带 `--profile migration` 执行 `liannu lint --dialect postgres`
- **THEN** 带时输出含 MIG.001，不带时不含任何 MIG 编号的问题项

### Requirement: MySQL 客户端指令被跳过

`DELIMITER` 行 SHALL 被识别为 MySQL 客户端的分隔符声明，按它切分后续语句，本身 SHALL NOT 当作一条语句审核；方言不是 `mysql` 而出现 `DELIMITER` 行时 SHALL 给出提示。

#### Scenario: 带自定义分隔符的文件

- **GIVEN** 方言为 `mysql`，文件内容依次为 `DELIMITER ;;`、`CREATE PROCEDURE p() BEGIN SELECT 1; END;;`、`DELIMITER ;`
- **WHEN** 执行 `liannu lint`
- **THEN** 两行 `DELIMITER` 不产生问题项，存储过程被识别为一条语句

### Requirement: 存储过程体不审核并明说

`mysql` 方言下，存储过程、函数、触发器的过程体内部 SHALL 不参与规则审核；引擎 SHALL 给出一条提示，写明「过程体未审核」，SHALL NOT 静默跳过。其他方言不适用 MySQL 过程体预处理。

#### Scenario: 过程体提示

- **GIVEN** 同上一条场景的文件
- **WHEN** 执行 `liannu lint`
- **THEN** 输出含一条「过程体未审核」的提示，位置指向该存储过程

### Requirement: liannu analyze

`liannu analyze` SHALL 输出统一分析结果的 JSON；退出码 SHALL 为 0（verdict=PASS）或 1（verdict 不是 PASS）或 2（用法错误），审核问题项 SHALL NOT 影响退出码。

#### Scenario: 审核问题不影响分析的退出码

- **GIVEN** 标准输入为 `SELECT * FROM t`
- **WHEN** 执行 `liannu analyze --dialect postgres`
- **THEN** 退出码为 0，输出的 advisories 非空

#### Scenario: 被拦截

- **GIVEN** 标准输入为 `SELECT pg_sleep(1)`
- **WHEN** 执行 `liannu analyze --dialect postgres`
- **THEN** 退出码为 1，输出的 report.verdict 为 BLOCKED

### Requirement: liannu rules

`liannu rules` SHALL 列出内置规则；`--dialect` SHALL 只列该方言下生效的规则；`--pack` SHALL 只列某个规则包；`--json` SHALL 输出结构化清单。

#### Scenario: 列出全部规则

- **WHEN** 执行 `liannu rules`
- **THEN** 退出码为 0，列出 216 条，每条含编号、级别与说明

#### Scenario: 按方言过滤

- **WHEN** 分别执行 `liannu rules --dialect postgres` 与 `liannu rules --dialect sqlite`
- **THEN** 前者含 DDL.020，后者不含

### Requirement: 多个文件的结果有序且互不中断

多个文件的结果 SHALL 按路径排序；某个文件读取失败时 SHALL 报告它、继续处理其余文件，最终退出码为 2。

#### Scenario: 一个文件读不到

- **GIVEN** 两个文件，其中一个不存在
- **WHEN** 执行 `liannu lint a.sql missing.sql`
- **THEN** 另一个文件照常审核并输出，标准错误指明读不到的文件，退出码为 2

### Requirement: lint 不修改文件

`liannu lint` 不带 `--fix` 时 SHALL NOT 修改任何文件。

#### Scenario: 只读

- **GIVEN** 一个内容有问题的文件
- **WHEN** 执行 `liannu lint`
- **THEN** 文件内容与修改时间都不变
