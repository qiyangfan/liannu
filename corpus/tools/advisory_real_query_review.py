#!/usr/bin/env python3
"""Replay advisory rules against Kongming SQL and Modou rule vectors."""

from __future__ import annotations

import argparse
import ast
import json
import runpy
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_MODOU = ROOT.parent / "modou"
DECISION_PATH = ROOT / "corpus/advisory/004-2.9-decisions.json"
REPORT_PATH = ROOT / "corpus/advisory/004-2.9-review.json"
MODOU_TO_LIANNU = {
    "ARG.001": "PERF.003",
    "ARG.004": "PERF.019",
    "ARG.005": "PERF.005",
    "ARG.006": "PERF.018",
    "ARG.011": "PERF.006",
    "CLA.001": "PERF.039",
    "CLA.002": "PERF.009",
    "CLA.003": "PERF.010",
    "CLA.015": "PERF.040",
    "COL.001": "PERF.001",
    "COL.002": "PERF.027",
    "DIS.001": "PERF.016",
    "FUN.001": "PERF.004",
    "FUN.005": "PERF.017",
    "JOI.001": "PERF.013",
    "LCK.002": "PERF.028",
    "RES.002": "PERF.011",
    "RES.003": "PERF.012",
    "SUB.002": "PERF.015",
}


def run(command: list[str], *, cwd: Path = ROOT, **kwargs: Any) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, text=True, check=True, **kwargs)


def build_analyzer() -> Path:
    run(["cargo", "build", "--locked", "-q", "-p", "liannu-cli"])
    executable = ROOT / "target/debug/liannu"
    if not executable.is_file():
        raise RuntimeError(f"CLI binary not found: {executable}")
    return executable


def analyze(executable: Path, dialect: str, sql: str) -> list[dict[str, Any]]:
    result = subprocess.run(
        [str(executable), "analyze", "--dialect", dialect, sql],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if result.returncode not in (0, 1):
        raise RuntimeError(f"liannu analyze failed ({result.returncode}): {result.stderr.strip()}")
    try:
        payload = json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError(f"invalid analyze JSON: {error}") from error
    return payload["advisory"]["advisories"]


def read_jsonl(path: Path) -> list[dict[str, Any]]:
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]


def modou_vectors(modou: Path) -> list[dict[str, Any]]:
    sys.path.insert(0, str(modou / "src"))
    for site_packages in sorted((modou / ".venv/lib").glob("python*/site-packages")):
        sys.path.insert(0, str(site_packages))
    test_file = modou / "tests/lint/test_rules.py"
    namespace = runpy.run_path(str(test_file))
    from modou.lint import RULES, lint_sql_text

    vectors: list[dict[str, Any]] = []
    for polarity, variable in (("positive", "POSITIVE_CASES"), ("negative", "NEGATIVE_CASES")):
        cases = namespace[variable]
        for modou_rule, sql in sorted(cases.items()):
            findings = lint_sql_text(sql, f"{polarity}:{modou_rule}", RULES)
            vectors.append(
                {
                    "id": f"{polarity}:{modou_rule}",
                    "polarity": polarity,
                    "modou_rule": modou_rule,
                    "sql": sql,
                    "modou_hits": [hit.rule_id for hit in findings],
                    "dialect": "mysql",
                }
            )
    tree = ast.parse(test_file.read_text(encoding="utf-8"), filename=str(test_file))
    sql_prefixes = ("SELECT ", "WITH ", "UPDATE ", "DELETE ", "INSERT ", "CREATE ", "/*! ")
    for node in ast.walk(tree):
        if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) or not node.name.startswith("test_"):
            continue
        class_name = next(
            (
                parent.name
                for parent in ast.walk(tree)
                if isinstance(parent, ast.ClassDef) and node in parent.body
            ),
            "module",
        )
        seen: set[str] = set()
        for value in ast.walk(node):
            if isinstance(value, ast.Constant) and isinstance(value.value, str):
                sql = value.value.strip()
                if sql.startswith(sql_prefixes) and sql not in seen:
                    seen.add(sql)
                    findings = lint_sql_text(sql, f"regression:{class_name}.{node.name}", RULES)
                    vectors.append(
                        {
                            "id": f"regression:{class_name}.{node.name}:{len(seen)}",
                            "polarity": "regression",
                            "modou_rule": None,
                            "sql": sql,
                            "modou_hits": [hit.rule_id for hit in findings],
                            "dialect": "mysql",
                        }
                    )
    return vectors


def initial_decision(collection: str, advisory: dict[str, Any], sample: dict[str, Any]) -> dict[str, str]:
    if collection == "墨斗" and sample["polarity"] == "positive":
        mapped = MODOU_TO_LIANNU.get(sample["modou_rule"])
        if advisory["rule"] == mapped:
            return {
                "status": "有意为之",
                "reason": f"命中墨斗正例 {sample['modou_rule']} 的既有映射 {mapped}",
            }
    if collection == "墨斗" and advisory["rule"] == "PERF.019" and "IN (1, NULL)" in sample["sql"]:
        return {"status": "有意为之", "reason": "规则文档将该形态定义为多余 NULL 的提示级命中"}
    if collection == "孔明":
        missing_context = {
            "PERF.002": "gold_sql 未提供问句或调用方返回行数约束，无法判定无上限读取是否有意",
            "PERF.025": "SQL 未提供窗口的业务口径，无法判定全局窗口是否有意",
            "PERF.029": "gold_sql 未提供调用方返回行数约束，无法判定全量排序是否有意",
            "PERF.034": "SQL 未提供连接表的业务用途，无法判定仅参与连接条件的表是否应保留",
            "PERF.039": "gold_sql 未提供查询范围意图，无法判定无 WHERE 的全量读取是否有意",
        }
        reason = missing_context.get(advisory["rule"], "真实查询只含 gold_sql，缺少足以裁定该命中意图的上下文")
    else:
        reason = (
            f"该 {sample['polarity']} 向量用于验证墨斗 {sample['modou_rule'] or '回归行为'}；"
            "它未声明此附带命中的业务意图"
        )
    return {"status": "待裁决", "reason": reason}


