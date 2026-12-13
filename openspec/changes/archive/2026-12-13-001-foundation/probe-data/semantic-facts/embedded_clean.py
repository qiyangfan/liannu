# 补测：把「无分组的 HAVING 里用聚合」与「序号越界」测干净（只编译不执行）。
import json, os, sqlite3, duckdb, chdb

PROBES = [
    ("A 无分组、HAVING 里只有聚合、选择列表也只有聚合", "SELECT count(*) FROM t HAVING count(*) > 1"),
    ("B 有分组、HAVING 里只有聚合（对照）", "SELECT x, count(*) FROM t GROUP BY x HAVING count(*) > 1"),
    ("C ORDER BY 序号越界", "SELECT x FROM t ORDER BY 3"),
    ("D GROUP BY 序号越界", "SELECT x FROM t GROUP BY 3"),
    ("E GROUP BY 序号在范围内", "SELECT x, y FROM t GROUP BY 1"),
    ("F 无分组、HAVING 里是非聚合列", "SELECT x FROM t HAVING x > 1"),
    ("G DISTINCT 后按不在选择列表里的列排序", "SELECT DISTINCT x FROM t ORDER BY y"),
    ("H WHERE 里用输出别名", "SELECT x + 1 AS z FROM t WHERE z > 1"),
    ("I HAVING 里用输出别名", "SELECT x, count(*) AS n FROM t GROUP BY x HAVING n > 1"),
    ("J GROUP BY 里用输出别名", "SELECT x + 1 AS z FROM t GROUP BY z"),
    ("K 名字两义时分组按输入列", "SELECT x AS y, y AS y FROM t GROUP BY y"),
    ("L 选择列表有未分组的列", "SELECT x, y FROM t GROUP BY x"),
    ("M 主键函数依赖", "SELECT pk, x FROM t GROUP BY pk"),
]
out = {}
# SQLite：EXPLAIN 只编译
c = sqlite3.connect(":memory:"); c.executescript("CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY); INSERT INTO t VALUES (1, 1, 1), (1, 2, 2);")
r = {}
for name, sql in PROBES:
    try: c.execute("EXPLAIN " + sql).fetchall(); r[name] = "接受"
    except Exception as e: r[name] = "拒绝：" + str(e)[:60]
out["SQLite " + sqlite3.sqlite_version] = r
# DuckDB
d = duckdb.connect(":memory:"); d.execute("SET enable_external_access=false")
d.execute("CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY)"); d.execute("INSERT INTO t VALUES (1, 1, 1), (1, 2, 2)")
r = {}
for name, sql in PROBES:
    try: d.execute("EXPLAIN " + sql).fetchall(); r[name] = "接受"
    except Exception as e: r[name] = "拒绝：" + str(e).split("\n")[0][:60]
out["DuckDB " + duckdb.__version__] = r
# ClickHouse（chdb）
s = chdb.session.Session()
s.query("CREATE TABLE t (x Int32, y Int32, pk Int32) ENGINE = Memory"); s.query("INSERT INTO t VALUES (1, 1, 1), (1, 2, 2)")
r = {}
for name, sql in PROBES:
    try: s.query("EXPLAIN " + sql).bytes(); r[name] = "接受"
    except Exception as e: r[name] = "拒绝：" + str(e).split("\n")[0][:60]
out["ClickHouse（chdb 4.5.1）"] = r
json.dump(out, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "clean_probes.json"), "w"), ensure_ascii=False, indent=1)
for name, sql in PROBES:
    print(name); print("   ", {k.split("（")[0][:9]: v for k, v in ((k, out[k][name]) for k in out)})
