# conformance Specification

## Purpose

一致性语料：把「引擎应该怎么判」写成可执行的规格——一份语料，按方言组织，所有入口回放，结果必须逐字节一致；解析器升级、规则改动、新增方言引起的任何行为变化都在门禁处暴露。

## Requirements

### Requirement: 单一语料覆盖全部问题码

仓库 SHALL 维护一份一致性语料，每条用例含输入、方言、策略与期望的判定结果。每个问题码 SHALL 至少有一条命中用例；每个拦截码另 SHALL 至少有一条放行用例。

#### Scenario: 码表全覆盖

- **GIVEN** 固定码表与一致性语料
- **WHEN** 统计各问题码的命中用例与放行用例
- **THEN** 每个问题码都有命中用例，每个拦截码都有放行用例，否则校验失败

### Requirement: 全入口回放一致

每个入口 SHALL 回放同一份语料与同一份一致性向量，并把输出与期望结果逐字节比对；任一入口不一致即视为门禁失败。

#### Scenario: 三入口回放一致

- **GIVEN** 001 的三入口（Rust 库、命令行、Python 包）
- **WHEN** 回放同一份语料
- **THEN** 输出逐字节相同

#### Scenario: 全部入口回放一致

- **GIVEN** 一致性语料全部用例与一致性向量集
- **WHEN** 分别经 Rust 库、命令行、Python 包、Node 包、WASM 包、JVM 绑定、Go 绑定、MCP 服务与 HTTP 边车回放
- **THEN** 各入口的输出均与期望结果逐字节相同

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

### Requirement: 对抗语料只增不删

对抗语料（试图绕过判定的输入）SHALL 只增不删；修改任何用例的期望结果 SHALL 附带理由。认证档方言的对抗语料 SHALL 覆盖该方言特有的绕过手法。

#### Scenario: 删除对抗用例被拒

- **GIVEN** 一次改动删除了对抗语料中的用例
- **WHEN** 执行语料完整性校验
- **THEN** 校验失败

#### Scenario: MySQL 可执行注释的对抗用例在册

- **GIVEN** `mysql` 方言的对抗语料
- **WHEN** 校验标签
- **THEN** 含把保留表、禁止函数与第二条语句藏进可执行注释的用例

#### Scenario: 第 1 代漏网形态的对抗用例在册

- **GIVEN** `postgres` 方言的对抗语料
- **WHEN** 校验标签
- **THEN** 含藏在 WITH 子句、派生表、EXISTS 与 IN 子查询里的合并语句与增删改语句，以及任意深度的行锁子句；对应用例的期望 verdict 均为 BLOCKED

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

### Requirement: 真实查询解析成功率看护

语料中的真实查询子集 SHALL 单独统计解析门通过的比例并设下限；比例低于下限即门禁失败。`postgres` 的首轮下限 SHALL 为 100%。

#### Scenario: 解析成功率达标

- **GIVEN** 真实查询子集与成功率下限
- **WHEN** 回放并统计解析门通过的比例
- **THEN** 比例不低于下限，否则门禁失败

### Requirement: 差分守卫

认证档方言 SHALL 各配一个测试期的差分裁判：对语料中标注为该方言合法的用例，断言裁判给出的语句类别与引擎的语句类别一致。

#### Scenario: 差分无不一致

- **GIVEN** 标注为 `postgres` 合法的用例与 PostgreSQL 官方解析器
- **WHEN** 逐条比对语句类别
- **THEN** 无不一致；发现的不一致逐条登记并裁定后回归

### Requirement: 写操作不得被当成读

对语料全部用例，差分裁判认为含写操作（数据修改 CTE，或任意位置嵌套的插入、更新、删除、合并语句）的输入，引擎的 verdict SHALL NOT 为 PASS。

#### Scenario: 裁判认为含写操作的输入引擎不放行

- **GIVEN** 全部用例与差分裁判
- **WHEN** 取出裁判认为含写操作的用例
- **THEN** 这些用例的引擎 verdict 均不是 PASS，否则门禁失败
