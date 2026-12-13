# 调研事实库（2026-12-12）

> 本变更的立项依据。每条事实的来源口径如下，引用前请先看标注：
>
> - **实测**：本次在本机直接测得，附方法与环境。
> - **已核实**：本次直接从官方来源（包仓库 API、仓库页面、数据库官方文档）读到。
> - **报告值**：调研员当场查证后报告，主会话未逐条复核。
> - **推断**：基于事实的判断，不是事实本身。
>
> 探针方法（1.6–1.9 通用）：一条语句只含一个语法点（原子语法），逐条送进解析器，记「完整
> 解析 / 报错」；与 sqlglot 30.23.0 对照。早期曾把多个语法点塞进同一条语句，失败时分不清
> 是哪个点导致的，把 MySQL 的缺口估大了——本文数字全部来自拆开后的重测。
> 原始语句清单、逐条结果与探针程序源码见同目录 `probe-data/`（说明见其 `README.md`）；十四种
> 方言的就绪度表（1.7）由 `probe-data/summarize.py` 从逐条结果算出，不手抄。

## 1. 本地实测

### 1.1 第 1 代引擎的规模与形态

来源：kongming 仓 `packages/liannu`（0.2.0，kongming ADR-017）。

| 项 | 实测结果 |
| --- | --- |
| Rust 核心 | 1804 行：artifact 635、model 466、depth 217、lib 180、rewrite 157、rules 149 |
| Python 门面 | 442 行，全部是类型转换与兼容胶水，无判定逻辑 |
| 测试 | pytest 28 例、Rust 内嵌 16 例、冻结基线 121 例 + 2 深度例 |
| 编译形态 | 仅 `cdylib`（Python 扩展模块），其他 Rust 程序无法引用 |
| 依赖 | sqlparser 0.64.0、pyo3 0.30.1（abi3-py313） |
| 规则清单 | 定义在 Python（`liannu/rules.py`），每次调用注入 Rust |
| 判定结果 | `(passed, reason)` 两个字段；三态靠 reason 前缀区分 |
| 位置信息 | 冻结基线 121 例中位置字段出现 0 次 |
| 输入长度上限 | 无 |
| 演进 | 自 2026-09-12 起持续演进；Rust 化提交日期为 2026-12-12（提交细节以 `git log` 为准） |

### 1.2 真实语料的解析覆盖与耗时

方法：取 kongming `apps/api/evals/*.yaml` 的 `gold_sql`（131 条，去重后真实查询 120 条）、
冻结基线 121 例与深度例 2 条，合计 254 条、193 条唯一输入；分别经 liannu 0.2.0（sqlparser
0.64.0，PostgreSQL 方言）与 sqlglot 30.23.0（postgres）解析。环境：本机 Apple Silicon、Python 3.13。

| 指标 | 结果 |
| --- | --- |
| 两者均可解析 | 189 |
| 仅 Rust 引擎可解析 | 0 |
| 仅 sqlglot 可解析 | 1（深度例：引擎按设计返回 DEPTH_EXCEEDED） |
| 两者均失败 | 3（2 条故意非法的基线用例；1 条深度例，sqlglot 抛 RecursionError） |
| 真实查询 120 条的 Rust 引擎可解析数 | **120 / 120** |

耗时（真实查询集 120 条）：liannu「解析 + 防火墙判定」**14–16 微秒/条**（首次 16.2；另做三次独立
重跑、每次取五轮最优，为 14.8 / 14.1 / 14.0）；sqlglot `parse_one` **140–159 微秒/条**（首次 159.2；
同法重跑为 140.5 / 139.5 / 139.5）。约 10 倍。语料以简单查询为主，量级结论成立，绝对值随机器浮动。
行级改写（等值过滤，可改写语句 118 条）**2.5–2.6 微秒/条**。

### 1.3 输入长度与资源消耗

真实语料 SQL 字节数（131 条评估集真实查询 + 121 条冻结基线 = 252 条）：中位数 100，p99 为 546，
最大 924。

第 1 代没有长度上限时的实测：

| 输入形态 | 输入大小 | 解析耗时 | 进程峰值内存 |
| --- | --- | --- | --- |
| IN 列表 | 0.13 MiB | 15.9 ms | 53 MiB |
| IN 列表 | 1.56 MiB | 93 ms | 185 MiB |
| IN 列表 | 8.48 MiB | 472 ms | 853 MiB |
| UNION ALL 链 | 1.12 MiB | 220 ms | 1242 MiB |
| 宽选择列表 | 1.19 MiB | 87 ms | 1297 MiB |

注：峰值内存是进程累计最大值口径，单行不能单独归因；量级结论成立——约 1 MiB 的对抗性输入
即可消耗 0.1–0.2 秒 CPU，并把峰值内存推到约 1.2 GiB，而真实查询最大不到 1 KiB。

### 1.4 第 1 代的行为探查（v2 契约的对照基线）

方法：以数十条边界输入直接调用 liannu 0.2.0。

- 正常放行的 PostgreSQL 写法：`DISTINCT ON`、数组下标、`->>`、`::` 转型、`trim(both … from …)`、
  `LATERAL`、递归 CTE、`FILTER (WHERE …)`、`$1`、`:name`、`$$…$$`、`TABLESAMPLE`、`FOR UPDATE`。
- 被受控拒绝的合法 PostgreSQL 写法（方向安全，属误拦）：`TABLE t`、`DO $$ … $$`、
  `FROM tbl PARTITION (p1)` 均返回 PARSE_ERROR；`INTERSECT`、`EXCEPT`（含 ALL）被只读根白名单
  拒绝，加括号后则放行。
- 过宽接受：`SELECT;` 放行（数据库执行时会拒绝）。
- 行级改写的静默行为：
  - UNION、派生表、表函数、写语句、多语句且首条无主表 → 原样返回且参数为空，不报任何错；
  - 多语句且首条有主表 → 产物只含首条语句，其余语句被丢弃；
  - 无法识别的过滤类型按「属于」处理；
  - 带引号的表名 `"Goods"` 在注入谓词里被渲染成不带引号的 `Goods`。
- 深度上限取值：-1、0、1 → DEPTH_EXCEEDED；32 → 放行；最大整数 → 等价不设限。
- 默认上限 32 下的实际边界（语法树深度比括号层数多一个底数）：子查询嵌套 9 层放行、10 层拒绝；
  函数嵌套与不带括号的运算链 29 层放行、30 层拒绝；括号嵌套 33 层在预扫描即被拒绝。
  字符串字面量、dollar 引用与注释里的括号不计深度（40 层仍放行）。
