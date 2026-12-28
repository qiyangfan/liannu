# cli Specification

## Purpose

命令行 `liannu`：给人、给脚本、给 CI 用的入口，以确定的退出码与逐字节稳定的 JSON 输出承载判定结果，同时作为其他入口的比对基准。方言必须显式给出，已登记方言无需额外启用。

## Requirements

### Requirement: check 子命令

`liannu check` SHALL 从文件或标准输入读取 SQL，按给定的方言、策略与上限输出判定；未给策略文件时 SHALL 使用方言默认清单。方言参数 SHALL 必填。

#### Scenario: 从标准输入判定

- **GIVEN** 方言为 `postgres`，标准输入为 `DELETE FROM t`
- **WHEN** 执行 `liannu check`
- **THEN** 输出 verdict=BLOCKED 与 code=BLOCKED_ROOT

#### Scenario: 指定策略文件判定

- **GIVEN** 方言为 `postgres`，策略文件含保留前缀 `sys_`，输入为 `SELECT * FROM sys_user`
- **WHEN** 执行 `liannu check` 并指定该策略文件
- **THEN** 输出 verdict=BLOCKED 与 code=RESERVED_TABLE

#### Scenario: 未指定方言按用法错误处理

- **GIVEN** 未给方言参数
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误含英文说明，不输出任何判定结果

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

### Requirement: JSON 输出为规范序列化

`--format json` 的输出 SHALL 与判定报告契约的规范序列化逐字节相同；默认的人读格式 SHALL 含 verdict，以及每个问题项的码、message 与位置。

#### Scenario: JSON 输出可与库结果比对

- **GIVEN** 同一输入与策略
- **WHEN** 执行 `liannu check --format json`，并与库接口的序列化结果比对
- **THEN** 两者逐字节相同

#### Scenario: 人读格式含问题码与位置

- **GIVEN** 方言为 `postgres`，输入 `SELECT pg_sleep(1)`
- **WHEN** 执行 `liannu check`
- **THEN** 人读输出含 FORBIDDEN_FUNC 与 message；位置可得时含该函数所在的行列

### Requirement: guard 子命令

`liannu guard` SHALL 按 `--filter` 给定的过滤条件请求带行级过滤放行，输出两种结果之一：可执行（退出码 0，输出产物 SQL 与参数名列表）或拒绝（退出码 1，输出判定报告）。`--filter` 的写法 SHALL 为 `列名:eq`（等于 1 个值）或 `列名:in:个数`（属于若干个值，个数为 1 到 1000）。拒绝时 SHALL NOT 输出任何 SQL 文本；写法无法识别、列名不是合法标识符或个数越界时退出码 SHALL 为 2。

#### Scenario: 可注入的查询输出产物

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM goods`，`--filter create_by:eq`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 0，输出标明可执行，产物含 `goods.create_by = :ds_0`，参数名列表为 `ds_0`

#### Scenario: 属于多个值的过滤输出多个参数

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM goods`，`--filter dept_id:in:3`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 0，产物含 `goods.dept_id IN (:ds_0, :ds_1, :ds_2)`，参数名列表为 `ds_0`、`ds_1`、`ds_2`

#### Scenario: 不可注入的形态被拒绝

- **GIVEN** 输入 `SELECT * FROM goods UNION SELECT * FROM goods`，`--filter create_by:eq`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 1，输出 verdict=BLOCKED 与 code=SCOPE_NOT_APPLIED，不含任何 SQL 文本

#### Scenario: 判定不通过的输入被拒绝

- **GIVEN** 输入分别为 `DELETE FROM goods` 与 `SELECT FROM WHERE`，`--filter create_by:eq`
- **WHEN** 分别执行 `liannu guard`
- **THEN** 退出码均为 1，前者的 verdict=BLOCKED、code=BLOCKED_ROOT，后者 verdict=ERROR、code=PARSE_ERROR，均不含任何 SQL 文本

#### Scenario: 过滤条件非法

- **GIVEN** `--filter` 的取值分别为 `create_by`（缺比较方式）、`create_by:eq:2`（等于却带多个值）、`dept_id:in:0`（个数为 0）、`dept_id:in:1001`（个数越界）、`a;b:eq`（列名不是合法标识符）
- **WHEN** 分别执行 `liannu guard`
- **THEN** 退出码均为 2，标准错误为英文说明，不输出任何 SQL 文本

