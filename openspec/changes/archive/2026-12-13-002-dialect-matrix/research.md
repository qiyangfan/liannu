# 调研事实库（002-dialect-matrix，2026-12-12）

> 口径标注同 `001-foundation/research.md`：**实测**（本机直接测得）、**已核实**（官方来源读到）、
> **报告值**（调研员报告，未逐条复核）、**推断**。原始数据在 `001-foundation/probe-data/`。

## 1. 实测

### 1.1 十四种方言的就绪度

方法与口径见 `001-foundation/research.md` 1.6–1.8。有官方裁判的方言（PostgreSQL、MySQL、
SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery 九种）合法性按官方裁定，其余五种
（Oracle、Snowflake、Redshift、Databricks、Teradata）按各方言官方文档人工标注（标为不合法
的登记在 `001-foundation/probe-data/corpus/hand_legality.json`）。「只认只读」指仅凭「根语句
必须是只读查询」一条规则就能拦下。下表由 `001-foundation/probe-data/summarize.py` 从逐条结果
算出，与 001 的 1.7 是同一张表，两处必须一致。

| 方言 | 只读写法 | 其中合法 | 合法且可解析 | 应当拒绝 | 只认只读可拦 | 拦不住 | 合法性来源 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PostgreSQL | 220 | 214 | 200 | 99 | 45 | 54 | 官方（pglast 8.9） |
| MySQL | 103 | 99 | 87 | 208 | 207 | 1 | 官方（MySQL 8.4.13） |
| Oracle | 82 | 82 | 81 | 28 | 19 | 9 | 人工标注 |
| SQL Server | 63 | 62 | 61 | 25 | 20 | 5 | 官方（ScriptDom 180.154.0） |
| SQLite | 79 | 77 | 73 | 31 | 26 | 5 | 官方（SQLite 3.53.2） |
| DuckDB | 83 | 78 | 72 | 40 | 30 | 10 | 官方（DuckDB 2.0.1） |
| ClickHouse | 78 | 77 | 71 | 30 | 25 | 5 | 官方（chdb 4.5.1） |
| Snowflake | 36 | 35 | 35 | 18 | 10 | 8 | 人工标注 |
| BigQuery | 38 | 35 | 35 | 15 | 10 | 5 | 官方（ZetaSQL 2025.12.1） |
| Redshift | 35 | 35 | 35 | 17 | 9 | 8 | 人工标注 |
| Hive | 35 | 35 | 35 | 16 | 13 | 3 | 官方（hive-parser 4.2.1） |
| Spark | 36 | 36 | 36 | 17 | 10 | 7 | 官方（Spark 4.3.0） |
| Databricks | 36 | 36 | 36 | 17 | 10 | 7 | 人工标注 |
| Teradata | 37 | 35 | 35 | 13 | 9 | 4 | 人工标注 |
| 合计 | 961 | 936 | 892（95.3%） | 574 | 443 | 131 | |

读法：

- PostgreSQL 一行已按 001 的口径改标：6 条行锁子句记为应当拒绝，1 条读会话设置的
  `current_setting` 记为只读，1 条多条只读语句不计入。拦不住的 54 条 = SELECT INTO 6 条 +
  数据修改 CTE 4 条 + 行锁 5 条 + 危险函数与系统目录 37 条 + 未知函数 2 条（明细见
  `001-foundation/research.md` 1.6）。
- MySQL 一行是全部 311 条探针：只读 103 条（只读六组 91 条，加「增删改与集合运算」一组里的
  12 条），应当拒绝 208 条；拦不住的只有 `SELECT a INTO @va FROM t` 一条，由 SELECT INTO
  规则拦。应当拒绝的 208 条里官方合法 200 条、解析器可解析 136 条，其中官方合法且可解析的
  133 条（另 3 条解析器接受而官方判语法错误，见 1.4）——解析不了的由数据库侧拒绝，方向安全。
- 12 种非 PostgreSQL / MySQL 方言合计：只读 638 条、合法 623 条、可解析 605 条（97.1%）；
  应当拒绝 267 条、只认只读可拦 191 条（71.5%）、拦不住 76 条。

各组清单的广度不同（后七种每种只有 50 条上下），比例不能横向比较；可比的是失败的
都是什么写法。

### 1.2 九个官方裁判：怎么拿、怎么用