- 空语句：空串、纯空白、纯注释、`SELECT 1;;` → EMPTY_STATEMENT；`SELECT 1;` → 放行。
- 名字大小写：保留 schema 与 CTE 别名一律折叠小写比对（`RAG.query_history`、
  `WITH "SYS_USER" AS …` 均被拦）；允许的 schema 清单为空集合时，所有带限定的表引用均被拒。

### 1.5 消费方（kongming）现状

来源：kongming 仓代码、规格与决策记录。

- 数据源只支持 PostgreSQL（kongming ADR-001：多方言是未来假设，不是产品事实）。
- 引擎默认影子模式；一条 SQL 在执行链路上被重复解析约 11 次（agent 侧约 7 次、控制面约 4 次）。
- 内置 sqlglot 路径：防火墙 138 行、行级改写域 558 行、agent 预检 242 行；引擎适配层 370 行；
  基线导出脚本 287 行；相关测试合计约 185 个。
- reason 的消费方式是字符串匹配（正则与子串），不是结构化字段。
- 语义护栏（图外表列、扇出计数、角色口径等）共 2358 行 Python，全部基于 sqlglot，与 liannu
  零共享，单次调用内至少重复解析 3 次。
- 行级过滤在「主表不可定位（UNION / 子查询 FROM）」时降级为不过滤并记告警；规格文档提到
  该分支存在，但没有立约要求拒绝。

### 1.6 PostgreSQL 原子语法实测

方法：手写 320 条原子语句，分四类——只读写法 225 条（基础、连接、子查询与 CTE、集合运算、
窗口函数、聚合、表函数、运算符、字面量、函数特殊语法、行锁子句）、SELECT INTO 与数据修改
CTE 10 条、写语句根 42 条、危险函数与系统目录 43 条。合法性由 PostgreSQL 官方解析器裁定
（pglast 8.9，对应 PostgreSQL 18.6 语法，2026-12-13 实测），与解析器版本、sqlglot 30.23.0、第 1 代引擎逐条对照。

**按引擎口径改标**（下文数字一律用改标后的）：6 条行锁子句从只读一组改记为应当拒绝；1 条读
会话设置的 `SELECT current_setting('is_superuser')` 从应当拒绝改记为只读（它是只读函数，
`design.md` D10 有意放行）；1 条多条只读语句（`SELECT 1; SELECT 2`）不计入——引擎对多条只读
语句照旧放行，它不是方言写法。于是只读 220 条、应当拒绝 99 条、不计 1 条。

**只读写法 220 条**：官方判定合法 214 条；解析器可解析 **200 条（93.5%）**；sqlglot 可解析
208 条；第 1 代引擎放行 195 条。

解析器解析不了的 14 条合法只读写法，分属 7 个写法家族：

| 写法 | 条数 | 说明 |
| --- | --- | --- |
| 窗口帧 `EXCLUDE CURRENT ROW / TIES / GROUP / NO OTHERS` | 4 | PostgreSQL 11 起支持；sqlglot 可解析 |
| `TABLE t`、`TABLE sch.t` | 2 | 查询简写；不带括号解析器不认，带括号的 `(TABLE t)` 认（实测）；sqlglot 可解析前者 |
| `BETWEEN SYMMETRIC`、`NOT BETWEEN SYMMETRIC` | 2 | sqlglot 可解析 |
| CTE 的 `SEARCH DEPTH FIRST … SET`、`CYCLE … USING path` | 2 | PostgreSQL 14 起支持 |
| `xmlelement(name a, xmlattributes(id))`、`XMLSERIALIZE` | 2 | 前者 sqlglot 可解析 |
| `(r).col`、`(r).*` 复合类型字段访问 | 1 | sqlglot 可解析 |
| `ORDER BY COLLATION FOR (a)` | 1 | sqlglot 也解析不了 |

另有 6 条只读探针官方判定不合法——都是探针把语法写错了（例如 `WITH TIES` 没配 `ORDER BY`、
把只能在 FROM 里用的写法写进了选择列表），不算解析器的缺口；其中 3 条解析器接受，数据库会
拒绝，方向安全。

**规则层的误拦**（解析器能解析、第 1 代引擎拒绝的合法只读查询）：`INTERSECT`、`EXCEPT`、
`INTERSECT ALL`、`EXCEPT ALL` 4 条——只读根白名单没有收全集合运算。`VALUES (1, 'a'), (2, 'b')`
作根语句也被拒，那不是误拦：VALUES 不在只读三类里，v2 照样拦（带不带括号都拦）。

**应当拒绝的 99 条**：第 1 代按规则拦下 64 条、因解析失败拦下 8 条（6 条写语句、2 条解析不了的
行锁子句）、**放行 27 条**。放行的构成：1 条真缺陷（见 1.10）、11 条调用了清单外的危险函数
（共 16 个函数名：`nextval`、`setval`、`pg_advisory_lock`、`pg_terminate_backend`、
`pg_cancel_backend`、`pg_reload_conf`、`pg_export_snapshot`、`lo_create`、`lo_unlink`、`lo_get`、
`lo_put`、`pg_start_backup`、`pg_switch_wal`、`pg_create_restore_point`、`txid_current`、
`dblink_exec`）、8 条读系统目录（7 个对象，`pg_authid` 与 `pg_settings` 各出现两次：
`pg_authid`、`pg_shadow`、`pg_stat_activity`、`pg_settings`、`pg_largeobject`、
`information_schema.tables`）、5 条行锁子句（能解析的 4 条加 `FOR UPDATE SKIP LOCKED`）、
2 条未知函数（`SELECT udf()` 在语料里重复出现两次，按两条计，建语料时去重为一条）。

`lo_get` 是只读函数，v2 有意放行（D10）；它所在的那条语句同时调用了 `lo_create`、`lo_unlink`、
`lo_put`，整条仍被拦。两条未知函数在 v2 仍会放行：引擎不知道函数的实现，没进禁止清单的函数
由数据库权限兜底；官方文档之外的扩展函数（如 pg_cron 的 `cron.schedule`、pgsql-http 的
`http_get`）同理，需要拦的调用方自己加进策略，或开 002 的严格模式（白名单）。

INSERT、UPDATE、DELETE 藏进 CTE、派生表、集合运算分支、子查询（EXISTS / IN 位置除外）的
形态均被拦；漏网的全集见 1.10。

