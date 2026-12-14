# dialect-execution-syntax Specification

## Purpose

执行语法表：每种方言「行数限制、只读事务、语句超时、标识符引用」怎么写，作为方言事实登记，供授权与限额（006）生成可执行产物。没登记的不猜。

## Requirements

### Requirement: 每种方言登记四项执行语法

每种已登记方言 SHALL 登记四项执行语法：行数限制的写法与「已有限制时怎么办」、只读事务的开启语句、语句超时的设置语句与单位、标识符引用符与名字大小写语义。某一项在该方言不存在或尚未核实时 SHALL 显式标为 `unsupported`，SHALL NOT 留空，也 SHALL NOT 用别的方言的写法顶替。

#### Scenario: 四项俱全或显式不支持

- **WHEN** 校验 14 种方言的执行语法表
- **THEN** 每种方言的四项都是「具体写法」或 `unsupported` 之一，否则校验失败

#### Scenario: 不同方言的行数限制写法各按各的

- **WHEN** 查看 PostgreSQL、SQL Server、Oracle 三种方言的行数限制项
- **THEN** 分别是 `LIMIT`、`TOP`、`FETCH FIRST … ROWS ONLY` 形态

#### Scenario: 只对查询生效的超时如实标注

- **WHEN** 查看 MySQL 的语句超时项
- **THEN** 该项注明只对查询语句生效，单位为毫秒

### Requirement: 模板实例化必须是该方言的合法语法

有官方或对照裁判的方言，执行语法的每一项在实例化（代入具体的数值与语句）后 SHALL 通过裁判的语法裁定；裁定为不合法的项 SHALL 降为 `unsupported`。

#### Scenario: 实例化后的语句过裁判

- **GIVEN** PostgreSQL 的四项执行语法
- **WHEN** 分别代入一条具体的只读查询与数值，交给 PostgreSQL 官方裁判
- **THEN** 四条实例化语句的 syntax 均为 `valid`

#### Scenario: 不合法的写法不进表

- **GIVEN** 一种写法在裁判处被裁定为语法错误
- **WHEN** 构建执行语法表
- **THEN** 构建失败并指出是哪一项；修正或标为 `unsupported` 后才通过

### Requirement: 未登记的写法不得猜测

调用方请求用到某一项执行语法而该项为 `unsupported` 时，引擎 SHALL 明确拒绝，SHALL NOT 用相近的写法代替。

#### Scenario: 请求不支持的执行语法被拒

- **GIVEN** 某方言的超时项为 `unsupported`
- **WHEN** 请求生成带超时的可执行产物
- **THEN** 得到明确的拒绝结果与原因，不产出任何 SQL 文本

### Requirement: 执行语法表可导出

引擎 SHALL 能按方言导出执行语法表，导出内容与判定时生效的表一致。

#### Scenario: 导出某方言的执行语法

- **GIVEN** 方言为 `postgres`
- **WHEN** 导出执行语法表
- **THEN** 得到含四项的结构合法清单，其中行数限制为 `LIMIT` 形态、只读事务为 `BEGIN READ ONLY`
