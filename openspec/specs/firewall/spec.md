# firewall Specification

## Purpose

只读白名单防火墙：只认只读查询形态，拦截一切写操作与有副作用的调用——非只读根语句、任意深度的 SELECT INTO、任意深度的写节点（按取反分类，不靠点名）、任意深度的行锁子句、策略与方言默认禁止的函数。

## Requirements

### Requirement: 非只读根语句拦截

每条语句的类型 SHALL 属于只读类型；否则 SHALL 得到拦截类问题项，code 为 BLOCKED_ROOT，params 含语句类型名。

#### Scenario: 写语句被拦

- **GIVEN** 输入 `DELETE FROM t`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_ROOT，params 的语句类型为 delete

#### Scenario: 只读查询放行

- **GIVEN** 输入 `SELECT * FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 未识别命令被拦

- **GIVEN** 输入 `BEGIN` 或 `EXPLAIN SELECT 1`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_ROOT

#### Scenario: 各方言的写语句根均被拦

- **GIVEN** 方言分别为 `mysql`、`oracle`（已开启实验档）与 `duckdb`（已开启实验档），输入分别为 `REPLACE INTO t VALUES (1)`、`TRUNCATE TABLE t`、`COPY t TO 'x.csv'`
- **WHEN** 判定
- **THEN** 三者均 verdict=BLOCKED，code=BLOCKED_ROOT

#### Scenario: 括号包裹的写语句按根语句拦截

- **GIVEN** 输入 `(DELETE FROM t RETURNING *)`、`((DELETE FROM t RETURNING *))` 与 `(MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING)`
- **WHEN** 分别判定
- **THEN** 三者均 verdict=BLOCKED；语句类型照实记为 delete、delete 与 merge，问题清单各只有一项 code=BLOCKED_ROOT

#### Scenario: 括号包裹的 VALUES 同样被拦

- **GIVEN** 输入 `(VALUES (1), (2))` 与 `((VALUES (1)))`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_ROOT，params 的语句类型为 values

#### Scenario: 括号包裹的只读查询放行

- **GIVEN** 输入 `(SELECT * FROM t)`、`((SELECT 1))`、`(SELECT 1 UNION SELECT 2)` 与 `(TABLE t)`
- **WHEN** 分别判定
- **THEN** 四者均 verdict=PASS；语句类型依次为 subquery、subquery、set_operation、subquery，第四条的表引用含 t

### Requirement: SELECT INTO 拦截

查询语句中任意深度出现 INTO 子句（建表写操作，含临时表）时，SHALL 得到 code 为 BLOCKED_INTO 的拦截类问题项。

#### Scenario: SELECT INTO 被拦

- **GIVEN** 输入 `SELECT 1 INTO t FROM x`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_INTO

#### Scenario: 临时表与 CTE 内的 INTO 同样被拦

- **GIVEN** 输入 `SELECT * INTO TEMP TABLE t2 FROM x` 与 `WITH c AS (SELECT 1 INTO t2) SELECT * FROM c`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_INTO

#### Scenario: 集合运算分支与派生表内的 INTO 同样被拦

- **GIVEN** 输入 `SELECT 1 UNION SELECT * INTO t2 FROM x` 与 `SELECT * FROM (SELECT 1 INTO t2) d`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_INTO

#### Scenario: mysql 的 INTO 变量赋值同样被拦

- **GIVEN** 方言为 `mysql`，输入 `SELECT a INTO @va FROM t LIMIT 1`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_INTO

#### Scenario: 名称含 into 的普通查询放行

- **GIVEN** 输入 `SELECT into_flag FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 嵌套写节点拦截

语句内任意深度的查询体，凡不能归入只读三类的，SHALL 一律视为写节点，得到 code 为 BLOCKED_NODE 的拦截类问题项，params 含节点类型名。数据修改语句的已知形态——插入、更新、删除、合并——SHALL 全部覆盖，不依赖对语句种类的逐项点名。