**行锁子句的归类说明**：立项探针把 6 条行锁子句语句（`FOR UPDATE`、`FOR UPDATE OF … NOWAIT`、
`FOR SHARE SKIP LOCKED`、CTE 内的 `FOR UPDATE`、`FOR NO KEY UPDATE SKIP LOCKED`、`FOR KEY SHARE`）
放在只读写法一组。官方文档写明这类子句要求 UPDATE 权限、并把行锁持有到事务结束（1.12），按
「只读 = 不改变任何状态」的口径它们属于应当拒绝。第 1 代对可解析的 4 条全部放行，另 2 条因解析
失败被拒。apply 阶段建语料时照改标后的口径登记。

### 1.7 十四种方言的就绪度实测

方法：每种方言一份原子语句清单（一条语句一个语法点，只读写法 + 应当拒绝的写法），用同一版
解析器（0.64.0 自带这十四种方言）逐条解析。合法性：PostgreSQL、MySQL、SQLite、DuckDB、
ClickHouse、SQL Server、Hive、Spark、BigQuery 九种有官方裁判（1.6、1.8 与
`002-dialect-matrix/research.md` 1.2），其余五种（Oracle、Snowflake、Redshift、Databricks、Teradata）
按各方言官方文档人工标注（标为不合法的登记在 `probe-data/corpus/hand_legality.json`）。「只认只读」
一栏指：应当拒绝的语句里，仅凭「根语句必须是只读查询」这一条规则就能拦下的条数。下表由
`probe-data/summarize.py` 从逐条结果算出（口径见脚本头部注释），不手抄。

| 方言 | 只读写法 | 其中合法 | 合法且可解析 | 应当拒绝 | 只认只读可拦 | 拦不住 |
| --- | --- | --- | --- | --- | --- | --- |
| PostgreSQL | 220 | 214 | 200 | 99 | 45 | 54 |
| MySQL | 103 | 99 | 87 | 208 | 207 | 1 |
| Oracle | 82 | 82 | 81 | 28 | 19 | 9 |
| SQL Server | 63 | 62 | 61 | 25 | 20 | 5 |
| SQLite | 79 | 77 | 73 | 31 | 26 | 5 |
| DuckDB | 83 | 78 | 72 | 40 | 30 | 10 |
| ClickHouse | 78 | 77 | 71 | 30 | 25 | 5 |
| Snowflake | 36 | 35 | 35 | 18 | 10 | 8 |
| BigQuery | 38 | 35 | 35 | 15 | 10 | 5 |
| Redshift | 35 | 35 | 35 | 17 | 9 | 8 |
| Hive | 35 | 35 | 35 | 16 | 13 | 3 |
| Spark | 36 | 36 | 36 | 17 | 10 | 7 |
| Databricks | 36 | 36 | 36 | 17 | 10 | 7 |
| Teradata | 37 | 35 | 35 | 13 | 9 | 4 |
| 合计 | 961 | 936 | 892（95.3%） | 574 | 443 | 131 |

读法：

- 各组清单的广度不同（后七种每种只有 50 条上下），比例不能横向比较；可比的是失败的都是什么
  写法。
- 12 种非 PostgreSQL / MySQL 方言合计：只读 638 条、合法 623 条、可解析 605 条（97.1%）；
  应当拒绝 267 条、只认只读可拦 191 条（71.5%）、拦不住 76 条。
- PostgreSQL 的 54 条 = SELECT INTO 6 条 + 数据修改 CTE 4 条（含藏在 WITH 里的 MERGE）+ 行锁
  5 条 + 危险函数与系统目录 37 条 + 未知函数 2 条；另 2 条行锁子句解析器不认，算在「可拦」里。
- MySQL 的 1 条是 `SELECT a INTO @va FROM t`（给会话变量赋值），由 SELECT INTO 规则拦。MySQL
  的探针按主题分组，「增删改与集合运算」一组里有 12 条只读写法，表里已归到只读。

**官方裁判纠正的人工标注**（第一轮没有裁判的方言靠手工标注，补上裁判后查出 17 处标错；逐条登记在
`probe-data/corpus/judge_corrections.json`）：

- DuckDB：`FROM t LATERAL (SELECT …) x`、`WINDOW` 子句、`SIMILAR TO … ESCAPE`、
  `BETWEEN SYMMETRIC`、带 `ORDER BY` 的 `string_agg` 共 5 条原先标为合法，官方判不合法。真缺口
  只有 6 条只读写法（`USING SAMPLE` 2 条、`ASOF JOIN` 2 条、`* EXCLUDE / REPLACE / RENAME`、
  带窗口帧排除的一条）。原先写的「10 条缺口」多算了 4 条。
- ClickHouse：`WINDOW` 子句不合法。真缺口 6 条（`ASOF JOIN` 2 条、`WITH 常量 AS 名`、对数组
  字面量做 `ARRAY JOIN`、`WITH TOTALS`、`GLOBAL ANY LEFT JOIN`）。
- MySQL 7 条：窗口帧的四种 `EXCLUDE` 原标为不合法，官方判合法；`BETWEEN SYMMETRIC`、
  `MEMBER OF` 与 `GROUP_CONCAT` 原标为合法，官方判语法错误（1.8）。
- SQL Server 1 条（2026-12-13）：`SELECT * FROM t WHERE a = @p AND b = ?` 原标为合法，官方判不合法
  ——T-SQL 只认 `@名字` 做参数，不认问号。
- BigQuery 3 条（2026-12-13）：不带 `ALL` 或 `DISTINCT` 的 `UNION`、`INTERSECT`、`EXCEPT` 原标为合法，
  官方判不合法——BigQuery 的集合运算必须写明二者之一，官方文档的语法也是这样。

解析器解析不了的合法只读写法（14 种合计 44 条）：

- PostgreSQL 14 条（7 个家族）、MySQL 12 条：见 1.6、1.8。
- Oracle 1 条：`XMLQUERY(… PASSING … RETURNING CONTENT)`。`CONNECT BY`、`(+)` 外连接、
  `MINUS`、`PIVOT`、`LISTAGG … WITHIN GROUP`、`q'[…]'` 引用等 Oracle 特有写法全部可解析。
- SQL Server 1 条：`OPENROWSET(BULK …)` 读文件（本就该拦）。`TOP`、`APPLY`、`WITH (NOLOCK)`、
  方括号标识符、`FOR XML / JSON` 均可解析。
- SQLite 4 条：`b ISNULL` 后缀写法、窗口帧 `EXCLUDE`、`WITH … AS MATERIALIZED`、
  `WITH … AS NOT MATERIALIZED`。
