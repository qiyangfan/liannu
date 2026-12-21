#!/usr/bin/env python3
"""执行语法表实例化产物的现场过裁判（027 任务 2.1；002 任务 4.2 落地）。

读 corpus/judges/inputs/exec-syntax.jsonl（Rust 侧 exec_syntax_fixtures.rs 生成），
喂给 corpus/judges/ 的进程级适配器。判定口径：正向实例化（row-limit / readonly /
timeout）全部 valid；每方言的 negative 探针必须 invalid——「不合法写法使复核断言
失败」。证据 log 落 corpus/judges/exec-syntax-results.jsonl。

用法（仓根目录）：
    .venv/bin/python -I corpus/tools/exec_syntax_check.py duckdb clickhouse   # 内嵌
    .venv/bin/python -I corpus/tools/exec_syntax_check.py mysql               # 临时容器
    .venv/bin/python -I corpus/tools/exec_syntax_check.py mssql               # ScriptDom
    .venv/bin/python -I corpus/tools/exec_syntax_check.py hive spark bigquery # Java
postgres / sqlite 的官方裁判在 Rust 侧（exec_syntax_fixtures.rs 用 pg_query 直接
复核、referee_sqlite.rs 用 rusqlite prepare），不经过本驱动。
"""

import json
import subprocess
import sys
from datetime import date

sys.dont_write_bytecode = True

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
INPUT = ROOT / "corpus/judges/inputs/exec-syntax.jsonl"
RESULTS = ROOT / "corpus/judges/exec-syntax-results.jsonl"
sys.path.insert(0, str(ROOT / "corpus/judges"))
import adapter_cmd  # noqa: E402


def run_adapter(argv, cases):
    inp = "".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases)
    proc = subprocess.run(argv, input=inp, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(f"{argv[0]} 退出码 {proc.returncode}：{proc.stderr[-500:]}")
    out = []
    for line in proc.stdout.splitlines():
        if line.strip():
            out.append(json.loads(line))
    if [o["id"] for o in out] != [c["id"] for c in cases]:
        raise SystemExit(f"{argv[0]}: 输出 id 与输入不一一对应（协议违规）")
    return out


def main(dialects):
    if not INPUT.exists():
        raise SystemExit("缺 corpus/judges/inputs/exec-syntax.jsonl（先跑 exec_syntax_fixtures）")
    all_records = [
        json.loads(line)
        for line in INPUT.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    out_lines = []
    bad = 0
    ran = set()
    for dialect in dialects:
        cases = [c for c in all_records if c["dialect"] == dialect]
        if not cases:
            print(f"{dialect}: 无夹具，跳过")
            continue
        out = run_adapter(adapter_cmd.adapter_command(dialect), cases)
        ran.add(dialect)
        negatives = 0
        dialect_bad = 0
        for c, o in zip(cases, out):
            expected = "invalid" if c["id"].endswith("negative") else "valid"
            ok = o["syntax"] == expected
            if not ok:
                bad += 1
                dialect_bad += 1
            if c["id"].endswith("negative"):
                negatives += 1
            out_lines.append(json.dumps({
                "id": c["id"],
                "dialect": dialect,
                "judge": dialect,
                "date": date.today().isoformat(),
                "syntax": o["syntax"],
                "expected": expected,
                "status": "match" if ok else "mismatch",
            }, ensure_ascii=False))
        print(f"{dialect}: {len(out)} 条（negative {negatives} 条），{'全过' if dialect_bad == 0 else '有失配'}")
    # 重写冻结件时保留本轮没跑到的行：no-judge 行（脚本不产出，人工登记）
    # 与未跑到方言的裁定行——部分方言重跑不得静默清掉其余证据
    if RESULTS.exists():
        for line in RESULTS.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            record = json.loads(line)
            if record.get("status") == "no-judge" or record.get("dialect") not in ran:
                out_lines.append(line)
    RESULTS.write_text("\n".join(out_lines) + "\n", encoding="utf-8")
    print(f"wrote {RESULTS}")
    return 1 if bad else 0


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1:]))
