# db-verify Specification

## Purpose

数据库侧确认（`liannu-verify`，可选组件）：连得上数据库才做得了的两件事——把真实的表结构拉成目录；按执行计划执行并落实只读事务、超时、取数上限与回滚。执行器只认执行计划，不认裸 SQL；执行之前核对产物摘要。

## Requirements

### Requirement: 拉取目录只读元数据

`catalog pull` SHALL 只查询系统目录（表、列、类型、可空、默认值、主键、外键、注释、索引），SHALL NOT 读取任何表的数据；产出的目录 SHALL 能被 003 的目录构造器接受，拉到的 schema SHALL 标为完整。

#### Scenario: 拉取并使用

- **GIVEN** 一个 PostgreSQL 连接，库里有表 `orders`
- **WHEN** 执行 `liannu-verify catalog pull`，并把产物作为目录交给判定与语义校验
- **THEN** 得到的目录里 `orders` 的列、主键、可空与数据库一致，schema 标为完整，语义校验可用

#### Scenario: 不读表数据

- **GIVEN** 同上
- **WHEN** 拉取目录并检查数据库侧的语句日志
- **THEN** 全部语句只访问系统目录，没有任何一条读取业务表

### Requirement: 连接地址从环境变量取

连接地址 SHALL 通过 `--url-env <变量名>` 从环境变量读取；SHALL NOT 出现在命令行参数、标准输出、日志或产出的目录文件里。

#### Scenario: 产物与日志里没有连接地址

- **WHEN** 拉取目录后检查标准输出、标准错误与产出文件
- **THEN** 都不含连接地址与口令

### Requirement: 执行器只认执行计划

`run` SHALL 只接受 `plan/1` 的执行计划；结构不合法的计划 SHALL 返回输入错误，SHALL NOT 连接数据库；SHALL NOT 提供执行裸 SQL 的路径。

#### Scenario: 缺字段的计划被拒

- **GIVEN** 一份缺少 `pre` 字段的 JSON
- **WHEN** 执行 `liannu-verify run`
- **THEN** 返回输入错误并指明缺失字段，没有发起任何数据库连接

### Requirement: 执行之前核对摘要

执行之前 SHALL 重算计划里 SQL 的摘要并与 `sql_digest` 比对；不一致时 SHALL 拒绝执行，SHALL NOT 连接数据库。

#### Scenario: 改过 SQL 的计划被拒

- **GIVEN** 一份执行计划，其中 `sql` 被手工改过而 `sql_digest` 没改
- **WHEN** 执行 `liannu-verify run`
- **THEN** 拒绝执行，错误指明摘要不一致，数据库上没有执行任何语句

### Requirement: 按计划落实前置与后置语句

执行器 SHALL 依次执行前置语句、预编译并绑定参数执行 SQL、无论成败都执行后置语句。

#### Scenario: 正常路径

- **GIVEN** 方言为 `postgres`，一份可执行计划（前置为只读事务与超时，后置为回滚）
- **WHEN** 执行 `liannu-verify run`
- **THEN** 返回的行与直接执行该 SQL 的结果相同，执行后连接不在事务里

#### Scenario: 出错也回滚

- **GIVEN** 一份 SQL 会被数据库拒绝的计划（例如列不存在）
- **WHEN** 执行 `liannu-verify run`
- **THEN** 返回执行错误，后置语句仍然执行，连接不在事务里

### Requirement: 取数上限是硬上限

取数上限 SHALL 由两层各自独立落实：SQL 里的行数限制（006 按方言写进最外层查询）由数据库落实；执行器 SHALL 自己数行，最多取 `max_rows + 1` 行——取到第 `max_rows + 1` 行就停止取数并关闭语句，SHALL 只返回 `max_rows` 行并标明已截断。已截断与否 SHALL 只看执行器是否取到第 `max_rows + 1` 行。

#### Scenario: 截断

- **GIVEN** `max_rows` 为 100，SQL 实际能返回 250 行
- **WHEN** 执行
- **THEN** 返回 100 行，结果的已截断标记为真

#### Scenario: 方言没有行数限制语法时上限仍然生效

- **GIVEN** `row_limit_by` 为 `driver`，`max_rows` 为 100，SQL 实际能返回 250 行
- **WHEN** 执行
- **THEN** 返回 100 行，已截断标记为真，数据库侧只取了 101 行就关闭了语句

#### Scenario: 没超过上限时不标截断

- **GIVEN** `max_rows` 为 100，SQL 实际能返回 40 行
- **WHEN** 执行
- **THEN** 返回 40 行，已截断标记为假

### Requirement: 驱动级超时与只读

`timeout_by` 为 `driver` 时，执行器 SHALL 按 `timeout_ms` 设置驱动级超时并取消超时的语句；执行器 SHALL 在连接层再设一层只读（方言支持时）。计划的 `read_only_by` 为 `unsupported` 时执行器 SHALL 拒绝执行。

#### Scenario: 超时被取消

- **GIVEN** `timeout_ms` 为 200，方言为 `postgres`，SQL 是一条要运行数秒的只读查询（大表上的自连接计数）
- **WHEN** 执行
- **THEN** 语句在超时后被取消，返回超时错误，后置语句仍然执行

#### Scenario: 无法落实只读时拒绝

- **GIVEN** 一份 `read_only_by` 为 `unsupported` 的计划
- **WHEN** 执行 `liannu-verify run`
- **THEN** 拒绝执行，错误指明该方言无法在数据库侧强制只读

#### Scenario: 连接层的只读是第二道保险

- **GIVEN** 方言为 `postgres`，一份计划里的 SQL 被换成写语句、摘要也被改成一致的值
- **WHEN** 执行 `liannu-verify run`
- **THEN** 数据库以只读事务为由拒绝，没有写入任何数据

### Requirement: 凭据与文本不进日志

`liannu-verify` 的日志 SHALL NOT 含连接地址、口令、主体属性与 SQL 文本；日志文本 SHALL 为英文。

#### Scenario: 日志干净

- **WHEN** 完成一次执行后检查日志
- **THEN** 含摘要是否一致、行数、耗时，不含连接地址、口令、主体属性与 SQL 文本