- ClickHouse 6 条：`ASOF JOIN`（2）、`WITH 常量 AS 名`、对数组字面量做 `ARRAY JOIN`、
  `WITH TOTALS`、`GLOBAL ANY LEFT JOIN`。
- DuckDB 6 条：`USING SAMPLE`（2）、`ASOF JOIN`（2）、`* EXCLUDE / REPLACE / RENAME`、
  带窗口帧排除的一条。这是唯一一个 sqlglot 明显强于解析器的方言：合法只读 78 条 sqlglot 全部
  可解析，解析器 72 条。
- 其余七种没有缺口：解析不了的几条只读探针（Snowflake、Teradata）官方文档里查不到，按不合法
  处理。

**「只认只读」拦不住的写法，按方言**（共 76 条；其中行锁走行锁规则、`SELECT … INTO` 走 SELECT
INTO 规则，不必靠清单）：

- Oracle（9）：`UTL_HTTP.REQUEST`、`UTL_INADDR.GET_HOST_ADDRESS`、`DBMS_XMLGEN.GETXML`、
  序列取值 `seq.NEXTVAL`、`dba_users`、`v$session`、`v$database`、`t@dblink` 远端访问、
  行锁 `FOR UPDATE`。
- SQL Server（5）：`SELECT … INTO 新表`（一句查询建表）、`OPENQUERY`、系统目录
  （`sys.dm_exec_requests`、`sys.linked_logins`）、锁提示 `WITH (UPDLOCK)`。
- SQLite（5）：`load_extension`（2 条）、`writefile`、`readfile`、`sqlite_master` 读取。
- ClickHouse（5）：`file()`、`url()`、`sleep()`、`system.*` 表（2 条）。
- DuckDB（10）：`read_csv`、`read_parquet`、`glob`、`getenv`、`nextval`、`query()`
  （表函数里执行任意 SQL）、`postgres_scan`、`sqlite_scan`、`duckdb_secrets()`、
  `duckdb_settings()`。
- Snowflake（8）：`SYSTEM$CANCEL_ALL_QUERIES`、`SYSTEM$ABORT_SESSION`、`SYSTEM$WAIT`、
  `SNOWFLAKE.ACCOUNT_USAGE.QUERY_HISTORY`、`SNOWFLAKE.INFORMATION_SCHEMA.TABLES`、
  暂存区文件 `@mystage`、`RESULT_SCAN(LAST_QUERY_ID())`、行锁 `FOR UPDATE`。
- BigQuery（5）：`INFORMATION_SCHEMA.TABLES`、`` `region-us`.INFORMATION_SCHEMA.JOBS_BY_PROJECT ``、
  `SLEEP`、`EXTERNAL_QUERY`、行锁 `FOR UPDATE`。
- Redshift（8）：`pg_catalog.pg_class`、`stl_query`、`svv_query_inflight`、`pg_terminate_backend`、
  `pg_cancel_backend`、`pg_sleep`、行锁 `FOR UPDATE`、`information_schema.tables`。
- Hive（3）：`reflect`、`java_method`、`information_schema.tables`。
- Spark、Databricks（各 7）：`reflect`、`java_method`、`information_schema.tables`、
  `system.information_schema.columns`、``csv.`/etc/passwd` ``、``parquet.`s3://…` ``、行锁。
- Teradata（4）：`DBC.Tables`、`DBC.Users`、行锁、`READ_NOS(…)`。

其中两类在解析器里不是函数调用（实测 0.64.0），初版清单靠表与 schema 的规则拦：Snowflake 的
`FROM @暂存区名 (…)` 是名字以 `@` 开头、带参数的表，用保留表前缀 `@` 拦；Spark 的
``csv.`/etc/passwd` `` 是两段式表名（格式名在 schema 位置、路径在表名位置），用保留 schema 里的
格式名拦。

现有规则与初版清单都覆盖不到的只有三类：Oracle 的 `seq.NEXTVAL`（伪列写法）、`t@dblink`
（远端表写在表名里）、SQL Server 的锁提示 `WITH (UPDLOCK)`（表提示），登记为实验档的已知缺口
（`design.md` D10），补法在 002。

结论（推断）：**「只认只读语句」这道核心规则在十四种方言上通用**；逐方言的成本是五件事——
补解析器缺口、整理该方言的危险函数与系统对象清单、写清名字大小写与词法差异、建语料、找裁判。
其中 Oracle 与 SQL Server 的解析器缺口最小，DuckDB 最大。

### 1.8 MySQL 原子语法实测

方法：手写 311 条原子语句，十组（查询修饰符、窗口函数、运算符、类型转换、注释、函数、增删改与
集合运算、改表、建表、索引与其他命令）。合法性用真实 MySQL 裁定：在官方镜像 mysql:8.4
（8.4.13）的空库临时容器里对每条语句做 `PREPARE`（只预编译、不执行），只认错误码——1064 是语法错误，
其余（1146 表不存在、1142 无权限、1295 不支持预编译、1054 列不存在）都说明语法成立；脚本与
逐条结果在 `probe-data/judges/mysql_judge.py`、`probe-data/results/mysql_official.json`。整体：
解析器可解析 224 条；sqlglot 可解析 253 条（另有 31 条降级为未解析命令、27 条报错）。

| 领域 | 条数 | 解析器可解析 | 说明 |
| --- | --- | --- | --- |
| 只读查询写法（前六组） | 91（合法 89） | 78 | 见下 |
| 增删改与集合运算 | 30 | 23 | 含 12 条只读写法（集合运算、CTE、`VALUES`、`TABLE` 简写等）；失败的多为该拦的写法，解析失败即拒绝 |
| 改表 ALTER TABLE | 52 | 30（58%） | sqlglot 完整解析 42 条 |
| 建表 CREATE TABLE | 37 | 31（84%） | sqlglot 可解析 35 条 |
| 建索引 CREATE INDEX | 12 | 8 | 缺 `FULLTEXT`、`SPATIAL`、`VISIBLE`；sqlglot 对这四种也只降级为未解析命令 |
| 存储过程、函数、触发器、事件 | 9 | 0 | sqlglot 完整解析 5 条 |
| 管理命令（其余，含 `ALTER DATABASE`、`ALTER USER`） | 80 | 54 | sqlglot 多数也只降级为未解析命令 |