### Requirement: 策略子命令

`liannu policy show-default` SHALL 按给定的方言输出默认清单；`liannu policy validate` SHALL 校验策略文件，合法时退出码为 0，非法时为 2。

#### Scenario: 导出默认清单

- **GIVEN** 方言为 `postgres`
- **WHEN** 执行 `liannu policy show-default`
- **THEN** 退出码为 0，输出一份合法的默认清单文档

#### Scenario: 校验非法策略

- **GIVEN** 策略文件含空字符串成员
- **WHEN** 执行 `liannu policy validate`
- **THEN** 退出码为 2，标准错误含英文说明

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

### Requirement: 错误文本与版本

用法与输入错误信息 SHALL 写入标准错误，SHALL NOT 含堆栈与内部路径；未指定语言时 SHALL 为英文，`--lang zh` 时为中文；`liannu --version` SHALL 输出引擎版本、契约版本与 C 接口版本三行；命令行运行过程 SHALL NOT 发起网络请求。

#### Scenario: 版本输出

- **WHEN** 执行 `liannu --version`
- **THEN** 输出含引擎版本号、契约版本号与 C 接口版本号三行

#### Scenario: 错误信息不含堆栈

- **GIVEN** 策略文件不存在
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误为英文说明，不含堆栈

#### Scenario: 中文说明

- **GIVEN** 策略文件不存在，带 `--lang zh`
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误为中文说明，不含堆栈

### Requirement: explain 子命令分析外部计划

`liannu explain` SHALL 从调用方指定的计划文件读取载荷，并要求显式给出方言与计划格式标识；必要的产品/格式版本与计划来源类别 SHALL 可传入。子命令 SHALL NOT 连接数据库、发出或执行 SQL。

#### Scenario: 分析 PostgreSQL JSON 计划

- **GIVEN** 方言为 `postgres`、格式为 `postgres-json`，计划文件含一份合法的 JSON 计划
- **WHEN** 执行 `liannu explain`
- **THEN** 输出 `query-plan-analysis/1` 报告，输入 SQL 不要求由连弩执行

#### Scenario: 格式参数缺失

- **GIVEN** 未给 `--dialect` 或 `--plan-format`
- **WHEN** 执行 `liannu explain`
- **THEN** 退出码为 2，标准输出为空，标准错误给出英文用法说明

#### Scenario: 计划文件不可读

- **GIVEN** 计划文件不存在或无法读取
- **WHEN** 执行 `liannu explain`
- **THEN** 退出码为 2，标准错误给出英文输入错误，不输出伪造的 PASS 报告

### Requirement: explain 结果与状态退出码

`liannu explain --format json` SHALL 输出规范计划报告；退出码 SHALL 为 0（PASS）、1（BLOCKED）或 2（用法/输入错误），BLOCKED SHALL 表示需要复核而不是安全策略拦截。

#### Scenario: 风险计划返回复核状态

- **GIVEN** 合法计划中有明确的全表扫描节点
- **WHEN** 执行 `liannu explain --format json`
- **THEN** 输出含 `PLAN.001` 与 `status=BLOCKED`，退出码为 1

#### Scenario: 有效且无发现的计划

- **GIVEN** 合法计划未触发计划发现
- **WHEN** 执行 `liannu explain --format json`
- **THEN** 输出 `status=PASS`，退出码为 0

### Requirement: interpret 子命令承接语义解释

原 `liannu explain` 语义报告 SHALL 迁移到 `liannu interpret`；主版本 SHALL NOT 保留旧子命令作为语义别名。

#### Scenario: 解释 SQL 判定结果

- **GIVEN** 一条 SQL、方言与可选策略/目录
- **WHEN** 执行 `liannu interpret`
- **THEN** 输出 `interpretation/1`，包含原有语义解释内容

#### Scenario: 旧语义调用不兼容

- **GIVEN** 脚本把 SQL 直接传给 `liannu explain`
- **WHEN** 在新主版本运行
- **THEN** 按计划输入参数校验失败，迁移目标为 `liannu interpret`
