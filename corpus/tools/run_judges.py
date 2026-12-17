#!/usr/bin/env python3
"""裁判回放驱动（002 任务 3.3/3.4/3.5/3.9 的验证入口）。

从 corpus/cases 组装某方言的协议输入，喂给 corpus/judges/ 下的适配器（启动命令由
corpus/judges/adapter_cmd.py 统一解析），把输出与 corpus/judgments/<方言>.json 的
冻结裁定逐条比对。冻结文件不动；语料里比裁定晚加的用例（无冻结裁定）只报告、不参与
比对。退出码非 0 表示出现与冻结裁定不一致的结果（引擎版本漂移须人工审校登记，见
judge-adapters「升级裁判后重新生成并暴露差异」）。

用法（仓根目录，用 .venv 的 python）：
    .venv/bin/python -I corpus/tools/run_judges.py duckdb clickhouse   # 内嵌裁判
    .venv/bin/python -I corpus/tools/run_judges.py mysql               # 起临时容器
    .venv/bin/python -I corpus/tools/run_judges.py mssql               # ScriptDom（需 pwsh+DLL）
    .venv/bin/python -I corpus/tools/run_judges.py hive spark bigquery # Java 裁判（首次拉依赖）
    .venv/bin/python -I corpus/tools/run_judges.py --contrast          # 对照裁判全方言
postgres/sqlite 的官方裁判在 Rust 测试里（tests/differential_postgres.rs、
tests/referee_sqlite.rs），随 cargo test 运行，不走本驱动。
"""

import json
import subprocess
import sys

sys.dont_write_bytecode = True

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CASES = ROOT / "corpus/cases"
FROZEN = ROOT / "corpus/judgments"
CONTRAST_OUT = ROOT / "corpus/judges/contrast-results.jsonl"
sys.path.insert(0, str(ROOT / "corpus/judges"))
import adapter_cmd  # noqa: E402


def load_cases(dialect):
    cases = []
    for f in sorted(CASES.glob("*.jsonl")):
        for line in f.read_text(encoding="utf-8").splitlines():
            if line.strip():
                c = json.loads(line)
                if c["dialect"] == dialect:
                    cases.append({"id": c["id"], "dialect": dialect, "sql": c["sql"]})
    return cases


def run_adapter(argv, cases):
    """按协议喂一批输入，校验输出 id 与输入一一对应。"""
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


def replay_official(dialects):
    bad = 0
    for dialect in dialects:
        cases = load_cases(dialect)
        out = run_adapter(adapter_cmd.adapter_command(dialect), cases)
        frozen = json.loads((FROZEN / f"{dialect}.json").read_text(encoding="utf-8"))["judgments"]
        mismatch, missing = [], 0
        for c, o in zip(cases, out):
            row = frozen.get(c["id"])
            if row is None:
                missing += 1
            elif row["syntax"] != o["syntax"]:
                mismatch.append((c["id"], row["syntax"], o["syntax"], o.get("detail", "")[:80]))
        verdict = "一致" if not mismatch else "不一致"
        print(f"{dialect}: {len(out)} 条，与冻结裁定{verdict}"
              f"{f'（无冻结裁定 {missing} 条，只报告）' if missing else ''}")
        for case_id, was, now, detail in mismatch:
            bad += 1
            print(f"  {case_id}: 冻结={was} 现判={now} {detail}")
    return bad


def replay_contrast():
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "judge_contrast", ROOT / "corpus/judges/judge_contrast.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    lines = []
    for dialect in sorted(mod.DIALECTS):
        cases = load_cases(dialect)
        out = run_adapter([sys.executable, "-I",
                           str(ROOT / "corpus/judges/judge_contrast.py"), dialect],
                          cases)
        valid = sum(o["syntax"] == "valid" for o in out)
        print(f"{dialect}: {len(out)} 条，对照裁判判合法 {valid}")
        for c, o in zip(cases, out):
            row = {"id": c["id"], "dialect": dialect, "syntax": o["syntax"]}
            lines.append(json.dumps(row, ensure_ascii=False))
    CONTRAST_OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"对照结果 -> {CONTRAST_OUT.relative_to(ROOT)}（{len(lines)} 条）")
    return 0


def main(argv):
    if argv[1:] == ["--contrast"]:
        return replay_contrast()
    dialects = argv[1:]
    supported = ("duckdb", "clickhouse", "mysql", "mssql", "hive", "spark", "bigquery")
    unknown = [d for d in dialects if d not in supported]
    if not dialects or unknown:
        print(f"usage: run_judges.py <{'|'.join(supported)}>... [--contrast]",
              file=sys.stderr)
        if unknown:
            print(f"未知方言或无内置裁判：{unknown}", file=sys.stderr)
        return 2
    return 1 if replay_official(dialects) else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