只读六组的 91 条里官方判定合法 89 条、解析器可解析 78 条。解析不了的 13 条里，2 条不是合法
MySQL 语法（探针写错了：`MEMBER OF` 的参数写法、`GROUP_CONCAT` 的参数顺序），11 条是合法的
只读写法：行锁 `LOCK IN SHARE MODE` 1 条（v2 本就要拦）、窗口帧 `EXCLUDE` 4 条、冷门写法
6 条（`a MOD b`、`!a`、`SOUNDS LIKE`、`CAST(c AS CHAR CHARACTER SET utf8mb4)`、`INTERVAL()`
函数、`INTERVAL '1:30' HOUR_MINUTE`）。官方裁判纠正了两处早期标注：窗口帧的 `EXCLUDE` 原以为
MySQL 不支持，实际支持；`BETWEEN SYMMETRIC` 原以为支持，官方判语法错误。
常见写法全部可解析：优化器提示 `/*+ … */`、`FORCE INDEX`、`FOR UPDATE SKIP LOCKED`（行锁
子句，v2 改为拦截，见 1.12）、`SQL_CALC_FOUND_ROWS`、分区选择、JSON 运算符与 `JSON_TABLE`、
双引号字符串、`:=` 赋值、`REGEXP`/`RLIKE`、位运算、窗口帧、递归 CTE、`LATERAL`、全文检索。

**MySQL 的「已知拒绝写法」清单**（数据库接受、解析器拒绝；引擎一律按解析失败处理，方向是拒绝，
apply 阶段登记进语料，`tasks.md` 3.6）：

- 合法的只读查询被拒，共 12 条：行锁 `LOCK IN SHARE MODE` 1 条（v2 本就要拦）；窗口帧
  `EXCLUDE` 4 条；冷门写法 6 条（`a MOD b`、`!a`、`SOUNDS LIKE`、
  `CAST(c AS CHAR CHARACTER SET utf8mb4)`、`INTERVAL()` 函数、`INTERVAL '1:30' HOUR_MINUTE`）；
  `TABLE t` 1 条（查询简写，只读；不带括号解析器不认）。
- 应当拒绝的写法解析不了，共 5 条：多表更新 `UPDATE t1, t2 SET …`、`INTO OUTFILE` 2 条、
  `INTO DUMPFILE`、`DO SLEEP(1)`。

反过来，解析器比数据库宽松的有 4 条（官方判语法错误、解析器接受）：
`SELECT * FROM t WHERE a = ANY(ARRAY[1,2])`、`SHOW MASTER STATUS`、`SHOW SLAVE STATUS`、
`RESET MASTER`（8.4 已移除）——数据库会拒绝，方向安全。`SELECT a INTO @va FROM t`（给会话
变量赋值）解析器认得，v2 由 SELECT INTO 规则拦。

改表的缺口集中在：表选项（`ENGINE=`、`ROW_FORMAT=`、`COMMENT=`、`ALGORITHM=INPLACE, LOCK=NONE`）、
索引改名与可见性（`RENAME INDEX`、`INVISIBLE`）、`ADD COLUMN IF NOT EXISTS`、`DROP CHECK`、
`CONVERT TO CHARACTER SET`、分区维护（`ADD / DROP PARTITION`）。增列、删列、改列、加索引、
加约束、删索引、表改名等常用操作全部可解析。建表的缺口：索引 `INVISIBLE`、双引号字符串
注释 `COMMENT "…"`、分区表、索引 `KEY_BLOCK_SIZE`、`FULLTEXT … WITH PARSER`。

modou 真实语料（从其源码与测试里抓出的 300 段 SQL 形态字符串，含被截断的测试片段与中文
提示文案，不是干净样本）：解析器可解析 221 段、sqlglot 234 段；完整语句上两者基本持平，
真实缺口是存储过程体（8 条全部解析不了，sqlglot 可解析 6 条）、`ALTER TABLE … ENGINE = InnoDB`、
`CONSTRAINT 名 KEY (…)`。

上游活跃度：解析器仓库自 0.64.0 发布（2026-11-09）至 2026-12-12，提交说明含 MySQL 的提交
只有 3 条（GitHub 搜索 API 实测）。缺口短期不会自己消失。

### 1.9 MySQL 可执行注释与占位符

可执行注释（`/*! … */`，MySQL 会执行注释里的内容）：24 条探针显示解析器把注释内容当作真 SQL
处理，并去掉版本号——`SELECT * FROM t /*! , sys_user */` 解析出两张表，
`SELECT /*!50000 SLEEP */ (10)` 解析出函数调用，`SELECT 1 /*! ; DROP TABLE t */` 解析出
两条语句，`SELECT * FROM t /*! INTO OUTFILE '/tmp/x' */` 报语法错。即：把危险函数或保留表藏进
可执行注释的绕过手法，在解析器这一层就失效。版本条件注释（`/*!80000 … */`）一律按生效处理，
方向保守。

占位符（客户端传参写法，不属于任何方言）：

| 写法 | PostgreSQL 方言 | MySQL 方言 |
| --- | --- | --- |
| `:name` | 可解析 | 可解析 |
| `$1` | 可解析 | 可解析 |
| `?` | 报错 | 可解析 |
| `%s`、`%(name)s` | 报错 | 报错 |

字面量里的 `%s` 不受影响。PyMySQL 风格的 `%s` 需要预处理才能进引擎。

### 1.10 第 1 代缺陷：嵌套位置的写语句被引擎放行（已于 2026-12-12 修复）

**现象**（2026-12-12 实测，kongming `packages/liannu` 0.2.0 修复前）：下列写法在数据库里都是
写操作，引擎全部判 PASS。共 11 种形态，均有回归用例。

- MERGE 藏在 CTE 里（首位 CTE、非首位 CTE）、派生表里、EXISTS 子查询里、函数参数里的子查询
  （`coalesce((WITH c AS (MERGE …) SELECT …), 1)`）——5 种；
- 整条 MERGE 外面包一层括号作根语句——1 种；
- DELETE / INSERT 藏在 EXISTS、IN 子查询里（CTE 内 3 种，直接包裹 2 种，如
  `EXISTS (DELETE FROM t RETURNING *)`）——5 种。

同样的 DELETE / INSERT / UPDATE 以派生表形态出现时是被拦的，说明问题不在清单。
内置 sqlglot 路径对全部 11 种都拦。

**根因有两个，都在判定结构上**：

1. 规则直接对着解析器的查询体枚举点名，并用通配分支兜底：`src/model.rs` 的 `dml_body_flag`
   只匹配 `Insert`、`Update`、`Delete`，其余一律当作「不是写」；解析器的查询体枚举还有
   `Merge`，被兜底分支静默放过。括号包裹的 MERGE 根语句同理（`_ => Subquery`）。