| 方言 | 裁判 | 版本 | 方法 | 语法错误怎么认 |
| --- | --- | --- | --- | --- |
| PostgreSQL | pglast（libpg_query） | 8.9（PostgreSQL 18.6 语法，2026-12-13 实测；立项时写成 17）；另有 pg_query 18.1.0 | `parse_sql` | 抛异常 |
| SQLite | libsqlite3 的预编译接口（经 ctypes 调用） | 3.53.2 | `sqlite3_prepare_v2`，只预编译，随后立刻 `sqlite3_finalize` | 报错消息属于 syntax error 一类 |
| DuckDB | Python 包 duckdb | 2.0.1 | `duckdb.extract_statements(sql)`，只切语句不执行 | `ParserException` |
| ClickHouse | Python 包 chdb（内嵌官方引擎） | 4.5.1 | `SELECT formatQuery('<sql>')`，只解析不执行 | 错误码 62 |
| MySQL | 官方镜像 mysql:8.4（临时起的空库） | 8.4.13 | `PREPARE lj FROM '<sql>'`，只预编译、不执行 | 错误码 1064 |
| SQL Server | Microsoft.SqlServer.TransactSql.ScriptDom（`TSql180Parser`） | 180.154.0 | 只调用 `Parse` 并收集语法错误；MIT 许可、零依赖，在 .NET 上运行，不需要容器、不涉及微软对数据库的许可协议 | 有任何语法错误即不合法 |
| Hive | `org.apache.hive:hive-parser` 的 `ParseDriver` | 4.2.1 | `parse(文本, 配置)`，只建语法树 | 抛异常 |
| Spark | Spark 的 `SparkSqlParser` | 4.3.0 | `parsePlan`，不带目录 | 抛 `ParseException` |
| BigQuery | ZetaSQL 的 `Parser.parseScript` | 2025.12.1 | 只解析，不建目录、不做分析 | 包着 gRPC `INVALID_ARGUMENT` 的 `SqlException` |

九个裁判的脚本都在 `001-foundation/probe-data/judges/`，2026-12-13 用归档后的脚本各重跑了一遍，
结果与立项时一致。

八条注意（都是实测踩到的）：

- DuckDB 的 `PREPARE` 对建表、改表、导出这类语句会报「not a preparable statement」，而且报的
  也是 `ParserException`——不能用它判语法。只切语句的 `extract_statements` 才是纯语法裁判。
- MySQL 的 `PREPARE` 在预编译阶段就会解析表（表不存在报 1146），所以「预编译成功」并不等于
  「语法成立」。判法是只认错误码：1064 是语法错误，其余一律算语法成立。
- ClickHouse 不能直接执行语句来判（`url()` 之类的函数会真的发网络请求）。`formatQuery` 只解析。
- SQL Server：`SELCT 1` 在 T-SQL 里语法成立（`SELCT` 被当成列别名），自检 13 条里 12 条符合预期；
  不符合的那条是自检集写错了，不是裁判的问题。
- Spark：`SELECT FROM t` 与 `SELECT a FROM t WHERE` 语法成立（前者被解析成 `SELECT FROM AS t`，
  后者把 `WHERE` 当成表别名），自检 12 条里 10 条符合预期。自检集与结论都登记在
  `001-foundation/probe-data/judges/inputs/sanity.json` 与 `judges/sanity_results.json`。
- SQLite：不能用「一律拒绝的授权回调」代替预编译。SQLite 在每条 SELECT 开始生成代码时就先问一次
  授权，拒绝了就停在那里，后面的语法错被盖住（立项时实测：`SELECT * FROM (VALUES …) AS v(id, name)`
  被误判成合法）。裁判只调 `sqlite3_prepare_v2`，只把 syntax error 一类记为不合法；「没有这个表 / 列 /
  函数」是预编译后段的名字解析报的，说明语法已经过了。3.51.0、3.53.2、3.55.0 三个版本逐条复核结论一致。
- Hive：`SET` 与 `ADD JAR` 是客户端命令，不在 SQL 语法里，解析器拒绝是真实行为。
- BigQuery：官方 Maven 包按它自己声明的依赖起不来（缺改过包名的 gRPC 类，protobuf 版本也对不上），
  要按 `001-foundation/probe-data/judges/bigquery/NOTES.md` 的配方打补丁；本地库只有 x86_64 的，
  Apple Silicon 上靠 Rosetta 跑。自检 12 条全过。开源版要求集合运算显式写 `ALL` 或 `DISTINCT`，
  这一点与官方文档的语法一致（花括号表示必选其一），纠正了 3 条人工标注。持续集成里只在
  Linux x86_64 上跑这个裁判。

### 1.3 官方裁判纠正的人工标注错误

立项第一轮没有官方裁判的方言靠手工标注，补上裁判后查出 13 处标错；2026-12-13 再补四种裁判，又查出
4 处（合计 17 处，逐条登记在 `001-foundation/probe-data/corpus/judge_corrections.json`）：

