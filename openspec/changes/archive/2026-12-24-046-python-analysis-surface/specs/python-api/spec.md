# Spec Delta

## MODIFIED Requirements

### Requirement: 接口面覆盖全部能力

Python 包 SHALL 提供引擎与策略的构造与 `Engine.catalog` 目录构造；check、guard、advisory、analyze、lineage、format、interpret、explain、workload 九个 SQL 调用；mongo、es、redis、milvus、memcached 五个模型调用；dialects、default_policy_doc 两个清单函数与 `main` 命令入口。`interpret` 接收 SQL 判定输入并返回 `interpretation/1`；`explain` 接收显式方言、格式版本与计划载荷并返回 `query-plan-analysis/1`；`workload` 接收规范化工作负载输入并返回 `workload-analysis/1`；模型调用接收对应模型的请求文档与显式来源声明（产品、版本）并返回 `model-envelope/1` 外壳对象。结果 SHALL 为带类型标注的不可变对象。

#### Scenario: 各调用各有返回对象

- **WHEN** 对同一引擎分别调用 check、guard、advisory、analyze、lineage、format、interpret、explain、workload 九个操作
- **THEN** 得到九种不同的结果对象，字段与各自契约一致

#### Scenario: analyze 返回统一分析信封

- **GIVEN** SQL 为 `SELECT pg_sleep(1)`
- **WHEN** 调用 `analyze`
- **THEN** 返回对象同时携带判定 findings、advisory、lineage 与 profile 字段，判定部分与 check 一致

#### Scenario: format 返回格式化报告

- **GIVEN** SQL 为 `select 1`
- **WHEN** 调用 `format`
- **THEN** 返回 `format/1` 报告：`status` 为 formatted，`text` 为规范排版，`changed` 标示是否发生改动

#### Scenario: catalog 由 DDL 构造

- **GIVEN** DDL 为 `CREATE TABLE t (a INTEGER)`
- **WHEN** 调用 `catalog`
- **THEN** 返回目录对象，与 CLI `catalog` 输出逐字节一致；输入不含 DDL 时返回 None

#### Scenario: 放行返回执行计划

- **GIVEN** 方言为 `postgres`，策略含行级规则「goods：create_by 等于主体属性 user」与行数上限 1000，主体属性 user 为 7
- **WHEN** 调用 guard，输入 `SELECT * FROM goods`
- **THEN** 结果为可执行，含执行计划（参数 `ds_0` 的值为 7、取数上限 1000）

#### Scenario: interpret 返回旧语义报告

- **GIVEN** SQL 为 `SELECT 1`
- **WHEN** 调用 `interpret`
- **THEN** 返回 `interpretation/1`，含原语义解释字段

#### Scenario: explain 返回计划报告

- **GIVEN** PostgreSQL 方言、已登记 JSON 格式标识与一份有效计划载荷
- **WHEN** 调用 `explain`
- **THEN** 返回 `query-plan-analysis/1`，不连接数据库

#### Scenario: 模型调用返回外壳对象

- **GIVEN** 一份 Redis 命令数组 `["GET","k"]` 与来源声明
- **WHEN** 调用 redis 模型调用
- **THEN** 返回 `model-envelope/1` 外壳对象，verdict 与字段符合 redis-analysis 契约

#### Scenario: 模型调用与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别经 Python 模型调用序列化与对应 CLI 子命令输出
- **THEN** 两份 JSON 逐字节相同
