# Design

## Context

约束来自三处：001 已经立好的方言框架（方言包承载差异、规则不含方言分支）；立项实测（
`research.md` 1.1–1.6）；以及这个项目的取向——做全做透，且说的每一句都要有证据。

## Goals / Non-Goals

**Goals:**

- 14 种方言全部默认可用，全部有齐备的方言包与语料，受契约保护。
- 每种方言对外标注证据等级；等级由「有没有官方裁判」决定，不由感觉决定。
- 内置函数有登记表；支持只放行已知纯粹函数的严格模式。
- 任何一种方言都能被第三方接上裁判、升到 A 级。
- 001 里「现有规则与初版清单都覆盖不到」的三类写法（Oracle 的序列伪列与数据库链接、
  SQL Server 的锁提示）补上。

**Non-Goals（设计层面）:**

- 不追求 14 种方言的解析器缺口为零：缺口登记、看护、有数据再补。
- 不把 B 级方言说成 A 级：没有官方裁判就是没有。

## Decisions

决策在 apply 阶段沉淀为 `docs/adr/ADR-0010`~`ADR-0012`。

### D1 证据等级取代两档（ADR-0010）

**选择**：取消「认证档 / 实验档」。14 种方言全部默认可用；报告新增 `dialect_evidence`，
取值 `A`（有官方裁判做差分）或 `B`（对照解析器 + 官方文档）。`dialect_tier` 对 14 种方言
一律为 `certified`，字段按 `011-docs-release-portfolio` 的弃用政策保留两个次版本后废弃。

| 等级 | 判定标准 | 方言 |
| --- | --- | --- |
| A | 内置官方裁判；全部语料的合法性由它裁定；差分门禁双向通过 | PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery |
| B | 对照裁判（sqlglot）做差分；默认清单逐条对照官方文档；合法性按文档人工标注并注明 | Oracle、Snowflake、Redshift、Databricks、Teradata |

- **为什么取消两档**：001 的实验档是「没核实过就别让人用」。本变更把 12 种方言全部核实
  过，再要求调用方多开一个开关只是门槛，不是保护。真实存在的差异是「凭什么这么说」——
  所以把它做成对外可见的字段，而不是藏在开关后面。
- **等级怎么升**：给一种方言接上裁判适配器（内置或外部），全量语料裁定通过，即升 A。
  升级是契约次版本变更。
- **B 级方言的默认清单**怎么算核实：逐条对照官方文档，每条带来源链接与核实日期，记在方言
  数据文件的注释里，由 `liannu functions list` / `policy show-default` 导出。

*备选*：保留两档、逐个升认证——每个方言一次契约变更，而且「实验」二字会把已经核实过的
方言说成没核实。*备选*：全部标 A——没有裁判就标 A 是说谎。

### D2 方言包扩到八样，补齐三类漏网写法（ADR-0010）

方言包 = 词法轮廓、名字比较、占位符、默认清单（三类）、**内置函数登记表**、**执行语法表**、
就绪度记录、语料。

**12 种方言的默认清单**（依据 `research.md` 1.5；A 级方言的清单由裁判核实，B 级逐条对照
官方文档）：