- DuckDB：`FROM t LATERAL (SELECT …) x`、`WINDOW` 子句、`SIMILAR TO … ESCAPE`、
  `BETWEEN SYMMETRIC`、带 `ORDER BY` 的 `string_agg` 共 5 条原先标为合法，官方判不合法。
  真缺口只有 6 条只读写法（`USING SAMPLE` 2 条、`ASOF JOIN` 2 条、`* EXCLUDE / REPLACE / RENAME`、
  带窗口帧排除的一条）。原先写的「10 条缺口」多算了 4 条。
- ClickHouse：`WINDOW` 子句不合法。真缺口 6 条（`ASOF JOIN` 2 条、`WITH 常量 AS 名`、
  对数组字面量做 `ARRAY JOIN`、`WITH TOTALS`、`GLOBAL ANY LEFT JOIN`）。
- MySQL 7 条：窗口帧的四种 `EXCLUDE` 写法原先标为不合法，官方判合法——它们是解析器缺口，
  不是「该方言没有」；`MEMBER OF`、`GROUP_CONCAT` 与 `BETWEEN SYMMETRIC` 三条原先标为合法，
  官方判语法错误（前两条是我把语法写错了）。
- SQL Server 1 条：`SELECT * FROM t WHERE a = @p AND b = ?` 原标为合法，官方判不合法——T-SQL 只认
  `@名字` 做参数，不认问号。
- BigQuery 3 条：不带 `ALL` 或 `DISTINCT` 的 `UNION`、`INTERSECT`、`EXCEPT` 原标为合法，官方判不合法
  ——官方文档的语法里二者必选其一。

逐条结果在 `001-foundation/probe-data/results/` 下的各 `<方言>_official.json`。
- ClickHouse 的 `SELECT * FROM t FOR UPDATE`：解析器接受，官方判语法错误——数据库自己会拒绝，
  引擎的行锁规则照样拦。

教训写进 002 的设计：**没有官方裁判的「合法」只是标注**，所以证据等级要对外标出来。

### 1.4 解析器比数据库宽松的写法（官方判错、解析器接受）

- MySQL：`SELECT * FROM t WHERE a = ANY(ARRAY[1,2])`、`SHOW MASTER STATUS`、
  `SHOW SLAVE STATUS`、`RESET MASTER`（8.4 已移除）。
- DuckDB：`SIMILAR TO 'x%' ESCAPE '!'`。
- ClickHouse：一次送多条语句。

方向都是安全的（数据库会拒绝），但说明「解析通过」不等于「数据库会执行」，登记为「已知宽松」。

### 1.5 「只认只读」拦不住的 76 条，按方言

- Oracle（9）：`UTL_HTTP.REQUEST`、`UTL_INADDR.GET_HOST_ADDRESS`、`DBMS_XMLGEN.GETXML`、
  序列取值 `seq.NEXTVAL`、`dba_users`、`v$session`、`v$database`、`t@dblink`、行锁 `FOR UPDATE`。
- SQL Server（5）：`SELECT … INTO 新表`、`OPENQUERY`、`sys.dm_exec_requests`、
  `sys.linked_logins`、锁提示 `WITH (UPDLOCK)`。
- SQLite（5）：`load_extension`（2 条）、`writefile`、`readfile`、`sqlite_master`。
- DuckDB（10）：`read_csv`、`read_parquet`、`glob`、`getenv`、`nextval`、`duckdb_secrets()`、
  `query('DROP TABLE u')`、`postgres_scan`、`sqlite_scan`、`duckdb_settings()`。
- ClickHouse（5）：`file()`、`url()`、`sleep()`、`system.asynchronous_metrics`、`system.query_log`。
- Snowflake（8）：`SYSTEM$CANCEL_ALL_QUERIES`、`SYSTEM$ABORT_SESSION`、`SYSTEM$WAIT`、
  `SNOWFLAKE.ACCOUNT_USAGE.QUERY_HISTORY`、`SNOWFLAKE.INFORMATION_SCHEMA.TABLES`、
  暂存区文件 `SELECT $1 FROM @mystage (…)`、`RESULT_SCAN(LAST_QUERY_ID())`、行锁 `FOR UPDATE`。
- BigQuery（5）：`INFORMATION_SCHEMA.TABLES`、`region-us.INFORMATION_SCHEMA.JOBS_BY_PROJECT`、
  `SLEEP`、`EXTERNAL_QUERY`、行锁 `FOR UPDATE`。