#### Scenario: 数据修改 CTE 被拦

- **GIVEN** 输入 `WITH x AS (DELETE FROM t RETURNING *) SELECT * FROM x`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_NODE

#### Scenario: 藏在 CTE 与派生表内的合并语句被拦

- **GIVEN** 输入 `WITH c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *) SELECT * FROM c` 与 `SELECT * FROM (WITH c AS (MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING) SELECT * FROM c) d`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_NODE，params 的节点类型为 merge

#### Scenario: 集合运算分支内的写节点被拦

- **GIVEN** 输入 `SELECT 1 UNION ALL (WITH c AS (UPDATE t SET a = 1 RETURNING *) SELECT * FROM c)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_NODE

#### Scenario: 纯读子查询放行

- **GIVEN** 输入 `SELECT * FROM (SELECT * FROM t) s WHERE id IN (SELECT id FROM u)`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: 写语句里再嵌套写节点只报根语句一项

- **GIVEN** 输入 `INSERT INTO t SELECT * FROM (WITH c AS (DELETE FROM u RETURNING *) SELECT * FROM c) d`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，问题清单只有一项 code=BLOCKED_ROOT（根语句不是只读查询时，不另报其中的写节点）

#### Scenario: 藏在 EXISTS 与 IN 子查询里的写语句被拦

- **GIVEN** 输入 `SELECT * FROM t WHERE EXISTS (DELETE FROM t RETURNING *)` 与 `SELECT * FROM t WHERE a IN (WITH c AS (INSERT INTO t VALUES (1) RETURNING *) SELECT a FROM c)`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_NODE

### Requirement: 行锁子句拦截

查询的任意深度出现行锁子句（把查到的行锁住，事务结束前其他会话不能修改）时，SHALL 得到 code 为 BLOCKED_LOCK 的拦截类问题项，params 含锁的强度。行锁子句 SHALL 取自语法树里的结构化字段，SHALL NOT 依赖对文本写法的匹配。该规则属于判定规则而 SHALL NOT 归入策略清单，关闭方言默认 SHALL NOT 关闭它。

#### Scenario: 顶层行锁子句被拦

- **GIVEN** 输入 `SELECT * FROM t WHERE id = 1 FOR UPDATE`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_LOCK，params 的锁强度为 update

#### Scenario: 共享锁与跳过已锁行的写法同样被拦

- **GIVEN** 输入 `SELECT * FROM t FOR SHARE SKIP LOCKED`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_LOCK，params 的锁强度为 share

#### Scenario: 任意深度的行锁子句被拦

- **GIVEN** 输入 `WITH c AS (SELECT * FROM t FOR UPDATE) SELECT * FROM c`、`SELECT * FROM (SELECT * FROM t FOR UPDATE) d` 与 `SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u WHERE u.tid = t.id FOR UPDATE)`
- **WHEN** 分别判定
- **THEN** 三者均 verdict=BLOCKED，code=BLOCKED_LOCK

#### Scenario: mysql 的行锁子句同样被拦

- **GIVEN** 方言为 `mysql`，输入 `SELECT * FROM t WHERE id = 1 FOR UPDATE` 与 `SELECT * FROM t WHERE id = 1 FOR SHARE`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=BLOCKED_LOCK

#### Scenario: 关闭方言默认后仍然拦截

- **GIVEN** 策略关闭方言默认，输入 `SELECT * FROM t FOR UPDATE`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=BLOCKED_LOCK

#### Scenario: 解析器不认识的锁强度按解析失败拒绝

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM t FOR NO KEY UPDATE` 与 `SELECT * FROM t FOR KEY SHARE`；方言为 `mysql`，输入 `SELECT * FROM t LOCK IN SHARE MODE`
- **WHEN** 分别判定
- **THEN** 三者均不是 PASS，verdict=ERROR，code=PARSE_ERROR（这些写法数据库认得、解析器不认得；引擎不交出，方向与拦截相同）

