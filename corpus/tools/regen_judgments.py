#!/usr/bin/env python3
"""裁定重建（002 任务 3.6 的「一条命令重新生成」；judge-adapters「升级裁判后重新生成
并暴露差异」场景）。

用 corpus/judges/ 下的内置裁判对某方言全量语料现场重裁，与 corpus/judgments/<方言>.json
的冻结裁定逐条比对并列出 syntax 变化与新增用例；--write 才落盘。落盘文件：
  - judge 沿用原文件的裁判名（引擎与版本都没变）；
  - version/date 换成重裁日，与立项裁定区分（E-P2-14：不允许给新裁定盖旧日戳）；
  - intent 语义与 build_judgments.py 同源（探针意图分组 + 未覆盖 sql 兜底 ro）；
  - defaults_on 取语料的 use_dialect_defaults。

前置：先跑 corpus/tools/run_judges.py 确认现场裁判与冻结裁定一致，再用本命令补齐
晚加语料的缺口；出现 syntax 变化须逐条审校（冻结记录不静默改写）。

用法（仓根目录）：.venv/bin/python -I corpus/tools/regen_judgments.py <方言>... [--write]
支持：duckdb / clickhouse / mysql / mssql / hive / spark / bigquery
（postgres/sqlite 的裁判在 Rust 测试里，裁定随测试比对，不走本命令）。
"""

import importlib.util
import json
import subprocess
import sys

sys.dont_write_bytecode = True

from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CASES = ROOT / "corpus/cases"
FROZEN = ROOT / "corpus/judgments"
sys.path.insert(0, str(ROOT / "corpus/judges"))
import adapter_cmd  # noqa: E402

SUPPORTED = ("duckdb", "clickhouse", "mysql", "mssql", "hive", "spark", "bigquery")


def load_cases(dialect):
    cases = []
    for f in sorted(CASES.glob("*.jsonl")):
        for line in f.read_text(encoding="utf-8").splitlines():
            if line.strip():
                c = json.loads(line)
                if c["dialect"] == dialect:
                    cases.append(c)
    return cases


def load_build_judgments():
    spec = importlib.util.spec_from_file_location(
        "build_judgments", ROOT / "corpus/tools/build_judgments.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def run_adapter(argv, cases):
    inp = "".join(
        json.dumps({"id": c["id"], "dialect": c["dialect"], "sql": c["sql"]},
                   ensure_ascii=False) + "\n" for c in cases)
    proc = subprocess.run(argv, input=inp, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(f"{argv[0]} 退出码 {proc.returncode}：{proc.stderr[-500:]}")
    out = [json.loads(l) for l in proc.stdout.splitlines() if l.strip()]
    if [o["id"] for o in out] != [c["id"] for c in cases]:
        raise SystemExit(f"{argv[0]}: 输出 id 与输入不一一对应（协议违规）")
    return out


def regen(dialect, write):
    old_path = FROZEN / f"{dialect}.json"
    old = json.loads(old_path.read_text(encoding="utf-8")) if old_path.exists() else None
    cases = load_cases(dialect)
    out = run_adapter(adapter_cmd.adapter_command(dialect), cases)

    bj = load_build_judgments()
    intent = bj.intent_map(dialect)
    today = date.today().isoformat()
    rows = {}
    for c, o in zip(cases, out):
        policy = c.get("policy") or {}
        rows[c["id"]] = {
            "syntax": o["syntax"],
            "intent": intent.get(c["sql"], "ro"),
            "defaults_on": bool(policy.get("use_dialect_defaults", False)),
        }

    if old:
        changed = [i for i in rows if i in old["judgments"]
                   and rows[i]["syntax"] != old["judgments"][i]["syntax"]]
        added = [i for i in rows if i not in old["judgments"]]
        removed = [i for i in old["judgments"] if i not in rows]
    else:
        changed, added, removed = [], list(rows), []
    print(f"{dialect}: 现场重裁 {len(rows)} 条；syntax 变化 {len(changed)}，"
          f"新增 {len(added)}，消失 {len(removed)}")
    for i in changed:
        print(f"  变化 {i}: {old['judgments'][i]['syntax']} -> {rows[i]['syntax']}")
    for i in added:
        print(f"  新增 {i}: {rows[i]['syntax']}（原冻结无此用例）")
    for i in removed:
        print(f"  消失 {i}: 冻结里有、语料里没有（未落盘，须人工核对）")
    if not write:
        print(f"{dialect}: dry-run，未写盘（加 --write 落盘）")
        return
    payload = {
        "judge": old["judge"] if old else "",
        "version": f"{today}（现场重裁）",
        "date": today,
        "annotated": old["annotated"] if old else False,
        "judgments": rows,
    }
    old_path.write_text(json.dumps(payload, ensure_ascii=False, indent=1) + "\n",
                        encoding="utf-8")
    print(f"{dialect}: 已写 {old_path.relative_to(ROOT)}")


def main(argv):
    args = argv[1:]
    write = "--write" in args
    dialects = [a for a in args if not a.startswith("--")]
    unknown = [d for d in dialects if d not in SUPPORTED]
    if not dialects or unknown:
        print(f"usage: regen_judgments.py <{'|'.join(sorted(SUPPORTED))}>... [--write]",
              file=sys.stderr)
        if unknown:
            print(f"未知方言或无进程级裁判：{unknown}", file=sys.stderr)
        return 2
    for d in dialects:
        regen(d, write)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