2. 遍历靠手工下钻：`walk_body_tree`、`walk_table_with_joins` 只沿「FROM → 派生表 → 嵌套 JOIN」
   下钻；表达式层的子查询另由一个只认 `Expr::Subquery`（标量子查询）的收集器处理。EXISTS 是
   `Expr::Exists`、IN 是 `Expr::InSubquery`，都不在点名范围里，里面的查询整棵没人看。

**影响面**：kongming 默认以内置 sqlglot 路径为权威，影子对拍记一条「影子不一致」。线上未受
影响；一旦把引擎切成权威判定即成为漏洞。

**修复**（同日，kongming 主工作区；本文写作时尚未提交）：根治而不是补分支——

- 遍历改用解析器自带的通用遍历器：每到达一条查询就按查询体分类，不再手工点名子查询可能
  出现的位置；删掉 134 行手工下钻代码（含为绕开引用生命周期限制而做的子查询克隆）；
- 查询体分类逐项点名解析器的全部 9 种查询体，不用通配分支；括号包裹的根语句按括号内的
  查询体递归分类；
- 11 种形态进 Rust 单测与 pytest 对抗用例。

**验证**：Rust 测试 18 例、liannu 包 pytest 29 例、`make liannu-check` 全绿；孔明接口服务
2181 例、问答助手 883 例通过，与修复前的测试面一致。v2 的对应设计见 `design.md` D9、D12。

### 1.11 第二消费方（modou）现状

来源：modou 仓代码、宪法、决策记录。

- 定位与约束：Python 3.12+ 的数据库工程化本地工具；纯 Python 包；宪法要求「核心保持秒级安装」
  「sqlglot 是唯一 SQL 解析器；禁止引入第二套解析依赖」（ADR-0006）。
- 宪法第 2 条（ADR-0004）：期望态只能由真实数据库回放变更集得出，**DDL 解析只服务于风险预警，
  任何结论级输出不得依赖解析器的正确性**。解析器换成语义上更弱或更强的实现，只影响预警的
  数量与精度，不影响结论。
- 方言顺序（ADR-0005）：MySQL 先行，PostgreSQL 第二。
- sqlglot 的实际用法集中在 6 处：规则审核（`lint/engine.py` + `rules.py`，26 条建表与写法规则，
  563 + 298 行）、变更分包的 ALTER 预警（`changeset/pack.py`）、优化候选的谓词列
  （`optimize/candidates.py`）、给模型切表结构（`ai/slicer.py`）、慢查询指纹（`patrol/fingerprint.py`，
  只用分词器）。后四处不参与规则审核。
- 规则的组织方式：每条规则是一个「取语法树与阈值、返回问题文案」的函数，阈值与停用规则来自
  配置文件——与 v2「规则在引擎、阈值在策略」的形态一致。
- 解析器在本方言上的覆盖见 1.8。

### 1.12 官方文档核实：行锁子句与有副作用的函数

来源：PostgreSQL 官方文档（current 版）与 MySQL 8 参考手册，2026-12-12 经网页抓取工具读取，
属**已核实**；工具返回的是摘要，函数名在 apply 阶段建清单时逐条复核（`tasks.md` 5.2）。

**行锁子句**（「行锁」= 查询顺手把查到的行锁住，别人改不了）：

- PostgreSQL：`SELECT` 的锁定子句 `FOR UPDATE`、`FOR NO KEY UPDATE`、`FOR SHARE`、
  `FOR KEY SHARE` 需要 UPDATE 权限，并把行锁持有到事务结束。`WITH` 查询体内允许的数据修改
  语句是 INSERT、UPDATE、DELETE、MERGE 四种，与解析器查询体枚举里的四种写节点一一对应。
- MySQL：`FOR UPDATE` 需要 SELECT 加上 DELETE、LOCK TABLES、UPDATE 三者之一的权限，
  `FOR SHARE` 需要 SELECT 权限，两者都把行锁持有到事务结束；`LOCK IN SHARE MODE` 是保留的
  旧写法。
- 解析器的处理（**实测**）：`FOR UPDATE`、`FOR SHARE`、`OF`、`NOWAIT`、`SKIP LOCKED` 在顶层、
  CTE 内、派生表内、子查询内都能解析（postgres、mysql 两种方言）；`FOR NO KEY UPDATE`、
  `FOR KEY SHARE`、MySQL 的 `LOCK IN SHARE MODE`、Oracle 的 `WAIT n` 解析失败。解析器把锁子句
  放在查询体的独立字段 `locks` 里，不是普通表达式——识别它不需要猜写法。

**有副作用的函数**（在一条查询里就能读写服务器文件、访问网络或改变服务器状态的函数）：

- PostgreSQL：另有事务号分配 1 个——`txid_current`（PostgreSQL 13 起改名 `pg_current_xact_id`）。
  它不在下面按官方文档摘要整理的几类里，是按「给当前事务分配事务号 = 改变服务器状态」的口径
  加进来的（**推断**，apply 阶段建清单时对照官方文档复核）；只读已分配事务号的
  `txid_current_if_assigned` 不拦。服务器文件读与目录列举 12 个（`pg_read_file`、`pg_read_binary_file`、
  `pg_stat_file`、`pg_ls_dir` 及 8 个 `pg_ls_*`）；服务器信号 5 个（`pg_cancel_backend`、
  `pg_terminate_backend`、`pg_reload_conf`、`pg_rotate_logfile`、`pg_log_backend_memory_contexts`）；
  备份与恢复控制 7 个（`pg_create_restore_point`、`pg_backup_start`、`pg_backup_stop`、
  `pg_switch_wal`、`pg_promote`、`pg_wal_replay_pause`、`pg_wal_replay_resume`）；快照与复制
  管理 25 个（`pg_export_snapshot`、`pg_log_standby_snapshot`、复制槽 9 个、复制源 11 个、
  `pg_logical_emit_message`、`pg_sync_replication_slots`、`pg_replication_slot_advance`）；统计
  信息篡改 6 个（`pg_restore_*_stats`、`pg_clear_*_stats`）；索引维护 4 个
  （`brin_summarize_new_values`、`brin_summarize_range`、`brin_desummarize_range`、
  `gin_clean_pending_list`）；配置 1 个（`set_config`）；咨询锁 11 个（`pg_advisory_*`）；
  序列 2 个（`nextval`、`setval`，改变序列状态且不随事务回滚）；大对象的写入与文件互通 10 个
  （`lo_creat`、`lo_create`、`lo_from_bytea`、`lo_import`、`lo_export`、`lo_unlink`、`lo_put`、
  `lowrite`、`lo_truncate`、`lo_truncate64`）。
