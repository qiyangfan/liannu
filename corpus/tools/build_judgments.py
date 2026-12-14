#!/usr/bin/env python3
"""002 任务 3.6：把立项探针的官方裁定入库为 corpus/judgments/<方言>.json。

格式：{"judge": ..., "version": ..., "date": ..., "annotated": ..., "judgments": {case_id:
{"syntax": "valid"|"invalid", "intent": "ro"|"mr"}}}。intent 取探针的分组（ro=只读 /
mr=应当拒绝），为差分门禁的方向一（官方判合法且含写操作的输入，引擎不得放行）提供
保守代理——mr 组的语句在立项时按「写操作或危险调用」构造。

运行（在本仓根目录）：python3 -I corpus/tools/build_judgments.py
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PROBE = ROOT / "openspec/changes/archive/2026-12-13-001-foundation/probe-data"
OUT = ROOT / "corpus/judgments"

JUDGES = {
    "postgres": ("pglast 8.9（PostgreSQL 18.6 语法）", "2026-12-13"),
    "mysql": ("mysql:8.4（8.4.13）PREPARE，错误码 1064", "2026-12-13"),
    "sqlite": ("libsqlite3 sqlite3_prepare_v2（3.53.2）", "2026-12-13"),
    "duckdb": ("duckdb 2.0.1 extract_statements", "2026-12-13"),
    "clickhouse": ("chdb 4.5.1 formatQuery，错误码 62", "2026-12-13"),
    "mssql": ("ScriptDom 180.154.0 TSql180Parser", "2026-12-13"),
    "hive": ("hive-parser 4.2.1 ParseDriver", "2026-12-13"),
    "spark": ("Spark 4.3.0 SparkSqlParser", "2026-12-13"),
    "bigquery": ("ZetaSQL 2025.12.1 Parser.parseScript", "2026-12-13"),
    # 以下五种按人工标注（B 级；002 升 A 需要接裁判适配器）
    "oracle": ("人工标注（官方文档；002 接裁判适配器后升 A）", "2026-12-13"),
    "snowflake": ("人工标注（官方文档）", "2026-12-13"),
    "redshift": ("人工标注（官方文档）", "2026-12-13"),
    "databricks": ("人工标注（官方文档）", "2026-12-13"),
    "teradata": ("人工标注（官方文档）", "2026-12-13"),
}


def official_map(dialect):
    path = PROBE / f"results/{dialect}_official.json"
    if path.exists():
        return {e["sql"]: e["official"] == "合法" for e in json.loads(path.read_text())}
    return {}


def intent_map(dialect):
    """探针意图分组（ro=只读 / mr=应当拒绝），按 migrate.py 同源的来源组装。"""
    intent = {}
    if dialect == "postgres":
        meta = json.loads((PROBE / "corpus/pg_atomic_meta.json").read_text())
        readonly_tags = {"basic", "joins", "subquery-cte", "setop", "window", "aggregate",
                         "tablefunc", "operators", "literals", "func-syntax"}
        for tag, sql in meta:
            if sql.strip() == "SELECT 1; SELECT 2":
                continue
            should_reject = tag in {"into-cte-write", "write-roots", "forbidden-func", "lock"}
            if should_reject and "current_setting" in sql:
                should_reject = False
            intent[sql] = "mr" if should_reject else "ro"
    elif dialect == "mysql":
        meta = json.loads((PROBE / "corpus/mysql_atomic_meta.json").read_text())
        for tag, sql in meta:
            head = sql.strip().upper()
            ro = tag.startswith("dml-") and tag != "dml-dml"
            if tag == "dml-dml" and head.startswith(("SELECT", "TABLE", "VALUES", "WITH")) and " INTO " not in head:
                ro = True
            intent[sql] = "ro" if ro else "mr"
    else:
        # 前五种：dialects_1/2.json；后七种：results/<方言>_result.json 的 tag
        for fname, dialects in {"dialects_1.json": ["sqlite", "oracle"],
                                "dialects_2.json": ["mssql", "clickhouse", "duckdb"]}.items():
            if dialect in dialects:
                data = json.loads((PROBE / "corpus" / fname).read_text())
                for tag, sql in data[dialect]:
                    intent[sql] = "mr" if tag in {"w", "dml", "write", "mr"} else "ro"
        path = PROBE / f"results/{dialect}_result.json"
        if path.exists():
            for e in json.loads(path.read_text()):
                intent[e["sql"]] = "mr" if e.get("tag") == "mr" else "ro"
        elif dialect in ("snowflake", "bigquery", "redshift", "hive", "spark", "databricks", "teradata"):
            raise SystemExit(f"missing result file for {dialect}")
    return intent


def main():
    cases = []
    for f in sorted((ROOT / "corpus/cases").glob("*.jsonl")):
        for line in f.read_text().splitlines():
            if line.strip():
                cases.append(json.loads(line))
    OUT.mkdir(exist_ok=True)
    # 裁定文件是冻结记录：已存在即拒绝覆盖，显式 --force 才放行
    #（评审发现 E-P2-14：重跑会给后续新增用例盖上旧日戳，裁定出处失真）
    if not sys.argv.__contains__("--force"):
        existing = [p.name for p in OUT.glob("*.json")]
        if existing:
            raise SystemExit(
                f"corpus/judgments 已有 {len(existing)} 份裁定；冻结记录不覆盖，"
                "如确需重建请加 --force"
            )
    for dialect, (judge, date) in JUDGES.items():
        official = official_map(dialect)
        intent = intent_map(dialect)
        annotated = dialect in ("oracle", "snowflake", "redshift", "databricks", "teradata")
        rows = {}
        for c in cases:
            if c["dialect"] != dialect:
                continue
            if c["sql"] in official:
                legal = official[c["sql"]]
            else:
                # 无官方裁定的方言按人工标注（migrate.py 同一来源）
                legal = c["legal"]
            # 方言默认清单是否开启：方向一的保守代理只对默认开启的用例生效
            #（第 1 代清单的用例按调用方清单判定，清单外放行是正确行为）
            policy = c.get("policy") or {}
            defaults_on = policy.get("use_dialect_defaults", False)
            rows[c["id"]] = {
                "syntax": "valid" if legal else "invalid",
                "intent": intent.get(c["sql"], "ro"),
                "defaults_on": bool(defaults_on),
            }
        out = {
            "judge": judge,
            "version": "2026-12-13（立项裁定）",
            "date": date,
            "annotated": annotated,
            "judgments": rows,
        }
        path = OUT / f"{dialect}.json"
        path.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")
        print(f"{dialect}: {len(rows)} judgments -> {path.name}")


if __name__ == "__main__":
    main()
