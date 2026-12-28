#!/usr/bin/env python3
"""校验 cargo-mutants outcomes.json 的变异得分门禁。

核心模块不低于 85%，安全模块（rules/*、scope.rs、parse/row_scope.rs、advisory.rs）
不低于 95%。得分 = 抓到 /（抓到 + 漏抓）；Unviable 与 Timeout 不计入分母，
Failure 计入漏抓，避免基线或构建错误被当成拦截成功。

用法（仓根目录；可传多份分片结果）：
  python3 scripts/mutant_score.py mutants.out/outcomes.json --allow-empty
  python3 scripts/mutant_score.py mutants/*/outcomes.json
"""
import json
import sys

SECURITY_PREFIXES = (
    "crates/liannu/src/rules/",
    "crates/liannu/src/scope.rs",
    "crates/liannu/src/parse/row_scope.rs",
    "crates/liannu/src/advisory.rs",
)


def is_security(path: str) -> bool:
    return any(path.startswith(prefix) for prefix in SECURITY_PREFIXES)


def score(caught: int, missed: int) -> float:
    total = caught + missed
    return 100.0 if total == 0 else caught * 100.0 / total


def main() -> int:
    args = [arg for arg in sys.argv[1:] if arg != "--allow-empty"]
    allow_empty = "--allow-empty" in sys.argv[1:]
    if not args:
        print(
            "usage: mutant_score.py <outcomes.json>... [--allow-empty]", file=sys.stderr
        )
        return 2
    caught = missed = 0
    sec_caught = sec_missed = 0
    missed_items = []
    for path in args:
        data = json.load(open(path, encoding="utf-8"))
        outcomes = data.get("outcomes", [])
        for item in outcomes:
            scenario = item.get("scenario")
            if not isinstance(scenario, dict) or "Mutant" not in scenario:
                if item.get("summary") not in ("Success", "CaughtMutant", None):
                    print(
                        f"{path}: baseline failed: {item.get('summary')}",
                        file=sys.stderr,
                    )
                    return 1
                continue
            summary = item.get("summary")
            if summary in ("Unviable", "Timeout"):
                continue
            file = scenario["Mutant"].get("file", "")
            if summary == "CaughtMutant":
                caught += 1
                if is_security(file):
                    sec_caught += 1
            else:
                missed += 1
                missed_items.append((file, summary, scenario["Mutant"].get("name", "")))
                if is_security(file):
                    sec_missed += 1
    total = caught + missed
    if total == 0:
        if allow_empty:
            print("0 mutants in diff range")
            return 0
        print("no viable mutants found", file=sys.stderr)
        return 1
    core = score(caught, missed)
    print(f"core: {caught}/{total} caught ({core:.1f}%, floor 85%)")
    if sec_caught + sec_missed:
        sec = score(sec_caught, sec_missed)
        print(
            f"security: {sec_caught}/{sec_caught + sec_missed} caught "
            f"({sec:.1f}%, floor 95%)"
        )
    ok = core >= 85.0
    if sec_caught + sec_missed and score(sec_caught, sec_missed) < 95.0:
        ok = False
    if not ok:
        for file, summary, name in missed_items[:20]:
            print(f"  missed: {file} [{summary}] {name}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
