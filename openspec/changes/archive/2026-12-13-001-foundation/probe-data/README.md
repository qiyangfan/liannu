# 立项实测数据（2026-12-12 立，2026-12-13 补）

本目录是 `research.md` 第 1.6–1.10 节全部数字的原始依据，也是 apply 阶段建一致性语料
（`tasks.md` 3.5–3.9）的直接来源。数据只读；要改结论请重跑探针并更新 `research.md`。
十四种方言的就绪度表不手抄：由 `summarize.py` 从 `results/` 算出。

## 环境

- 解析器：sqlparser 0.64.0（`probe-src/Cargo.toml` 钉死版本）
- 对照：sqlglot 30.23.0
- 官方裁判（合法性裁定，只解析不执行）：九种方言都有，清单、搭法与坑见 `judges/README.md`。
  PostgreSQL 用 pglast 8.9（对应 PostgreSQL 18.6 语法）；SQLite 用 libsqlite3 的预编译接口（3.53.x）；
  MySQL 用临时起的官方镜像 mysql:8.4（8.4.13）里的 `PREPARE`（只预编译、不执行）；DuckDB 用 Python 包 duckdb 2.0.1；
  ClickHouse 用内嵌官方引擎的 chdb 4.5.1；SQL Server 用 ScriptDom 180.154.0；Hive 用 hive-parser 4.2.1；
  Spark 用 Spark 4.3.0 的 `SparkSqlParser`；BigQuery 用 ZetaSQL 2025.12.1
- 第 1 代引擎：kongming `packages/liannu` 0.2.0（经其 apps/api 的 Python 环境调用）
- 机器：Apple Silicon，macOS

## 文件

### 探针与逐条结果

| 路径 | 内容 |
| --- | --- |
| `probe-src/main.rs`、`probe-src/Cargo.toml` | 探针程序：逐条解析，输出「序号、状态、语句类别或报错」；`ast` 模式把语法树还原成 SQL |
| `corpus/pg_atomic_meta.json` | PostgreSQL 原子语句 320 条，每条带分组标签 |
| `corpus/mysql_atomic_meta.json` | MySQL 原子语句 311 条，每条带分组标签 |
| `corpus/dialects_1.json`、`dialects_2.json`、`dialects_3.json` | 十二种方言的原子语句，每条带「只读 / 应当拒绝」标签：Oracle 110、SQLite 110、SQL Server 88、ClickHouse 108、DuckDB 123、Snowflake 54、BigQuery 53、Redshift 52、Hive 51、Spark 53、Databricks 53、Teradata 50 |
| `corpus/core_standard.json` | 十二种方言共用的 23 条标准写法（并入各自的清单） |
| `corpus/hand_legality.json` | 没有官方裁判的方言里，人工标注为不合法的只读探针语句（Snowflake 1 条、Teradata 2 条）及依据 |
| `corpus/judge_corrections.json` | 官方裁判纠正过的人工标注，共 17 条（DuckDB 5、MySQL 7、ClickHouse 1、SQL Server 1、BigQuery 3） |
| `corpus/mysql_exec_comment.txt` | MySQL 可执行注释探针 24 条 |
| `corpus/merge_cte.txt` | 第 1 代缺陷的复现用例（MERGE 藏在 WITH 子句里等） |
| `results/pg_atomic_result.json` | PostgreSQL 四方对照：官方解析器裁定、解析器、sqlglot、第 1 代引擎 |
| `results/pg_atomic_v1.json` | 第 1 代引擎对 PostgreSQL 320 条的原始判定 |
| `results/mysql_atomic_result.json` | MySQL 解析器与 sqlglot 逐条对照 |
| `results/{oracle,mssql,sqlite,clickhouse,duckdb}_result.json` | 五种方言的逐条结果 |
| `results/{snowflake,bigquery,redshift,hive,spark,databricks,teradata}_result.json` | 其余七种方言的逐条结果 |
| `results/*_official.json` | 九种有官方裁判的方言的官方裁定逐条结果，每条带 `official`、`official_msg`；后补的四种（SQL Server、Hive、Spark、BigQuery）还带 `exception` 与解析器结果 |
| `results/fourteen_dialect_summary.json` | 十四种方言的就绪度表（`summarize.py` 的输出；各列口径见脚本头部注释） |

结果文件里的状态取值：解析器为 `OK` / `ERR` / `COMMAND`（退化为未解析命令）；
sqlglot 为 `OK` / `ERR` / `COMMAND`；第 1 代引擎为 `PASS` / `REJECT` / `EXC`。
官方裁定在 `*_official.json` 里：前一轮的五种（PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse）用 `合法` / `语法错误`，
后补的四种（SQL Server、Hive、Spark、BigQuery）用 `合法` / `不合法` / `其他`，比较时只看等不等于 `合法`。
立项时登记在 `pg_atomic_result.json` 的 `pg` 一栏与各 `*_result.json` 的官方一栏用 `OK` / `ERR`，
其中 SQLite 有两条 `EXPLAIN` 当时记错，以 `sqlite_official.json` 为准。