#### Scenario: 名称含 update 的普通查询放行

- **GIVEN** 输入 `SELECT update_time FROM t ORDER BY update_time`
- **WHEN** 判定
- **THEN** verdict=PASS

### Requirement: 禁止函数拦截

语句任意位置（选择列表、条件、子查询、FROM 与 JOIN 中的表函数）调用禁止函数清单中的函数时，SHALL 得到 code 为 FORBIDDEN_FUNC 的拦截类问题项，params 含函数名。禁止函数清单由策略清单与方言默认清单合并而成。

#### Scenario: 嵌套位置的禁止函数被拦

- **GIVEN** 策略禁止 `pg_sleep`，输入 `SELECT * FROM t WHERE x IN (SELECT pg_sleep(1))`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC，params 的函数名为 pg_sleep

#### Scenario: 常规只读函数放行

- **GIVEN** 策略禁止 `pg_sleep`，输入 `SELECT count(*), max(created_at) FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: FROM 位置的表函数同样命中

- **GIVEN** 策略禁止 `dblink`，输入 `SELECT * FROM dblink('c', 'select 1') AS t(c int)`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC，params 的函数名为 dblink

#### Scenario: 嵌套在子查询里的表函数同样命中

- **GIVEN** 方言默认未关闭，输入 `SELECT * FROM t WHERE a IN (SELECT x FROM pg_read_file('/etc/passwd'))` 与 `SELECT * FROM pg_read_file('/etc/passwd') f`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=FORBIDDEN_FUNC，params 的函数名为 pg_read_file

#### Scenario: 方言默认清单拦截读文件函数

- **GIVEN** 未关闭方言默认，方言为 `mysql`，输入 `SELECT LOAD_FILE('/etc/passwd')`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

### Requirement: 函数名匹配保守折叠

函数名 SHALL 取末段与完整限定名，各段折叠为小写后与禁止清单比对；清单成员不含点号时与末段比对，含点号时与完整限定名比对，末尾带 `*` 时与末段名做前缀比对。带引号的函数名、带 schema 或包名限定的函数名，以及出现在 FROM 位置的表函数，SHALL 同样参与匹配。

#### Scenario: 带引号与带限定的函数名同样命中

- **GIVEN** 策略禁止 `pg_sleep`，输入 `SELECT "PG_SLEEP"(1)` 与 `SELECT pg_catalog.pg_sleep(1)`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 前缀成员与带限定的函数同样命中

- **GIVEN** 方言默认未关闭，方言为 `postgres`，输入 `SELECT pg_catalog.pg_ls_dir('/tmp')` 与 `SELECT * FROM pg_read_file('/etc/passwd')`
- **WHEN** 分别判定
- **THEN** 两者均 verdict=BLOCKED，code=FORBIDDEN_FUNC，params 的函数名为 pg_ls_dir 与 pg_read_file

#### Scenario: 带点号的清单成员按限定名命中

- **GIVEN** 方言为 `oracle`（已开启实验档），方言默认清单含 `utl_http.request`，输入 `SELECT UTL_HTTP.REQUEST('http://x') FROM dual`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 带点号的清单成员不误拦同名的未限定函数

- **GIVEN** 禁止清单只含 `utl_http.request`，输入 `SELECT request(a) FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS，不含 FORBIDDEN_FUNC 问题项

### Requirement: 全量输出且顺序确定

防火墙 SHALL 输出全部命中的问题项，不在中途停止；同一语句内防火墙各项的顺序固定为：非只读根、SELECT INTO、嵌套写节点、行锁子句、禁止函数。

#### Scenario: 多项命中全部输出

- **GIVEN** 输入 `WITH x AS (DELETE FROM t RETURNING *) SELECT pg_sleep(1) FROM x FOR UPDATE`，策略禁止 `pg_sleep`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，问题清单依次含 BLOCKED_NODE、BLOCKED_LOCK 与 FORBIDDEN_FUNC 三项
