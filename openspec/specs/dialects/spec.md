# dialects Specification

## Purpose

方言分档：哪些方言的判定受契约保护、哪些只是接通；报告如何标识方言与档位；以及「同一套规则适用于所有方言、规则不随方言分叉」如何被检查。两档是本变更交付时的诚实标注，`002-dialect-matrix` 用证据等级取代它。

## Requirements

### Requirement: 方言分认证与实验两档

引擎 SHALL 登记十四种方言，每个方言归属认证档或实验档之一。认证档为 `postgres` 与 `mysql`；实验档为 `oracle`、`mssql`、`sqlite`、`clickhouse`、`duckdb`、`snowflake`、`bigquery`、`redshift`、`hive`、`spark`、`databricks` 与 `teradata`。清单 SHALL 可供调用方导出。

#### Scenario: 方言清单与档位

- **WHEN** 导出已登记方言清单
- **THEN** 清单含上述十四个方言，`postgres` 与 `mysql` 的档位为认证，其余十二个为实验

### Requirement: 报告标明方言与档位

每份报告 SHALL 含 dialect 与 dialect_tier 两个字段；dialect 取值为已登记的方言名，dialect_tier 取值为 `certified` 或 `experimental`。

#### Scenario: 认证档报告

- **GIVEN** 方言为 `postgres`
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect 为 `postgres`，dialect_tier 为 `certified`

#### Scenario: 实验档报告

- **GIVEN** 方言为 `oracle` 且已声明允许实验档
- **WHEN** 判定任意输入
- **THEN** 报告的 dialect 为 `oracle`，dialect_tier 为 `experimental`

### Requirement: 判定规则不随方言分叉

策略关闭方言默认清单时，对只含标准写法的同一组输入与同一策略，各已启用方言的判定结果除 dialect 与 dialect_tier 两个字段外 SHALL 逐字节相同。

#### Scenario: 方言无关查询在各方言上一致

- **GIVEN** 一组只用标准写法的查询（含一条放行、一条写语句、一条命中禁止函数、一条跨 schema、一条带行锁子句），同一策略（关闭方言默认），方言分别为 `postgres`、`mysql` 与全部已开启的实验档方言
- **WHEN** 逐个方言回放该组查询
- **THEN** 各方言的输出除 dialect 与 dialect_tier 外逐字节相同

### Requirement: 实验档行为不属契约承诺

实验档方言的判定结果与默认清单 SHALL 在文档中标明「不承诺」；同一主版本内调整实验档方言的行为 SHALL NOT 视为破坏性变更。

#### Scenario: 文档标明不承诺

- **GIVEN** 引擎的对外文档
- **WHEN** 查阅实验档方言章节
- **THEN** 明确写明实验档的判定结果与默认清单不受契约版本保护
