"""DuckDB 与 ClickHouse 官方裁判：只解析不执行，逐条给出「合法 / 语法错误」，结果写回 results/。

用法（两个 Python 包按立项时的版本钉死，不装进任何项目环境）：
    uv run --with duckdb==2.0.1 --with chdb==4.5.1 python judges/embedded_judges.py

- DuckDB：`extract_statements` 只切语句不执行。不用 `PREPARE`——它对建表、改表这类语句报
  「not a preparable statement」，报的也是 ParserException，分不清是不是语法错。
- ClickHouse：内嵌官方引擎上跑 `SELECT formatQuery('<sql>')`，只解析不执行。不能直接执行
  被裁定的语句——`url()` 这类函数会真的发网络请求。
"""
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
DIALECTS = ("duckdb", "clickhouse")


def duckdb_judge(sql):
    import duckdb

    try:
        duckdb.extract_statements(sql)
        return "合法", ""
    except Exception as e:  # noqa: BLE001 — ParserException 及其他都按不合法处理，消息留档
        return "语法错误", f"{type(e).__name__}: {e}"[:160]


def clickhouse_judge(sql):
    import chdb

    literal = "'" + sql.replace("\\", "\\\\").replace("'", "\\'") + "'"
    try:
        chdb.query(f"SELECT formatQuery({literal})")
        return "合法", ""
    except Exception as e:  # noqa: BLE001
        # 错误码 62 是语法错误；其余错误码照实记下，由统计脚本区分
        return "语法错误", f"{type(e).__name__}: {e}"[:160]


JUDGES = {"duckdb": duckdb_judge, "clickhouse": clickhouse_judge}


def main():
    only = sys.argv[1:] or list(DIALECTS)
    for name in only:
        judge = JUDGES[name]
        results = json.loads((BASE / "results" / f"{name}_result.json").read_text(encoding="utf-8"))
        out = []
        for r in results:
            verdict, msg = judge(r["sql"])
            out.append({
                "tag": r["tag"], "sql": r["sql"],
                "official": verdict, "official_msg": msg,
                "rust": r["rust"], "rust_kind": r["rust_kind"],
            })
        target = BASE / "results" / f"{name}_official.json"
        target.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        ro = [o for o in out if o["tag"] == "ro"]
        print(f"{name}: 只读 {len(ro)}，官方合法 {sum(o['official'] == '合法' for o in ro)}，"
              f"合法且可解析 {sum(o['official'] == '合法' and o['rust'] == 'OK' for o in ro)}；"
              f"应当拒绝 {len(out) - len(ro)}，其中官方合法 "
              f"{sum(o['official'] == '合法' for o in out if o['tag'] != 'ro')}")


if __name__ == "__main__":
    main()
