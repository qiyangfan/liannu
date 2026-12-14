# schema-scope Specification

## Purpose

显式 schema 限定名的白名单校验：防止模型生成的 SQL 通过 `schema.table` 形态跨出调用方允许的 schema 范围。名字怎么比对由方言决定，两个方向都从安全的一侧出错。

## Requirements

### Requirement: 显式限定名须落在允许清单内

策略提供了允许的 schema 清单时，带两段限定名（schema.table）的表引用，其 schema SHALL 落在清单内，否则 SHALL 得到 code 为 CROSS_SCHEMA 的拦截类问题项，params 含该 schema。未限定名的引用与表函数 SHALL NOT 触发本规则。

#### Scenario: 允许清单内的限定名放行

- **GIVEN** 允许清单为 `tenant_a` 与 `public`，输入 `SELECT * FROM tenant_a.goods JOIN public.region USING (region_id)`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 清单外的限定名被拦

- **GIVEN** 允许清单为 `tenant_a`，输入 `SELECT * FROM tenant_b.goods`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA，params 的 schema 为 tenant_b

#### Scenario: 未限定名不受本规则影响

- **GIVEN** 允许清单为 `tenant_a`，输入 `SELECT * FROM goods`
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 空的允许清单拒绝全部限定名

策略提供了允许的 schema 清单但清单为空时，所有带 schema 限定的表引用 SHALL 得到 code 为 CROSS_SCHEMA 的拦截类问题项；未限定名的引用 SHALL NOT 受影响。

#### Scenario: 空清单拒绝限定名

- **GIVEN** 允许清单为空，输入 `SELECT * FROM tenant_a.goods`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA

#### Scenario: 空清单不拦未限定名

- **GIVEN** 允许清单为空，输入 `SELECT * FROM goods`
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 允许清单的比对按方言从严

与允许清单比对时，`postgres` 方言下未加引号的 schema SHALL 折叠为小写后比对、加引号的 SHALL 按原文比对；`mysql` 与实验档方言下 SHALL 一律按原文比对，不论是否加引号。策略清单本身 SHALL NOT 被折叠。

#### Scenario: postgres 未加引号的大写名按折叠匹配

- **GIVEN** 方言为 `postgres`，允许清单为 `tenant_a`，输入 `SELECT * FROM TENANT_A.goods`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: postgres 加引号的名按原文比对

- **GIVEN** 方言为 `postgres`，允许清单为 `tenant_ita`，输入 `SELECT * FROM "Tenant_Ita".t`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA

#### Scenario: mysql 不折叠大小写

- **GIVEN** 方言为 `mysql`，允许清单为 `tenant_a`，输入 `SELECT * FROM TENANT_A.goods`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA

#### Scenario: mysql 加反引号的名按原文匹配

- **GIVEN** 方言为 `mysql`，允许清单为 `tenant_a`，输入 ``SELECT * FROM `tenant_a`.goods``
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 三段及以上限定名拦截

带三段或更多限定名的表引用 SHALL 得到 code 为 CROSS_SCHEMA 的拦截类问题项，params 为首段名。

#### Scenario: 三段式被拦

- **GIVEN** 输入 `SELECT * FROM db.public.t`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=CROSS_SCHEMA，params 的 schema 为 db
