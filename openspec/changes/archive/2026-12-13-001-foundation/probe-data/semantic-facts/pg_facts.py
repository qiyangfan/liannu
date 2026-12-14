#!/usr/bin/env python3
"""PostgreSQL 实测：PREPARE 只做解析与分析，不执行查询。

连的是一个临时起的容器（用本机已有的 pgvector/pgvector:pg18 镜像，官方 postgres 镜像加 pgvector 扩展），
容器由调用方起与删，名字可用环境变量 LIANNU_PG_CONTAINER 改：
    docker run -d --name liannu-audit-pg-x7q9 -e POSTGRES_PASSWORD=x pgvector/pgvector:pg18
等它就绪（docker exec <容器> pg_isready -U postgres）再跑。结果写在本脚本旁边的 pg_results.json。
"""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from facts_def import FACTS, EXTRA_PG

C = os.environ.get("LIANNU_PG_CONTAINER", "liannu-audit-pg-x7q9")

def psql(sql, timeout=30):
    p = subprocess.run(["docker", "exec", "-i", C, "psql", "-U", "postgres", "-At", "-c", sql],
                       capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip(), p.stderr.strip()

def main():
    rc, out, err = psql("SELECT version();")
    version = out.split(",")[0].split(" on ")[0].replace("PostgreSQL ", "").strip() if not err else "?"
    print("version:", version, file=sys.stderr)

    # 建表
    rc, out, err = psql("DROP TABLE IF EXISTS t; DROP TABLE IF EXISTS u;"
                        "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT);"
                        "CREATE TABLE u (pk INT PRIMARY KEY, x INT);")
    if "ERROR" in err:
        print("setup error:", err, file=sys.stderr); sys.exit(1)

    results = {}
    for fid, key, feat, sql in FACTS + EXTRA_PG:
        rc, out, err = psql(f"PREPARE q AS {sql};")
        if err and ("ERROR" in err):
            results[key] = {"verdict": "拒绝", "evidence": "实测", "detail": err.splitlines()[0][:200], "version": version}
        else:
            results[key] = {"verdict": "接受", "evidence": "实测", "detail": out.splitlines()[0][:100] if out else "PREPARE 成功", "version": version}
        print(fid, key, results[key]["verdict"], file=sys.stderr)
    json.dump(results, open(os.path.join(HERE, "pg_results.json"), "w"), ensure_ascii=False, indent=1)
    print("done -> pg_results.json", file=sys.stderr)

if __name__ == "__main__":
    main()
