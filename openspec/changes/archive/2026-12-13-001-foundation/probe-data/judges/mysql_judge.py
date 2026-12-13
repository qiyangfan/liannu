"""MySQL 官方裁判：对语料逐条做 PREPARE（只预编译、不执行），按错误码分类。

连的是一个临时起的、空库的官方镜像，除了 PREPARE 与 DEALLOCATE PREPARE 不发别的语句。起容器
（用完 `docker rm -f liannu-judge-mysql`；不要连别人常驻的 MySQL 容器）：
    docker run -d --name liannu-judge-mysql -p 33061:3306 \
        -e MYSQL_ROOT_PASSWORD=judge -e MYSQL_DATABASE=judge mysql:8.4

PREPARE 在预编译阶段就会解析表（表不存在报 1146），所以只认错误码 1064 为语法错误；其余
（1146、1295、1305、1054 等）都说明语法成立。

用法（需要一个带 pymysql 的 Python）：
    python judges/mysql_judge.py            # 逐条裁定，和 results/mysql_official.json 里登记的比对
    python judges/mysql_judge.py --write    # 把裁定写进 results/mysql_official.json
"""
import json, time, sys
from pathlib import Path
import pymysql

BASE = Path(__file__).resolve().parent.parent
CONNECT = dict(host="127.0.0.1", port=33061, user="root", password="judge", database="judge")

ready = False
for _ in range(60):
    try:
        conn = pymysql.connect(**CONNECT,
                               autocommit=True, connect_timeout=3)
        with conn.cursor() as c:
            c.execute("SELECT VERSION()")
            ver = c.fetchone()[0]
        ready = True
        break
    except Exception as e:  # noqa: BLE001
        last = e
        time.sleep(2)
if not ready:
    print("MySQL 没起来:", last)
    sys.exit(1)
print("MySQL 版本:", ver)

def judge(sql):
    with conn.cursor() as c:
        try:
            c.execute("PREPARE lj FROM %s", (sql,))
            c.execute("DEALLOCATE PREPARE lj")
            return "合法", None
        except pymysql.err.MySQLError as e:
            code = e.args[0]
            # 预编译失败的语句没有句柄可释放；释放失败不算错误
            try:
                c.execute("DEALLOCATE PREPARE lj")
            except pymysql.err.MySQLError:
                pass
            # 1064 是语法错误；其余（表不存在 1146、无权限 1142、不支持预编译 1295、列不存在 1054）都说明语法成立
            return ("语法错误" if code == 1064 else "合法"), code

meta = json.load(open(BASE / "corpus/mysql_atomic_meta.json", encoding="utf-8"))
res = {r["sql"]: r for r in json.load(open(BASE / "results/mysql_atomic_result.json", encoding="utf-8"))}
rows = [(g, sql) for g, sql in meta]
out = []
for g, sql in rows:
    v, code = judge(sql)
    out.append({"group": g, "sql": sql, "official": v, "official_code": code, "rust": res[sql]["rust"], "gl": res[sql]["gl"]})

STORED = BASE / "results/mysql_official.json"
if STORED.exists():
    old = {r["sql"]: r["official"] for r in json.load(open(STORED, encoding="utf-8"))}
    diff = [r for r in out if old.get(r["sql"]) != r["official"]]
    print(f"\n== 与 {STORED.name} 里登记的裁定比对：{len(out) - len(diff)} 条一致，{len(diff)} 条不一致 ==")
    for r in diff:
        print("   ", repr(r["sql"][:100]), "当时", old.get(r["sql"]), "现在", r["official"])
if "--write" in sys.argv:
    json.dump(out, open(STORED, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("已写入", STORED)
import collections
cnt = collections.Counter()
ro_groups = {"dml-select-modifier", "dml-window", "dml-operator", "dml-cast-collate", "dml-comment", "dml-func"}
print("\n== 分组统计：官方合法性 × 解析器 ==")
for r in out:
    cnt[(r["group"], r["official"], r["rust"])] += 1
for k, v in cnt.items():
    print("  ", k, v)
ro = [r for r in out if r["group"] in ro_groups]
print("\n== 只读六组 ==")
print("  条数", len(ro), "官方合法", sum(1 for r in ro if r["official"] == "合法"),
      "解析器可解析", sum(1 for r in ro if r["rust"] == "OK"),
      "官方合法且解析器可解析", sum(1 for r in ro if r["official"] == "合法" and r["rust"] == "OK"))
print("  官方合法但解析器失败（真缺口）:")
for r in ro:
    if r["official"] == "合法" and r["rust"] != "OK":
        print("    ", repr(r["sql"][:90]))
print("  官方判语法错误但解析器接受（偏宽）:")
for r in ro:
    if r["official"] != "合法" and r["rust"] == "OK":
        print("    ", repr(r["sql"][:90]), "code", r["official_code"])
print("  官方判语法错误且解析器失败:")
for r in ro:
    if r["official"] != "合法" and r["rust"] != "OK":
        print("    ", repr(r["sql"][:90]), "code", r["official_code"])
other = [r for r in out if r["group"] not in ro_groups]
print("\n== 其余各组（改表、建表、建索引、增删改、管理命令）==")
print("  条数", len(other), "官方合法", sum(1 for r in other if r["official"] == "合法"),
      "解析器可解析", sum(1 for r in other if r["rust"] == "OK"),
      "官方合法且解析器可解析", sum(1 for r in other if r["official"] == "合法" and r["rust"] == "OK"),
      "官方合法但解析器失败", sum(1 for r in other if r["official"] == "合法" and r["rust"] != "OK"))
for g in ["alter", "create-table", "create-index", "dml-dml"]:
    xs = [r for r in other if r["group"] == g]
    ok = sum(1 for r in xs if r["official"] == "合法" and r["rust"] == "OK")
    legal = sum(1 for r in xs if r["official"] == "合法")
    print(f"  {g}: {len(xs)} 条，官方合法 {legal}，其中解析器可解析 {ok}（{ok*100//max(legal,1)}%）")
print("  改表组官方合法但解析器失败的语句:")
for r in other:
    if r["group"] == "alter" and r["official"] == "合法" and r["rust"] != "OK":
        print("    ", repr(r["sql"][:90]))
conn.close()
