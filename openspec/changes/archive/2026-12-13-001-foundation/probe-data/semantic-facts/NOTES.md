# 方言语义事实核对笔记（003-query-understanding 审计）

日期：2026-12-13。实测 = PREPARE / EXPLAIN 只编译不执行；数据在临时容器或内存库里。

## 一、矩阵结果表

接受 = 数据库编译通过；拒绝 = 一定失败；部分 = 有条件；没查到 = 未实测且文档未取到原文。
带「文档」的格子取自现行官方文档原文（`facts.json` 里有 `url` 与 `quote`），未实测。

| # | 事实 | PG 18.6 | MySQL 8.4 严格 | MySQL 宽松 | SQLite 3.53 | DuckDB 2.0.1 | CH 26.11 | Spark 4.3 | Oracle | SQL Server | Snowflake | BigQuery | Redshift | Hive | Databricks | Teradata |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | GROUP BY 输出列别名 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 部分(23ai+) | 拒绝 | 接受 | 接受(文档) | 没查到 | 拒绝(旧证) | 没查到 | 没查到 |
| 2 | GROUP BY 序号 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 部分(参数默认关) | 拒绝 | 接受 | 接受(文档) | 接受 | 部分(参数默认关) | 没查到 | 没查到 |
| 3 | GROUP BY 同选择列表表达式 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 4 | GROUP BY 不在选择列表的列 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 没查到 | 接受 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 5 | 选择列表有未分组列 | 拒绝 | 拒绝(1055) | 接受(任意值) | 接受(裸列) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 拒绝 | 没查到 | 没查到 | 没查到 |
| 6 | 主键函数依赖 | 接受 | 接受 | 接受 | 接受(不强制) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 7 | ORDER BY 输出列别名 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 没查到 | 接受(文档) | 没查到 | 没查到 | 没查到 | 接受 |
| 8 | ORDER BY 序号 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 没查到 | 接受(文档) | 接受 | 部分 | 没查到 | 没查到 |
| 9 | DISTINCT 排序项不在选择列表 | 拒绝 | 拒绝(3065) | 接受 | 接受 | 接受 | 接受 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 10 | 无分组 HAVING 聚合 | 拒绝 | 拒绝(1140) | 接受 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 11 | 无分组 HAVING 非聚合列 | 拒绝 | 接受 | 接受 | 拒绝 | 拒绝 | 接受 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 拒绝(文档推断) | 没查到 | 没查到 | 没查到 | 没查到 |
| 12 | WHERE 用别名(输入列缺席) | 拒绝 | 拒绝 | 拒绝 | 接受 | 接受 | 接受 | 拒绝 | 拒绝 | 没查到 | 没查到 | 拒绝(文档) | 没查到 | 没查到 | 没查到 | 没查到 |
| 13 | HAVING 用别名 | 拒绝 | 接受 | 接受 | 接受 | 接受 | 接受 | 接受 | 部分(23ai+) | 没查到 | 没查到 | 接受(文档) | 没查到 | 没查到 | 没查到 | 没查到 |
| 14 | GROUP BY 两义名(双别名) | 拒绝(按输入列) | 拒绝(1052两义) | 拒绝 | 接受 | 拒绝(按输入列) | 拒绝(重复别名) | 拒绝(按输入列) | 没查到 | 没查到 | 没查到 | 拒绝(文档同类示例) | 没查到 | 没查到 | 没查到 | 没查到 |
| 15 | UNION 列数不同 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝(裸UNION语法先拦) | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 16 | 连接+一侧主键分组 | 拒绝(u.x) | 接受 | 接受 | 接受(不强制) | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 17 | 子查询主键分组 | 拒绝(FD不穿子查询) | 接受 | 接受 | 接受 | 拒绝 | 拒绝 | 拒绝 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 18 | WHERE 名字与输入列冲突 | 接受(输入列) | 接受 | 接受 | 接受(不可区分) | 接受 | 接受 | 接受 | 没查到 | 没查到 | 没查到 | 接受(输入列,文档) | 没查到 | 没查到 | 没查到 | 没查到 |
| 19 | GROUP BY 名字=唯一输入列 | 拒绝(输入列优先) | 拒绝(输入列优先) | 接受 | 接受(不可区分) | 拒绝(输入列优先) | 接受(别名优先!) | 拒绝(输入列优先) | 没查到 | 没查到 | 没查到 | 接受(别名优先!,文档) | 没查到 | 没查到 | 没查到 | 没查到 |
| 20 | ORDER BY 名字与输入列冲突 | 接受(输出列优先) | 接受(不可区分) | 接受 | 接受(别名优先) | 接受 | 接受 | 接受 | 没查到 | 没查到 | 没查到 | 接受(输出别名优先,文档) | 没查到 | 没查到 | 没查到 | 没查到 |
| 21 | 未引号名字大小写 | 折叠(接受) | 区分(拒绝,lctn=0) | 同左 | 不区分(接受) | 不区分(接受) | 区分(拒绝) | 未测 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |
| 22 | 引号名字按原文 | 是(拒绝"PK") | 是(拒绝`T`) | 同左 | 接受(双引号兜底坑) | 接受(整体不区分!) | 是(拒绝) | 未测 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 | 没查到 |