def decisions_by_key(decisions: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {entry["key"]: entry for entry in decisions.get("decisions", [])}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--modou", type=Path, default=DEFAULT_MODOU)
    parser.add_argument("--refresh", action="store_true", help="accepted for explicit reproducible replay")
    args = parser.parse_args()
    if not args.modou.is_dir():
        parser.error(f"Modou checkout does not exist: {args.modou}")

    decisions = json.loads(DECISION_PATH.read_text(encoding="utf-8")) if DECISION_PATH.exists() else {"decisions": []}
    known_decisions = decisions_by_key(decisions)
    executable = build_analyzer()
    findings: list[dict[str, Any]] = []

    for sample in read_jsonl(ROOT / "corpus/cases/real-queries.jsonl"):
        for advisory in analyze(executable, sample["dialect"], sample["sql"]):
            key = f"kongming:{sample['id']}:{advisory['rule']}"
            findings.append(
                {
                    "key": key,
                    "collection": "孔明",
                    "sample_id": sample["id"],
                    "rule": advisory["rule"],
                    "level": advisory["level"],
                    "message": advisory["message"],
                    "sql": sample["sql"],
                    "decision": known_decisions.get(key, {"status": "待裁决", "reason": "尚无可由样例语义支持的审核结论"}),
                }
            )

    vectors = modou_vectors(args.modou)
    for vector in vectors:
        for advisory in analyze(executable, vector["dialect"], vector["sql"]):
            key = f"modou:{vector['id']}:{advisory['rule']}"
            findings.append(
                {
                    "key": key,
                    "collection": "墨斗",
                    "sample_id": vector["id"],
                    "modou_rule": vector["modou_rule"],
                    "modou_expected_polarity": vector["polarity"],
                    "modou_hits": vector["modou_hits"],
                    "rule": advisory["rule"],
                    "level": advisory["level"],
                    "message": advisory["message"],
                    "sql": vector["sql"],
                    "decision": known_decisions.get(key, initial_decision("墨斗", advisory, vector)),
                }
            )

    report = {
        "source": {
            "kongming": "corpus/cases/real-queries.jsonl",
            "modou_test": "tests/lint/test_rules.py",
            "modou_vectors": "POSITIVE_CASES + NEGATIVE_CASES",
        },
        "sample_counts": {"孔明": 120, "墨斗": len(vectors)},
        "findings": findings,
    }
    REPORT_PATH.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    grouped: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for finding in findings:
        grouped[finding["collection"]].append(finding)
    lines = [
        "## 10. 004-2.9 真实样例误报复核",
        "",
        "> 以下数据由 `python3 corpus/tools/advisory_real_query_review.py --refresh` 重放生成。",
        "> 结论逐命中登记于 `corpus/advisory/004-2.9-review.json`；未有样例语义依据的命中标为待裁决。",
        "",
        "| 集合 | 样例数 | 实际命中 | 严重误报 | 严重待裁决 |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    unresolved_severe = 0
    severe_false_positives = 0
    for collection in ("孔明", "墨斗"):
        rows = grouped[collection]
        severe = [row for row in rows if row["level"] == "error"]
        false_count = sum(row["decision"]["status"] == "误报" for row in severe)
        pending_count = sum(row["decision"]["status"] == "待裁决" for row in severe)
        severe_false_positives += false_count
        unresolved_severe += pending_count
        lines.append(f"| {collection} | {report['sample_counts'][collection]} | {len(rows)} | {false_count} | {pending_count} |")
    lines.extend(
        [
            "",
            "警告级每规则误报率按「已裁定误报命中数 / 集合样例数」计算；待裁决数单列，不能当作零误报。",
            "",
            "| 集合 | 规则 | 命中 | 误报 | 待裁决 | 误报率 |",
            "| --- | --- | ---: | ---: | ---: | ---: |",
        ]
    )
    for collection in ("孔明", "墨斗"):
        rows = grouped[collection]
        rules = sorted({row["rule"] for row in rows if row["level"] == "warning"})
        for rule in rules:
            matched = [row for row in rows if row["rule"] == rule and row["level"] == "warning"]
            fp = sum(row["decision"]["status"] == "误报" for row in matched)
            pending = sum(row["decision"]["status"] == "待裁决" for row in matched)
            rate = fp / report["sample_counts"][collection] * 100
            lines.append(f"| {collection} | {rule} | {len(matched)} | {fp} | {pending} | {rate:.2f}% |")
    lines.extend(
        [
            "",
            f"严重级当前已裁定误报：{severe_false_positives}；严重级待裁决命中：{unresolved_severe}。",
            "只有严重级误报为零且严重级待裁决为零，才能判定严重级门槛通过。",
            "",
        ]
    )
    rules_path = ROOT / "docs/rules.md"
    text = rules_path.read_text(encoding="utf-8")
    marker = "## 10. 004-2.9 真实样例误报复核"
    if marker in text:
        text = text[: text.index(marker)].rstrip() + "\n\n"
    rules_path.write_text(text + "\n".join(lines), encoding="utf-8")
    print(f"孔明样例={report['sample_counts']['孔明']}，墨斗向量={len(vectors)}，总命中={len(findings)}")
    print(f"严重误报={severe_false_positives}，严重待裁决={unresolved_severe}")


if __name__ == "__main__":
    main()
