# Spec Delta

## Purpose

14 种方言全部到位：都能直接用、对外标明证据等级、支持到什么程度可以由命令重新生成。

## ADDED Requirements

### Requirement: 十四种方言全部默认可用

引擎 SHALL 接受 14 种已登记方言中的任意一种，SHALL NOT 要求额外开启：PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、Oracle、SQL Server、Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata。

#### Scenario: 方言清单含十四种

- **WHEN** 导出已登记方言清单
- **THEN** 清单恰含上述 14 种方言，每种标明证据等级

#### Scenario: 任一方言不加开关即可构造

- **GIVEN** 方言分别为 `oracle`、`snowflake`、`teradata`
- **WHEN** 构造引擎并判定 `SELECT 1`
- **THEN** 三次构造均成功，判定均 verdict=PASS

#### Scenario: 未登记方言仍然拒绝

- **GIVEN** 方言参数为 `db2`
- **WHEN** 构造引擎
- **THEN** 返回输入错误，不回退到其他方言

### Requirement: 报告标注证据等级

每份报告 SHALL 含 dialect_evidence 字段，取值为 `A`（有官方裁判做差分）或 `B`（对照解析器与官方文档）。证据等级 SHALL 与方言登记表一致，SHALL NOT 由调用方指定。

#### Scenario: 有官方裁判的方言标 A

- **GIVEN** 方言分别为 `postgres`、`mysql`、`sqlite`、`duckdb`、`clickhouse`、`mssql`、`hive`、`spark`、`bigquery`
- **WHEN** 判定 `SELECT 1`
- **THEN** 九份报告的 dialect_evidence 均为 `A`

#### Scenario: 没有官方裁判的方言标 B

- **GIVEN** 方言为 `oracle`
- **WHEN** 判定 `SELECT 1`
- **THEN** 报告的 dialect_evidence 为 `B`

#### Scenario: 方言清单与报告一致

- **GIVEN** 任意已登记方言
- **WHEN** 先导出方言清单，再以该方言判定任意输入
- **THEN** 报告的 dialect_evidence 与清单里该方言的等级相同

### Requirement: 方言事实齐备

每种已登记方言 SHALL 有齐备的方言事实：词法轮廓、名字比较语义、占位符形态、默认清单、内置函数登记表、执行语法表、就绪度记录、语料。事实不齐备的方言 SHALL NOT 登记。

#### Scenario: 事实不齐备的方言登记失败

- **GIVEN** 一个缺少执行语法表的方言数据文件
- **WHEN** 构建方言登记表
- **THEN** 构建失败，并指出缺少哪一项

#### Scenario: 十四种方言事实全部齐备

- **WHEN** 执行方言事实完整性校验
- **THEN** 14 种方言的八项事实全部非空（执行语法表的某一项可以显式标为不支持），否则校验失败

### Requirement: 逐写法支持清单可导出且可复现

引擎 SHALL 能按方言导出支持清单：只读写法的总数、合法数、可解析数，应当拒绝的总数与拦截数，以及逐条解析不了或拦不住的语句。清单 SHALL 由语料生成，SHALL NOT 手工维护。

#### Scenario: 导出的计数与语料一致

- **WHEN** 执行方言支持清单导出
- **THEN** 每种方言的只读写法总数等于语料中标注为只读的用例数，应当拒绝的总数等于标注为应当拒绝的用例数

#### Scenario: 重复导出结果一致

- **GIVEN** 同一语料与同一引擎版本
- **WHEN** 连续导出两次
- **THEN** 两份清单逐字节相同

#### Scenario: 文档里的方言矩阵由清单生成

- **WHEN** 运行文档生成命令
- **THEN** 方言矩阵页的每个数字都来自支持清单导出，并注明生成命令、引擎版本与日期

## REMOVED Requirements

### Requirement: 方言分认证与实验两档

**Reason**: 两档由证据等级取代——差异真实存在的是「凭什么说它行」，用报告字段与清单导出对外标注，而不是用开关与档位。

**Migration**: 方言清单导出里的「档位」一列改为「证据等级」，取值 `A` 或 `B`；报告的 `dialect_tier` 字段对 14 种方言一律为 `certified`，按 `011-docs-release-portfolio` 的弃用政策保留两个次版本后废弃。

### Requirement: 实验档行为不属契约承诺

**Reason**: 14 种方言的默认清单都已逐条核实并带来源，全部受契约保护。

**Migration**: 对外文档删除「实验档不承诺」一节，改为按证据等级说明每种方言的合法性是怎么裁定的。

## MODIFIED Requirements

### Requirement: 报告标明方言与档位

每份报告 SHALL 含 dialect、dialect_tier 与 dialect_evidence 三个字段；dialect 取值为已登记的方言名，dialect_tier 对全部已登记方言 SHALL 为 `certified`，dialect_evidence 取值为 `A` 或 `B`。

#### Scenario: 有官方裁判的方言报告

- **GIVEN** 方言为 `postgres`
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect 为 `postgres`，dialect_tier 为 `certified`，dialect_evidence 为 `A`

#### Scenario: 认证档报告

- **GIVEN** 方言为 `postgres`
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect 为 `postgres`，dialect_tier 为 `certified`

#### Scenario: 实验档报告

- **GIVEN** 方言为 `oracle` 且已声明允许实验档
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect_tier 为 `experimental`

#### Scenario: 没有官方裁判的方言报告

- **GIVEN** 方言为 `oracle`
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect 为 `oracle`，dialect_tier 为 `certified`，dialect_evidence 为 `B`

### Requirement: 判定规则不随方言分叉

策略关闭方言默认清单时，对只含标准写法的同一组输入与同一策略，各已登记方言的判定结果除 dialect、dialect_tier 与 dialect_evidence 三个字段外 SHALL 逐字节相同。

#### Scenario: 方言无关查询在各方言上一致

- **GIVEN** 一组只用标准写法的查询（含一条放行、一条写语句、一条命中禁止函数、一条跨 schema、一条带行锁子句），同一策略（关闭方言默认），方言分别为全部 14 种已登记方言
- **WHEN** 逐个方言回放该组查询
- **THEN** 各方言的输出除 dialect、dialect_tier 与 dialect_evidence 外逐字节相同
