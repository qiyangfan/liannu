# benchmarks Specification

## Purpose

基准对比：对 sqlglot、sqruff、sqlformat、pg_query，六组负载，方法与原始结果全部公开，不许挑负载。目标是判定比 sqlglot 快十倍以上，以及最坏情况下的耗时线性增长。

## Requirements

### Requirement: 六组负载与四个对照对象

基准 SHALL 包含六组负载（真实查询集、模型风格的短语句、最坏情况的深嵌套、格式化、内容扫描、全量规则审核），对照对象 SHALL 至少含 sqlglot、sqruff-lib、sqlformat、pg_query。

#### Scenario: 负载与对照齐全

- **WHEN** 运行全部基准
- **THEN** 六组负载都有结果，四个对照对象至少各在一组负载里有可比的数字

### Requirement: 对照对象做同一段工作

四个对照对象各比哪一段 SHALL 固定下来并写进基准脚本：sqlglot 30.40.0 比「解析成语法树，再把整棵树走一遍」，对应连弩 check 里解析加判定这两步；sqruff-lib 0.44.0 与 sqlformat 0.5.1 比「一条语句格式化一遍」；pg_query 18.1.0 比「一条 PostgreSQL 语句解析一遍」。计时的起止点、预热与重复次数 SHALL 对两边一视同仁。

#### Scenario: 对照口径写进脚本

- **WHEN** 查看基准脚本里每个对照对象的调用
- **THEN** 每个对照对象只有上述那一段工作在计时区间内，读文件与构造数据都在区间外

### Requirement: 性能目标

同一台机器上，判定（含解析）的耗时 SHALL 不超过 sqlglot 解析加判定的十分之一；深嵌套输入的耗时 SHALL 随输入规模线性增长。

#### Scenario: 比 sqlglot 快十倍

- **WHEN** 在真实查询集上比较连弩的判定与 sqlglot 30.40.0 的解析加判定
- **THEN** 连弩的耗时中位数不超过 sqlglot 的十分之一

#### Scenario: 没有指数路径

- **GIVEN** 嵌套深度分别为 16、32、64、128 的四条输入
- **WHEN** 分别计时
- **THEN** 耗时与输入规模成正比，深度 128 的耗时不高于深度 16 的 12 倍（输入规模按 8 倍增长）

### Requirement: 方法与原始结果公开

基准脚本、对照对象的版本、原始结果与机器配置 SHALL 入库；连弩不占优的负载 SHALL 照实公布。

#### Scenario: 可复现

- **WHEN** 在另一台机器上按文档重跑
- **THEN** 得到结构相同的报告，连弩不占优的负载也在报告里

### Requirement: 性能回退门禁

每次合并 SHALL 对比入库的基线；退化超过 20% 且超出测量噪声时任务 SHALL 失败。

#### Scenario: 回退被拦下

- **GIVEN** 一次改动让判定慢了一倍
- **WHEN** 运行合并前的基准
- **THEN** 任务失败并指出退化的负载与倍数
