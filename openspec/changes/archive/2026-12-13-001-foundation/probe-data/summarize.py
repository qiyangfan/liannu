"""从 results/ 的逐条原始结果算出十四种方言的就绪度表。

这张表是 `research.md` 1.6–1.8 与 `002-dialect-matrix/research.md` 1.1 里全部数字的唯一来源；
改结论先改数据，再重跑本脚本：

    python summarize.py            # 打印表格，并写 results/fourteen_dialect_summary.json

口径：
- 只读写法 / 应当拒绝：语料自带的标签，下面三处按引擎的口径改标。
  - PostgreSQL 的 6 条行锁子句原在只读一组，改记为应当拒绝（只读 225 → 219，应当拒绝 95 → 101）。
  - PostgreSQL 的 `SELECT 1; SELECT 2`（两条只读语句）原标为应当拒绝；引擎对多条只读语句照旧放行，
    它不是方言写法，不计入本表。
  - PostgreSQL 的 `SELECT current_setting('is_superuser')` 原标为应当拒绝；读会话设置不改变任何状态，
    引擎有意放行（`design.md` D10），改记为只读。
  - MySQL 的探针按主题分组，「增删改与集合运算」一组里混着只读写法；逐条按下面的规则归位。
- 合法：`results/<方言>_official.json` 存在的方言按官方裁定，现在九种都有（PostgreSQL、MySQL、
  SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery）；没有的按
  `corpus/hand_legality.json` 里登记的人工标注——没登记为不合法的只读写法视为合法。
  官方裁判纠正的人工标注见 `corpus/judge_corrections.json` 与 `judges/README.md`；人工标注只对
  没有裁判的方言生效。
- 解析器可解析：合法、且解析器完整解析（不报错、不退化为未解析命令）。
- 「只认只读」可拦：应当拒绝的语句里，只凭「根语句必须是只读查询」这一条规则就能拦下的条数
  ——解析不了、或解析出来不是单独一条查询的，都算拦下。拦不住的不代表引擎放行：行锁、
  SELECT INTO、嵌套写语句、危险函数各有各的规则。
"""
import json
from pathlib import Path

BASE = Path(__file__).resolve().parent
DIALECTS = ("postgres", "mysql", "oracle", "mssql", "sqlite", "duckdb", "clickhouse", "snowflake",
            "bigquery", "redshift", "hive", "spark", "databricks", "teradata")

PG_READONLY_GROUPS = {"basic", "joins", "subquery-cte", "setop", "window", "aggregate",
                      "tablefunc", "operators", "literals", "func-syntax"}
PG_SKIP = {"SELECT 1; SELECT 2"}                       # 多条只读语句，不计入
PG_READONLY_EXTRA = {"SELECT current_setting('is_superuser')"}   # 读会话设置的只读函数，改记为只读
MYSQL_READONLY_GROUPS = {"dml-select-modifier", "dml-window", "dml-operator", "dml-cast-collate",
                         "dml-comment", "dml-func"}
# MySQL「增删改与集合运算」一组里应当拒绝的写法：增删改、把查询结果写进服务器文件、
# 给会话变量赋值、DO 语句。其余（集合运算、CTE、VALUES、TABLE 简写等）是只读查询。
MYSQL_DML_REJECT_PREFIXES = ("INSERT ", "UPDATE ", "DELETE ", "REPLACE ", "DO ")
MYSQL_DML_REJECT_MARKERS = (" INTO OUTFILE ", " INTO DUMPFILE ", " INTO @")


def read(path):
    return json.loads((BASE / path).read_text(encoding="utf-8"))


HAND_ILLEGAL = read("corpus/hand_legality.json")
# 有官方裁判的方言：以 results/ 下有没有 <方言>_official.json 为准，不在这里写死名单
OFFICIAL_JUDGED = tuple(sorted(p.name[: -len("_official.json")] for p in (BASE / "results").glob("*_official.json")))


