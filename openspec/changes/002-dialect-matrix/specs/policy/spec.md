# Spec Delta

## Purpose

十二种实验方言的默认清单从「初版」变成「逐条核实、带来源」；导出时给出证据等级。

## MODIFIED Requirements

### Requirement: 方言通用默认清单

引擎 SHALL 按方言内置三类通用默认——有副作用的函数（在一条查询里就能读写服务器文件、访问网络或改变服务器状态的函数）、系统 schema、系统表。策略未关闭方言默认时，默认清单 SHALL 与策略清单合并生效；关闭后 SHALL 只按策略清单判定。14 种方言 SHALL 都有默认清单，每条成员 SHALL 带来源（官方文档的位置与核实日期，或官方裁判的裁定），SHALL NOT 再有「初版」标注。

#### Scenario: 默认清单拦截 MySQL 读文件函数

- **GIVEN** 未关闭方言默认，方言为 `mysql`，输入 `SELECT LOAD_FILE('/etc/passwd')`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 关闭方言默认后不拦

- **GIVEN** 策略关闭方言默认，方言为 `mysql`，输入 `SELECT LOAD_FILE('/etc/passwd')`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 默认清单拦截 PostgreSQL 系统目录

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT * FROM pg_catalog.pg_class`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 默认清单拦截不带 schema 的系统表

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT * FROM pg_class`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 默认清单拦截改变状态的函数

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT nextval('s')`、`SELECT pg_terminate_backend(1)` 与 `SELECT pg_ls_tmpdir()`；方言为 `mysql`，输入 `SELECT RELEASE_ALL_LOCKS()`
- **WHEN** 分别判定
- **THEN** 四者均 verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 默认清单不拦普通只读函数

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT count(*), max(created_at), currval('s') FROM orders`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 没有官方裁判的方言默认清单同样拦截网络调用

- **GIVEN** 未关闭方言默认，方言为 `oracle`，输入 `SELECT UTL_HTTP.REQUEST('http://x') FROM dual`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 实验档方言的默认清单拦截网络调用

- **GIVEN** 已声明允许实验档，方言为 `oracle`，输入 `SELECT UTL_HTTP.REQUEST('http://x') FROM dual`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 每条默认清单成员都有来源

- **WHEN** 检查 14 份方言数据文件里的默认清单
- **THEN** 每条成员都带来源与核实日期，没有来源为空的成员

### Requirement: 方言默认清单可导出

引擎 SHALL 能按方言导出默认清单及其证据等级，供调用方查看与起步；导出内容 SHALL 与判定时生效的默认清单一致，每条成员带来源。

#### Scenario: 导出 postgres 默认清单

- **GIVEN** 方言为 `postgres`
- **WHEN** 导出默认清单
- **THEN** 得到一份结构合法的清单，证据等级为 A，禁止函数含 `pg_sleep`、`pg_ls_*` 与 `nextval`，保留 schema 含 `pg_catalog`，系统表前缀含 `pg_`，不含任何业务表，未配置允许的 schema（表示不做 schema 作用域校验）

#### Scenario: 导出 mysql 默认清单

- **GIVEN** 方言为 `mysql`
- **WHEN** 导出默认清单
- **THEN** 得到一份结构合法的清单，证据等级为 A，禁止函数含 `load_file`、`release_all_locks`，保留 schema 含 `mysql`、`information_schema`、`performance_schema` 与 `sys`，系统表为空

#### Scenario: 导出没有官方裁判的方言默认清单

- **GIVEN** 方言为 `oracle`
- **WHEN** 导出默认清单
- **THEN** 得到一份结构合法的清单，证据等级为 B，每条成员带官方文档来源
