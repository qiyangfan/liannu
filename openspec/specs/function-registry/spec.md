# function-registry Specification

## Purpose

内置函数登记表：每种方言的内置函数按「会不会改状态」分三类登记，来源可核对；在登记表之上提供严格模式——只放行已知纯粹的函数与调用方明确允许的函数。

## Requirements

### Requirement: 内置函数登记表

每种已登记方言 SHALL 有一份内置函数登记表，每条含函数名、类别与来源。类别 SHALL 为三种之一：`pure`（纯粹，同样输入同样结果且不改变任何状态）、`nondeterministic`（结果不确定但不改变状态）、`side_effecting`（改变状态、读写文件、访问网络或改变会话）。来源 SHALL 标明是官方目录生成、官方文档整理还是对照解析器推断。

#### Scenario: 有副作用的函数被登记为有副作用

- **WHEN** 查询 PostgreSQL 登记表中 `pg_sleep`、`nextval`、`pg_read_file` 的条目
- **THEN** 三者的类别均为 `side_effecting`

#### Scenario: 不确定但无副作用的函数单独成类

- **WHEN** 查询登记表中 `random` 的条目
- **THEN** 类别为 `nondeterministic`，不是 `side_effecting`

#### Scenario: 纯粹函数被登记为纯粹

- **WHEN** 查询 PostgreSQL 登记表中 `count`、`lower`、`md5` 的条目
- **THEN** 三者的类别均为 `pure`

#### Scenario: 每条都有来源

- **WHEN** 校验任一方言的登记表
- **THEN** 不存在来源为空的条目，否则校验失败

### Requirement: 严格模式只放行已知函数

策略把函数模式设为严格时，语句中任意位置调用不在下列范围之内的函数 SHALL 得到 FORBIDDEN_FUNC：登记表中类别为 `pure` 的函数；策略按名、按前缀、按所在 schema 明确允许的函数。类别为 `nondeterministic` 的函数在策略未显式允许时 SHALL 同样被拦。

#### Scenario: 严格模式拦下有副作用的函数

- **GIVEN** 严格模式，方言为 `postgres`，输入 `SELECT pg_sleep(1)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 严格模式默认拦下结果不确定的函数

- **GIVEN** 严格模式，方言为 `postgres`，输入 `SELECT random()`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 严格模式放行纯粹函数

- **GIVEN** 严格模式，方言为 `postgres`，输入 `SELECT count(*), lower(name) FROM t GROUP BY lower(name)`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 严格模式拦下不认识的函数

- **GIVEN** 严格模式，方言为 `postgres`，输入 `SELECT some_extension_function(1)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC，问题项的建议文本给出「在策略里按名或按 schema 允许」的做法

#### Scenario: 按 schema 放行用户自定义函数

- **GIVEN** 严格模式，策略允许 schema `app` 里的函数，输入 `SELECT app.my_udf(1)`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 策略显式允许结果不确定的函数

- **GIVEN** 严格模式，策略允许 `random`，输入 `SELECT random()`
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 默认模式行为不变

策略未设置函数模式、或设为默认时，函数判定 SHALL 与 001 的行为一致：只拦方言默认清单与策略清单里的函数，未列入清单的函数放行。

#### Scenario: 默认模式放行结果不确定的函数

- **GIVEN** 默认模式，方言为 `postgres`，输入 `SELECT random()`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 默认模式仍然拦下有副作用的函数

- **GIVEN** 默认模式，方言为 `postgres`，输入 `SELECT pg_sleep(1)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

### Requirement: 登记表可导出

引擎 SHALL 能按方言、按类别导出登记表，每条带来源与登记表版本号；导出内容 SHALL 与判定时生效的登记表一致。

#### Scenario: 导出有副作用的函数

- **GIVEN** 方言为 `postgres`，类别为 `side_effecting`
- **WHEN** 导出登记表
- **THEN** 得到一份结构合法的清单，含 `pg_sleep` 与 `nextval`，每条带来源，不含任何 `pure` 类别的函数

#### Scenario: 严格模式与导出一致

- **GIVEN** 严格模式与导出的 `pure` 函数清单
- **WHEN** 对清单里的每个函数构造一条调用语句并判定
- **THEN** 均不含 FORBIDDEN_FUNC 问题项

### Requirement: 登记表生成可复现

由官方目录生成的登记表（PostgreSQL）SHALL 由入库的生成器从官方数据文件产出；同一份官方数据文件与同一版生成器 SHALL 产出逐字节相同的登记表。人工分拣（把易变函数分成「不确定」与「有副作用」）SHALL 是一份入库的、带理由的清单。

#### Scenario: 重新生成结果一致

- **GIVEN** 已入库的官方数据文件与分拣表
- **WHEN** 运行生成器
- **THEN** 产出的登记表与已入库的登记表逐字节相同

#### Scenario: 分拣表每条有理由

- **WHEN** 校验人工分拣表
- **THEN** 每条都有非空的理由，否则校验失败
