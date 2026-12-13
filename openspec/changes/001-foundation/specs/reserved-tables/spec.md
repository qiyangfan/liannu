# Spec Delta

## Purpose

保留表拒读：防止模型生成的 SQL 读取调用方声明为保留的表（控制面表、他人记忆、平台产出表等）以及方言通用的系统目录，覆盖裸名、限定名与 CTE 遮蔽三种形态。与保留清单比对一律折叠大小写，宁可误拦。

## ADDED Requirements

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

### Requirement: CTE 遮蔽拦截

CTE 别名命中策略的保留前缀或保留精确名时，SHALL 得到 code 为 RESERVED_TABLE 的拦截类问题项，params 含该别名。CTE 别名 SHALL 折叠为小写后比对，带引号也折叠。

#### Scenario: CTE 遮蔽保留名被拦

- **GIVEN** 策略含保留前缀 `sys_`，输入 `WITH sys_user AS (SELECT * FROM public.sys_user) SELECT * FROM sys_user`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 带引号的大写 CTE 别名同样被拦

- **GIVEN** 策略含保留前缀 `sys_`，输入 `WITH "SYS_USER" AS (SELECT 1 AS id) SELECT * FROM "SYS_USER"`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: 非保留 CTE 名的引用放行

- **GIVEN** 输入 `WITH recent AS (SELECT * FROM orders) SELECT * FROM recent`
- **WHEN** 判定
- **THEN** verdict=PASS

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
