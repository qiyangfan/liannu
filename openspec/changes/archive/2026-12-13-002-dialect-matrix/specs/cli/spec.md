# Spec Delta

## Purpose

命令行随方言事实的补齐而变化：实验档开关与「未经认证」提示取消；方言清单子命令改列证据等级与支持清单。

## REMOVED Requirements

### Requirement: 实验档方言须显式开启

**Reason**: 开关取消（见 engine 能力的同名移除）。

**Migration**: 开启选项继续被接受但不再有作用；标准错误里「该方言未经认证」的提示随之删除。

## MODIFIED Requirements

### Requirement: 退出码

命令行退出码 SHALL 为：0 表示放行（或带行级过滤放行成功）；1 表示拦截、判定错误或带行级过滤放行被拒；2 表示用法或输入错误（方言未登记、策略文件非法、文件读取失败、过滤条件写法非法）。

#### Scenario: 三态对应退出码

- **GIVEN** 方言为 `postgres`，输入分别为 `SELECT 1`、`DELETE FROM t`、`SELECT FROM WHERE`
- **WHEN** 分别执行 `liannu check`
- **THEN** 退出码分别为 0、1、1，且三者的 verdict 分别为 PASS、BLOCKED、ERROR

#### Scenario: 未登记方言退出码为 2

- **GIVEN** 方言参数为 `db2`
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误含英文说明

#### Scenario: 任一方言不加开关即可判定

- **GIVEN** 方言参数为 `oracle`，未加任何开启选项，输入为 `DELETE FROM t`
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 1，输出 verdict=BLOCKED 与 dialect_evidence=B

### Requirement: 方言清单子命令

`liannu dialects` SHALL 列出全部已登记方言与证据等级，退出码为 0；执行过程 SHALL NOT 读取任何文件（支持清单在构建时由语料生成并编入二进制）。

#### Scenario: 列出方言与证据等级

- **WHEN** 执行 `liannu dialects`
- **THEN** 退出码为 0，输出恰含 `postgres`、`mysql`、`sqlite`、`duckdb`、`clickhouse`（证据等级 A）与 `oracle`、`mssql`、`snowflake`、`bigquery`、`redshift`、`hive`、`spark`、`databricks`、`teradata`（证据等级 B）

#### Scenario: 列出方言与档位

- **WHEN** 执行 `liannu dialects`
- **THEN** 退出码为 0，输出含 `postgres`、`mysql`（认证、默认可用）与另外十二种方言（实验、须显式开启）：`oracle`、`mssql`、`sqlite`、`clickhouse`、`duckdb`、`snowflake`、`bigquery`、`redshift`、`hive`、`spark`、`databricks`、`teradata`

#### Scenario: 支持清单随清单导出

- **WHEN** 执行 `liannu dialects --json`
- **THEN** 每种方言的四类语料计数与逐条失败清单与语料一致，重复导出逐字节相同