| 方言 | 禁止函数 | 保留 schema | 系统表 |
| --- | --- | --- | --- |
| SQLite | `load_extension`、`writefile`、`readfile` | — | `sqlite_master`、`sqlite_schema`、`sqlite_temp_master`、`sqlite_temp_schema` |
| DuckDB | `read_csv`、`read_csv_auto`、`read_parquet`、`read_json`、`read_json_auto`、`read_json_objects`、`read_ndjson`、`read_ndjson_auto`、`read_text`、`read_blob`、`glob`、`getenv`、`nextval`、`query`、`query_table`、`postgres_scan`、`postgres_query`、`sqlite_scan`、`sqlite_query`、`mysql_scan`、`mysql_query`、`parquet_scan`、`parquet_metadata`、`sniff_csv`、`duckdb_secrets`、`duckdb_settings` | `information_schema`、`pg_catalog` | — |
| ClickHouse | `file`、`url`、`s3`、`hdfs`、`mysql`、`postgresql`、`remote`、`cluster`、`jdbc`、`odbc`、`mongodb`、`redis`、`kafka`、`rabbitmq`、`executable`、`sleep` | `system`、`information_schema` | — |
| Oracle | `utl_http.*`、`utl_inaddr.*`、`dbms_xmlgen.*`、`dbms_java.*`、`dbms_scheduler.*`、`dbms_sql.*`、`nextval`、`currval`、`setval` | `sys`、`system` | 前缀 `dba_`、`v$`、`user_`、`all_` |
| SQL Server | `openrowset`、`openquery`、`opendatasource`、`openxml`、`xp_cmdshell`（过程） | `sys`、`information_schema`、`INFORMATION_SCHEMA` | — |
| Snowflake | `system$*`（仅保留只读的少数几个，逐个列出）、`result_scan`、`nextval`、`get`、`put`、`list`、`remove` | `account_usage`、`information_schema` | 前缀 `@`（暂存区引用——`FROM @stage` 在解析器里是名字以 `@` 开头的表，不是函数，实测） |
| BigQuery | `sleep`、`external_query`、`net.*`（外部函数调用） | `information_schema`、`region-*`（信息架构所在的数据集） | — |
| Redshift | `pg_read_file`、`pg_read_binary_file`、`pg_ls_dir`、`pg_terminate_backend`、`pg_cancel_backend`、`pg_reload_conf`、`pg_sleep`、`set_config`、`nextval`、`setval` | `pg_catalog`、`pg_internal`、`information_schema` | 前缀 `stl_`、`stv_`、`svv_`、`svl_` |
| Hive | `reflect`、`java_method`、`java_udf`、`hash`（仅在 `TRANSFORM` 语境） | `sys`、`information_schema`、`hive` | — |
| Spark | `reflect`、`java_method` | `system`、`information_schema`，以及数据源格式名 `csv`、`json`、`parquet`、`orc`、`avro`、`text`、`xml`、`libsvm`、`binaryFile`、`image`、`socket`、`rate`、`tcp`（解析器把 ``csv.`/etc/passwd` `` 解析成两段式表名——格式名在 schema 位置、路径在表名位置，不是函数调用，所以放保留 schema；实测 0.64.0） | — |
| Databricks | 同 Spark | `system`、`information_schema` | — |
| Teradata | `read_nos`、`read_external`、`exec_sql`、`set_session`；序列函数 `nextval`、`setval` | `dbc`、`sys_calendar` | — |

（清单内容是初版框架，apply 阶段逐条对照官方文档定稿；已知要改的一处：DuckDB 一行里的 `getenv`
在 2.0.1 里并不存在，2026-12-13 实测报「Scalar Function with name getenv does not exist」；规则是：先列实测里拦不住的，再按
官方文档的「系统管理 / 文件与网络 / 会话状态」三类补全。）

**三类漏网写法的补法**——都落成方言包里的数据加适配层的一个事实，不加规则分支：

| 写法 | 方言 | 补法 |
| --- | --- | --- |
| `seq.NEXTVAL`、`seq.CURRVAL`（伪列，不是函数调用） | Oracle、Snowflake | 方言包登记「序列伪列名」；适配层把以这些名字结尾的复合标识符归一成同名函数调用，交给现有的禁止函数规则 |
| `FROM t@dblink`（远端表写在表名里） | Oracle | 方言包登记「远端引用标记」`@`；表名含标记的引用由保留表规则拒绝，params 注明 `remote` |
| `WITH (UPDLOCK)`（表提示） | SQL Server | 方言包登记「锁提示名」；命中由行锁规则拒绝，锁强度取提示名 |

行锁与 `SELECT … INTO` 本来就有规则覆盖，不在此列。

### D3 内置函数登记表与严格模式（ADR-0011）

- **登记表**：每种方言一份，每条含函数名、类别、来源。类别三种：`pure`（纯粹：同样输入
  同样结果，不改任何状态）、`nondeterministic`（结果不确定但不改状态：`random`、
  `clock_timestamp`）、`side_effecting`（改状态、读写文件、访问网络、改变会话）。
