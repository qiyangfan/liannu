# Research

调研日期：2026-12-16。范围是连弩长期分析能力：导入数据库或执行引擎已经产生的 SQL 执行样本与聚合观测；数据库采集、监控、保留与告警交付留在核心之外。本文记录官方来源证明的信号、原始粒度和适配限制，不将“支持一种 SQL 方言”误解为“其性能遥测有同一种格式”。

## 结论

1. 14 种方言均存在可供外部适配层使用的运行数据或执行遥测来源，但粒度从单次作业、有限环形事件、计划/cursor 累计值，到 session/plan 时间窗聚合不等。Hive 与 SQLite 尤其依赖宿主配置或执行引擎，不存在可直接假定的统一持久慢查询表。
2. 可跨来源表达的是带单位和定义的信号族，不是同名字段的无条件同义词。墙钟时长、数据库执行时长、CPU 时间、排队时间、结果拉取时间、并行任务时间、读取行/字节、slot 或 buffer 消耗的定义都可能不同，必须与来源和观测范围一同保存。
3. 慢查询判断应由调用方为具体指标和统计函数配置阈值。单次尾延迟、高频重复、窗口累计执行时间、读取量与并发排队分别回答不同问题；没有普遍适用的方言无关“慢”阈值，也不应混成无解释的总分。
4. 静态 SQL 形态、执行计划和运行工作负载是三类证据。没有计划节点或来源明确给出的索引使用事实时，运行耗时、扫描行数或字节数都不足以推出“未命中索引”；全表/分区扫描也不自动等于低效，尤其在分析型引擎中。计划关联须有可信关联键，详见 018。
5. 来源原生查询 ID / digest 与 `liannu-fingerprint/1` 不能互换。它们的归并范围可能受数据库、用户、schema、plan、对象 ID、版本、别名和字面量列表长度影响。统一模型必须保留“来源 + 实例/范围 + 原生键”，SQL 可用时另算连弩指纹。
6. 采集配置会造成可见性缺口。有限容量导致淘汰或 catch-all 聚合、日志只保留超过门槛的记录、配置未启用、采样 SQL 只代表某个 fingerprint、时间窗不同、服务刷新延迟、统计重置和游标淘汰，均须在输入中表达或由适配层归一为完整度信息。缺失不等于零。

## 14 方言的官方遥测形态