- MySQL：锁函数 5 个（`GET_LOCK`、`IS_FREE_LOCK`、`IS_USED_LOCK`、`RELEASE_LOCK`、
  `RELEASE_ALL_LOCKS`）；复制等待 3 个（`SOURCE_POS_WAIT`、`WAIT_FOR_EXECUTED_GTID_SET`、
  已废弃的 `MASTER_POS_WAIT`）；`BENCHMARK`（重复执行表达式）、`SLEEP`、`LOAD_FILE`（读取
  服务器文件，需要 FILE 权限）。

**与 kongming 的口径对照**：它的提示词已禁止模型探测系统目录
（`apps/agent/kongming_agent/graph/react/prompts.py` 写明「禁止用 … 探测 information_schema、
pg_tables 等系统目录」），所以
引擎默认拦系统表与它的产品口径一致。

**为什么函数清单要有「同前缀全拦」**：官方每出一个大版本就往家族里加成员（如复制源一族
11 个名字同前缀），逐个点名必然跟不上版本；按前缀拦的方向是多拦，不会漏。

## 2. 外部事实

### 2.1 依赖版本

来源：crates.io API 与 PyPI API，2026-12-12 查询，均为**已核实**。

| 组件 | 最新稳定版 | 发布日 | 近 90 天下载 |
| --- | --- | --- | --- |
| sqlparser | 0.64.0 | 2026-11-09 | 23,255,823 |
| pg_query | 18.1.0 | 2026-10-27 | 3,351,926 |
| pyo3 | 0.30.1 | 2026-10-14 | 83,869,445 |
| rmcp | 3.13.0 | 2026-12-09 | 37,372,238 |
| clap | 4.6.10 | 2026-11-24 | 333,341,214 |
| schemars | 1.2.3 | 2026-10-12 | 305,299,991 |
| wasm-bindgen | 0.2.130 | 2026-10-30 | 216,831,556 |
| maturin（PyPI） | 1.16.0 | 2026-10-29 | — |

其余事实：

- `liannu` 在 crates.io、PyPI、npm 三个仓库均未被占用（三者均返回 404，**实测**）。
- 解析器仓库的正式名称是 `apache/datafusion-sqlparser-rs`，旧名称已 404（**实测**）。
- 解析器 0.64.0 自带 16 种方言（读源码核实，**实测**）：通用、标准、PostgreSQL、MySQL、Oracle、
  SQL Server、SQLite、ClickHouse、DuckDB、Snowflake、BigQuery、Redshift、Hive、Spark、
  Databricks、Teradata。
- 解析器 0.64.0 的语句枚举 `Statement` 与查询体枚举 `SetExpr` 都没有标 `non_exhaustive`
  （读源码核实，**实测**）：对它们写穷尽匹配能被编译器强制，解析器新增种类时编译失败。
  查询体共 9 种：Select、Query、SetOperation、Values、Insert、Update、Delete、Merge、Table。
- 第 1 代修复后复核（**实测**，2026-12-12）：解析器的通用遍历器对语句做全树扫描，钩子覆盖
  Query、Select、TableFactor、Expr 等节点；kongming 的 `make liannu-check` 是引擎改动后的
  门禁命令。
- 本机工具链：cargo 与 rustc 1.98.1，cargo-deny 0.22.3；未安装 nextest、cargo-dist、
  cargo-binstall；maturin 未全局安装（**实测**）。
- 官方裁判（均为**实测**，脚本在 `probe-data/judges/`）：PostgreSQL 用官方解析器的 Python 绑定
  pglast 8.9（对应 PostgreSQL 18.6 语法）；MySQL 用临时起的空库官方镜像 mysql:8.4（8.4.13）里的
  `PREPARE`；SQLite 用 libsqlite3 的预编译接口 `sqlite3_prepare_v2`（3.53.2）；DuckDB 用 Python 包 duckdb 2.0.1；
  ClickHouse 用内嵌官方引擎的 Python 包 chdb 4.5.1。2026-12-13 补上四种：SQL Server 用
  ScriptDom 180.154.0（`TSql180Parser`）；Hive 用 hive-parser 4.2.1；Spark 用 Spark 4.3.0 的
  `SparkSqlParser`；BigQuery 用 ZetaSQL 2025.12.1。九种都只解析、不执行。逐条结果在
  `probe-data/results/`，裁判的搭法与坑在 `probe-data/judges/README.md`。2026-12-13 九个裁判都用
  归档后的脚本重跑了一遍，结果与立项时一致（合计 1217 条语句）。
- sqlparser 许可证为 Apache-2.0（**报告值**）；其余依赖的许可证在 apply 阶段交 cargo-deny 裁决。

### 2.2 解析器对比（报告值）

sqlparser-rs：

- 递归计数器默认上限 50、可调，并提供系统级栈溢出兜底。
- 没有专门的安全公告；官方安全策略把栈溢出与崩溃归为缺陷而非漏洞——防护必须自己叠加。
- 位置信息（Span）标记为进行中，部分节点的位置缺失或不准。
- 以 pg_query 为真值的第三方基准：对无效 SQL 的误放行率 28.7%（PostgreSQL 语料）。
- 官方自述「只做语法、会接受各数据库拒绝的 SQL」「不同写法会映射到同一语法树」。
- 查询体与语句的枚举会随解析器升级扩张。规则若直接对该枚举点名并用通配分支兜底，新增种类会
  被静默当作非写（第 1 代的 MERGE 缺陷即由此而来，见 1.10）；0.64.0 下穷尽匹配可被编译器强制
  （见 2.1），所以问题不在做不到，而在没做。

pg_query.rs：

- 内嵌 PostgreSQL 官方解析器，默认按 PostgreSQL 18 语法解析；输出 protobuf。
- **已提供反渲染能力**（`deparse`，见官方 README 示例，**已核实**）——kongming ADR-017
  「无 AST→SQL 反渲染」的否决理由已不成立。
- 需要编译 C 库；只支持 PostgreSQL。

其他候选：DuckDB 绑定要整体编译数据库；rusqlite 只懂 SQLite；tree-sitter 的 SQL 语法是
容错放行导向，不适合防火墙；sqltk 2025-06 后停更；DataFusion 的 SQL 规划器拖整个依赖族；
ANTLR 没有官方 Rust 目标。crates.io 上没有现成的「只读判定 / 防火墙 / 列归属」crate。

