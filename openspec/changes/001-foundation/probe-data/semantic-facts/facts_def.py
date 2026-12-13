# 事实清单：id, key, 特征名, SQL
# 表结构：t(x INT, y INT, pk INT PRIMARY KEY, a INT)，u(pk INT PRIMARY KEY, x INT)
FACTS = [
    (1, "group_alias", "分组子句写输出列别名", "SELECT x + 1 AS z FROM t GROUP BY z"),
    (2, "group_ordinal", "分组子句写序号", "SELECT x FROM t GROUP BY 1"),
    (3, "group_same_expr", "分组子句写与选择列表相同的表达式", "SELECT x + 1 FROM t GROUP BY x + 1"),
    (4, "group_non_selected", "分组子句写不在选择列表里的列", "SELECT count(*) FROM t GROUP BY y"),
    (5, "select_ungrouped", "选择列表里有未分组的列", "SELECT x, y FROM t GROUP BY x"),
    (6, "fd_pk", "分组列是主键且选择列表有其他列(函数依赖)", "SELECT pk, x FROM t GROUP BY pk"),
    (7, "order_alias", "排序子句写输出列别名", "SELECT x + 1 AS z FROM t ORDER BY z"),
    (8, "order_ordinal", "排序子句写序号", "SELECT x FROM t ORDER BY 1"),
    (9, "distinct_order_non_selected", "DISTINCT 后按不在选择列表里的列排序", "SELECT DISTINCT x FROM t ORDER BY y"),
    (10, "having_agg_no_group", "没有分组子句却在 HAVING 里用聚合", "SELECT x FROM t HAVING count(*) > 1"),
    (11, "having_nonagg_no_group", "没有分组子句且 HAVING 引用非聚合列", "SELECT x FROM t HAVING x > 1"),
    (12, "where_alias_input_absent", "WHERE 里用输出列别名(同名输入列不存在)", "SELECT x + 1 AS z FROM t WHERE z > 1"),
    (13, "having_alias", "HAVING 里用输出列别名", "SELECT x, count(*) AS n FROM t GROUP BY x HAVING n > 1"),
    (14, "group_alias_input_conflict", "分组子句名字与输入列同名(两义)", "SELECT x AS y, y AS y FROM t GROUP BY y"),
    (15, "union_col_count", "集合运算两侧列数不同", "SELECT x FROM t UNION SELECT x, y FROM t"),
    (16, "fd_join", "连接后按一侧主键分组选该侧其他列", "SELECT t.pk, t.x, u.x FROM t JOIN u ON t.pk = u.pk GROUP BY t.pk"),
    (17, "fd_subquery", "按子查询输出列分组且该列来自主键", "SELECT s.pk, s.x FROM (SELECT pk, x FROM t) s GROUP BY s.pk"),
    (18, "where_alias_input_exists", "WHERE 里的名字与同名输入列冲突", "SELECT y AS x FROM t WHERE x > 1"),
    (19, "group_alias_input_conflict_single", "分组子句名字与唯一输入列同名", "SELECT x AS y FROM t GROUP BY y"),
    (20, "order_alias_input_conflict", "排序子句名字与输入列同名(两义)", "SELECT y AS x FROM t ORDER BY x"),
]

# 材料里提到、但 SQL 因引擎而异的事实（大小写/引号），逐引擎单独给
EXTRA_PG = [
    (21, "unquoted_name_case", "未加引号的名字是否折叠大小写", "SELECT PK FROM t"),
    (22, "quoted_name_exact", "加引号的名字按原文", 'SELECT "PK" FROM t'),
]
EXTRA_MYSQL = [
    (21, "unquoted_name_case", "未加引号的表名是否区分大小写", "SELECT x FROM T"),
    (22, "quoted_name_exact", "加引号的名字按原文", "SELECT X FROM `T`"),
]

ENGINE_KEYS = ["postgres", "mysql_strict", "mysql_loose", "sqlite", "duckdb",
               "clickhouse", "spark"]
