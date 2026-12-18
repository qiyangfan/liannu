# Research

调研日期：2026-12-17。目的：为「标识符匹配语义」方言事实取 14 种登记方言的官方证据（红线 11）。方法：逐方言取官方文档原文；ClickHouse 官方语法文档未显式陈述标识符大小写，按本仓四引擎探针实测（2026-12-16，见 010 保障批次记录）登记并标注证据形态。核对口径：**未引号匹配**（折叠方向）与**带引号匹配**（折叠/精确）两轴。

## 十四方言证据表

| 方言 | 未引号匹配 | 带引号匹配 | 官方依据 |
| --- | --- | --- | --- |
| PostgreSQL | 折小写 | 精确 | "Quoting an identifier also makes it case-sensitive, whereas unquoted names are always folded to lower case. FOO, foo, and "foo" are considered the same, but "Foo" and "FOO" are different." —— [SQL Syntax: Lexical Structure](https://www.postgresql.org/docs/current/sql-syntax-lexical.html) |
| MySQL（列名/索引/存储例程/事件） | 折叠（永不区分大小写） | 折叠 | "These identifiers are never case-sensitive: column names, column aliases, index names, partition names, stored routine names, event names." —— [Identifier Case Sensitivity](https://dev.mysql.com/doc/refman/8.0/en/identifier-case-sensitivity.html) |
| MySQL（库/表/触发器） | 随 `lower_case_table_names`（0=精确；1/2=折叠） | 同左（部署事实） | "0: comparisons case-sensitive. 1/2: comparisons not case-sensitive"（默认随平台）；引擎零 IO 不可知，由调用方目录 `case_sensitive` 策略声明 —— 同上 |
| SQLite | 折叠（ASCII） | 折叠（引号不影响） | "SQLite is case insensitive for keywords and identifiers"（ASCII）；本仓探针 2026-12-16 实测全折叠 —— [Keywords](https://www.sqlite.org/lang_keywords.html) |
| DuckDB | 折叠 | 折叠 | "SQL is case-insensitive about keywords and identifiers. When returning identifiers, their original cases are preserved." —— [SQL Introduction](https://duckdb.org/docs/stable/sql/introduction) |
| ClickHouse | 精确 | 精确 | 官方语法文档未显式陈述标识符大小写；本仓探针实测全精确（CTE 轮四引擎探针）。证据等级：探针实测，登记为探针口径 |
| Oracle | 折**大写** | 精确 | "Nonquoted identifiers are not case sensitive. Oracle interprets them as uppercase. Quoted identifiers are case sensitive." —— [Database Object Names and Qualifiers](https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/Database-Object-Names-and-Qualifiers.html) |
| SQL Server | 随数据库排序规则（默认 CI，可 CS） | 同左 | "The default collation of the database is assigned to identifiers of objects in a database."（排序规则决定大小写敏感）—— [Database Identifiers](https://learn.microsoft.com/en-us/sql/sql/relational-databases/databases/database-identifiers) |
| Snowflake | 折**大写** | 精确（默认；`QUOTED_IDENTIFIERS_IGNORE_CASE=TRUE` 时折叠） | 未引号 "stored and resolved as uppercase"；带引号 "The case of the identifier is preserved when storing and resolving"；默认引号精确 —— [Identifier Requirements](https://docs.snowflake.com/en/sql-reference/identifiers-syntax) |
| BigQuery（数据集/表名） | 精确（`is_case_insensitive` 可改） | 精确 | "Dataset and table names are case-sensitive unless the is_case_insensitive option is set to TRUE." —— [Lexical structure: Case sensitivity](https://docs.cloud.google.com/bigquery/docs/reference/standard-sql/lexical) |
| BigQuery（列名/字段名） | 折叠 | 折叠 | 同表："Column names: No"（case-sensitive 列 = No）—— 同上 |
| Redshift | 折叠 | 折叠（默认；`enable_case_sensitive_identifier=true` 才区分） | "**ASCII letters in standard and delimited identifiers** are case-insensitive and are folded to lowercase in the database."（标准与带引号一律折叠）—— [Names and identifiers](https://docs.aws.amazon.com/redshift/latest/dg/r_names.html) |
| Hive | 折叠 | 折叠 | "Table names and column names are case insensitive but SerDe and property names are case sensitive." —— [LanguageManual DDL](https://cwiki.apache.org/confluence/display/Hive/LanguageManual+DDL) |
| Spark | 折叠（`spark.sql.caseSensitive=false` 默认） | 折叠（同配置控制） | "Both regular identifiers and delimited identifiers are case-insensitive."（delimited=反引号）—— [Identifier](https://spark.apache.org/docs/latest/sql-ref-identifier.html) |
| Databricks | 折叠 | 折叠 | "Identifiers are case-insensitive when referenced."（delimited=反引号）—— [SQL reference: Identifiers](https://docs.databricks.com/en/sql/language-manual/sql-ref-identifiers.html) |
| Teradata | 折叠 | 折叠 | "Object names are not case-dependent"（与会话模式无关；CASESPECIFIC 只管字符**数据**比较）—— [Object Names](https://docs.teradata.com/r/Lake-Working-with-SQL/SQL-Reference/SQL-Fundamentals/Basic-SQL-Syntax/Object-Names) |

## 归纳出的语义空间

1. **折叠方向**：小写（多数）vs **大写**（Oracle、Snowflake）——事实必须表达方向，不能只有「折/不折」。
2. **引号轴独立**：PostgreSQL/Oracle/Snowflake 引号精确；SQLite/DuckDB/Redshift/Hive/Spark/Databricks/Teradata 引号也折叠；ClickHouse 全精确；BigQuery/MySQL 按对象类分裂。
3. **按对象类分裂**：BigQuery（表/数据集精确、列折叠）、MySQL（列永远折叠、表随部署）——事实必须能按「表类 / 列类」分别声明。
4. **部署依赖项**（`lower_case_table_names`、SQL Server 排序规则、Snowflake 会话参数、Redshift/BigQuery 开关）：引擎零 IO 不可知；调用方目录 `case_sensitive` 策略只覆盖 SQL 标识符与目录 canonical 名的比较。CTE 与别名是 SQL 内部名字，仍按方言事实匹配，避免目录元数据改变局部名称解析与画像。

## 与本仓现状的分歧（实测）

- resolve.rs `cte_matches`（392 行）：带引号一律精确 → SQLite/DuckDB/Redshift/Hive/Spark/Databricks/Teradata 的带引号 CTE 引用漏匹配（方言事实应为折叠）。
- catalog.rs `find_table`（321/328 行等）：丢弃引用侧引号标记、无条件折叠 → PostgreSQL/Oracle/Snowflake/BigQuery 表类的带引号引用误匹配（方言事实应为精确）。
- profile.rs `is_cte`（198 行）：无视引号一律折叠 → 与 resolve 在「带引号定义 + 大小写不同引用」上结论相反（内部自相矛盾）。
- 本仓探针（2026-12-16）：PostgreSQL=未引号折叠/引号原文；SQLite/DuckDB=全折叠；ClickHouse/MySQL 8.4（lctn=0）=全精确——与上表官方口径一致。

## 研究限制

- 官方文档的「折叠」均指 ASCII 字母；非 ASCII 字符各引擎依赖本地化，本变更按 KP-05 口径只折 ASCII，不对非 ASCII 做折叠（各方言一致收严，不模拟本地化）。
- Snowflake `QUOTED_IDENTIFIERS_IGNORE_CASE`、Redshift `enable_case_sensitive_identifier`、BigQuery `is_case_insensitive`、SQL Server CS 排序规则是可配置项：引擎取默认（未配置）语义为方言事实，偏离默认的部署由目录 `case_sensitive` 策略在目录对象查找时覆盖；CTE 与别名不读该目录策略。目录策略与方言事实取更严格者（exact 优先），保守方向与红线 2 一致。
- ClickHouse 官方文档缺口以探针实测补位；若后续官方文档显式陈述与探针冲突，以官方为准并在方言包登记处更新证据。
