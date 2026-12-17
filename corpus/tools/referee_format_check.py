#!/usr/bin/env python3
"""formatter 第三道门禁（005 任务 4.3）：官方裁判复核格式化产物。

对有内置裁判的方言，取冻结裁定判「合法」的语料逐条格式化（liannu format），再把
格式化输出交同一裁判复核（启动命令由 corpus/judges/adapter_cmd.py 解析）。formatter
规格要求：输入合法且能格式化时，格式化输出 SHALL 被官方裁判判定为合法——任何一条
invalid 都按退出码 1 逐条列出。格式化失败的用例不计（规格前提「能格式化」），但如实
报告条数。

用法（仓根目录）：
    cargo build --locked -p liannu-cli
    .venv/bin/python -I corpus/tools/referee_format_check.py duckdb clickhouse mysql mssql hive spark bigquery
（postgres/sqlite 的裁判在 Rust 测试侧，格式化产物可经 tests/differential_postgres.rs /
referee_sqlite.rs 同口径复核。）
"""

import json
import subprocess
import sys

sys.dont_write_bytecode = True

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CASES = ROOT / "corpus/cases"
FROZEN = ROOT / "corpus/judgments"
LIANNU = ROOT / "target/debug/liannu"
sys.path.insert(0, str(ROOT / "corpus/judges"))
import adapter_cmd  # noqa: E402

SUPPORTED = ("duckdb", "clickhouse", "mysql", "mssql", "hive", "spark", "bigquery")


def load_legal(dialect):
    frozen = json.loads((FROZEN / f"{dialect}.json").read_text(encoding="utf-8"))["judgments"]
    cases = []
    for f in sorted(CASES.glob("*.jsonl")):
        for line in f.read_text(encoding="utf-8").splitlines():
            if line.strip():
                c = json.loads(line)
                if c["dialect"] == dialect and frozen.get(c["id"], {}).get("syntax") == "valid":
                    cases.append({"id": c["id"], "dialect": dialect, "sql": c["sql"]})
    return cases


def format_one(dialect, sql):
    proc = subprocess.run([str(LIANNU), "format", "--dialect", dialect],
                          input=sql, capture_output=True, text=True, timeout=60)
    return proc.returncode, proc.stdout, proc.stderr


def run_adapter(argv, cases):
    inp = "".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases)
    proc = subprocess.run(argv, input=inp, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(f"{argv[0]} 退出码 {proc.returncode}：{proc.stderr[-500:]}")
    out = [json.loads(l) for l in proc.stdout.splitlines() if l.strip()]
    if [o["id"] for o in out] != [c["id"] for c in cases]:
        raise SystemExit(f"{argv[0]}: 输出 id 与输入不一一对应（协议违规）")
    return out


def main(argv):
    dialects = argv[1:]
    unknown = [d for d in dialects if d not in SUPPORTED]
    if not dialects or unknown:
        print(f"usage: referee_format_check.py <{'|'.join(SUPPORTED)}>...", file=sys.stderr)
        if unknown:
            print(f"未知方言或裁判未接入：{unknown}", file=sys.stderr)
        return 2
    if not LIANNU.exists():
        print(f"先构建 CLI：cargo build --locked -p liannu-cli（缺 {LIANNU}）", file=sys.stderr)
        return 2

    bad = 0
    for dialect in dialects:
        cases = load_legal(dialect)
        formatted, unformattable = [], []
        for c in cases:
            code, out, err = format_one(dialect, c["sql"])
            if code != 0:
                unformattable.append((c["id"], err.strip()[:80]))
            else:
                formatted.append({"id": c["id"], "dialect": dialect, "sql": out})
        out = run_adapter(adapter_cmd.adapter_command(dialect), formatted)
        invalid = [(c["id"], o.get("detail", "")[:80])
                   for c, o in zip(formatted, out) if o["syntax"] != "valid"]
        print(f"{dialect}: 合法语料 {len(cases)} 条，格式化成功 {len(formatted)} 条"
              f"（失败 {len(unformattable)} 条，规格前提「能格式化」不计），"
              f"裁判复核判合法 {len(formatted) - len(invalid)} 条")
        for case_id, detail in invalid:
            bad += 1
            print(f"  {case_id}: 格式化产物被判语法错误 {detail}")
        for case_id, err in unformattable[:5]:
            print(f"  （格式化失败 {case_id}: {err}）")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
