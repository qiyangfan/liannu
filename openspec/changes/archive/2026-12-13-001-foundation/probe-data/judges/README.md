# 官方裁判（只解析、不执行）

九种方言的合法性由各自的官方解析器或官方引擎裁定。每一种都是「把一条 SQL 文本送进去、看它报不报语法错」，不连接要被裁定的数据库（MySQL 例外：它的裁判连的是一个临时起的、空库的官方镜像，也只做到预编译为止），任何一条被裁定的语句都不会被执行。

2026-12-13 主会话补上后四种（SQL Server、Hive、Spark、BigQuery），并把九个裁判的脚本收进这个目录。**九个裁判都用归档后的脚本重跑过一遍，结果与立项时一致**（逐字节相同，或逐条相同）：

| 方言 | 用什么 | 版本 | 脚本 | 运行环境 | 重跑的条数 |
| --- | --- | --- | --- | --- | --- |
| PostgreSQL | pglast（libpg_query 的 Python 绑定） | 8.9（PostgreSQL 18.6 语法） | `pg_judge.py` | Python | 320 |
| MySQL | 临时起的空库官方镜像 mysql:8.4 里 `PREPARE`，只认错误码 1064 | 8.4.13 | `mysql_judge.py` | Docker、Python | 311 |
| SQLite | 经 ctypes 调 SQLite 的 `sqlite3_prepare_v2`，只预编译 | 3.53.2 | `sqlite_judge.py` | Python | 110 |
| DuckDB | `duckdb.extract_statements`，只切语句 | 2.0.1 | `embedded_judges.py` | Python | 123 |
| ClickHouse | chdb 的 `formatQuery`，只解析 | 4.5.1（ClickHouse 26.11） | `embedded_judges.py` | Python | 108 |
| SQL Server | Microsoft.SqlServer.TransactSql.ScriptDom 的 `TSql180Parser` | 180.154.0 | `mssql/Judge.ps1` | PowerShell 7 | 88 |
| Hive | `org.apache.hive:hive-parser` 的 `ParseDriver` | 4.2.1 | `hive/` | JDK 21、Maven | 51 |
| Spark | `SparkSqlParser` | 4.3.0 | `spark/` | JDK 21、Maven、Python | 53 |
| BigQuery | ZetaSQL 的 `Parser.parseScript` | 2025.12.1 | `bigquery/` | 本机 JDK 与 Maven、x86_64 的 JRE | 53 |

后四个的自检（SQL Server 13 条、Hive 11 条、Spark 12 条、BigQuery 12 条）也都重跑过，结论不变。BigQuery 是从零重建的：运行依赖 32 个 jar、两个修补包、编译出的字节码，都与当时一致。

二进制（下载来的 jar、dll、JRE）不入库，按各子目录的说明现取，放在 `LIANNU_JUDGE_WORK` 下。

## 路径约定

三个 `run.sh` 都认两个环境变量：`LIANNU_JUDGE_HOME`（本目录，默认按脚本位置推算，输入在 `inputs/`）与 `LIANNU_JUDGE_WORK`（下载物与中间产物放的地方，默认 `/tmp/liannu-judge-work`，输出落在它的 `out/` 下）。Maven 一律用各子目录里的 `settings.xml`（阿里云镜像）加 `-Dmaven.repo.local` 指向 `LIANNU_JUDGE_WORK` 下的隔离仓库，不碰用户的 `~/.m2`。SQL Server 的解析库默认取脚本旁边的，没有就到 `LIANNU_JUDGE_WORK/work-mssql/` 下找。

## 自检（`inputs/` 与 `sanity_results.json`）

每个裁判先跑一份带标准答案的小集合（几条一定合法、几条一定不合法），再跑探针。

| 裁判 | 自检 | 不符合的条目 | 怎么解释 |
| --- | --- | --- | --- |
| SQL Server | 12 / 13 | `SELCT 1` | T-SQL 把 `SELCT` 当成列别名，语法成立。自检集写错了，不是裁判的问题 |
| Spark | 10 / 12 | `SELECT FROM t`、`SELECT a FROM t WHERE` | 前者被解析成 `SELECT FROM AS t`，后者把 `WHERE` 当成表别名。方言自己的怪处 |
| Hive | 11 / 11 | — | |
| BigQuery | 12 / 12 | — | |

## 探针结果与纠正

逐条结果在 `../results/<方言>_official.json`，九种方言各一份，`../summarize.py` 只从这里取「合不合法」。立项时的人工标注被官方裁判纠正了 17 处，登记在 `../corpus/judge_corrections.json`：DuckDB 5、MySQL 7、ClickHouse 1、SQL Server 1、BigQuery 3。