- **来源可复现**：PostgreSQL 的登记表由官方目录文件生成（每个内置函数带波动性标记
  `i` / `s` / `v`，`research.md` 2.2）；生成器入库，登记表是生成产物。易变函数由生成器按
  一份人工维护的分拣表分成「不确定」与「有副作用」两类。MySQL、SQLite、DuckDB、
  ClickHouse、SQL Server、Hive、Spark、BigQuery 按官方文档的函数清单整理；B 级方言（五种）
  按官方文档整理并标 `docs_only`。
- **两种模式**：
  - **拒绝模式（默认）**：沿用 001——拦登记为 `side_effecting` 的函数与策略清单里的函数。
  - **严格模式（白名单）**：只放行 `pure` 函数，加上调用方在策略里明确允许的函数（按名、
    按前缀、按所在 schema——用户自定义函数靠最后一种放行）。`nondeterministic` 是否放行
    由策略开关决定，默认不放行（结果不可复现，对审计不友好）。严格模式是策略选项
    `function_mode: "strict"`。
- **为什么值得做**：拒绝模式永远追不全扩展带来的危险函数（pg_cron、pgsql-http、各家云的
  函数）；严格模式把「不认识的就拦」变成一句配置。这也是 001 里登记为「已知边界」的那件事
  的解法。
- **导出与核对**：`liannu functions list --dialect <方言> [--category side_effecting]`，输出
  带来源；`policy show-default` 带登记表版本号。

*备选*：只做拒绝模式、把清单列全——永远慢官方一拍。*备选*：严格模式默认开启——大多数
只读分析会用到易变函数（`now()` 是稳定的，`random()` 不是），默认开启误拦太多。

### D4 裁判适配器：进程级协议（ADR-0012）

- **协议**：一个可执行程序（脚本或二进制），从标准输入读换行分隔的 JSON，每行
  `{"id": …, "dialect": …, "sql": …}`；标准输出每行
  `{"id": …, "syntax": "valid" | "invalid", "detail": …}`。可选 `"kind"` 给语句类别。不许有状态，
  同样输入必须同样输出。
- **内置适配器**：

| 方言 | 适配器形态 | 做法 |
| --- | --- | --- |
| PostgreSQL | Rust 测试二进制 | pg_query 18.1.0 解析 |
| SQLite | Rust 测试二进制 | rusqlite（bundled）`prepare` |
| DuckDB | Python 脚本 | duckdb 2.0.1 `extract_statements` |
| ClickHouse | Python 脚本 | chdb 4.5.1 `formatQuery`，错误码 62 |
| SQL Server | PowerShell 脚本（需 .NET 运行时） | ScriptDom 180.154.0 的 `TSql180Parser`，只解析 |
| Hive | Java 程序（需 JDK 与 hive-parser 4.2.1 的 jar） | `ParseDriver.parse`，只建语法树 |
| Spark | Java 程序（需 JDK 与 Spark 4.3.0 的 jar） | `SparkSqlParser`，不带目录 |
| BigQuery | Java 程序（需 x86_64 的 JDK 与打补丁后的 jar） | ZetaSQL 2025.12.1 的 `Parser.parseScript` |
| MySQL | Python 脚本（需容器） | 只读连接 `PREPARE`，错误码 1064 |
| 对照（全部方言） | Python 脚本 | sqlglot 30.40.0 |

- **为什么是进程级而不是库内调用**：裁判分属五种工具链（Rust crate、Python 包、容器里的
  服务、.NET、Java）。进程级协议让每一种都只是一段脚本，测试代码里不出现它们的依赖；没有 Docker、没有 Java 的
  开发者照样跑前五个裁判与 SQL Server 的裁判（需要 .NET）。BigQuery 的裁判最难搭（配方在
  `001-foundation/probe-data/judges/bigquery/NOTES.md`），持续集成里固定在 Linux x86_64 上跑。代价是每次调用有进程启动开销——按批喂语句即可。
- **裁定结果入库**：`corpus/judgments/<方言>.json` 记每条语句的裁定与裁判版本，由
  `liannu judges run` 重新生成。门禁比对的是入库的裁定与引擎的判定，所以门禁本身不需要
  裁判在场；升级裁判时重新生成并审校差异。
