"""把四个进程级裁判（SQL Server、Hive、Spark、BigQuery）的原始输出并入逐条结果文件。

产出 `../results/<方言>_official.json`：每条带官方裁定（official、official_msg、exception）与解析器结果
（rust、rust_kind），顺序与 `../results/<方言>_result.json` 一致。`../summarize.py` 读的就是这个文件。
另外四个裁判（PostgreSQL、MySQL、SQLite、DuckDB 与 ClickHouse）的脚本自己写这个文件，不用到这里合并。

用法：merge_results.py <mssql|hive|spark|bigquery> <裁判原始输出.json> [<输出.json>]
裁判原始输出是 run.sh 写到 ${LIANNU_JUDGE_WORK}/out/ 下的那一份（数组，每项带 idx、tag、sql、official…）。
省略输出路径时直接写 `../results/<方言>_official.json`。
"""
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent


def main():
    dialect, raw = sys.argv[1], Path(sys.argv[2])
    dst = Path(sys.argv[3]) if len(sys.argv) > 3 else BASE / f"results/{dialect}_official.json"
    verdicts = {r["sql"]: r for r in json.loads(raw.read_text(encoding="utf-8-sig"))}
    out = []
    for r in json.loads((BASE / f"results/{dialect}_result.json").read_text(encoding="utf-8")):
        v = verdicts[r["sql"]]
        out.append({
            "tag": r["tag"],
            "sql": r["sql"],
            "official": v["official"],
            "official_msg": v["official_msg"],
            "exception": v.get("exception", ""),
            "rust": r["rust"],
            "rust_kind": r.get("rust_kind") or r.get("detail"),
        })
    dst.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    dist = {}
    for o in out:
        dist[o["official"]] = dist.get(o["official"], 0) + 1
    print(f"{dialect}：{len(out)} 条，{dist}，已写 {dst}")


if __name__ == "__main__":
    main()
