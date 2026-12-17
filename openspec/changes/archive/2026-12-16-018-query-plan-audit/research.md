# 研究记录

调研日期：2026-12-16。目标是为 14 种已登记方言各指定至少一种有官方依据的计划输入形态，并明确机器格式、实测性质与格式漂移风险。方言解析支持等级 A/B 不等于计划适配器证据等级；计划格式需要独立记录其产品版本与已验证轮廓。

## 调研结论

1. 没有一个跨数据库的原生 EXPLAIN 计划格式。JSON、XML、结构化行与面向人的文本并存；即使同为 JSON，节点字段和语义也因数据库及版本而异。近期产品版本还会新增输出模式，格式清单必须带调研日期并随官方版本复核。
2. BigQuery 的官方执行计划入口是作业统计 JSON 的 `queryPlan`；它描述已经运行的作业，不是可由连弩生成的 EXPLAIN 估算计划。应支持该输入并标为运行后证据。
3. SQLite 官方说明 `EXPLAIN QUERY PLAN` 的输出细节可能随版本改变。其输入应是原始结构化行而非 shell 绘制的 ASCII 树，并按 SQLite 版本轮廓解析。
4. PostgreSQL、MySQL、DuckDB、ClickHouse 的 `ANALYZE` 类模式会执行查询；连弩只解析调用方交来的结果，绝不发出 SQL、连接数据库或声称自己测得耗时。DuckDB 的 `EXPLAIN ANALYZE` 支持 JSON，另有结构不同的 JSON profiling 输出；ClickHouse 26.7 引入 `EXPLAIN ANALYZE`，当前官方文档说明它沿用 `EXPLAIN PLAN` 的显示选项，包括 JSON。
5. 扫描节点与“慢”不是同义词。只报告计划明确表达的访问路径；不得将扫描节点泛化成必然低效。候选索引未被选择必须同时有“候选索引”和“已选索引”字段作证。
6. Hive 的 JSON 输出针对 `AUTHORIZATION`/`LOCKS` 元数据，不是查询计划；Hive 的计划及 `ANALYZE` 行数以文本呈现。Snowflake `partitionsAssigned` 是编译期剪枝后的上界，不等于执行时实际读取量。Teradata 官方支持文本和 XML 计划；动态计划可能部分执行请求，必须与静态计划区分。
7. 机器可读格式优先；只有官方计划以文本呈现的方言使用受版本约束的文本适配器。无法识别的版本/格式应明确返回错误；已识别但含未知节点时保留节点并标记分析不完整。

## 14 方言计划输入矩阵

