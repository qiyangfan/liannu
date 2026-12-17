#!/usr/bin/env python3
"""003 任务 1.9：七引擎语义事实矩阵的逐格现场回放。

用可用引擎重跑立项探针（probe-data/semantic-facts/facts_def.py 的 22 条 + 补测
clean_probes 的 13 条），与冻结矩阵逐格比对。判定口径与立项探针完全一致：
只预编译 / 只编译，不执行——PG 与 MySQL 用 PREPARE，内嵌引擎用 EXPLAIN。

  - postgres：pgvector:pg18 临时容器（与立项同镜像线）
  - mysql_strict / mysql_loose：mysql:8.4 临时容器，两种 sql_mode 各一遍
  - sqlite / duckdb / clickhouse：内嵌引擎
  - spark：本机无 Spark 4.3 运行时，本列不可回放——保留立项裁定，如实标注
    （2026-12-16 阻塞记录：需 Spark 运行时；补齐后重跑本脚本即覆盖）

退出码非 0 = 出现与冻结矩阵不一致的格子（须逐格审校，不许静默改矩阵）。

用法（仓根目录）：.venv/bin/python -I corpus/tools/semantic_facts_replay.py
"""

import importlib.util
import json
import os
import sqlite3
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FACTS_DIR = ROOT / "openspec/changes/archive/2026-12-13-001-foundation/probe-data/semantic-facts"

PG_CONTAINER = "liannu-facts-pg"
PG_IMAGE = "pgvector/pgvector:pg18"
MY_CONTAINER = "liannu-facts-mysql"
MY_IMAGE = "mysql:8.4"
MY_PW = "auditmy123"
MY_DB = "audit"

REPLAYED = ["postgres", "mysql_strict", "mysql_loose", "sqlite", "duckdb", "clickhouse", "spark"]


def docker(*args, timeout=120):
    return subprocess.run(["docker", *args], capture_output=True, text=True, timeout=timeout)


def wait_pg():
    for _ in range(60):
        if docker("exec", PG_CONTAINER, "pg_isready", "-U", "postgres").returncode == 0:
            return
        time.sleep(2)
    raise SystemExit("PG 容器没在预期时间内就绪")


def wait_mysql():
    for _ in range(90):
        p = docker("exec", MY_CONTAINER, "mysql", "-uroot", f"-p{MY_PW}", MY_DB,
                   "-e", "SELECT 1;")
        if p.returncode == 0 and "ERROR" not in p.stderr:
            return
        time.sleep(2)
    raise SystemExit("MySQL 容器没在预期时间内就绪")


def pg_probe(sql):
    """PREPARE 只解析分析（立项 pg_facts.py 同口径）。返回 (接受/拒绝, 明细首行)。"""
    p = docker("exec", "-i", PG_CONTAINER, "psql", "-U", "postgres", "-At", "-c",
               f"PREPARE q AS {sql};")
    err = p.stderr.strip()
    if "ERROR" in err:
        return "拒绝", err.splitlines()[0][:200]
    return "接受", ""


def my_probe(sql, loose_mode):
    """PREPARE 只预编译；宽松模式先切 sql_mode。stderr 只认 ERROR 行
    （命令行带口令必有一行口令警告）。立项 mysql_facts.py 同口径。"""
    stmt = (f"SET SESSION sql_mode='{loose_mode}'; PREPARE q FROM '{sql}';"
            if loose_mode else f"PREPARE q FROM '{sql}';")
    p = docker("exec", "-i", MY_CONTAINER, "mysql", "-uroot", f"-p{MY_PW}", MY_DB, "-e", stmt)
    for line in p.stderr.splitlines():
        if line.startswith("ERROR"):
            return "拒绝", line[:200]
    return "接受", ""


def embedded_probe(explain):
    """内嵌引擎：逐条 EXPLAIN（只编译）。explain(sql) 异常即拒绝。"""
    results = {}
    for _fid, key, _feat, sql in FACTS:
        try:
            explain(sql)
            results[key] = "接受"
        except Exception:  # noqa: BLE001 — 编译期异常一律按拒绝
            results[key] = "拒绝"
    return results