| 方言 | 官方记录或接口 | 观测粒度与可用信号 | 对规范输入的影响 |
| --- | --- | --- | --- |
| PostgreSQL | [`pg_stat_statements`](https://www.postgresql.org/docs/current/pgstatstatements.html) | 按 query 结构、数据库和用户聚合；提供 calls、总/均值/最小/最大/标准差执行时间、行数、shared/temp blocks 等；有 `stats_since`、重置时间和淘汰计数。queryid 跨大版本不保证稳定。 | 将其标为累计聚合并携带起始/重置时刻、queryid 范围及去分配/容量信息；数据库时间单位为毫秒。查询文本可能为空。 |
| MySQL | [Performance Schema 摘要表](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-statement-summary-tables.html)、[digest 与采样](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-statement-digests.html)、[事件计时](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-timing.html) | 按 `SCHEMA_NAME + DIGEST` 聚合；有 COUNT、总/最小/平均/最大等待时间、直方图及代表性 SQL 样本；历史事件表有限长且受 consumer/instrument 配置影响。时间以近似皮秒呈现，摘要可被截断到 `DIGEST=NULL` 桶，TRUNCATE 会重置或清除统计。 | 区分代表性 SQL 样本与逐条执行事件；适配器须标注 instrumentation、digest 容量/丢失、重置边界和代表性样本，不将 picosecond 数值的显示精度说成测量精度。 |
| SQLite | [`sqlite3_stmt_status`](https://www.sqlite.org/c3ref/c_stmtstatus_counter.html)、[prepared statement scan status](https://www.sqlite.org/c3ref/stmt_scanstatus.html) | 宿主可从单个 prepared statement 获取 full-scan steps、sort、automatic-index rows、VM steps、run 次数和循环扫描数据；接口本身不提供跨进程持久历史。 | 适配器必须明确这些是宿主执行时采集的 statement 级计数；核心不从 EXPLAIN 文本或 SQL 结构补造实际计数。 |
| DuckDB | [Profiling](https://duckdb.org/docs/current/dev/profiling) | 单次执行的 JSON profiling 可提供 latency、operator timing、rows scanned/cardinality、CPU、blocked time、峰值内存与临时目录等；采集依 profiling 配置。 | 区分查询根节点总值与逐算子值、累计与非累计 metrics；未开启 profiling 的查询没有可推断的运行数据。 |
| ClickHouse | [`system.query_log`](https://clickhouse.com/docs/en/operations/system-tables/query_log)、[官方 query-log 分析示例](https://clickhouse.com/blog/clickhouse-debugging-issues-with-system-tables) | 有 QueryStart、QueryFinish、异常等不同事件；完成事件包含 query duration、读写行/字节、内存和可归一查询 hash。相同执行会有开始与完成记录。 | 适配器按事件类型去重并默认选择正确的完成态；多副本/分布式查询需保留 initial/query ID 及执行角色，不能把事件行数当执行次数。 |
| Oracle | [`V$SQL`](https://docs.oracle.com/en/database/oracle/oracle-database/19/refrn/V-SQL.html) | 子 cursor 维度包含 executions、elapsed/CPU time、buffer gets、disk reads、rows processed 等累计统计；elapsed 是数据库时间且并行 worker 累加后可超过墙钟时长。 | 以 cursor/source identity 和生命周期标记累计值；对两次快照求差必须在同一 cursor 生命周期与重置区间内由适配层确认。不能把 `ELAPSED_TIME` 直接解释为用户等待时长。 |
| SQL Server | [Query Store runtime 数据模型](https://learn.microsoft.com/en-us/sql/relational-databases/performance/how-query-store-collects-data?view=sql-server-ver16)、[`sys.query_store_runtime_stats`](https://learn.microsoft.com/sql/relational-databases/system-catalog-views/sys-query-store-runtime-stats-transact-sql) | 按 plan、execution type 与自动时间窗汇总；提供执行数及平均、最小、最大、标准差等运行统计。查询文本相同但 plan-affecting settings 不同可分成不同记录。 | 身份与分组粒度必须包含 plan/context 和 interval；适配器保留成功、取消与异常执行类型，不能只用 query 文本合并。 |
| Snowflake | [`QUERY_HISTORY`](https://docs.snowflake.com/en/sql-reference/account-usage/query_history)、[Query Hash](https://docs.snowflake.com/en/user-guide/query-hash) | 按语句执行记录 query_id、耗时、排队/编译/执行时间、扫描字节、分区、spill、结果行等；另有 canonical/parameterized query hash 和 hash version。某些表类型可能不完整记录短查询或经过采样。 | 区分 execution 与 queue/compile 等时间；携带 hash 版本、warehouse/context 和历史来源完整度。不能默认 history 是所有 workload 的全量样本。 |
| BigQuery | [`INFORMATION_SCHEMA.JOBS`](https://cloud.google.com/bigquery/docs/information-schema-jobs)、[Job REST resource](https://cloud.google.com/bigquery/docs/reference/rest/v2/Job) | 每个 job 可提供处理字节、slot-ms、时段、作业状态和 query plan；脚本父 job 汇总子 job 资源，重复汇总会双计；系统历史保留边界有限。 | 将 job 视为单次作业执行而非传统连接数据库的一次 SQL call；保留 parent/child、retry/final attempt、region 与 cache 状态，聚合时排除会重复覆盖的父记录。 |
| Redshift | [`SYS_QUERY_HISTORY`](https://docs.aws.amazon.com/redshift/latest/dg/SYS_QUERY_HISTORY.html) | 用户查询记录提供 query ID、elapsed/queue/execution/planning time、返回行/字节、执行状态以及 user/generic query hash；某些系统视图另提供 segment/step 级读写与 spill。 | 保留 query_hash_version、队列与执行拆分及父查询/子步骤边界；SQL 文本可能截断，SYS 与旧 STL 查询 ID 不能混作一个命名空间。 |
| Hive | [Hive Metrics](https://hive.apache.org/docs/latest/user/hive-metrics/)、[配置属性](https://hive.apache.org/docs/latest/user/configuration-properties/) | HiveServer2 通过 JMX、JSON、本地文件或 HDFS reporter 暴露操作数、完成数、队列/执行引擎任务等指标；底层执行可为 MapReduce、Tez 或 Spark，采集配置与服务版本影响字段。 | Hive 方言不对应唯一遥测 schema。适配器需声明发行版、HS2/执行引擎、reporter 和 query/operation 到任务的关联，未提供的维度保持缺失。 |
| Spark | [Monitoring and Instrumentation](https://spark.apache.org/docs/latest/monitoring)、[Web UI SQL 详情](https://spark.apache.org/docs/latest/web-ui.html) | Spark SQL 执行与阶段任务有持续时间及算子/执行指标；应用退出后需启用 event log 并由 History Server 复原。 | 分别标识 SQL execution、job/stage/task；task CPU 时长求和不等于 query wall-clock；未持久化 event log 时不能假设可回溯。 |
| Databricks | [Query History API](https://docs.databricks.com/api/query-history/v1/query-history)、[`system.query.history`](https://docs.databricks.com/gcp/en/admin/system-tables/query-history) | 语句执行 ID 与历史记录提供 duration、compile/queue/execution、rows/bytes/files/partitions、spill、shuffle、result cache 与来源实体；系统表有访问权限和数据可用延迟。 | 保留 query execution ID、workspace/warehouse/compute 与 source；分开 provisioning/capacity queue、execution 和 result fetch，并遵循授权与延迟完整度。 |
| Teradata | [DBQL logging controls](https://docs.teradata.com/r/Lake-Database-Reference/Database-Administration/Tracking-Query-Behavior-with-Database-Query-Logging-Operational-DBAs/SQL-Statements-to-Control-Logging/LIMIT-Logging-Options)、[SUMMARY logging](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Definition-Language-Detailed-Topics/BEGIN-QUERY-CAPTURE-COMMENT/BEGIN-QUERY-LOGGING/Using-SUMMARY-Query-Logging-for-Tactical-Queries) | DBQL 可记录 query/step 明细，也可按 collection period 对 session 汇总 query count、elapsed、CPU、I/O；阈值日志可能只为超阈执行写明细。 | 声明 logging mode、阈值和 collection period；阈值以下只计总量的场景必须标成有选择偏差，不能据此声称样本完整或推导未记录执行耗时。 |

## 横向模型约束

### 执行样本与聚合不可混算

- 单次执行记录回答尾部个例问题；聚合记录回答重复负担、均值/分位或来源窗口问题。只有聚合来源直接提供的统计函数（例如 `avg`、`max`、`p95`）可按该函数解释；单次观测样本不能冒充完整总体分布。
- 从单次样本重算时，只能声明基于当前导入集合的 count/sum/min/max/mean。若来源只采慢查询或做抽样，该结果必须带采样完整度；不得把它宣称为真实总体百分位。
- 一个来源可能同时提供单次日志与累积摘要，或父/子作业、QueryStart/QueryFinish、plan/cursor 多版本。适配器负责来源内的事件去重和父子口径归一；核心不按 SQL 文本猜重复。

### 指标单位和计时边界不可抹平

- 同名 `duration` 可能包括或排除排队、编译、取结果和并行 worker；CPU/task 时间可大于墙钟。窗口累计 elapsed、平均执行时间、最大单次 latency、队列时长分别建为不同 metric identity。
- 数值的原生单位和来源定义应被保留；进入统一阈值比较前，只允许按显式且精确的单位换算规则转换。缺单位、精度不足或不同定义不兼容时，保留原值并跳过对应阈值，不猜。
- 累积计数器可能随全局/单 query reset、服务重启、cursor eviction、session 生命周期或日志清理归零。两快照差值的合法性检查属于读取来源的适配器；导入核心应收到带 temporality、窗口或 reset epoch 的观测，不能自行假设计数单调。

### 查询身份和证据关联

- 来源键需有 namespace 和 scope（例如实例、数据库/schema、用户/role、warehouse、plan、执行引擎、算法版本）；纯 `query_id` 字符串没有足够的全局唯一性。
- 原生 digest/hash 由数据库自身的解析、schema、plan/context 和算法版本决定；`liannu-fingerprint/1` 是 SQL AST 结构指纹，既不承诺等于原生 digest，也不替代实例范围。若按 SQL 指纹跨源归并，报告须显示关联算法和明确范围。
- 导入样本所带 SQL 若能由连弩方言解析，可计算画像与静态 `PERF.*`；计划报告须由输入提供并具有明确可信关联，不得从共同文本、相近时间或哈希偶合宣称计划属于该次执行。

### 全表扫描、索引与联表风险的证据归属

- 实际扫描的行数/字节/分区可说明工作量，不能单独证明数据库做了表全扫描；没有索引命中计数也不等于索引未命中。
- `PERF.*` 是语法结构或调用方目录的预运行提示；`PLAN.*` 是外部计划格式明确呈现的计划事实；工作负载指标是外部执行记录/摘要中的运行信号。报告可以并列这些证据，但每项必须保留来源和关联置信边界。
- “高频联表”可作为 workload group 的频次/累计负担视图；JOIN 数或跨表 shape 是画像事实；只有运行计划或来源指标能证实时才陈述 join 物理执行、shuffle 或放大行数。不能由 SQL JOIN 数直接宣称“联表风暴”。

## 来源资料清单

- PostgreSQL：[pg_stat_statements](https://www.postgresql.org/docs/current/pgstatstatements.html)
- MySQL：[Statement Summary Tables](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-statement-summary-tables.html)、[Statement Digests and Sampling](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-statement-digests.html)、[Event Timing](https://dev.mysql.com/doc/refman/8.4/en/performance-schema-timing.html)
- SQLite：[Statement Status Counters](https://www.sqlite.org/c3ref/c_stmtstatus_counter.html)、[Prepared Statement Scan Status](https://www.sqlite.org/c3ref/stmt_scanstatus.html)
- DuckDB：[Profiling](https://duckdb.org/docs/current/dev/profiling)
- ClickHouse：[system.query_log](https://clickhouse.com/docs/en/operations/system-tables/query_log)、[Query log examples](https://clickhouse.com/blog/clickhouse-debugging-issues-with-system-tables)
- Oracle：[V$SQL](https://docs.oracle.com/en/database/oracle/oracle-database/19/refrn/V-SQL.html)
- SQL Server：[How Query Store collects data](https://learn.microsoft.com/en-us/sql/relational-databases/performance/how-query-store-collects-data?view=sql-server-ver16)、[sys.query_store_runtime_stats](https://learn.microsoft.com/sql/relational-databases/system-catalog-views/sys-query-store-runtime-stats-transact-sql)
- Snowflake：[QUERY_HISTORY](https://docs.snowflake.com/en/sql-reference/account-usage/query_history)、[Query Hash](https://docs.snowflake.com/en/user-guide/query-hash)
- BigQuery：[INFORMATION_SCHEMA.JOBS](https://cloud.google.com/bigquery/docs/information-schema-jobs)、[Job resource](https://cloud.google.com/bigquery/docs/reference/rest/v2/Job)
- Redshift：[SYS_QUERY_HISTORY](https://docs.aws.amazon.com/redshift/latest/dg/SYS_QUERY_HISTORY.html)
- Hive：[Hive Metrics](https://hive.apache.org/docs/latest/user/hive-metrics/)、[Configuration Properties](https://hive.apache.org/docs/latest/user/configuration-properties/)
- Spark：[Monitoring and Instrumentation](https://spark.apache.org/docs/latest/monitoring)、[Web UI](https://spark.apache.org/docs/latest/web-ui.html)
- Databricks：[Query History API](https://docs.databricks.com/api/query-history/v1/query-history)、[Query history system table](https://docs.databricks.com/gcp/en/admin/system-tables/query-history)
- Teradata：[DBQL LIMIT logging](https://docs.teradata.com/r/Lake-Database-Reference/Database-Administration/Tracking-Query-Behavior-with-Database-Query-Logging-Operational-DBAs/SQL-Statements-to-Control-Logging/LIMIT-Logging-Options)、[SUMMARY query logging](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Definition-Language-Detailed-Topics/BEGIN-QUERY-CAPTURE-COMMENT/BEGIN-QUERY-LOGGING/Using-SUMMARY-Query-Logging-for-Tactical-Queries)

本矩阵只标明官方资料中可核实的遥测面，不构成每个方言/版本均有同等字段、稳定保留期或相同采集性能开销的承诺。具体外部适配器仍须按它所支持的数据库产品版本、采集配置和字段定义提供独立证据与冻结样例。
