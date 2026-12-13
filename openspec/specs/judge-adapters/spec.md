# judge-adapters Specification

## Purpose

裁判适配器：把「官方解析器或官方引擎怎么判」变成一道可重复的门禁。统一的进程级协议、内置九个官方裁判、裁定结果入库、三向差分、任何人可接外部裁判。

## Requirements

### Requirement: 裁判适配器协议

裁判适配器 SHALL 是一个无状态的可执行程序：从标准输入读取换行分隔的 JSON，每行含 id、dialect、sql；向标准输出每条输入输出一行 JSON，含 id 与 syntax（`valid` 或 `invalid`）。同样输入 SHALL 产生同样输出；一次输入的多条语句 SHALL 互不影响。

#### Scenario: 按协议应答

- **GIVEN** 输入两行，分别是 `SELECT 1` 与 `SELECT FROM WHERE`
- **WHEN** 运行任一内置裁判适配器（方言匹配）
- **THEN** 输出两行，前者的 syntax 为 `valid`，后者为 `invalid`，id 与输入一一对应

#### Scenario: 一条出错不影响其余

- **GIVEN** 输入三条，第二条让裁判内部崩溃
- **WHEN** 运行适配器
- **THEN** 仍然输出三行，第二条的 syntax 为 `invalid` 并带错误明细，第一、三条正常

#### Scenario: 重复运行结果一致

- **GIVEN** 同一批输入
- **WHEN** 运行适配器两次
- **THEN** 两次输出逐字节相同

### Requirement: 内置官方裁判

仓库 SHALL 内置 PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery 九种方言的官方裁判适配器，以及一个覆盖全部方言的对照裁判。官方裁判 SHALL 只做语法裁定，SHALL NOT 执行被裁定的语句。

#### Scenario: 九个官方裁判可运行

- **WHEN** 用各自的内置裁判适配器裁定本方言语料
- **THEN** 九个适配器都正常结束，并对每条输入给出 syntax 结果，结果与入库的立项裁定（`001-foundation/probe-data/results/<方言>_official.json`）逐条相同

#### Scenario: 裁定不执行语句

- **GIVEN** ClickHouse 语料中的 `SELECT * FROM url('http://169.254.169.25.43/latest', 'CSV', 'a String')`
- **WHEN** 经 ClickHouse 官方裁判裁定
- **THEN** 裁定过程中不发起任何网络请求（由网络隔离环境下的运行证明），输出 syntax 为 `valid`

### Requirement: 裁定结果入库

每种有裁判的方言，其语料的裁定结果 SHALL 入库：每条用例的语法是否成立、裁判名称与版本、裁定日期。入库的裁定 SHALL 能由一条命令重新生成；差分门禁 SHALL 只读入库的裁定，SHALL NOT 要求裁判在场。

#### Scenario: 入库裁定带裁判版本

- **WHEN** 查看任一已入库的裁定文件
- **THEN** 文件头部含裁判名称、裁判版本与裁定日期，正文每条用例都有 syntax 结果

#### Scenario: 没有裁判的环境也能跑门禁

- **GIVEN** 一台没有 Docker、没有安装任何数据库引擎的机器
- **WHEN** 执行差分门禁
- **THEN** 门禁正常完成并给出结论

#### Scenario: 升级裁判后重新生成并暴露差异

- **GIVEN** 已入库的裁定，升级了 MySQL 镜像版本
- **WHEN** 重新生成裁定
- **THEN** 命令列出所有 syntax 结果发生变化的用例；存在变化而未审校登记时，门禁失败

### Requirement: 三向差分门禁

差分门禁 SHALL 检查三个方向：①官方或对照认为合法、且含写操作的输入，引擎不得放行；②裁判判语法错误而解析器接受的写法 SHALL 登记为「已知宽松」，登记之外出现新的宽松写法时门禁失败；③裁判判合法而解析器失败的写法 SHALL 登记为「已知拒绝写法」。

#### Scenario: 含写操作的输入不被放行

- **GIVEN** 裁定文件里标为合法且含写操作的全部用例
- **WHEN** 执行门禁
- **THEN** 这些用例的引擎 verdict 均不是 PASS，否则门禁失败并逐条列出

#### Scenario: 新出现的宽松写法使门禁失败

- **GIVEN** 已登记的「已知宽松」清单
- **WHEN** 解析器升级后新出现一条「官方判错、解析器接受」的写法
- **THEN** 门禁失败并列出该写法；登记后才通过

#### Scenario: 已知宽松只增不减需附理由

- **GIVEN** 一次改动从「已知宽松」清单里删掉了一条
- **WHEN** 执行语料完整性校验
- **THEN** 没有附理由时校验失败

### Requirement: 外部裁判接入

门禁 SHALL 接受命令行指定的外部裁判：把某种方言映射到一条可执行命令。外部裁判 SHALL 遵循同一协议；它的裁定与内置裁判同等对待。

#### Scenario: 给 B 级方言接外部裁判

- **GIVEN** 一个遵循协议的 Oracle 裁判命令，参数把 `oracle` 映射到它
- **WHEN** 重新生成裁定并执行门禁
- **THEN** Oracle 语料的裁定来自该外部裁判，三向检查全部执行

#### Scenario: 协议不合规的外部裁判被拒

- **GIVEN** 一条不输出 JSON 的命令
- **WHEN** 把它指定为某方言的裁判并运行
- **THEN** 命令以用法错误失败，错误文本指出协议要求，已有的入库裁定不被修改

### Requirement: 证据等级的升降有据

一种方言的证据等级由「是否存在可运行的官方裁判且三向门禁通过」决定，SHALL NOT 手工填写。方言从 B 级升到 A 级 SHALL 作为契约次版本变更登记。

#### Scenario: 接上官方裁判并全量通过后升为 A 级

- **GIVEN** 某 B 级方言接入官方裁判，全部语料裁定完成且三向门禁通过
- **WHEN** 导出方言清单
- **THEN** 该方言的证据等级为 `A`

#### Scenario: 官方裁判不可用时降回 B 级

- **GIVEN** 某 A 级方言的官方裁判连续两次无法运行
- **WHEN** 重新生成裁定
- **THEN** 生成命令失败并说明原因；在补上裁定之前，门禁对该方言使用上一份入库裁定并在清单里标出裁定日期
