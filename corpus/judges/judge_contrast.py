#!/usr/bin/env python3
"""对照裁判（sqlglot，judge-adapters 协议适配器；002 任务 3.5）。

覆盖全部 14 种方言，只解析不执行。sqlglot 对残缺输入有时会补全成功，所以它的裁定是
「对照」性质而非官方裁定；结果汇总进 corpus/judges/contrast-results.jsonl 供复核，
不进 corpus/judgments/（那里只放官方裁定）。

用法：.venv 的 python3 -I judge_contrast.py <liannu 方言名> < 输入 > 输出
版本：sqlglot 30.40.0。
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import protocol

# liannu 方言名 -> sqlglot 方言名
DIALECTS = {
    "postgres": "postgres",
    "mysql": "mysql",
    "sqlite": "sqlite",
    "duckdb": "duckdb",
    "clickhouse": "clickhouse",
    "mssql": "tsql",
    "oracle": "oracle",
    "snowflake": "snowflake",
    "redshift": "redshift",
    "databricks": "databricks",
    "teradata": "teradata",
    "hive": "hive",
    "spark": "spark",
    "bigquery": "bigquery",
}


def main(argv):
    if len(argv) != 2 or argv[1] not in DIALECTS:
        print(f"usage: judge_contrast.py <{'|'.join(sorted(DIALECTS))}>", file=sys.stderr)
        return 2

    import sqlglot

    name = DIALECTS[argv[1]]

    def judge(sql):
        try:
            sqlglot.parse(sql, read=name)
            return "valid", ""
        except Exception as e:  # noqa: BLE001 — sqlglot 解析异常按不合法，明细留档
            return "invalid", f"{type(e).__name__}: {e}"

    protocol.serve(judge)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
