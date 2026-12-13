# reserved-tables Specification

## Purpose

保留表拒读：防止模型生成的 SQL 读取调用方声明为保留的表（控制面表、他人记忆、平台产出表等）以及方言通用的系统目录，覆盖裸名、限定名与 CTE 遮蔽三种形态。与保留清单比对一律折叠大小写，宁可误拦。

## Requirements

### Requirement: 保留末段名拦截

任何表引用的末段名命中保留前缀或保留精确名清单（策略清单与方言默认清单合并）时，SHALL 得到 code 为 RESERVED_TABLE 的拦截类问题项，params 含该表名。判定 SHALL NOT 因 schema 限定而豁免；末段名 SHALL 折叠为小写后比对，带引号也折叠。

#### Scenario: 裸名与限定名均被拦

- **GIVEN** 策略含保留前缀 `sys_` 与保留名 `user_memory`，输入 `SELECT * FROM sys_user` 与 `SELECT * FROM public.user_memory`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 带引号的名同样命中

- **GIVEN** 方言为 `postgres`，策略含保留前缀 `sys_`，输入 `SELECT * FROM "SYS_USER"`；方言为 `mysql`，输入 ``SELECT * FROM `SYS_USER` ``
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 普通业务表放行

- **GIVEN** 策略含保留前缀 `sys_`，输入 `SELECT * FROM orders o JOIN payments p ON p.order_id = o.id`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 方言默认清单拦下不带 schema 的系统表

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT * FROM pg_class`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 同名业务表不因别的 schema 被误拦

- **GIVEN** 未关闭方言默认，方言为 `postgres`，输入 `SELECT * FROM tenant_a.orders`
- **WHEN** 判定
- **THEN** verdict=PASS，不含 RESERVED_TABLE 问题项

### Requirement: CTE 遮蔽

同作用域内先定义后引用的 CTE 引用 SHALL NOT 被当作表：不参与保留表与 schema 作用域检查
（数据库把该名字解析到 CTE，保留表并未被读取）；CTE 体内部的表引用照常接受全部检查。
不在引用所在作用域定义的同名 CTE（更深查询块里定义）SHALL NOT 豁免该引用。别名比对
折叠为小写，带引号也折叠。apply 阶段对抗评审裁决：同作用域豁免 + 跨作用域从严
（实现语义与数据库解析一致且精确；旧文本「别名命中即拦」会误拦合法查询，
且与冻结语料的三方矛盾见 docs/corpus-review.md）。

#### Scenario: CTE 体里的保留表被拦

- **GIVEN** 策略含保留前缀 `sys_`，输入 `WITH sys_user AS (SELECT * FROM public.sys_user) SELECT * FROM sys_user`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 同作用域 CTE 引用放行

- **GIVEN** 策略含保留前缀 `sys_`，输入 `WITH "SYS_USER" AS (SELECT 1 AS id) SELECT * FROM "SYS_USER"`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 非保留 CTE 名的引用放行

- **GIVEN** 输入 `WITH recent AS (SELECT * FROM orders) SELECT * FROM recent`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 深层同名 CTE 不豁免外层真表

- **GIVEN** 策略含保留前缀 `sys_`，输入 `SELECT * FROM sys_user WHERE EXISTS (WITH sys_user AS (SELECT 1) SELECT 1)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

### Requirement: 保留 schema 拦截

表引用显式限定的 schema 段命中保留 schema 清单（策略清单与方言默认清单合并）时，SHALL 得到 code 为 RESERVED_TABLE 的拦截类问题项，params 为 `schema.table`。schema 段 SHALL 折叠为小写后比对，带引号也折叠。

#### Scenario: 保留 schema 被拦

- **GIVEN** 策略的保留 schema 为 `rag`，输入 `SELECT * FROM rag.query_history`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 带引号的大写保留 schema 同样被拦

- **GIVEN** 策略的保留 schema 为 `rag`，输入 `SELECT * FROM "RAG".query_history`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 方言默认清单拦截系统 schema

- **GIVEN** 未关闭方言默认，方言为 `mysql`，输入 `SELECT * FROM mysql.user`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 同名裸名不被保留 schema 规则误伤

- **GIVEN** 策略的保留 schema 为 `rag`，输入 `SELECT * FROM query_history`
- **WHEN** 判定
- **THEN** verdict=PASS