## 二、材料里原有事实的核对结论

1. **【与材料相反·最重要】** `specs/name-resolution/spec.md`「不支持分组别名的方言按表列解析」的 Scenario 写「方言为 postgres，`SELECT amount*2 AS double_amount FROM orders GROUP BY double_amount` → double_amount 未找到」。实测 PG 18.6 `PREPARE` 接受；官方文档原文（sql-select.html GROUP BY 节）：「An expression used inside a grouping_element can be an input column name, or the name or ordinal number of an output column…」。PG 支持分组子句引用输出别名，Scenario 的 GIVEN/THEN 都错了。
2. **【与材料相反】** design.md D1 第④遍「排序与分组子句先看输出别名再看来源列」。GROUP BY 恰好相反：PG 文档明文「In case of ambiguity, a GROUP BY name will be interpreted as an input-column name rather than an output column name」；实测 MySQL（1055 指向输入列）、DuckDB、Spark（MISSING_AGGREGATION 指向 x）全部输入列优先；ClickHouse 是唯一别名优先的特例。ORDER BY 输出列优先是对的（PG 文档「This is the opposite of the choice that GROUP BY will make」、SQLite 文档规则 2）。排序与分组不能共用同一条解析顺序。
3. **【与材料一致】** design.md D3「MySQL 允不允许未分组列取决于 sql_mode」：实测严格拒绝(1055)/宽松接受。
4. **【与材料一致】** design.md D3「SQLite 允许未分组列取任意值」：实测接受，文档「bare column…is considered a feature」。
5. **【与材料一致】** design.md D3「PG 允许主键函数依赖，作为规则里的一个条件」：实测接受；文档「A functional dependency exists if the grouped columns…are the primary key of the table containing the ungrouped column」。补充边界：FD 不穿派生表（事实 17 拒绝）、join 另一侧的列不受保护（事实 16 因 u.x 拒绝）；MySQL 的 FD 检测更强（16、17 都接受）。
6. **【材料没写】** design.md D3 把「宽松度」都挂在 sql_mode/方言上，但实测宽松模式同时放宽了 DISTINCT+ORDER BY 限制（3065 只在 ONLY_FULL_GROUP_BY 下出现，关掉就接受）。「DISTINCT 排序项管不管」在 MySQL 不是固定方言事实，而是随 sql_mode 变的。
7. **【与材料相反】** semantic-validation SEM.009（HAVING 引用既非聚合也非分组的列，默认严重=「一定执行失败」）：MySQL 严格模式实测接受 `SELECT x FROM t HAVING x > 1`（无 GROUP BY、非聚合），ClickHouse 也接受。按严重级报会误报。同时 SQLite 反而拒绝无分组无聚合的 HAVING（连 `HAVING count(*)>1` 都拒绝，"HAVING clause on a non-aggregate query"），比材料假设的更严。
8. **【材料没写】** SEM.005 举例 postgres 要求 DISTINCT 排序列在选择列表（实测拒绝，正确）；但 SQLite/DuckDB/ClickHouse 接受（材料未列），MySQL 随 sql_mode 变化（材料未写）。
9. **【材料没写】** design.md D1 说「方言差异只通过三条事实进入」且暗示是布尔宽松度开关：实测至少有四类不是布尔的东西——(a) 名字优先级（输入列 vs 输出别名，GROUP BY/ORDER BY 各不同）；(b) 函数依赖（PG 仅基础表主键、MySQL 检测到 join 等价与子查询、其余不支持——是能力差别不是开关）；(c) 随会话参数变化的值（MySQL sql_mode、Oracle group_by_position_enabled、Hive position.alias）；(d) 版本相关（Oracle 23ai 起 GROUP BY/HAVING 才接受别名）。
10. **【材料没写】** SEM.008「排序或分组序号越界」：序号本身在 SQL Server（GROUP BY 无序号）、Oracle（默认参数关）、Hive（默认参数关）并不普遍存在；「越界未找到」的门槛只在支持序号的方言成立。序号越界本身本次未实测（不在矩阵）。
11. **【与材料一致】** research.md 第 3 节「PostgreSQL 折叠小写、MySQL 取决于操作系统与系统变量」：PG 实测折叠（SELECT PK 命中 pk）；MySQL Linux 容器 lower_case_table_names=0 表名区分大小写（SELECT x FROM T 拒绝）。SQL Server「取决于排序规则」未实测未取证（没查到）。
12. **【材料没写】** DuckDB 标识符整体不区分大小写（连双引号都匹配不区分），与 PG「引号按原文」直接相反；SQLite 有双引号兜底成字符串字面量的坑，编译通过的探针不能证明大小写语义。
13. **【材料没写·解析器内部】** research.md 第 3 节「USING(col)/NATURAL JOIN 的语法树表示」是解析器实现问题，不是「数据库接受与否」的方言事实，不在矩阵内。PG 文档 USING 节原文已取得（合并列只保留一份、可带 join_using_alias）。