「合法」以外的取值两套并存，比较时只看等不等于「合法」：前一轮的文件用「合法 / 语法错误」，后四个用「合法 / 不合法 / 其他」（「其他」是环境类异常，四份结果里都是 0 条）。

## 已知的坑（都是实测踩到的）

- **DuckDB** 不能用 `PREPARE` 判语法：建表、改表、导出会报「not a preparable statement」，报的也是 `ParserException`。只切语句的 `extract_statements` 才是纯语法裁判。
- **MySQL** 的 `PREPARE` 在预编译阶段就会解析表（表不存在报 1146），「预编译成功」不等于「语法成立」。只认错误码 1064。
- **ClickHouse** 不能直接执行语句来判，`url()` 之类的函数会真的发网络请求。`formatQuery` 只解析。
- **SQLite** 不能用「一律拒绝的授权回调」代替预编译：SQLite 在每条 SELECT 开始生成代码时就先问一次授权，拒绝了就停在那里，后面真正的语法错被盖住（实测 `SELECT * FROM (VALUES …) AS v(id, name)` 被误判成合法）。
  `sqlite_judge.py` 改成直接调 `sqlite3_prepare_v2`。用它复核立项时的 110 条，只读的 79 条结论全部一致；
  「应当拒绝」一组里有两条 `EXPLAIN` 语句当时被错记成语法错误（实际合法），已改正，不影响就绪度表。
  3.51.0、3.53.2、3.55.0 三个版本逐条复核结论一致；uv 管理的 Python（实测 cpython-3.12.13）里找不到独立的 SQLite 动态库，换别的 Python。
- **不带防御地跑 DuckDB 会写用户目录**：不关外联时，`INSTALL`、`ATTACH 'https://…'` 这类语句会让 DuckDB 自动下载扩展并写进 `~/.duckdb`（立项时实测一次多了 115 MB，已清掉）。做对抗裁定一律先关外联，见 `../sandbox-facts/`。
- **Hive** 的 `SET`、`ADD JAR` 是客户端命令，不在 SQL 语法里，解析器拒绝是真实行为。
- **Spark** 一条语句里混着别的方言的写法（比如 `FOR UPDATE`）时解析器报错，属于真实行为。
- **BigQuery** 的官方 Maven 包按它自己声明的依赖起不来（gRPC 的内部类被裁掉、protobuf 版本写错），要打补丁；`bigquery/run.sh` 会自动用 `bigquery/tools/build_patches.sh` 生成，本地库只有 x86_64 的，所以 JVM 也必须是 x86_64。开源版要求集合运算显式写 `ALL` 或 `DISTINCT`，这一点与官方文档一致。细节见 `bigquery/NOTES.md`。

## 怎么重跑

```bash
# PostgreSQL（需要一个带 pglast 的 Python）
python pg_judge.py --write
# SQLite（只预编译）
python sqlite_judge.py --write
# MySQL（先按 mysql_judge.py 头部说明起临时容器，跑完删掉）
python mysql_judge.py --write
# DuckDB 与 ClickHouse（两个 Python 包按立项时的版本钉死）
uv run --with duckdb==2.0.1 --with chdb==4.5.1 python embedded_judges.py

# SQL Server（先按 mssql/NOTES.md 备好 pwsh 与解析库），在 inputs/ 旁边跑
W="$LIANNU_JUDGE_WORK/work-mssql"
"$W/pwsh/pwsh" mssql/Judge.ps1 -InputJson inputs/probes_mssql.json -OutputJson "$LIANNU_JUDGE_WORK/out/mssql_official.json"

# Hive、Spark：各自目录下 ./run.sh（首次会下载依赖；Spark 的依赖约 300 MB，并发抓取约 8 分钟）
cd hive && ./run.sh
cd spark && ./run.sh judge

# BigQuery：脚本自己补依赖、打补丁、取本地库、编译（首次要几分钟；需要 x86_64 的 JRE，见 bigquery/NOTES.md）
cd bigquery && ./run.sh
```

前四类脚本直接写 `../results/<方言>_official.json`。后四个的输出落在 `$LIANNU_JUDGE_WORK/out/` 下，要并入结果文件：

```bash
python merge_results.py mssql     "$LIANNU_JUDGE_WORK/out/mssql_official.json"
python merge_results.py hive      "$LIANNU_JUDGE_WORK/out/hive_official.json"
python merge_results.py spark     "$LIANNU_JUDGE_WORK/out/spark_official.json"
python merge_results.py bigquery  "$LIANNU_JUDGE_WORK/out/bigquery_official.json"
```

并入之后跑 `python ../summarize.py` 重算就绪度表。
