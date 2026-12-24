# Spec Delta

## MODIFIED Requirements

### Requirement: Python 接口与契约一一对应

Python 包 SHALL 提供 `python-api` 规定的接口：引擎与策略的构造与 `Engine.catalog` 目录构造，check、guard、advisory、analyze、lineage、format、interpret、explain、workload 九个调用，mongo、es、redis、milvus、memcached 五个模型调用，以及 dialects、default_policy_doc 两个清单函数与 `main` 命令入口。`interpret` SHALL 返回 `interpretation/1`；`explain` SHALL 接收调用方提供的计划并返回 `query-plan-analysis/1`；模型调用 SHALL 接收对应模型的请求文档与显式来源声明并返回 `model-envelope/1` 外壳对象。返回值 SHALL 为带类型标注的不可变对象；guard 的放行结果 SHALL 只有可执行与拒绝两种，拒绝结果 SHALL NOT 携带 SQL 文本。

#### Scenario: 判定返回契约对象

- **GIVEN** 已构造的引擎与策略，策略含保留前缀 `sys_`
- **WHEN** 调用 check，输入 `SELECT * FROM sys_user`
- **THEN** 返回对象的 verdict 为 BLOCKED，findings 中至少一项的 code 为 RESERVED_TABLE

#### Scenario: 放行返回 PASS

- **GIVEN** 已构造的引擎与策略
- **WHEN** 调用 check，输入 `SELECT 1`
- **THEN** 返回对象的 verdict 为 PASS，findings 为空

#### Scenario: 报告对象带方言与档位

- **GIVEN** 判定方言为 `postgres`
- **WHEN** 构造报告对象
- **THEN** 对象携带 dialect 与 dialect_tier（弃用政策保留字段）

#### Scenario: 报告对象带方言与证据等级

- **GIVEN** 以方言 `mysql` 构造的引擎
- **WHEN** 调用 check
- **THEN** 返回对象的 dialect 为 `mysql`，dialect_tier 为 `certified`，dialect_evidence 为 `A`

#### Scenario: 带行级过滤放行的两种结果

- **GIVEN** 已构造的引擎与策略，过滤为「列 create_by 等于 1 个值」
- **WHEN** 分别以 `SELECT * FROM goods` 与 `SELECT * FROM goods UNION SELECT * FROM goods` 调用 guard
- **THEN** 前者的结果为可执行且含执行计划，后者为拒绝、verdict 为 BLOCKED、findings 含 `SCOPE_NOT_APPLIED`，且不含 SQL 文本

#### Scenario: interpret 返回原语义报告

- **GIVEN** 一个可解析的 SQL 输入
- **WHEN** 调用 `interpret`
- **THEN** 返回的契约版本为 `interpretation/1`

#### Scenario: explain 接收计划载荷

- **GIVEN** 计划输入标记 `dialect=postgres`、受支持格式版本与合法载荷
- **WHEN** 调用 `explain`
- **THEN** 返回的契约版本为 `query-plan-analysis/1`，不执行或连接数据库

#### Scenario: 统一分析与命令行输出一致

- **GIVEN** 同一份 SQL 与默认策略
- **WHEN** 分别经 `analyze` 序列化与 CLI `analyze` 输出
- **THEN** 两份输出逐字节相同

#### Scenario: 血缘与目录与命令行输出一致

- **GIVEN** 同一份 SQL
- **WHEN** 分别经 `lineage`/`catalog` 序列化与对应 CLI 子命令 JSON 输出
- **THEN** 两份输出逐字节相同

#### Scenario: format 返回绑定契约报告

- **GIVEN** SQL 为 `select 1`
- **WHEN** 调用 `format`
- **THEN** 返回 `format/1` 报告（与 Node `format_text` 同一契约；CLI `--json` 信封是命令行展示层口径，二者排版文本一致）

#### Scenario: 模型调用返回契约对象

- **GIVEN** 一份 Mongo find 文档与来源声明
- **WHEN** 调用 mongo 模型调用
- **THEN** 返回对象 contract_version 为 `model-envelope/1`，model 为 mongodb，字段与 mongodb-analysis 契约一致

#### Scenario: 模型调用返回外壳对象

- **GIVEN** 一份 Mongo find 文档与来源声明
- **WHEN** 调用 mongo 模型调用
- **THEN** 返回对象 contract_version 为 `model-envelope/1`，model 为 mongodb，字段与 mongodb-analysis 契约一致

#### Scenario: 模型调用与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别经 Python 包序列化与对应 CLI 子命令输出
- **THEN** 两份输出逐字节相同
