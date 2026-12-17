#!/usr/bin/env python3
"""DuckDB 与 ClickHouse 官方裁判（judge-adapters 协议适配器；002 任务 3.3）。

只解析不执行：DuckDB 用 `extract_statements`（只切语句，不用 PREPARE——它对建表改表
报 not preparable，分不清是不是语法错）；ClickHouse 用内嵌官方引擎的 `formatQuery`
（错误码 62 为语法错误）。语料里的 `url()` 不会因此发网络请求；隔离环境的机器证明见
`corpus/tools/prove_isolation.sh`（docker --network none 下裁定仍给出 valid）。

用法：.venv 的 python3 -I judge_embedded.py <duckdb|clickhouse> < 输入 > 输出
版本：duckdb 2.0.1 / chdb 4.5.1，与立项裁定（2026-12-13）同版本。
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import protocol


def duckdb_judge(sql):
    import duckdb

    try:
        duckdb.extract_statements(sql)
        return "valid", ""
    except Exception as e:  # noqa: BLE001 — ParserException 及其他一律按不合法，明细留档
        return "invalid", f"{type(e).__name__}: {e}"


def clickhouse_judge(sql):
    import chdb

    literal = "'" + sql.replace("\\", "\\\\").replace("'", "\\'") + "'"
    try:
        chdb.query(f"SELECT formatQuery({literal})")
        return "valid", ""
    except Exception as e:  # noqa: BLE001 — 62 是语法错误；其余码也按不合法，明细留档
        return "invalid", f"{type(e).__name__}: {e}"


JUDGES = {"duckdb": duckdb_judge, "clickhouse": clickhouse_judge}


def main(argv):
    if len(argv) != 2 or argv[1] not in JUDGES:
        print("usage: judge_embedded.py <duckdb|clickhouse>", file=sys.stderr)
        return 2
    protocol.serve(JUDGES[argv[1]])
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
