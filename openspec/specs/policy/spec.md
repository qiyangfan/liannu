# policy Specification

## Purpose

判定策略作为引擎的输入：哪些表保留、哪些 schema 允许，全部由调用方声明；引擎只替调用方执行。引擎另按方言内置三类通用事实（有副作用的函数、系统 schema、系统表）作为默认清单，调用方可查看、可关闭、可追加。

## Requirements

### Requirement: 引擎不内置调用方业务清单

保留前缀与保留精确名 SHALL 只能由调用方以策略提供；方言默认清单 SHALL NOT 含任何调用方的业务表。

#### Scenario: 默认策略不拦业务表

- **GIVEN** 策略不含任何保留项，输入 `SELECT * FROM sys_user`
- **WHEN** 判定
- **THEN** verdict=PASS，不含 RESERVED_TABLE 问题项

#### Scenario: 策略声明后即刻生效

- **GIVEN** 策略含保留前缀 `sys_`，输入 `SELECT * FROM sys_user`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

### Requirement: 策略在构造时校验

策略成员为空串或仅空白，或同一清单内成员重复时，策略构造 SHALL 失败并报告策略错误，SHALL NOT 进入判定。

#### Scenario: 非法成员被拒

- **GIVEN** 保留前缀清单含空串或仅空白的成员
- **WHEN** 构造策略
- **THEN** 返回策略错误，不产出可用的策略对象

#### Scenario: 合法策略构造成功

- **GIVEN** 保留前缀 `sys_`、禁止函数 `pg_sleep`
- **WHEN** 构造策略
- **THEN** 构造成功，可用于判定

### Requirement: 未配置 schema 作用域时不校验

策略未提供允许的 schema 清单时，引擎 SHALL NOT 执行 schema 作用域校验。

#### Scenario: 未配置允许清单则跨 schema 不拦

- **GIVEN** 策略未配置允许的 schema，输入 `SELECT * FROM tenant_b.goods`
- **WHEN** 判定
- **THEN** verdict=PASS，且不含 CROSS_SCHEMA 问题项

#### Scenario: 配置允许清单后按清单拦截

- **GIVEN** 策略的允许 schema 为 `tenant_a`，输入 `SELECT * FROM tenant_b.goods`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA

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

### Requirement: 禁止函数清单的前缀写法

禁止函数清单的成员末尾带 `*` 时，SHALL 按前缀匹配函数名的末段（折叠小写）；带引号的函数名与带 schema 或包名限定的函数名 SHALL 同样按末段参与前缀匹配。星号 SHALL NOT 出现在其他位置，前缀本身 SHALL NOT 为空；违反时策略构造 SHALL 失败。

#### Scenario: 前缀成员拦下整族函数

- **GIVEN** 策略的禁止函数含 `acme_internal_*`，输入 `SELECT ACME_INTERNAL_RUN(1)` 与 `SELECT util.acme_internal_run(1)`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 不以该前缀开头的函数放行

- **GIVEN** 策略的禁止函数只含 `acme_internal_*`，输入 `SELECT acme_run(1)`
- **WHEN** 判定
- **THEN** verdict=PASS，不含 FORBIDDEN_FUNC 问题项

#### Scenario: 星号位置非法的策略被拒

- **GIVEN** 禁止函数清单含 `pg_*_dir` 或 `*`
- **WHEN** 构造策略
- **THEN** 返回策略错误，不产出可用的策略对象

### Requirement: 策略可跨调用复用

策略对象 SHALL 不可变，可跨多次判定与带行级过滤的放行复用；判定过程 SHALL NOT 修改策略。

#### Scenario: 复用策略结果一致

- **GIVEN** 一个策略与一组输入
- **WHEN** 以同一策略反复判定全部输入
- **THEN** 每次结果逐字节一致