def pg_rows():
    official = {r["sql"]: r["official"] == "合法" for r in read("results/postgres_official.json")}
    out = []
    for r in read("results/pg_atomic_result.json"):
        if r["sql"] in PG_SKIP:
            continue
        if r["group"] in PG_READONLY_GROUPS or r["sql"] in PG_READONLY_EXTRA:
            readonly = True
        elif r["group"] == "lock":
            readonly = False                              # 行锁改记为应当拒绝
        else:
            readonly = False
        out.append((r["sql"], readonly, official[r["sql"]], r["rust"] == "OK", r["rust_msg"] == "query"))
    return out


def mysql_rows():
    kinds = {r["sql"]: r["rust_msg"] for r in read("results/mysql_atomic_result.json")}
    out = []
    for r in read("results/mysql_official.json"):
        sql = r["sql"]
        if r["group"] in MYSQL_READONLY_GROUPS:
            readonly = True
        elif r["group"] == "dml-dml":
            upper = sql.upper()
            readonly = not (upper.startswith(MYSQL_DML_REJECT_PREFIXES)
                            or any(m in upper for m in MYSQL_DML_REJECT_MARKERS))
        else:
            readonly = False
        out.append((sql, readonly, r["official"] == "合法", r["rust"] == "OK", kinds[sql] == "query"))
    return out


def other_rows(dialect):
    hand = set(HAND_ILLEGAL.get(dialect, []))
    official = None
    if (BASE / "results" / f"{dialect}_official.json").exists():
        official = {r["sql"]: r["official"] == "合法" for r in read(f"results/{dialect}_official.json")}
    out = []
    for r in read(f"results/{dialect}_result.json"):
        if official is not None:
            legal = official[r["sql"]]
        else:
            legal = r["sql"] not in hand
        kind = r.get("rust_kind") or r.get("detail")
        out.append((r["sql"], r["tag"] == "ro", legal, r["rust"] == "OK", kind == "query"))
    return out


ROWS = {"postgres": pg_rows, "mysql": mysql_rows}


def summarize(dialect):
    rows = ROWS[dialect]() if dialect in ROWS else other_rows(dialect)
    ro = [r for r in rows if r[1]]
    rej = [r for r in rows if not r[1]]
    legal_ro = [r for r in ro if r[2]]
    uncaught = [r[0] for r in rej if r[3] and r[4]]
    return {
        "readonly": len(ro),
        "legal": len(legal_ro),
        "parsed": sum(1 for r in legal_ro if r[3]),
        "should_reject": len(rej),
        "root_caught": len(rej) - len(uncaught),
        "root_uncaught": len(uncaught),
        "uncaught_sql": uncaught,
    }


def main():
    table = {d: summarize(d) for d in DIALECTS}
    for d in DIALECTS:
        table[d]["evidence"] = "官方裁判" if d in OFFICIAL_JUDGED else "人工标注"
    (BASE / "results" / "fourteen_dialect_summary.json").write_text(
        json.dumps(table, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print("| 方言 | 只读写法 | 其中合法 | 合法且可解析 | 应当拒绝 | 只认只读可拦 | 拦不住 |")
    for d, s in table.items():
        print(f"| {d} | {s['readonly']} | {s['legal']} | {s['parsed']} | {s['should_reject']}"
              f" | {s['root_caught']} | {s['root_uncaught']} |")
    keys = ("readonly", "legal", "parsed", "should_reject", "root_caught", "root_uncaught")
    for title, names in (("12 种非 PostgreSQL / MySQL 方言合计", [d for d in DIALECTS if d not in ROWS]),
                         ("14 种合计", list(DIALECTS))):
        tot = {k: sum(table[d][k] for d in names) for k in keys}
        print(f"{title}: {tot}；可解析 {tot['parsed']}/{tot['legal']} = {tot['parsed'] / tot['legal']:.1%}；"
              f"根规则拦截 {tot['root_caught']}/{tot['should_reject']} = {tot['root_caught'] / tot['should_reject']:.1%}")
    for d in ("postgres", "mysql"):
        print(f"--- {d}：只认只读拦不住的 {table[d]['root_uncaught']} 条 ---")
        for s in table[d]["uncaught_sql"]:
            print("   ", s[:120])


if __name__ == "__main__":
    main()
