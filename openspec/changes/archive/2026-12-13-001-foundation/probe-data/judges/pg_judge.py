"""PostgreSQL 官方裁判：pglast（libpg_query 的 Python 绑定，就是 PostgreSQL 自己的解析器），只解析不执行。

对每条语句只调 `parse_sql`，不建目录、不做名字解析，所以「表不存在」这类语义问题不会出现。

用法（需要一个带 pglast 的 Python；立项时用的是 8.9，对应 PostgreSQL 18.6 语法）：
    python judges/pg_judge.py            # 逐条裁定，和 results/pg_atomic_result.json 里登记的 pg 字段比对
    python judges/pg_judge.py --write    # 把裁定写进 results/postgres_official.json
"""
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent


def pg_judge(parse_sql, sql):
    try:
        parse_sql(sql)
        return "合法", ""
    except Exception as e:  # noqa: BLE001 — 语法错误抛 ParseError，消息留档
        return "语法错误", f"{type(e).__name__}: {e}"[:160]


def main():
    import pglast
    from pglast import parser

    rows = json.loads((BASE / "results/pg_atomic_result.json").read_text(encoding="utf-8"))
    out, diff = [], 0
    for r in rows:
        official, msg = pg_judge(parser.parse_sql, r["sql"])
        stored = "合法" if r["pg"] == "OK" else "语法错误"
        if official != stored:
            diff += 1
            print("与立项时的登记不同：", r["group"], "|", r["sql"][:80], "| 当时", stored, "| 现在", official, "|", msg[:60])
        out.append({"sql": r["sql"], "official": official, "official_msg": msg})
    print(f"pglast {pglast.__version__}；{len(out)} 条；与立项时不同 {diff} 条；"
          f"合法 {sum(o['official'] == '合法' for o in out)}、语法错误 {sum(o['official'] == '语法错误' for o in out)}")
    if "--write" in sys.argv:
        (BASE / "results/postgres_official.json").write_text(
            json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print("已写 results/postgres_official.json")


if __name__ == "__main__":
    main()