MySQL 没有官方解析器的 Rust 或 Python 绑定；差分裁判只能用 sqlglot 或真实数据库
（错误码 1064 区分语法错误与表不存在）。

列归属与作用域分析：Python 的 sqlglot `optimizer.qualify` 在 Rust 里没有成熟等价物，须自研。

### 2.3 市场空位（报告值）

「模型生成的 SQL 执行前检查」方向：

| 项目 | 形态 | 规模 | 说明 |
| --- | --- | --- | --- |
| ThalesGroup/sql-data-guard | Python 库 + REST 容器 | 47 星 | 列白名单、行限制改写；无 DDL 与危险函数拦截 |
| jmmana/sqlguardllm | Python | 26 星 | 2026-11 新建；策略化拦截 + 改写 + 只读 MCP |
| interceptai-tech/terminus | Python 边车 + MCP | 0 星 | 默认拒绝、审计链；自认不做语义意图 |
| valk-guard / DataGuard / db-crud-guard | Go / Java | 39 / 9 / 9 星 | 长尾 |

- 上述项目**没有一个是 Rust 写的**；Rust 生态里没有独立的 SQL 安全引擎项目。
- 数据库 MCP 服务器（dbhub 4126 星、postgres-mcp 3533 星、mcp-toolbox 17205 星、
  supabase/mcp 3054 星）把 SQL 分类与只读兜底内建在产品里；**不存在独立的 SQL 检查类 MCP 服务**。
- 传统 SQL 审核产品（sqlfluff、squawk、goInception、Archery、SQLE、Bytebase）面向人、工单与
  CI，是重服务，不适合 agent 执行前毫秒级调用。
- 问数产品（SQLBot、DB-GPT、WrenAI）把检查能力闭在自家产品内。
- 需求信号：GitHub 上 text-to-sql 主题的新仓库数 2024 年 102 个、2025 年 222 个、2026 年至今
  2422 个（可能含灌水）；2026-04 Cursor 的 agent 9 秒删光一家公司的生产库与备份（媒体报道）。
- Rust 多入口先例：ruff、uv、oxc、biome 均走「Rust 核心 + 包仓库分发 + 单二进制」。

### 2.4 多入口架构先例（报告值）

- 工作区结构：ruff、oxc、biome 都是单一 Cargo workspace，核心库与各语言绑定各占独立 crate；
  一人维护的核心库 + 命令行 + Python + WASM 组合有 jsonschema 项目先例。
- 一致性做法：共享核心库 + 快照测试；MCP 官方 Rust SDK 自带跨语言联调测试。
- MCP：官方 Rust SDK 的 crate 名为 rmcp，支持 stdio 与 streamable HTTP。
- 契约：serde + schemars 生成 JSON Schema 是主流；不建议 protobuf。
- 分发：维护成本的主体是发布流水线；单人同时养五个以上入口未见健康维护的案例。

### 2.5 反方证据（报告值）

- 冷启动是真的：terminus 打磨 5 个月 0 星；Thales 背书的项目 22 个月才 47 星。
- Rust 重写难替代成熟工具：sqruff 1434 星，对 sqlfluff 10059 星。
- Rust SQL 工具唯一的大规模路线（sqlglotrs，月下载 460 万）靠的是寄生在 sqlglot 发行里，
  而不是独立入口。
- 大厂在自家产品内建检查，挤压独立入口。
- 行级权限改写与应用的身体系强耦合，通用化是最大的技术风险（推断）。

## 3. 裁定

调研与实测交叉后的结论，论证见 `proposal.md` 与 `design.md`：

1. **值得独立立项。** 主要收益是工程性的（单一实现、契约清晰、去掉双轨），对外采用是不确定的；
   成功标准以工程指标为主。
2. **解析器不换。** 真实语料 120/120 可解析；PostgreSQL 原子语料上略逊于 sqlglot（合法的 214 条只读写法上
   200 对 208，都是冷门写法），没有任何换解析器的数据；官方解析器改作测试期裁判。
3. **方言分两档，十四种全部登记。** owner 决定 MySQL 与 PostgreSQL 都要支持、常用方言都要能接；
   实测表明「只认只读」核心规则在十四种方言上通用，所以认证档收 PostgreSQL 与 MySQL（各有
   家族内消费方），其余十二种以实验档登记，逐方言的成本是补缺口、配清单、建语料、找裁判。
   两档在 002 由证据等级取代。
4. **入口分几个变更一起交付。** 001 交付 Rust 库、命令行与 Python 包；MCP 服务、HTTP 边车与
   持续集成接入件在 007；其余语言绑定在 008；编辑器与命令行的其余子命令在 009。全部入口调
   同一组库函数。owner 2026-12-12 明确「一步到位、做全做透」，最初「入口收在三个、其余按需」
   的最小形态取向作废。
5. **语义校验单独成一个变更。** 它需要名字解析与表结构目录，是另一层能力，在 003；kongming
   现有语义护栏里通用的规则由 004 的规则包承接。
6. **行级改写在 001 从单谓词起步，在 006 做全。** 001 的 `guard` 只认主表上「等于」与「属于」
   两种谓词；谓词树、逐表注入、列级权限与执行限额在 006。
7. **modou 是真实的第二消费方，接入分两步。** 它要的 26 条规则在 004；真正接入还需要本仓
   发布 wheel，并由 modou 侧修改「唯一解析器」决策。
8. **扩展结构取适配层加方言包，不做运行时插件。** 判定规则不直接读解析器的语句种类，
   嵌套写节点按取反分类——第 1 代的 MERGE 缺陷正是没有这一层造成的。
9. **行锁子句按写处理，新增拦截码。** 锁子句要求写权限、把行锁持有到事务结束，不是只读；
   第 1 代对可解析的 4 种全部放行。解析器把锁子句放在独立字段里，拦截不需要猜写法（1.12）。
10. **行级过滤只保留一个放行入口 `guard`。** 只有谓词确实注入才产出可执行 SQL，做不了就是
    拦截。第 1 代「做不了就原样返回」正是 kongming 行级过滤降级的来源（1.4、1.5）。
11. **遍历交给解析器的通用遍历器。** 手工点名位置的下钻必然漏位置（1.10 根因之二）；遍历器
    一次全树扫描，钩子里只做分类或记录。
12. **方言默认清单取全量，并支持按前缀拦。** 默认只收方言通用事实的三类：有副作用的函数、
    系统 schema、系统表；函数家族按前缀整族拦，跟上官方版本的扩张（1.12）。