- **外部裁判**：策略之外的命令行参数 `--judge <方言>=<命令>`。社区可以给 Oracle、Snowflake、Teradata、
  各家云数仓写自己的裁判；内置目录里登记已知可用的第三方裁判。

*备选*：全部做成 Rust 依赖——DuckDB、ClickHouse、MySQL 没有好用的纯 Rust 解析库，而且把
三种 C / C++ 依赖带进测试环境。*备选*：每次门禁都现场跑裁判——慢，且没有容器的环境跑不了。

### D5 差分门禁变双向（ADR-0012）

- 方向一（安全）：官方认为合法且含写操作的输入，引擎不得放行。
- 方向二（宽松）：官方判语法错误的输入，解析器接受——登记为「已知宽松」，数量只增不减
  需附理由；每个方言的宽松数进支持清单。立项时已知 6 条（`research.md` 1.4）。
- 方向三（缺口）：官方判合法、解析器失败的输入，登记为「已知拒绝写法」，进语料。
- 合法性以入库的裁定为准；B 级方言的裁定来自对照裁判加人工标注，标注为 `annotated`。

### D6 逐写法支持清单由语料生成（ADR-0012）

- `liannu dialects --json` 导出每种方言的四类计数与逐条失败清单。
- 文档站的「方言矩阵」页由脚本从同一份数据生成，数字旁边带「由哪条命令、哪个裁判版本、
  哪一天」生成。手改文档页会被校验拦下。
- 为什么：支持度是一个会随解析器升级漂移的事实，手写页面必然过期。

### D7 执行语法表（ADR-0010）

每种方言登记四样写法，供 006 生成带限额的可执行产物：

| 项 | 内容 | 例 |
| --- | --- | --- |
| 行数限制 | 语法形态（`LIMIT` / `TOP` / `FETCH FIRST`）与「已有限制时怎么办」 | PostgreSQL：`LIMIT n`；SQL Server：`TOP n`；Oracle：`FETCH FIRST n ROWS ONLY` |
| 只读事务 | 开启语句 | PostgreSQL：`BEGIN READ ONLY`；MySQL：`START TRANSACTION READ ONLY` |
| 语句超时 | 语句级超时的设置语句与单位 | PostgreSQL：`SET LOCAL statement_timeout = '3s'`；MySQL：`SET SESSION max_execution_time = 3000` |
| 标识符引用 | 引用符与名字大小写语义的指针 | MySQL：反引号 |

- 某一项某种方言没有（或没核实）就登记为 `unsupported`，006 据此拒绝而不是猜。
- 有裁判的方言，模板实例化后的语句必须过裁判（语法成立）才算登记完成。

### 行为变化登记（相对 001）

| 项 | 001 | 本变更 |
| --- | --- | --- |
| 实验档开关 | 12 种方言构造时须显式开启 | 取消，14 种方言默认可用 |
| 报告的方言标识 | `dialect` + `dialect_tier` | 增加 `dialect_evidence`（`A` / `B`） |
| 函数判定 | 拒绝模式 | 增加严格模式（策略选项，默认仍为拒绝模式） |
| Oracle 序列伪列、数据库链接，SQL Server 锁提示 | 放行（登记为已知缺口） | 拦截 |
| 方言默认清单 | 12 种方言为初版 | 14 种方言全部核实并带来源 |

## 风险与权衡

- [B 级方言的清单核实靠人读文档] → 每条带来源与日期；裁判接口留着，升 A 的路是通的。
- [严格模式误拦用户自定义函数] → 按 schema 放行；报告指出被拦函数所在的 schema，给出策略片段。
- [裁判版本漂移（数据库升级改变语法）] → 裁定结果入库并带版本；升级裁判是显式动作，差异逐条审。
- [登记表生成依赖 PostgreSQL 源码文件路径] → 路径未核实（`research.md` 2.2），apply 第一步先核实；
  核实不到就改为从官方文档页生成。
- [14 份语料的维护量] → 七种云端与数仓方言的语料较薄，各 50 条上下；数量进支持清单，透明。

## Migration Plan

- 未发布，无迁移。001 与本变更都归档前完成的话，实验档开关从未对外存在过。
- 孔明、墨斗零影响：两者用的 PostgreSQL 与 MySQL 行为不变（只多一个报告字段）。
