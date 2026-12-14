"""从 results.jsonl 算出双轨走法的对齐率表（005 的 research.md 5 与 design.md 的数字唯一来源）。

    python summarize_align.py

口径：
- 输入是立项时标注为「合法且解析器可解析」的语句，逐条给出四种结局：对齐、对不上、没覆盖、可执行注释。
- EXCLUDED 里是立项之后被官方裁判改判为不合法的语句（见 ../corpus/judge_corrections.json），它们不再属于
  「合法」输入，从表里剔除；原始结果文件不动，在这里剔除是为了让数字与就绪度表口径一致。
- 「去掉没覆盖后的对齐率」= 对齐 ÷（对齐 + 对不上 + 可执行注释）。
"""
import json
from collections import OrderedDict
from pathlib import Path

BASE = Path(__file__).resolve().parent
EXCLUDED = {
    ("mssql", "SELECT * FROM t WHERE a = @p AND b = ?"),
    ("bigquery", "SELECT a FROM t1 UNION SELECT a FROM t2"),
    ("bigquery", "SELECT a FROM t1 INTERSECT SELECT a FROM t2"),
    ("bigquery", "SELECT a FROM t1 EXCEPT SELECT a FROM t2"),
}
GROUPS = [("postgres",), ("mysql",), ("oracle",), ("mssql",), ("sqlite",), ("duckdb",), ("clickhouse",),
          ("snowflake",), ("bigquery",), ("redshift", "hive", "spark", "databricks"), ("teradata",)]


def main():
    rows = [json.loads(line) for line in (BASE / "results.jsonl").read_text(encoding="utf-8").splitlines() if line.strip()]
    dropped = [r for r in rows if (r["dialect"], r["sql"]) in EXCLUDED]
    assert len(dropped) == len(EXCLUDED), f"应剔除 {len(EXCLUDED)} 条，实际找到 {len(dropped)} 条"
    rows = [r for r in rows if (r["dialect"], r["sql"]) not in EXCLUDED]
    total = OrderedDict()
    print("| 方言 | 语句数 | 对齐 | 对齐率 | 对不上 | 没覆盖 | 可执行注释 | 去掉没覆盖后的对齐率 |")
    print("|---|---|---|---|---|---|---|---|")
    for group in GROUPS:
        c = OrderedDict(aligned=0, mismatch=0, uncovered=0, exec_comment=0)
        for r in rows:
            if r["dialect"] in group:
                c[r["status"]] += 1
        n = sum(c.values())
        denom = n - c["uncovered"]
        print(f"| {' + '.join(group)} | {n} | {c['aligned']} | {c['aligned'] / n:.1%} | {c['mismatch']} | {c['uncovered']} | {c['exec_comment']} | {c['aligned'] / denom:.1%} |")
        for k, v in c.items():
            total[k] = total.get(k, 0) + v
    n = sum(total.values())
    denom = n - total["uncovered"]
    print(f"| 合计 | {n} | {total['aligned']} | {total['aligned'] / n:.1%} | {total['mismatch']} | {total['uncovered']} | {total['exec_comment']} | {total['aligned'] / denom:.1%} |")
    print(f"\n合计：{n} 条；对齐 {total['aligned']}；对不上 {total['mismatch']}；没覆盖 {total['uncovered']}；可执行注释 {total['exec_comment']}；"
          f"去掉没覆盖后 {total['aligned']}/{denom} = {total['aligned'] / denom:.1%}")
    (BASE / "summary.json").write_text(json.dumps(
        {"excluded": sorted(f"{d}: {s}" for d, s in EXCLUDED), "total": dict(total),
         "alignment_excluding_uncovered": round(total['aligned'] / denom, 4)}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