### 裁判

`judges/` 下是九个裁判的脚本（2026-12-13 都用归档后的脚本重跑过一遍，结果与立项时一致）、四个后补裁判的输入与自检结果，
清单、搭法与坑见 `judges/README.md`。

### 2026-12-13 新增的五组实测

| 路径 | 回答什么问题 | 结论写在哪 |
| --- | --- | --- |
| `formatter-align/` | 格式化的「语法树加词流」双轨走法，在全部「合法且能解析」的语句上对不对得上 | `005-formatter/research.md` 5。输入 `probes.json`，原型 `proto/`，逐条结果 `results.jsonl`，汇总脚本 `summarize_align.py`（剔除 4 条后被改判的语句：1335 条，去掉没覆盖后对齐 97.0%） |
| `semantic-facts/` | 各方言在「分组与筛选子句里能不能引用输出别名」这类语义上到底怎么行事 | `003-query-understanding/research.md` 4。七种引擎实测（`facts.json`），其余按官方文档 |
| `sandbox-facts/` | 对拍与对抗裁定时，怎么保证样本读写不了文件、发不出网络请求 | `010-assurance/research.md` 6。DuckDB 关外联的开关、SQLite 的白名单式授权回调、卡死要另外防 |
| `judges/inputs/`、`judges/sanity_results.json` | 四个新裁判跑的是哪些语句、自检过没过 | `002-dialect-matrix/research.md` 1.2 |
| `kani-scale/` | 形式化验证工具 Kani 能验证多大的输入：输入的树每深一层，耗时与内存涨多少 | `010-assurance/research.md` 7。玩具工程 `toy/`，有效数据 `measurements.csv` |

## 方法与口径

- **原子语法**：一条语句只含一个语法点。早期把多个语法点塞进同一条语句，失败时分不清是
  哪个点导致的，曾把 MySQL 的缺口估大；本目录全部是拆开后的重测。
- **合法性裁定**：九种方言有官方裁判（PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、
  Hive、Spark、BigQuery）；其余五种（Oracle、Snowflake、Redshift、Databricks、Teradata）按
  各方言语法人工标注，未用官方解析器核实，标为不合法的登记在 `corpus/hand_legality.json`。
  补上裁判后人工标注被纠正了 17 处（`corpus/judge_corrections.json`）。
- **按引擎口径改标**（`summarize.py` 里的三处）：PostgreSQL 的 6 条行锁子句记为应当拒绝，
  1 条读会话设置的 `current_setting` 记为只读，1 条多条只读语句不计入；MySQL 探针按主题分组，
  「增删改与集合运算」一组里的 12 条只读写法归到只读。
- **「只认只读」可拦**：应当拒绝的语句里，仅凭「根语句必须是只读查询」这一条规则就能拦下的
  条数——解析不了、或解析出来不是单独一条查询的都算拦下。不含函数清单，也不含行锁与
  SELECT INTO 两条规则。
- 各方言清单的广度不同，比例不能横向比较；可比的是失败的都是什么写法（见 `research.md` 1.6–1.8）。

## 复现

```bash
cd probe-src && cargo build --release
./target/release/liannu-parser-probe postgres < <(把 *_meta.json 的 sql 字段用 "\n<<<>>>\n" 连接)
./target/release/liannu-parser-probe mysql   < …
./target/release/liannu-parser-probe <oracle|mssql|sqlite|clickhouse|duckdb|snowflake|bigquery|redshift|hive|spark|databricks|teradata> ast < …

# 官方裁判：九个的搭法与命令见 judges/README.md。前四个直接写 results/<方言>_official.json：
python judges/pg_judge.py --write            # PostgreSQL（需要一个带 pglast 的 Python）
python judges/sqlite_judge.py --write        # SQLite（只预编译）
python judges/mysql_judge.py --write         # MySQL（先起一个临时的 mysql:8.4，命令在脚本头部）
uv run --with duckdb==2.0.1 --with chdb==4.5.1 python judges/embedded_judges.py   # DuckDB 与 ClickHouse
# SQL Server、Hive、Spark、BigQuery 的输出落在 LIANNU_JUDGE_WORK/out/ 下，用 judges/merge_results.py 并入

# 就绪度表
python summarize.py
# 格式化对齐率表
python formatter-align/summarize_align.py
```

解析探针的记录之间用单独一行的 `<<<>>>` 分隔。
