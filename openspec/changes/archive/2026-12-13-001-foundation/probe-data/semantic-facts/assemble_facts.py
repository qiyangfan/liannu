#!/usr/bin/env python3
"""汇总实测与文档结果，生成 facts.json。可重复运行。"""
import json, os

D = os.path.dirname(os.path.abspath(__file__)) + "/"
pg = json.load(open(D + "pg_results.json"))
my = json.load(open(D + "mysql_results.json"))
sq = json.load(open(D + "sqlite_results.json"))
du = json.load(open(D + "duckdb_results.json"))
ch = json.load(open(D + "chdb_results.json"))
sp_raw = json.load(open(D + "spark_results.json"))
sp = {r["key"]: r for r in sp_raw}
sq_case = json.load(open(D + "sqlite_case.json"))
du_case = json.load(open(D + "duckdb_case.json"))
ch_case = json.load(open(D + "chdb_case.json"))

def M(res, detail=None):
    d = dict(res)
    if detail is not None:
        d["detail"] = detail
    return {"verdict": d["verdict"], "evidence": "实测",
            "detail": d.get("detail", ""), "version": d.get("version", "")}

def R(verdict, url, quote, detail=""):
    return {"verdict": verdict, "evidence": "报告值", "url": url, "quote": quote, "detail": detail}

def NA(note=""):
    return {"verdict": "没查到", "evidence": "报告值", "detail": note}

PG_DOC = "https://www.postgresql.org/docs/current/sql-select.html"
MY_DOC = "https://dev.mysql.com/doc/refman/8.4/en/group-by-handling.html"
SQ_DOC = "https://sqlite.org/lang_select.html"
ORA_19 = "https://docs.oracle.com/en/database/oracle/oracle-database/19/sqlrf/SELECT.html"
ORA_23 = "https://gavinsoorma.com.au/knowledge-base/oracle-database-23ai-group-by-enhancements"
ORA_26 = "https://dev.to/vahidusefzadeh/oracle-database-23ai-group-by-and-having-using-column-aliases-5fen"
SS_OB = "https://learn.microsoft.com/en-us/sql/t-sql/queries/select-order-by-clause-transact-sql?view=sql-server-ver17"
SS_GB = "https://learn.microsoft.com/en-us/sql/t-sql/queries/select-group-by-transact-sql?view=sql-server-ver17"
SN_GB = "https://docs.snowflake.com/en/sql-reference/constructs/group-by"
BQ_DOC = "https://cloud.google.com/bigquery/docs/reference/standard-sql/query-syntax"
RS_GB = "https://docs.aws.amazon.com/redshift/latest/dg/r_GROUP_BY_clause.html"
HI_GB = "https://hive.apache.org/docs/latest/language/languagemanual-groupby"
TD_OB = "https://docs.teradata.com/r/Enterprise_IntelliFlex_VMware/SQL-Data-Manipulation-Language/SELECT-Statements/ORDER-BY-Clause/ORDERING-BY-Clause-Examples/Example-Ordering-By-a-Column-Alias-Name"

