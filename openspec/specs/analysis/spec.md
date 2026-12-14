# analysis Specification

## Purpose

统一分析入口 `analyze`：一次调用拿到判定、审核、画像，以及按请求的归属表与血缘。五段都从同一棵语法树算出来，输入只解析一次。格式化与放行不在其中——它们的产物是 SQL，各有各的入口。

## Requirements

### Requirement: 统一分析结果含三段默认段

`analyze` SHALL 返回 report、advisories、profile 三段，以及 section_errors；SHALL NOT 默认包含归属表与血缘。

#### Scenario: 默认三段

- **GIVEN** 输入 `SELECT * FROM orders`
- **WHEN** 分析
- **THEN** 结果含 report、advisories、profile、section_errors，不含 resolved 与 lineage

### Requirement: 归属表与血缘按请求计算

选项请求归属表或血缘时，对应段 SHALL 出现；无法计算时 SHALL 不输出该段，并在 section_errors 里写明原因。

#### Scenario: 请求两段

- **GIVEN** 目录里有表 `orders`，请求归属表与血缘，输入 `SELECT id FROM orders`
- **WHEN** 分析
- **THEN** 结果含 resolved 与 lineage 两段，section_errors 为空

#### Scenario: 无法计算的段写明原因

- **GIVEN** 输入 `SELECT 1; SELECT 2`，请求血缘
- **WHEN** 分析
- **THEN** lineage 段不出现，section_errors 含原因 MULTI_STATEMENT

### Requirement: 一次解析

各段 SHALL 从同一棵语法树与同一份结构索引算出；一次分析里输入 SHALL 只被解析一次。

#### Scenario: 解析次数

- **GIVEN** 任意输入与全部可选段
- **WHEN** 分析
- **THEN** 语法树只构建一次（以计数探针验证）

### Requirement: 各段与单独调用逐字节相同

analyze 的 report SHALL 与单独判定的报告逐字节相同；advisories SHALL 与单独审核的结果逐字节相同；profile SHALL 与单独计算的画像逐字节相同。

#### Scenario: 分开调用结果一致

- **GIVEN** 同一输入、策略与目录
- **WHEN** 分别做判定、审核、画像，再做一次 analyze
- **THEN** analyze 的三段与三次单独调用的结果逐字节相同

### Requirement: analyze 不产出 SQL

analyze 的结果 SHALL NOT 含格式化后的 SQL，也 SHALL NOT 含执行计划或任何可执行产物。

#### Scenario: 结果里没有 SQL 产物

- **WHEN** 检查任意输入的 analyze 结果
- **THEN** 不存在格式化文本与执行计划字段

### Requirement: 结果确定

同一引擎版本、方言、输入、策略与目录下，analyze 的序列化结果 SHALL 逐字节稳定。

#### Scenario: 重复分析一致

- **WHEN** 分析三次并序列化
- **THEN** 三次输出逐字节相同