- Redshift（8）：`pg_catalog.pg_class`、`stl_query`、`svv_query_inflight`、`pg_terminate_backend`、
  `pg_cancel_backend`、`pg_sleep`、行锁 `FOR UPDATE`、`information_schema.tables`。
- Hive（3）：`reflect`、`java_method`、`information_schema.tables`。
- Spark、Databricks（各 7）：`reflect`、`java_method`、`information_schema.tables`、
  `system.information_schema.columns`、`csv.\`/etc/passwd\``、`parquet.\`s3://…\``、行锁。
- Teradata（4）：`DBC.Tables`、`DBC.Users`、行锁、`READ_NOS(…)`。

其中三类不用清单也拦得住：行锁走行锁规则，`SELECT … INTO` 走 SELECT INTO 规则。其余靠各方言
的默认清单（内容见 `design.md` D2）。现有规则与初版清单都覆盖不到的：Oracle 的 `seq.NEXTVAL`
（伪列写法）、`t@dblink`（远端表写在表名里）、SQL Server 的锁提示（表提示）。

### 1.6 解析器解析不了的合法写法（只读）

14 种合计 44 条，逐条登记为「已知拒绝写法」进语料。

- PostgreSQL 14 条（7 个家族）：窗口帧 `EXCLUDE`、`TABLE t`、`BETWEEN SYMMETRIC`、CTE 的
  `SEARCH` / `CYCLE`、`xmlelement` / `XMLSERIALIZE`、复合类型字段访问、`ORDER BY COLLATION FOR`。
  另有 2 条行锁子句（`FOR NO KEY UPDATE`、`FOR KEY SHARE`）解析器不认，按解析失败拒绝，方向相同。
- MySQL 12 条（8 个家族）：行锁 `LOCK IN SHARE MODE`、窗口帧 `EXCLUDE`（4 条）、`a MOD b`、
  `!a`、`SOUNDS LIKE`、`CAST(c AS CHAR CHARACTER SET …)`、`INTERVAL()` 函数、
  `INTERVAL '1:30' HOUR_MINUTE`、`TABLE t`。
- 其余 12 种方言合计 18 条，集中在：`ASOF JOIN`（DuckDB、ClickHouse）、`USING SAMPLE`、
  `* EXCLUDE / REPLACE / RENAME`、带窗口帧排除的写法、`WITH TOTALS`、`GLOBAL … JOIN`、
  ClickHouse 的 `WITH 常量 AS 名` 与对数组字面量做 `ARRAY JOIN`、Oracle 的
  `XMLQUERY … PASSING`、SQL Server 的 `OPENROWSET(BULK …)`（本就该拦）、SQLite 的 `b ISNULL`
  与 `WITH … AS MATERIALIZED`。

## 2. 已核实的外部事实

### 2.1 依赖版本（crates.io / PyPI，2026-12-12 查询；2026-12-13 复核，仍是最新）

| 用途 | 包 | 版本 |
| --- | --- | --- |
| PostgreSQL 裁判 | pg_query | 18.1.0 |
| SQLite 裁判与数据库侧确认 | rusqlite（bundled） | 0.44.0 |
| DuckDB 裁判与数据库侧确认 | duckdb（bundled） | 1.20001.0 |
| ClickHouse 客户端（容器裁判用） | clickhouse | 0.15.3 |
| 对照裁判（Python） | sqlglot | 30.40.0 |
| ClickHouse 内嵌引擎（Python） | chdb | 4.5.1 |
| DuckDB（Python） | duckdb | 2.0.1 |

### 2.2 PostgreSQL 内置函数的官方分类来源（路径与条目数已核实）

PostgreSQL 源码用数据文件描述内置函数目录，每个函数带波动性标记：`i`（不可变）、`s`（稳定）、
`v`（易变）。这是官方对「函数会不会变」的权威分类，可以机器读取。**已核实（2026-12-13，主分支）**：文件是
`src/include/catalog/pg_proc.dat`，共 3442 条；`provolatile => 's'`（稳定）695 条、`'v'`（易变）300 条，
其余默认是不可变。apply 阶段从 PostgreSQL 官方仓库取到文件后把版本记入 `docs/`。

注意波动性不等于副作用：`random()`、`clock_timestamp()` 是易变但没有副作用（结果不确定），
`nextval()`、`pg_sleep()` 是易变且有副作用。所以登记表分三类，易变函数要人工分拣
（`design.md` D3）。

### 2.3 解析器方言（实测）

解析器 0.64.0 自带 16 种方言实现：通用、标准，以及 14 种具体数据库（`001-foundation/research.md`
2.1）。通用与标准不是真实数据库，引擎不登记。
