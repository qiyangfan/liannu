# python-binding Specification

## Purpose

Python 包：让 Python 程序以原生扩展的形式使用引擎——接口与判定报告契约一一对应、异常分类明确、序列化结果与其他入口逐字节一致。

## Requirements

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

### Requirement: 序列化与其他入口一致

Python 端对报告的序列化结果 SHALL 与命令行对同一输入、同一策略的 JSON 输出逐字节一致。

#### Scenario: Python 与命令行输出一致

- **GIVEN** 同一输入与同一策略
- **WHEN** 分别经 Python 包序列化与命令行 JSON 输出
- **THEN** 两份输出逐字节相同

### Requirement: 异常分类

非法输入（方言未登记、上限非法、过滤参数非法）SHALL 抛出输入错误；策略非法 SHALL 抛出策略错误；引擎内部异常 SHALL 抛出引擎错误。三类异常均为常规异常的子类，SHALL NOT 以绕过常规异常捕获的形态抛出，也 SHALL NOT 在消息中暴露内部堆栈。

#### Scenario: 未登记方言抛输入错误

- **GIVEN** 以方言 `db2` 构造引擎
- **WHEN** 执行构造
- **THEN** 抛出输入错误，可被常规的「捕获异常」语句捕获

#### Scenario: 实验档未开启抛输入错误

- **GIVEN** 以方言 `oracle` 构造引擎且未声明允许实验档
- **WHEN** 执行构造
- **THEN** 抛出输入错误，说明该方言属于实验档

#### Scenario: 任一方言不加开关即可构造

- **GIVEN** 以方言 `oracle` 构造引擎，未声明允许实验档
- **WHEN** 执行构造
- **THEN** 构造成功，不抛异常

#### Scenario: 非法策略抛策略错误

- **GIVEN** 保留前缀清单含空串
- **WHEN** 构造策略
- **THEN** 抛出策略错误

#### Scenario: 判定不抛异常

- **GIVEN** 任意输入（含语法错误、超长、超深）
- **WHEN** 调用 check
- **THEN** 不抛异常，结果经返回对象的 verdict 与 findings 表达

### Requirement: 包不依赖其他 SQL 解析库

Python 包的运行时依赖 SHALL NOT 包含任何 SQL 解析库；包 SHALL 带类型标注信息，供类型检查器使用。

#### Scenario: 依赖清单无解析库

- **GIVEN** Python 包的依赖清单
- **WHEN** 检查运行时依赖
- **THEN** 不含任何 SQL 解析库

### Requirement: 自检

包 SHALL 提供自检函数：运行内置冒烟用例并返回是否通过与说明；自检过程 SHALL NOT 抛异常。

#### Scenario: 自检通过

- **WHEN** 调用自检函数
- **THEN** 返回的通过标志为真，且过程不抛异常

### Requirement: 判定期间不占用解释器锁

各调用的计算期间 SHALL NOT 持有 Python 解释器锁，使多线程调用得以并行。

#### Scenario: 多线程判定确实并行

- **GIVEN** 8 个线程，各自对一批耗时约 5 毫秒的输入（SQL 或计划解析）重复调用 20 次
- **WHEN** 并发运行，并读取包内置的「同时在判定中的最大线程数」计数器（仅测试构建提供）
- **THEN** 计数器不小于 2——若计算期间持有解释器锁，该计数器恒为 1
