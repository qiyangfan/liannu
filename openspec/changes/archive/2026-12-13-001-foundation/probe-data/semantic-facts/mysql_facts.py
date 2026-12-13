#!/usr/bin/env python3
"""MySQL 8.4 实测：PREPARE 只做预编译，不执行查询。严格与宽松 sql_mode 各跑一遍。

连的是一个临时起的官方镜像容器，容器由调用方起与删，名字可用环境变量 LIANNU_MYSQL_CONTAINER 改：
    docker run -d --name liannu-audit-my-k3m8 -e MYSQL_ROOT_PASSWORD=auditmy123 -e MYSQL_DATABASE=audit mysql:8.4
等它就绪再跑。结果写在本脚本旁边的 mysql_results.json。
"""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from facts_def import FACTS, EXTRA_MYSQL

C = os.environ.get("LIANNU_MYSQL_CONTAINER", "liannu-audit-my-k3m8")
PW = "auditmy123"
DB = "audit"

def mysql(sql, timeout=30):
    p = subprocess.run(["docker", "exec", "-i", C, "mysql", "-uroot", f"-p{PW}", DB, "-e", sql],
                       capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip(), p.stderr.strip()

def verdict_of(rc, out, err):
    errline = ""
    for line in err.splitlines():
        if line.startswith("ERROR"):
            errline = line[:200]
            break
    if errline:
        return {"verdict": "拒绝", "evidence": "实测", "detail": errline}
    return {"verdict": "接受", "evidence": "实测", "detail": ""}

def main():
    def val(out):
        # mysql -e 输出带表头，取最后一行才是值
        lines = [l for l in out.splitlines() if l.strip()]
        return lines[-1] if lines else ""

    rc, out, err = mysql("SELECT VERSION();")
    # 命令行带口令时 mysql 一定会往 stderr 打一行警告，不能拿 stderr 非空当失败，只认 ERROR 行
    version = val(out) if not any(l.startswith("ERROR") for l in err.splitlines()) else "?"
    rc, out, err = mysql("SELECT @@sql_mode;")
    strict_mode = val(out)
    loose_mode = strict_mode.replace("ONLY_FULL_GROUP_BY,", "").replace("ONLY_FULL_GROUP_BY", "")
    rc, out, err = mysql("SELECT @@lower_case_table_names;")
    lctn = val(out)
    print("version:", version, "lctn:", lctn, file=sys.stderr)

    rc, out, err = mysql("DROP TABLE IF EXISTS t, u, T;"
                         "CREATE TABLE t (x INT, y INT, pk INT PRIMARY KEY, a INT);"
                         "CREATE TABLE u (pk INT PRIMARY KEY, x INT);")
    if "ERROR" in err:
        print("setup error:", err, file=sys.stderr); sys.exit(1)

    results = {}
    # 严格模式（默认）
    strict = {}
    for fid, key, feat, sql in FACTS:
        rc, out, err = mysql(f"PREPARE q FROM '{sql}';")
        d = verdict_of(rc, out, err); d["version"] = version
        strict[key] = d
    # 宽松模式（去掉 ONLY_FULL_GROUP_BY）
    loose = {}
    for fid, key, feat, sql in FACTS:
        rc, out, err = mysql(f"SET SESSION sql_mode='{loose_mode}'; PREPARE q FROM '{sql}';")
        d = verdict_of(rc, out, err)
        d["version"] = version + " (sql_mode 无 ONLY_FULL_GROUP_BY)"
        loose[key] = d
    # 大小写事实（与 sql_mode 无关，放两份）
    for fid, key, feat, sql in EXTRA_MYSQL:
        rc, out, err = mysql(f"PREPARE q FROM '{sql}';")
        d = verdict_of(rc, out, err); d["version"] = version
        d["detail"] = (d.get("detail", "") + f" lower_case_table_names={lctn}").strip()
        strict[key] = d
        loose[key] = dict(d); loose[key]["version"] = version + " (sql_mode 无 ONLY_FULL_GROUP_BY)"

    json.dump({"strict": strict, "loose": loose},
              open(os.path.join(HERE, "mysql_results.json"), "w"), ensure_ascii=False, indent=1)
    print("done -> mysql_results.json", file=sys.stderr)

if __name__ == "__main__":
    main()