| 方言 | 官方计划来源与拟接受输入 | 机器可读性 | 估算/实测边界 | 版本与解析边界 |
| --- | --- | --- | --- | --- |
| PostgreSQL | `EXPLAIN (FORMAT JSON)`；接受 JSON 顶层计划数组。 | 是，JSON。 | 普通 EXPLAIN 是估算；`ANALYZE` 给实际行数/耗时且会执行语句。 | 携带服务器版本与 JSON 轮廓；估算与实际字段分开。来源：[EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html)、[Using EXPLAIN](https://www.postgresql.org/docs/current/using-explain.html)。 |
| MySQL | `EXPLAIN FORMAT=JSON` 的 JSON v1/v2；`EXPLAIN ANALYZE` 的 TREE 输出。 | JSON 估算格式；TREE 为结构化文本。 | `ANALYZE` 实际执行语句；JSON v1 与迭代器树字段不同，不能按同一结构解释。 | 要求显式格式标识和服务器版本；JSON v2 与 TREE 分开适配。来源：[EXPLAIN](https://dev.mysql.com/doc/refman/8.4/en/explain.html)、[EXPLAIN output formats](https://dev.mysql.com/doc/refman/8.4/en/explain-output.html)、[JSON format history](https://dev.mysql.com/blog-archive/new-json-format-for-explain/)。 |
| SQLite | `EXPLAIN QUERY PLAN` 原始行：`node id`、`parent id`、辅助值、`detail`。 | 数据库接口返回结构化行；shell 的树状文本只是展示形式。 | 估算访问路径，不是实际执行耗时。 | 官方声明展示格式会变；必须携带 SQLite 版本，只接受已验证的原始行轮廓。来源：[EXPLAIN QUERY PLAN](https://sqlite.org/eqp.html)。 |
| DuckDB | `EXPLAIN (FORMAT JSON)`、`EXPLAIN ANALYZE (FORMAT JSON)`，以及 `enable_profiling='json'`/`enable_profiling(format := 'json')` 的 profiling JSON。 | 均为 JSON；EXPLAIN 计划、ANALYZE 计划与 profiling 输出使用独立格式 ID。 | 普通 EXPLAIN 给估算；ANALYZE 给实际 cardinality/timing 且会执行查询。Profiling JSON 也来自运行后采集，字段依配置和产品版本变化。 | 要求 DuckDB 版本与格式标识；不得将 profiling JSON 当作 EXPLAIN 计划 JSON。来源：[Profiling](https://duckdb.org/docs/current/dev/profiling)、[EXPLAIN](https://duckdb.org/docs/current/guides/meta/explain)。 |
| ClickHouse | `EXPLAIN PLAN json=1`；`EXPLAIN ANALYZE` 自 26.7 起支持，且当前官方文档说明其接受与 PLAN 相同的显示选项，因此可用 `json=1`。 | 估算与实测计划均可输出 JSON；JSON 计划节点为带 `Node Type`、`Node Id`、`Plans` 等字段的树。 | `EXPLAIN ANALYZE` 会实际运行查询并丢弃结果；提供运行时间、读取行/字节、各步骤耗时与并行度。索引分析可给出过滤的 parts/granules，但不是传统候选索引清单。自 25.9 起，索引输出只有在 `use_query_condition_cache=0`、`use_skip_indexes_on_data_read=0` 时才有可靠解释性。 | `clickhouse-plan-json` 与 `clickhouse-analyze-json` 独立版本轮廓；索引分析另用 `clickhouse-plan-json-indexes` 轮廓并要求调用方显式声明前述设置；实测格式最低版本为 26.7。未知版本/字段布局不支持，缺少设置来源时不以索引输出触发发现。来源：[EXPLAIN](https://clickhouse.com/docs/sql-reference/statements/explain)、[26.7 release](https://clickhouse.com/blog/clickhouse-release-26-07)。 |
| Oracle | `EXPLAIN PLAN` 后由 `DBMS_XPLAN.DISPLAY` 产生的计划行文本；另接受调用方按计划行字段导出的结构化行记录。 | 官方常见展示是计划表格文本；结构化行是显式标记的调用方导出形态。 | `EXPLAIN PLAN` 记录估算计划；实际游标计划属于运行后来源。 | `DBMS_XPLAN` 输出列可随格式选项变化；输入要求声明展示格式与 Oracle 版本，不将任意对齐文本猜成另一格式。来源：[Generating and Displaying Execution Plans](https://docs.oracle.com/en/database/oracle/oracle-database/26/tgsql/generating-and-displaying-execution-plans.html)。 |
| SQL Server | 估算 Showplan XML；接受 `SHOWPLAN_XML` XML 以及明确声明 schema 版本的实际 Showplan XML。 | 是，XML。 | `SET SHOWPLAN_XML` 返回估算计划且不执行语句；实际执行计划来自调用方已运行的语句。 | 读取 XML schema 版本；不支持版本显式报错。来源：[SET SHOWPLAN_XML](https://learn.microsoft.com/en-us/sql/t-sql/statements/set-showplan-xml-transact-sql)。 |
| Snowflake | `EXPLAIN USING JSON`。 | 是，JSON。 | EXPLAIN 给逻辑计划；`partitionsAssigned`/`bytesAssigned` 是编译期剪枝后的运行上界，运行时 join pruning 可进一步减少实际读取；查询历史统计是另一种运行后证据。 | JSON 结构按官方输出格式轮廓解析；保留 Snowflake 服务版本（若来源可提供）与输入格式版本。来源：[EXPLAIN](https://docs.snowflake.com/en/sql-reference/sql/explain)。 |
| BigQuery | 已完成作业的 `statistics.query.queryPlan` JSON。 | 是，Jobs API JSON。 | 该计划来自运行后的作业，含阶段与运行统计；不能称为离线 EXPLAIN 估算。dry run 的字节估算不等同于执行计划。 | 标记 BigQuery Jobs API 版本与作业计划来源；只接受计划字段，不接收或保存凭据。来源：[Query plan explanation](https://cloud.google.com/bigquery/docs/query-plan-explanation)、[Jobs resource](https://cloud.google.com/bigquery/docs/reference/rest/v2/Job)。 |
| Redshift | `EXPLAIN` / `EXPLAIN VERBOSE` 输出文本。 | 否，面向人的文本。 | 查询计划估算成本是同一计划内的相对量，不是毫秒或跨方言可比值。 | 以 Redshift 产品版本和输出配置建立文本轮廓；报告保留原始操作符类别，不将成本换算成耗时。来源：[EXPLAIN](https://docs.aws.amazon.com/redshift/latest/dg/r_EXPLAIN.html)。 |
| Hive | 普通/`EXTENDED`、`CBO [COST|JOINCOST]` 与 `ANALYZE` 计划文本。Hive 2.2.0 起 `ANALYZE` 在计划上标注实际行数；Hive 4.0.0 起支持 CBO 计划。 | 面向人的文本。`FORMATTED` JSON 输出是 `AUTHORIZATION`/`LOCKS` 元数据，不能作为查询计划输入。 | 普通/CBO 为优化器计划；`ANALYZE` 行内同时给出估算与实际行数，归入运行后证据。 | 按 Hive 版本及普通、EXTENDED、CBO、ANALYZE 模式独立建轮廓；拒绝把 JSON 授权/锁元数据解析成计划。来源：[EXPLAIN](https://cwiki.apache.org/confluence/spaces/Hive/pages/27362037/LanguageManual%2BExplain)。 |
| Spark | `EXPLAIN FORMATTED`、`EXTENDED`、`COST` 的文本输出。 | 否，面向人的文本。 | 逻辑计划、优化逻辑计划与物理计划是不同阶段；扫描与 shuffle 风险只从物理计划节点报告。 | 携带 Spark 版本及 explain 模式；不把逻辑计划节点误映射为已执行操作。来源：[EXPLAIN](https://spark.apache.org/docs/latest/sql-ref-syntax-qry-explain.html)。 |
| Databricks | Databricks SQL 的 `EXPLAIN` 模式输出；适配其声明的 Spark/Databricks 运行时计划文本轮廓。 | 否，主要为面向人的计划文本。 | 输出计划阶段按模式区分；实际运行指标须来自作业结果，不从计划文本臆造。 | 记录 Databricks Runtime/SQL Warehouse 版本与模式；不得仅因 Spark 语法相似就共用未经验证的解析器。来源：[EXPLAIN](https://docs.databricks.com/en/sql/language-manual/sql-ref-syntax-qry-explain.html)。 |
| Teradata | 静态 `EXPLAIN` 英文文本或官方 XML 文本输出。 | 文本或 XML。 | 静态 EXPLAIN 不运行 SQL；动态计划可能部分运行请求，必须标为 `dynamic`，不可冒充静态估算或触发静态计划规则。 | `teradata-explain-text` 与 `teradata-explain-xml` 分别建版本轮廓；动态来源不是本 change 的静态计划轮廓。来源：[EXPLAIN request modifier](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Manipulation-Language/Query-and-Workload-Analysis-Statements/EXPLAIN-Request-Modifier)、[Capturing EXPLAIN Text Output in XML Format](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Manipulation-Language/Query-and-Workload-Analysis-Statements/EXPLAIN-Request-Modifier/Usage-Notes/Capturing-EXPLAIN-Text-Output-in-XML-Format)。 |

## 发现证据适用矩阵

同一发现编号不代表每个方言都能提供同样证据。适配器对每个源格式显式声明事实能力；未显示的字段不得由规则猜出。

| 方言 | 可证明扫描路径的计划事实 | 候选索引未选证据 | 可用的运行后字段 |
| --- | --- | --- | --- |
| PostgreSQL | `Seq Scan` / `Parallel Seq Scan` 表示顺序扫描路径；不代表扫描必然低效。 | 否；计划没有完整的候选索引清单。 | `ANALYZE` 节点的实际行数、loops、time；输入源标 actual。 |
| MySQL | JSON `access_type=ALL` 表示全表访问；其他扫描型访问须区分整表与索引扫描。 | 是；需同时有 `possible_keys` 非空与 `key` 为空。 | TREE/受支持版本的 actual rows、loops、timing。 |
| SQLite | 原始 EQP 行 `SCAN` 与 `SEARCH` 可区分遍历与查找路径；索引扫描不能误称表扫描。 | 否；EQP detail 没有“候选索引集合 + 选择结果”配对事实。 | EQP 不提供实际运行行数/耗时。 |
| DuckDB | 扫描操作符可报告；只有载荷明确给出完整输入范围时才称全量扫描。 | 否；计划不提供完整候选索引与已选索引的对照。 | `EXPLAIN ANALYZE` JSON 或 profiling JSON 可含实际 cardinality 与 timing，按各自格式轮廓解析。 |
| ClickHouse | `ReadFromStorage` 等节点证明读取路径，不单独证明全量扫描；`EXPLAIN PLAN indexes=1` 给出已过滤 parts/granules 数，只有显式标注索引分析轮廓且采集设置满足官方条件时，才可据明确总量与剩余量报告计划范围。 | 否；primary/skip index 消除部分 granules 的分析不等于候选索引集合与实际选中索引的配对。 | 26.7+ `EXPLAIN ANALYZE` 可提供运行时间、读取量、各步骤指标与并行度；必须使用 actual JSON 轮廓。 |
| Oracle | `TABLE ACCESS FULL` 可证明全表访问路径；具体对象与过滤条件分开保留。 | 否；计划行显示已选操作，不构成完整候选索引目录。 | 仅调用方另交已执行游标统计时可标 actual。 |
| SQL Server | `Table Scan` 表示堆/表扫描；`Index Scan` 与 `Index Seek` 分开标记。 | 否；`MissingIndexes` 是优化器建议，不等同于完整候选索引未选。 | Actual Showplan 的行数、elapsed time 与 spill。 |
| Snowflake | `partitionsAssigned == partitionsTotal` 时仅报告“编译期未剪枝的计划分区范围”；它是实际读取的上界，运行时 join pruning 可能进一步减少读取。 | 不适用；Snowflake 此计划不提供传统候选索引字段。 | 查询历史来源的执行时间、扫描/溢写统计。 |
| BigQuery | Jobs `queryPlan` 的 READ 阶段本身不证明扫描完整表；需要独立总分区/总输入范围证据，否则不报 `PLAN.001`。 | 不适用；不从 READ 阶段推断索引未命中。 | 作业阶段的运行后 rows、shuffle 与时间统计。 |
| Redshift | `Seq Scan` 可报告顺序扫描路径；“慢”仍需结合实际行数和 workload。 | 否；EXPLAIN 文本不列出完整候选索引集合。 | 单独的运行后查询统计才可标 actual。 |
| Hive | `TableScan` 与明确的分区裁剪信息可报告；缺少总分区基数时不声称全分区扫描。 | 否；计划没有可用的候选索引配对字段。 | Hive 2.2.0+ `EXPLAIN ANALYZE` 文本在节点上以 `估算/实际` 形式给行数；其他外部运行统计须使用单独格式轮廓。 |
| Spark | 物理计划的 scan 与明确 partition filters 可报告；逻辑计划不报告物理扫描。 | 否；操作符不提供候选/已选索引集合。 | 运行后 SQL metrics 的 rows、shuffle 与 spill。 |
| Databricks | 物理 scan、partition pruning 与已知分区总数齐备时报告扫描范围；单独 scan 节点不推全量。 | 否；不推导传统索引命中状态。 | 外部作业计划的 rows、shuffle、spill 与 timing。 |
| Teradata | 计划明确标示全表/全 AMP 扫描时报告该路径；AMP 数量不能单独证明全表读取。 | 否；EXPLAIN 操作不提供完整候选索引集合。 | 外部 DBQL/运行计划字段才可标 actual。 |

## 可报告事实与措辞边界

- **扫描路径**：适配器只在输入计划能证明访问路径或扫描范围时产生 `PLAN.001`。对 Snowflake 等只有编译期剪枝上界的格式，报告限定为“计划扫描范围”，不得声称运行时实际读完全部分区；不说 SQL 必然慢。比如列存仓库扫描、低选择率查询或小表扫描可能是优化器的合理选择。
- **候选索引未选**：`PLAN.002` 只在格式同时提供候选索引集合与已选索引、且前者非空而后者为空时触发。MySQL JSON 的 `possible_keys`/`key` 可满足这项证据；只显示扫描节点或没有目录索引清单时不能推断。
- **估算偏差**：仅在计划的同一节点同时给出可可靠对应的 estimated/actual rows 时比较；数值精确存为十进制文本，不转换为浮点数，不比较不同方言的成本单位。
- **显式 spill / 索引建议**：只报告输入里直接标出的 spill、bytes spilled 或优化器 missing-index recommendation；原样保留“数据库给出的建议”身份，不伪装成连弩生成的建索引结论。
- **证据完整度**：未知节点保留其来源类型并降低完整度；不能因忽略未知节点而返回“无风险”。格式错误、产品版本与已验证格式不符、输入超限均返回明确的 ERROR 状态。
- **静态规则**：`PERF.*` 保持 017 已立项的静态含义与 39 个编号；尤其 `PERF.039` 的无 WHERE 只表示 SQL 结构，不表示全表扫描。

## 命名迁移依据

- 原 `explain/1` 是从 `Analysis` 汇总判定、语义、画像、血缘的语义说明，见 [ADR-0018](../../../../docs/adr/ADR-0013-name-resolution.md)。
- 该操作公开名改为 `interpret`，输出契约改为 `interpretation/1`；新增计划结果使用独立 `query-plan-analysis/1`。
- 新计划分析不复用执行 SQL 所需的 `plan/1`，也不把旧语义报告的 JSON 结构重新标记成计划。
- `explain` 输入要求包含显式方言、格式 ID、必要的产品/格式版本、来源类型和原始计划载荷；格式不可识别时不得猜测其他适配器。

## 官方资料索引

- PostgreSQL: [EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html)、[Using EXPLAIN](https://www.postgresql.org/docs/current/using-explain.html)
- MySQL: [EXPLAIN](https://dev.mysql.com/doc/refman/8.4/en/explain.html)、[EXPLAIN output formats](https://dev.mysql.com/doc/refman/8.4/en/explain-output.html)、[JSON format history](https://dev.mysql.com/blog-archive/new-json-format-for-explain/)
- SQLite: [EXPLAIN QUERY PLAN](https://sqlite.org/eqp.html)
- DuckDB: [EXPLAIN](https://duckdb.org/docs/current/guides/meta/explain)、[Profiling](https://duckdb.org/docs/current/dev/profiling)
- ClickHouse: [EXPLAIN](https://clickhouse.com/docs/sql-reference/statements/explain)、[26.7 release](https://clickhouse.com/blog/clickhouse-release-26-07)
- Oracle: [Generating and Displaying Execution Plans](https://docs.oracle.com/en/database/oracle/oracle-database/26/tgsql/generating-and-displaying-execution-plans.html)
- SQL Server: [SET SHOWPLAN_XML](https://learn.microsoft.com/en-us/sql/t-sql/statements/set-showplan-xml-transact-sql)
- Snowflake: [EXPLAIN](https://docs.snowflake.com/en/sql-reference/sql/explain)
- BigQuery: [Query plan explanation](https://cloud.google.com/bigquery/docs/query-plan-explanation)、[Jobs resource](https://cloud.google.com/bigquery/docs/reference/rest/v2/Job)
- Redshift: [EXPLAIN](https://docs.aws.amazon.com/redshift/latest/dg/r_EXPLAIN.html)
- Hive: [EXPLAIN](https://cwiki.apache.org/confluence/spaces/Hive/pages/27362037/LanguageManual+Explain)
- Spark: [EXPLAIN](https://spark.apache.org/docs/latest/sql-ref-syntax-qry-explain.html)
- Databricks: [EXPLAIN](https://docs.databricks.com/en/sql/language-manual/sql-ref-syntax-qry-explain.html)
- Teradata: [EXPLAIN request modifier](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Manipulation-Language/Query-and-Workload-Analysis-Statements/EXPLAIN-Request-Modifier)、[Capturing EXPLAIN Text Output in XML Format](https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Manipulation-Language/Query-and-Workload-Analysis-Statements/EXPLAIN-Request-Modifier/Usage-Notes/Capturing-EXPLAIN-Text-Output-in-XML-Format)