## 三、踩到的坑

- **PG**：`psql -c` 把 NOTICE（DROP TABLE IF EXISTS）也打到 stderr，不能拿 stderr 非空当失败，要认「ERROR」字样。
- **MySQL**：`mysql -e "SELECT @@sql_mode"` 输出带表头，取值必须取最后一行——第一版脚本把表头拼进宽松模式值导致全部误报（已修）。宽松模式必须用真实查询到的 sql_mode 减去 ONLY_FULL_GROUP_BY 再 SET。
- **MySQL PREPARE 的 1140 判定对象是选择列表**：`SELECT x FROM t HAVING count(*)>1` 报 1140（因为 SELECT 里的 x），`SELECT x FROM t HAVING x>1` 反而通过——不能想当然以为是 HAVING 检查本身。
- **ClickHouse（chdb）**：裸 `UNION`（不加 ALL/DISTINCT）直接语法拒绝，列数检查根本轮不到，测事实 15 要补 `UNION ALL` 版本；chdb 的连接对象没有 `.execute`，要用 `.query`。
- **SQLite**：`EXPLAIN` 能拦住 unknown column 与 HAVING 误用，但双引号兜底成字符串字面量会让 `"T"` 这类探针「假通过」。
- **DuckDB**：`SET enable_external_access=false` 必须在建表前设置且同连接不能重开（协调方已验证）。
- **Spark（Java 嵌入）**：Spark 4 的 Scala API 不向 Java 声明受检异常，`catch (AnalysisException)` 直接编译不过；只能 `catch (Throwable)` 按类名分类。分析失败实际抛的是 `ExtendedAnalysisException`（带 [MISSING_AGGREGATION]/[MISSING_GROUP_BY]/[UNRESOLVED_COLUMN] 错误类）。探针表用惰性临时视图（SELECT 常量），只 analyzed 不产生 action。
- **chdb/uv**：协调方提示本机已有 `/tmp/liannu-probe/judges/bin/python`（duckdb 2.0.1 + chdb 4.5.1），避免了慢网拉包；chdb==4.5.1 实际是 ClickHouse 26.11.1.1。
- **Oracle/Snowflake 官方页**：23ai SELECT 页 404、Snowflake constructs/select 页抓取两次网络失败；Oracle 事实改用 19c 官方页 + 23ai/26ai 两篇带原文的第三方文章，已在 facts.json 标注来源等级。

## 四、没查到（仅文档也没拿到原文的格）

