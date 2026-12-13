# Spec Delta

## Purpose

语料从「两种认证档齐备、其余冒烟集」扩到十四种方言全部齐备；合法性标注在有官方裁判的方言上换成裁定结果。

## MODIFIED Requirements

### Requirement: 按方言组织的语料

一致性语料 SHALL 按方言组织。14 种已登记方言 SHALL 全部齐备四类用例：原子语法（一条语句只含一个语法点）、对抗、深度、真实查询。有官方裁判的九种方言（PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery），合法性标注 SHALL 全部来自官方裁定；其余五种（Oracle、Snowflake、Redshift、Databricks、Teradata）按官方文档人工标注并标明来源。

#### Scenario: 十四种方言语料齐备

- **WHEN** 执行语料完整性校验
- **THEN** 每种方言的四类用例均不为空，否则校验失败

#### Scenario: 有裁判的方言不再有人工标注

- **WHEN** 统计 PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse 五份语料里的合法性标注来源
- **THEN** 全部是官方裁定，没有人工标注

#### Scenario: 认证档语料齐备

- **GIVEN** postgres 与 mysql 两种 001 认证档方言
- **WHEN** 统计语料四类
- **THEN** 原子语法、对抗、深度与真实查询都有存量（001 冻结语料）

#### Scenario: 实验档冒烟集只增不删

- **GIVEN** 001 冻结的实验方言冒烟集
- **WHEN** 校验删除
- **THEN** 删除一条用例时校验失败

#### Scenario: 语料只增不删

- **GIVEN** 一次改动删除了任一方言的一条语料，或未附理由地改了期望结果
- **WHEN** 执行语料完整性校验
- **THEN** 校验失败

### Requirement: 已知拒绝写法的登记

14 种方言的已知解析缺口 SHALL 逐条登记为「已知拒绝写法」用例并冻结；某条已登记的写法不再被拒绝时，门禁 SHALL 失败，直到有人更新登记。

#### Scenario: 已知拒绝写法被解析后门禁失败

- **GIVEN** `postgres` 的 `TABLE t` 登记为已知拒绝写法
- **WHEN** 升级解析器后该用例的 verdict 变为 PASS
- **THEN** 回放门禁失败，更新登记后方可通过

#### Scenario: 两个认证档方言都有登记

- **GIVEN** 认证档为 `postgres` 与 `mysql`
- **WHEN** 校验「已知拒绝写法」标签
- **THEN** `postgres` 不少于 16 条、`mysql` 不少于 15 条，任一不足即校验失败

#### Scenario: 登记条数与立项实测一致

- **WHEN** 按「已知拒绝写法」标签统计
- **THEN** `postgres` 不少于 16 条、`mysql` 不少于 17 条、14 种合计不少于 44 条，任一不足即校验失败