def main():
    global FACTS
    spec = importlib.util.spec_from_file_location("facts_def", FACTS_DIR / "facts_def.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    FACTS = mod.FACTS

    frozen = json.loads((FACTS_DIR / "facts.json").read_text(encoding="utf-8"))
    by_id = {f["id"]: f for f in frozen}

    live = {}

    # --- postgres（临时容器，用完即删）---
    docker("rm", "-f", PG_CONTAINER)
    docker("run", "-d", "--name", PG_CONTAINER, "-e", "POSTGRES_PASSWORD=x", PG_IMAGE)
    try:
        wait_pg()
        docker("exec", "-i", PG_CONTAINER, "psql", "-U", "postgres", "-At", "-c",
               "DROP TABLE IF EXISTS t, u;"
               "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT);"
               "CREATE TABLE u (pk INT PRIMARY KEY, x INT);")
        rows = {}
        for fid, key, _feat, sql in FACTS + mod.EXTRA_PG:
            verdict, detail = pg_probe(sql)
            rows[key] = verdict
            if detail:
                rows[key + "_detail"] = detail
        live["postgres"] = rows
    finally:
        docker("rm", "-f", PG_CONTAINER)

    # --- mysql strict / loose（临时容器，用完即删）---
    docker("rm", "-f", MY_CONTAINER)
    docker("run", "-d", "--name", MY_CONTAINER, "-e", f"MYSQL_ROOT_PASSWORD={MY_PW}",
           "-e", f"MYSQL_DATABASE={MY_DB}", MY_IMAGE)
    try:
        wait_mysql()
        p = docker("exec", "-i", MY_CONTAINER, "mysql", "-uroot", f"-p{MY_PW}", MY_DB,
                   "-e", "SELECT @@sql_mode;")
        strict_mode = [l for l in p.stdout.splitlines() if l.strip()][-1]
        loose_mode = strict_mode.replace("ONLY_FULL_GROUP_BY,", "").replace(
            "ONLY_FULL_GROUP_BY", "")
        docker("exec", "-i", MY_CONTAINER, "mysql", "-uroot", f"-p{MY_PW}", MY_DB, "-e",
               "DROP TABLE IF EXISTS t, u;"
               "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT);"
               "CREATE TABLE u (pk INT PRIMARY KEY, x INT);")
        strict, loose = {}, {}
        for _fid, key, _feat, sql in FACTS:
            strict[key] = my_probe(sql, "")[0]
            loose[key] = my_probe(sql, loose_mode)[0]
        for _fid, key, _feat, sql in mod.EXTRA_MYSQL:
            v = my_probe(sql, "")[0]
            strict[key] = v
            loose[key] = v
        live["mysql_strict"] = strict
        live["mysql_loose"] = loose
    finally:
        docker("rm", "-f", MY_CONTAINER)

    # --- sqlite / duckdb / clickhouse（内嵌，只编译）---
    con = sqlite3.connect(":memory:")
    con.executescript("CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT);"
                      "CREATE TABLE u (pk INT PRIMARY KEY, x INT);")
    live["sqlite"] = embedded_probe(lambda sql: con.execute("EXPLAIN " + sql).fetchall())
    con.close()

    import duckdb
    d = duckdb.connect(":memory:")
    d.execute("SET enable_external_access=false")
    d.execute("CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT)")
    d.execute("CREATE TABLE u (pk INT PRIMARY KEY, x INT)")
    live["duckdb"] = embedded_probe(lambda sql: d.execute("EXPLAIN " + sql).fetchall())
    d.close()

    import chdb
    s = chdb.session.Session()
    s.query("CREATE TABLE t (x Int32, y Int32, pk Int32, a Int32) ENGINE = Memory")
    s.query("CREATE TABLE u (pk Int32, x Int32) ENGINE = Memory")
    live["clickhouse"] = embedded_probe(lambda sql: s.query("EXPLAIN " + sql).bytes())
    s.close()

    # --- spark（立项 SparkFacts 探针原样重跑，只分析不执行；jar 复用 002 3.9c
    #     已拉取的裁判依赖，探针文件从归档只读引用，产物落 LIANNU_JUDGE_WORK）---
    jars = Path(os.environ.get("LIANNU_JUDGE_WORK", "/tmp/liannu-judge-work")) / "work-spark/jars"
    if not (jars / "spark-sql_2.13-4.3.0.jar").exists():
        print("spark: 缺 spark-sql_2.13-4.3.0.jar（先跑 corpus/judges/spark/run.sh custom "
              "引导依赖），本列跳过")
    else:
        out_dir = jars.parent / "tmp"
        out_dir.mkdir(parents=True, exist_ok=True)
        out_path = out_dir / "facts-spark.json"
        subprocess.run(
            ["java", "-Xmx2g", f"-Djava.io.tmpdir={out_dir}",
             "--add-opens=java.base/java.lang=ALL-UNNAMED",
             "--add-opens=java.base/java.lang.invoke=ALL-UNNAMED",
             "--add-opens=java.base/java.lang.reflect=ALL-UNNAMED",
             "--add-opens=java.base/java.io=ALL-UNNAMED",
             "--add-opens=java.base/java.net=ALL-UNNAMED",
             "--add-opens=java.base/java.nio=ALL-UNNAMED",
             "--add-opens=java.base/java.util=ALL-UNNAMED",
             "--add-opens=java.base/java.util.concurrent=ALL-UNNAMED",
             "--add-opens=java.base/java.util.concurrent.atomic=ALL-UNNAMED",
             "--add-opens=java.base/jdk.internal.ref=ALL-UNNAMED",
             "-cp", f"{jars}/*", str(FACTS_DIR / "SparkFacts.java"), str(out_path)],
            check=True, capture_output=True, text=True, timeout=900)
        live["spark"] = {row["key"]: row["verdict"]
                         for row in json.loads(out_path.read_text(encoding="utf-8"))}

    # --- 逐格比对：facts_def 的 key 按 FACTS+EXTRA 顺序映射回 id ---
    key_to_id = {}
    for fid, key, _feat, _sql in FACTS + mod.EXTRA_PG + mod.EXTRA_MYSQL:
        key_to_id[key] = fid
    bad = 0
    checked = 0
    for eng in REPLAYED:
        rows = live[eng]
        mismatch = []
        n = 0
        for key, verdict in rows.items():
            if key.endswith("_detail"):
                continue
            cell = by_id[key_to_id[key]]["results"].get(eng)
            if not cell:
                continue
            n += 1
            checked += 1
            if cell.get("verdict") != verdict:
                mismatch.append((key_to_id[key], key, cell.get("verdict"), verdict,
                                 rows.get(key + "_detail", "")))
        print(f"{eng}: {n} 格，与冻结矩阵一致 {n - len(mismatch)}，不一致 {len(mismatch)}")
        for fid, key, was, now, detail in mismatch:
            bad += 1
            print(f"  #{fid} {key}: 冻结={was} 现测={now} {detail}")

    if "spark" not in live:
        spark_cells = sum(1 for f in frozen
                          if f["results"].get("spark", {}).get("evidence") == "实测")
        print(f"spark: 无 Spark 运行时，列不可回放（立项实测 {spark_cells} 格保留原判；"
              "补齐后重跑本脚本即覆盖）")
    print(f"合计复核 {checked} 格（22 事实 × {len(REPLAYED)} 引擎），不一致 {bad} 格")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