- Snowflake：除「GROUP BY 可按名或按位置引用投影列」一条官方快照外，选择列表要求、DISTINCT+ORDER BY、WHERE/HAVING 别名、大小写全部没查到。
- BigQuery：第一轮只拿到旧文档镜像与转述；主会话复核时从现行 query-syntax 页取到了别名可见性、名字优先级、
  序号的原文（见第六节），选择列表强制、FD、DISTINCT 限制仍没查到。
- Redshift：GROUP BY 匹配规则与序号拿到官方原文；别名、ORDER BY 限制没查到。
- Hive：位置别名参数默认值拿到官方原文；别名、DISTINCT 限制、裸列行为只有旧帖子。
- Databricks：文档原文没查到；所有格标注「同源引擎 Spark 4.3 实测参考」，不算实测覆盖。
- Teradata：仅 ORDER BY 别名官方示例页；其余没查到。
- SQL Server：WHERE 别名拒绝、HAVING 别名、大小写行为没查到原文（行为上通行结论是拒绝/排序规则决定，未落 facts.json 结论格）。
- 序号越界（SEM.008 的「越界」分支）与 USING/NATURAL 合并列的数据库侧行为未实测（不在矩阵内）。

## 五、文件清单

- `facts_def.py` + `pg_facts.py` + `mysql_facts.py` + `embed_facts.py`（sqlite/duckdb/chdb 共用）+ `SparkFacts.java` + `assemble_facts.py`，全部可重复运行，路径按脚本所在位置推算。`pg_facts.py` 与 `mysql_facts.py` 连的临时容器由调用方起与删（命令写在各自文件头）；`SparkFacts.java` 用
  `java -cp "<Spark 的 jars 目录>/*" SparkFacts.java <输出.json>` 运行。
- 原始结果：`pg_results.json`、`mysql_results.json`（strict/loose 两份）、`sqlite_results.json`、`duckdb_results.json`、`chdb_results.json`、`spark_results.json`、`sqlite_case.json`、`duckdb_case.json`、`chdb_case.json`。
- 补测：`embedded_clean.py` → `clean_probes.json`（三个内嵌引擎）；`server_clean.sh` → `server_clean.out`（PostgreSQL 与 MySQL）。
- 汇总：`facts.json`（22 条事实 × 15 个引擎口径，330 格）。
- 容器 `liannu-audit-pg-x7q9`、`liannu-audit-my-k3m8` 已于收尾时删除。

## 六、主会话复核（2026-12-13）

- **脚本去掉了写死的临时目录路径**，一律按脚本所在位置找输入、写结果；`assemble_facts.py` 依赖的三个
  `*_case.json` 补进了本目录（之前漏拷）。
- **换一个目录整套重跑**：七个引擎的原始结果与归档的逐字节一致（PostgreSQL 18.6、MySQL 8.4.13、SQLite 3.53.2、
  DuckDB 2.0.1、ClickHouse 26.11、Spark 4.3.0）。
- **改了两处标签，判定都没变**：`mysql_results.json` 与 `facts.json` 里 MySQL 的版本号原来是问号——
  `mysql_facts.py` 把命令行带口令时的一行警告当成了查询失败，已修；`clean_probes.json` 里 SQLite 的版本号
  原来写死成 3.53.1，实际跑的是 3.53.2（本机只有裁判用的那个 Python 同时装了 duckdb 与 chdb），已改成运行时取。
- **补上服务器端的补测**：`server_clean.sh` 重写成 PostgreSQL 与 MySQL 各跑 14 条（与 `embedded_clean.py`
  的探针同一批），输出存为 `server_clean.out`，临时容器用完即删。结论与第 4 节表格一致；其中 MySQL 宽松模式下
  `SELECT x AS y FROM t GROUP BY y` 不报错，按谁解释看不出来（表格里对应一格已改成「按谁未测」）。
- **BigQuery 一列换成现行官方文档原文**（查询语法一页，2026-12-13 取得）：原来 3 格有结论（其中 2 格引的是
  旧文档镜像与第三方转述）、19 格没查到；现在 8 格接受、3 格拒绝，每格在 `facts.json` 里都有 `url` 与 `quote`，
  引文逐条核对过确实出自原文；仍有 11 格没查到（未分组的列、函数依赖、DISTINCT 排序等，文档里没找到明文）。
  都是文档结论，没有实测。