FACTS = [
    (1, "分组子句写输出列别名", "SELECT x + 1 AS z FROM t GROUP BY z", {
        "postgres": M(pg["group_alias"]),
        "mysql_strict": M(my["strict"]["group_alias"]), "mysql_loose": M(my["loose"]["group_alias"]),
        "sqlite": M(sq["group_alias"]), "duckdb": M(du["group_alias"]), "clickhouse": M(ch["group_alias"]),
        "spark": M(sp["group_alias"]),
        "oracle": R("部分（有条件）", ORA_23, "23ai: `group by owner, \"Object Type\"` 可用；此前 ORA-00904: \"Object Type\": invalid identifier",
                    "≤21c 拒绝，23ai 起接受（23ai 起官方示例与第三方知识库一致；19c 官方原文见事实 13 的 alias 条）"),
        "sqlserver": R("拒绝", SS_GB, "A GROUP BY column expression can't contain a column alias that you define in the SELECT list."),
        "snowflake": R("接受", SN_GB, "A GROUP BY clause can reference expressions in the projection clause by name or by position."),
        "bigquery": R("接受", BQ_DOC, "GROUP BY clauses may also refer to aliases. If a query contains aliases in the SELECT clause, those aliases override names in the corresponding FROM clause.",
                      "现行官方文档原文（2026-12-13 取自 query-syntax 页）"),
        "redshift": NA(), "hive": R("拒绝", "https://stackoverflow.com/questions/29443253/hive-more-clean-way-to-select-as-and-group-by",
                                    "Hive cannot recognize the alias name 'year'", "2015 年帖子，对应旧版本；现行版本未取到官方原文"),
        "databricks": NA("未取到 Databricks 文档原文；同源引擎 Spark 4.3 实测为接受"),
        "teradata": NA()}),
    (2, "分组子句写序号", "SELECT x FROM t GROUP BY 1", {
        "postgres": M(pg["group_ordinal"]), "mysql_strict": M(my["strict"]["group_ordinal"]),
        "mysql_loose": M(my["loose"]["group_ordinal"]), "sqlite": M(sq["group_ordinal"]),
        "duckdb": M(du["group_ordinal"]), "clickhouse": M(ch["group_ordinal"]), "spark": M(sp["group_ordinal"]),
        "oracle": R("部分（有条件）", ORA_23, "ALTER SESSION SET group_by_position_enabled=TRUE;（默认 FALSE）之后 GROUP BY 1,2 才可用"),
        "sqlserver": R("拒绝", SS_GB, "GROUP BY 语法只有 column-expression / ROLLUP / CUBE / GROUPING SETS，无序号形式（全文无 positional 项）"),
        "snowflake": R("接受", SN_GB, "A GROUP BY clause can reference expressions in the projection clause by name or by position."),
        "bigquery": R("接受", BQ_DOC, "The GROUP BY clause can refer to expression names in the SELECT list. The GROUP BY clause also allows ordinal references to expressions in the SELECT list, using integer values.",
                      "现行官方文档原文"),
        "redshift": R("接受", RS_GB, "Expressions in the GROUP BY clause can also reference the select list by using ordinal numbers."),
        "hive": R("部分（有条件）", HI_GB, "For Hive 0.11.0 through 2.1.x, set hive.groupby.orderby.position.alias to true (the default is false). For Hive 2.2.0 and later, set hive.groupby.position…"),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), "teradata": NA()}),
    (3, "分组子句写与选择列表相同的表达式", "SELECT x + 1 FROM t GROUP BY x + 1", {
        "postgres": M(pg["group_same_expr"]), "mysql_strict": M(my["strict"]["group_same_expr"]),
        "mysql_loose": M(my["loose"]["group_same_expr"]), "sqlite": M(sq["group_same_expr"]),
        "duckdb": M(du["group_same_expr"]), "clickhouse": M(ch["group_same_expr"]), "spark": M(sp["group_same_expr"]),
        "oracle": R("接受", ORA_19, "If the select list and GROUP BY columns of a top-level query or of a subquery do not match, then the statement results in ORA-00979.",
                    "选择列表表达式与 GROUP BY 相同即「匹配」"),
        "sqlserver": R("接受", SS_GB, "允许示例：SELECT ColumnA + ColumnB FROM T GROUP BY ColumnA + ColumnB;"),
        "snowflake": NA(), "bigquery": NA(), "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), "teradata": NA()}),
    (4, "分组子句写不在选择列表里的列", "SELECT count(*) FROM t GROUP BY y", {
        "postgres": M(pg["group_non_selected"]), "mysql_strict": M(my["strict"]["group_non_selected"]),
        "mysql_loose": M(my["loose"]["group_non_selected"]), "sqlite": M(sq["group_non_selected"]),
        "duckdb": M(du["group_non_selected"]), "clickhouse": M(ch["group_non_selected"]), "spark": M(sp["group_non_selected"]),
        "sqlserver": R("接受", SS_GB, "The column must appear in the FROM clause of the SELECT statement, but isn't required to appear in the SELECT list."),
        "oracle": NA(), "snowflake": NA(), "bigquery": NA(), "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), "teradata": NA()}),
    (5, "选择列表里有未分组的列", "SELECT x, y FROM t GROUP BY x", {
        "postgres": M(pg["select_ungrouped"]), "mysql_strict": M(my["strict"]["select_ungrouped"]),
        "mysql_loose": M(my["loose"]["select_ungrouped"]), "sqlite": M(sq["select_ungrouped"]),
        "duckdb": M(du["select_ungrouped"]), "clickhouse": M(ch["select_ungrouped"]), "spark": M(sp["select_ungrouped"]),
        "oracle": R("拒绝", ORA_19, "If the select list and GROUP BY columns of a top-level query or of a subquery do not match, then the statement results in ORA-00979."),
        "sqlserver": R("拒绝", SS_GB, "you must include each table or view column in the GROUP BY list if you use it in any nonaggregate expression in the <select> list"),
        "redshift": R("拒绝", RS_GB, "The list of columns or expressions must match the list of non-aggregate expressions in the select list of the query."),
        "snowflake": NA(), "bigquery": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝 [MISSING_AGGREGATION]"), "teradata": NA()}),
    (6, "分组列是主键且选择列表有其他列（函数依赖）", "SELECT pk, x FROM t GROUP BY pk", {
        "postgres": M(pg["fd_pk"]), "mysql_strict": M(my["strict"]["fd_pk"]), "mysql_loose": M(my["loose"]["fd_pk"]),
        "sqlite": M(sq["fd_pk"]), "duckdb": M(du["fd_pk"]), "clickhouse": M(ch["fd_pk"]), "spark": M(sp["fd_pk"]),
        "oracle": R("拒绝", ORA_19, "同事实 5：选择列表与 GROUP BY 不匹配即 ORA-00979；未见任何主键函数依赖豁免条款"),
        "sqlserver": R("拒绝", SS_GB, "同事实 5 的强制条款；全文无函数依赖豁免"),
        "snowflake": NA(), "bigquery": NA(), "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝"), "teradata": NA()}),
    (7, "排序子句写输出列别名", "SELECT x + 1 AS z FROM t ORDER BY z", {
        "postgres": M(pg["order_alias"]), "mysql_strict": M(my["strict"]["order_alias"]),
        "mysql_loose": M(my["loose"]["order_alias"]), "sqlite": M(sq["order_alias"]),
        "duckdb": M(du["order_alias"]), "clickhouse": M(ch["order_alias"]), "spark": M(sp["order_alias"]),
        "oracle": R("接受", ORA_19, "The alias can be used in the order_by_clause but not other clauses in the query"),
        "sqlserver": R("接受", SS_OB, "You can specify a sort column as a name or column alias, or as a non-negative integer representing the position of the column in the select list."),
        "teradata": R("接受", TD_OB, "官方示例页：Example: Ordering By a Column Alias Name"),
        "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "Column aliases from a FROM clause or SELECT list are allowed. If a query contains aliases in the SELECT clause, those aliases override names in the corresponding FROM clause.",
                      "ORDER BY 子句一节，现行官方文档原文"),
        "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), }),
    (8, "排序子句写序号", "SELECT x FROM t ORDER BY 1", {
        "postgres": M(pg["order_ordinal"]), "mysql_strict": M(my["strict"]["order_ordinal"]),
        "mysql_loose": M(my["loose"]["order_ordinal"]), "sqlite": M(sq["order_ordinal"]),
        "duckdb": M(du["order_ordinal"]), "clickhouse": M(ch["order_ordinal"]), "spark": M(sp["order_ordinal"]),
        "oracle": R("接受", ORA_19, "Specify a position to order rows by the value of the expressions in that position of the select list"),
        "sqlserver": R("接受", SS_OB, "or as a non-negative integer representing the position of the column in the select list"),
        "redshift": R("接受", RS_GB, "示例：group by 1,2  order by 3, 4, 2, 1"),
        "hive": R("部分（有条件）", "https://hive.apache.org/docs/latest/language/languagemanual-sortby",
                  "For Hive 0.11.0 through 2.1.x, set hive.groupby.orderby.position.alias to true (the default is false).",
                  "位置别名受参数控制；现行版本 ORDER BY 的默认值未取到原文"),
        "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "GROUP BY and ORDER BY can also refer to a third group: Integer literals, which refer to items in the SELECT list. The integer 1 refers to the first item in the SELECT list, 2 refers to the second item, etc.",
                      "现行官方文档原文"),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), "teradata": NA()}),
    (9, "DISTINCT 后按不在选择列表里的列排序", "SELECT DISTINCT x FROM t ORDER BY y", {
        "postgres": M(pg["distinct_order_non_selected"]), "mysql_strict": M(my["strict"]["distinct_order_non_selected"]),
        "mysql_loose": M(my["loose"]["distinct_order_non_selected"]), "sqlite": M(sq["distinct_order_non_selected"]),
        "duckdb": M(du["distinct_order_non_selected"]), "clickhouse": M(ch["distinct_order_non_selected"]),
        "spark": M(sp["distinct_order_non_selected"]),
        "oracle": R("拒绝", ORA_19, "若 DISTINCT/UNIQUE，则 ORDER BY 表达式必须在选择列表内，否则 ORA-01791: not a SELECTed expression",
                    "ORA-01791 文本取自 Oracle 错误码文档与 SELECT 页约束的通行表述"),
        "sqlserver": R("拒绝", SS_OB, "If the SELECT statement contains one of the following clauses or operators, you must define column names and aliases specified in the ORDER BY clause in the select list: … SELECT DISTINCT"),
        "snowflake": NA(), "bigquery": NA(), "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝"), "teradata": NA()}),
    (10, "没有分组子句却在 HAVING 里用聚合", "SELECT x FROM t HAVING count(*) > 1", {
        "postgres": M(pg["having_agg_no_group"]), "mysql_strict": M(my["strict"]["having_agg_no_group"]),
        "mysql_loose": M(my["loose"]["having_agg_no_group"]), "sqlite": M(sq["having_agg_no_group"]),
        "duckdb": M(du["having_agg_no_group"]), "clickhouse": M(ch["having_agg_no_group"]),
        "spark": M(sp["having_agg_no_group"]),
        "oracle": R("拒绝", ORA_19, "选择列表与 GROUP BY 不匹配即 ORA-00979（HAVING 使查询成为聚合查询，选择列表的非聚合列仍受限）"),
        "sqlserver": R("拒绝", SS_GB, "同事实 5 的强制条款（HAVING 不改变对选择列表的要求）"),
        "snowflake": NA(), "bigquery": NA(), "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝 [MISSING_GROUP_BY]"), "teradata": NA()}),
    (11, "没有分组子句且 HAVING 引用非聚合列", "SELECT x FROM t HAVING x > 1", {
        "postgres": M(pg["having_nonagg_no_group"]), "mysql_strict": M(my["strict"]["having_nonagg_no_group"]),
        "mysql_loose": M(my["loose"]["having_nonagg_no_group"]), "sqlite": M(sq["having_nonagg_no_group"]),
        "duckdb": M(du["having_nonagg_no_group"]), "clickhouse": M(ch["having_nonagg_no_group"]),
        "spark": M(sp["having_nonagg_no_group"]),
        "oracle": R("拒绝", ORA_19, "同事实 5（HAVING 里的非聚合列同样要求在 GROUP BY 内）"),
        "sqlserver": R("拒绝", SS_GB, "同事实 5 的强制条款"),
        "snowflake": NA(),
        "bigquery": R("拒绝", BQ_DOC, "Aggregation doesn't have to be present in the HAVING clause itself, but aggregation must be present in at least one of the following forms",
                      "按文档推断：全句没有聚合函数即不满足；未实测"),
        "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝 [MISSING_GROUP_BY]"), "teradata": NA()}),
    (12, "WHERE 里用输出列别名（同名输入列不存在）", "SELECT x + 1 AS z FROM t WHERE z > 1", {
        "postgres": M(pg["where_alias_input_absent"]),
        "mysql_strict": M(my["strict"]["where_alias_input_absent"]), "mysql_loose": M(my["loose"]["where_alias_input_absent"]),
        "sqlite": M(sq["where_alias_input_absent"]), "duckdb": M(du["where_alias_input_absent"]),
        "clickhouse": M(ch["where_alias_input_absent"]), "spark": M(sp["where_alias_input_absent"]),
        "oracle": R("拒绝", ORA_19, "The alias can be used in the order_by_clause but not other clauses in the query"),
        "sqlserver": NA("无明文原文；通行行为为拒绝（ORA-00904 同类错误），未取证不落结论"),
        "snowflake": NA(),
        "bigquery": R("拒绝", BQ_DOC, "The WHERE clause only references columns available via the FROM clause; it can't reference SELECT list aliases.",
                      "现行官方文档原文；启用可选特性 reusable column aliases 之后才可以在 WHERE 里用别名"),
        "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为拒绝 [UNRESOLVED_COLUMN]"), "teradata": NA()}),
    (13, "HAVING 里用输出列别名", "SELECT x, count(*) AS n FROM t GROUP BY x HAVING n > 1", {
        "postgres": M(pg["having_alias"]), "mysql_strict": M(my["strict"]["having_alias"]),
        "mysql_loose": M(my["loose"]["having_alias"]), "sqlite": M(sq["having_alias"]),
        "duckdb": M(du["having_alias"]), "clickhouse": M(ch["having_alias"]), "spark": M(sp["having_alias"]),
        "oracle": R("部分（有条件）", ORA_26, "Starting with Oracle AI Database 26ai, you can use column aliases directly in the GROUP BY and HAVING clauses.（文中实测库为 23ai Free）",
                    "≤21c ORA-00904 拒绝；23ai 起可用"),
        "mysql 文档佐证": R("接受", MY_DOC, "The MySQL extension permits the use of an alias in the HAVING clause for the aggregated column"),
        "sqlserver": NA(), "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "The HAVING clause references columns available via the FROM clause, as well as SELECT list aliases.",
                      "现行官方文档原文"),
        "redshift": NA(), "hive": NA(),
        "databricks": NA("同源引擎 Spark 4.3 实测为接受"), "teradata": NA()}),
    (14, "分组子句名字与输入列同名（两义：别名也同名）", "SELECT x AS y, y AS y FROM t GROUP BY y", {
        "postgres": M(pg["group_alias_input_conflict"], "错误指向 t.x：GROUP BY y 被解析为输入列 t.y"),
        "mysql_strict": M(my["strict"]["group_alias_input_conflict"]), "mysql_loose": M(my["loose"]["group_alias_input_conflict"]),
        "sqlite": M(sq["group_alias_input_conflict"]), "duckdb": M(du["group_alias_input_conflict"],
                "错误指向 column x：按输入列 t.y 解释"),
        "clickhouse": M(ch["group_alias_input_conflict"]), "spark": M(sp["group_alias_input_conflict"],
                "错误指向 x 未分组：按输入列 t.y 解释"),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(),
        "bigquery": R("拒绝", BQ_DOC, "A SELECT list or subquery containing multiple explicit or implicit aliases of the same name is allowed, as long as the alias name isn't referenced elsewhere in the query, since the reference would be ambiguous. … The following query contains aliases that are ambiguous in the GROUP BY clause because they are duplicated in the SELECT list",
                      "官方文档里的同类示例（两个别名同名又在 GROUP BY 里引用）；未实测"),
        "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (15, "集合运算两侧列数不同", "SELECT x FROM t UNION SELECT x, y FROM t", {
        "postgres": M(pg["union_col_count"]), "mysql_strict": M(my["strict"]["union_col_count"]),
        "mysql_loose": M(my["loose"]["union_col_count"]), "sqlite": M(sq["union_col_count"]),
        "duckdb": M(du["union_col_count"]), "clickhouse": M(ch["union_col_count"],
                "裸 UNION 先被 ClickHouse 语法拒绝（须写 UNION ALL/DISTINCT）；补测 UNION ALL 列数不同：拒绝，UNION_ALL_RESULT_STRUCTURES_MISMATCH"),
        "spark": M(sp["union_col_count"]),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(), "bigquery": NA(), "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (16, "连接后按一侧主键分组选该侧其他列", "SELECT t.pk, t.x, u.x FROM t JOIN u ON t.pk = u.pk GROUP BY t.pk", {
        "postgres": M(pg["fd_join"], "t.x 可（函数依赖成立），u.x 不可"),
        "mysql_strict": M(my["strict"]["fd_join"]), "mysql_loose": M(my["loose"]["fd_join"]),
        "sqlite": M(sq["fd_join"]), "duckdb": M(du["fd_join"]), "clickhouse": M(ch["fd_join"]),
        "spark": M(sp["fd_join"]),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(), "bigquery": NA(), "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (17, "分组对象是子查询输出列且该列来自主键", "SELECT s.pk, s.x FROM (SELECT pk, x FROM t) s GROUP BY s.pk", {
        "postgres": M(pg["fd_subquery"], "PG 的函数依赖不穿过派生表"),
        "mysql_strict": M(my["strict"]["fd_subquery"]), "mysql_loose": M(my["loose"]["fd_subquery"]),
        "sqlite": M(sq["fd_subquery"]), "duckdb": M(du["fd_subquery"]), "clickhouse": M(ch["fd_subquery"]),
        "spark": M(sp["fd_subquery"]),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(), "bigquery": NA(), "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (18, "WHERE 里的名字与同名输入列冲突", "SELECT y AS x FROM t WHERE x > 1", {
        "postgres": M(pg["where_alias_input_exists"], "按输入列 x 解释（别名不在 WHERE 作用域）"),
        "mysql_strict": M(my["strict"]["where_alias_input_exists"]), "mysql_loose": M(my["loose"]["where_alias_input_exists"]),
        "sqlite": M(sq["where_alias_input_exists"], "编译均接受；别名/输入列谁优先仅凭编译无法区分"),
        "duckdb": M(du["where_alias_input_exists"]), "clickhouse": M(ch["where_alias_input_exists"]),
        "spark": M(sp["where_alias_input_exists"]),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "The WHERE clause only references columns available via the FROM clause; it can't reference SELECT list aliases.",
                      "按文档：WHERE 里的 x 只能指输入列（别名在 WHERE 里不可见）；未实测"),
        "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (19, "分组子句名字与唯一输入列同名", "SELECT x AS y FROM t GROUP BY y", {
        "postgres": M(pg["group_alias_input_conflict_single"], "错误指向 t.x：输入列优先（官方文档明文一致）"),
        "mysql_strict": M(my["strict"]["group_alias_input_conflict_single"], "1055 指向 t.x：输入列优先"),
        "mysql_loose": M(my["loose"]["group_alias_input_conflict_single"]),
        "sqlite": M(sq["group_alias_input_conflict_single"]),
        "duckdb": M(du["group_alias_input_conflict_single"], "错误指向 column x：输入列优先"),
        "clickhouse": M(ch["group_alias_input_conflict_single"],
                "接受：补测 SELECT x AS y, count(*) FROM t GROUP BY y 亦接受 → 别名优先（CH 特例）"),
        "spark": M(sp["group_alias_input_conflict_single"], "MISSING_AGGREGATION 指向 x：输入列优先"),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "If a query contains aliases in the SELECT clause, those aliases override names in the corresponding FROM clause. … A name is not ambiguous in GROUP BY, ORDER BY or HAVING if it's both a column name and a SELECT list alias, as long as the name resolves to the same underlying object.",
                      "按文档：别名覆盖 FROM 里的同名，GROUP BY y 指的是别名（即 x）；未实测"),
        "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (20, "排序子句名字与输入列同名（两义）", "SELECT y AS x FROM t ORDER BY x", {
        "postgres": M(pg["order_alias_input_conflict"],
                "官方文档明文：ORDER BY 把两义简单名解释为输出列名（与 GROUP BY 相反）"),
        "mysql_strict": M(my["strict"]["order_alias_input_conflict"], "编译接受；两种解释都合法，仅凭编译无法区分谁优先"),
        "mysql_loose": M(my["loose"]["order_alias_input_conflict"]),
        "sqlite": M(sq["order_alias_input_conflict"], "文档明文规则 2：标识符匹配输出列别名即按该别名排序"),
        "duckdb": M(du["order_alias_input_conflict"]), "clickhouse": M(ch["order_alias_input_conflict"]),
        "spark": M(sp["order_alias_input_conflict"]),
        "oracle": NA(), "sqlserver": NA(), "snowflake": NA(),
        "bigquery": R("接受", BQ_DOC, "Column aliases from a FROM clause or SELECT list are allowed. If a query contains aliases in the SELECT clause, those aliases override names in the corresponding FROM clause.",
                      "按文档：ORDER BY x 指的是输出别名（即 y）；未实测"),
        "redshift": NA(),
        "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (21, "未加引号的名字大小写", "PG: SELECT PK FROM t；MySQL: SELECT x FROM T；嵌入式: SELECT x FROM T", {
        "postgres": M(pg["unquoted_name_case"], "折叠为小写后命中 pk 列"),
        "mysql_strict": M(my["strict"]["unquoted_name_case"], "lower_case_table_names=0（Linux 容器）：表名区分大小写"),
        "mysql_loose": M(my["loose"]["unquoted_name_case"]),
        "sqlite": M({"verdict": "接受", "detail": "SELECT x FROM T 接受：表名不区分大小写", "version": sq["group_alias"]["version"]}),
        "duckdb": M({"verdict": "接受", "detail": "标识符不区分大小写（保留原样显示）", "version": du["group_alias"]["version"]}),
        "clickhouse": M({"verdict": "拒绝", "detail": ch_case["unquoted"][1], "version": ch["group_alias"]["version"]}),
        "spark": NA("未测；Spark 标识符默认不区分大小写（spark.sql.caseSensitive=false），未实测不落结论"),
        "oracle": NA(), "sqlserver": NA("材料写「取决于排序规则」，未查到原文，未实测"), "snowflake": NA(),
        "bigquery": NA(), "redshift": NA(), "hive": NA(), "databricks": NA(), "teradata": NA()}),
    (22, "加引号的名字按原文", "PG: SELECT \"PK\" FROM t；MySQL: SELECT X FROM `T`；嵌入式: SELECT X FROM \"T\"", {
        "postgres": M(pg["quoted_name_exact"], "引号内大小写按原文，\"PK\" 不命中 pk"),
        "mysql_strict": M(my["strict"]["quoted_name_exact"]), "mysql_loose": M(my["loose"]["quoted_name_exact"]),
        "sqlite": M({"verdict": "接受", "detail": "接受但须警惕 SQLite 双引号兜底：匹配不到标识符时按字符串字面量解释（行为不等于大小写不敏感），探针无法区分", "version": sq["group_alias"]["version"]}),
        "duckdb": M({"verdict": "接受", "detail": "引号标识符同样不区分大小写（与 PG 相反）", "version": du["group_alias"]["version"]}),
        "clickhouse": M({"verdict": "拒绝", "detail": ch_case["quoted"][1], "version": ch["group_alias"]["version"]}),
        "spark": NA(), "oracle": NA(), "sqlserver": NA(), "snowflake": NA(), "bigquery": NA(),
        "redshift": NA(), "hive": NA(), "databricks": NA(), "teradata": NA()}),
]

for f in FACTS:
    f[3].pop("mysql 文档佐证", None)

json.dump([{"id": i, "feature": feat, "sql": sql, "results": res} for i, feat, sql, res in FACTS],
          open(D + "facts.json", "w"), ensure_ascii=False, indent=1)
print("facts.json written,", len(FACTS), "facts")
