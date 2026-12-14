#!/usr/bin/env python3
"""SQLite / DuckDB / ClickHouse(chdb) 实测：EXPLAIN 只编译不执行。
用法: PYTHONDONTWRITEBYTECODE=1 <python> -B embed_facts.py <sqlite|duckdb|chdb>
"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from facts_def import FACTS

ENGINE = sys.argv[1]
OUT = {
    "sqlite": os.path.join(HERE, "sqlite_results.json"),
    "duckdb": os.path.join(HERE, "duckdb_results.json"),
    "chdb": os.path.join(HERE, "chdb_results.json"),
}[ENGINE]

CREATE_T = {
    "sqlite": "CREATE TABLE t (x INTEGER, y INTEGER, pk INTEGER PRIMARY KEY, a INTEGER)",
    "duckdb": "CREATE TABLE t (x INTEGER, y INTEGER, pk INTEGER PRIMARY KEY, a INTEGER)",
    "chdb": "CREATE TABLE t (x Int32, y Int32, pk Int32, a Int32) ENGINE = Memory",
}
# chdb 的 Memory 表没有主键约束，函数依赖事实只能测「非聚合列是否强制分组」，
# 表级主键带来的函数依赖在 ClickHouse 里不存在（会在 NOTES.md 写明）。
CREATE_U = {
    "sqlite": "CREATE TABLE u (pk INTEGER PRIMARY KEY, x INTEGER)",
    "duckdb": "CREATE TABLE u (pk INTEGER PRIMARY KEY, x INTEGER)",
    "chdb": "CREATE TABLE u (pk Int32, x Int32) ENGINE = Memory",
}

def main():
    if ENGINE == "sqlite":
        import sqlite3
        con = sqlite3.connect(":memory:")
        version = "SQLite " + sqlite3.sqlite_version
    elif ENGINE == "duckdb":
        import duckdb
        con = duckdb.connect(":memory:")
        con.execute("SET enable_external_access=false")
        version = "DuckDB " + duckdb.__version__
    else:
        import chdb
        con = chdb.connect(":memory:")
        version = "chdb " + chdb.__version__
        r = con.query("SELECT version()")
        version += " (ClickHouse " + str(r).split("\t")[0].strip() + ")"

    run = con.execute if ENGINE != "chdb" else con.query
    run(CREATE_T[ENGINE])
    run(CREATE_U[ENGINE])

    results = {}
    for fid, key, feat, sql in FACTS:
        try:
            run("EXPLAIN " + sql)
            results[key] = {"verdict": "接受", "evidence": "实测", "detail": "", "version": version}
        except Exception as e:
            msg = str(e).replace("\n", " ")[:220]
            results[key] = {"verdict": "拒绝", "evidence": "实测", "detail": msg, "version": version}
        print(fid, key, results[key]["verdict"], file=sys.stderr)

    json.dump(results, open(OUT, "w"), ensure_ascii=False, indent=1)
    print("done -> " + OUT, file=sys.stderr)

if __name__ == "__main__":
    main()
