"""Python 入口的语料回放、并发一致性与命令行输出一致性（tasks.md 7.6）。

运行（wheel 安装后）：python -m pytest python/tests -q
"""

import io
import json
import threading
from contextlib import redirect_stdout
from pathlib import Path

import pytest

import liannu

ROOT = Path(__file__).resolve().parent.parent.parent
CASES_DIR = ROOT / "corpus/cases"
EXPECTED = {}
for line in (ROOT / "corpus/expected.jsonl").read_text().splitlines():
    if line.strip():
        e = json.loads(line)
        EXPECTED[e["id"]] = e["expected"]


def load_cases():
    cases = []
    for path in sorted(CASES_DIR.glob("*.jsonl")):
        for line in path.read_text().splitlines():
            if line.strip():
                cases.append(json.loads(line))
    return cases


def build(case):
    limits = case.get("limits") or {}
    engine = liannu.Engine(
        case["dialect"],
        enable_experimental=bool(limits.get("enable_experimental")),
        max_depth=limits.get("max_depth", 32),
        max_length=limits.get("max_length", 64 * 1024),
    )
    policy = liannu.Policy(case.get("policy") or {}, dialect=case["dialect"])
    return engine, policy


def canonical(report_dict):
    """报告 dict → 规范 JSON 文本（与 Rust 序列化逐字节可比）。"""
    return json.dumps(report_dict, separators=(",", ":"), ensure_ascii=False)


CASES = load_cases()


@pytest.mark.parametrize("case", CASES, ids=[c["id"] for c in CASES])
def test_corpus_replay(case):
    engine, policy = build(case)
    actual = engine.check(case["sql"], policy)
    assert canonical(actual) == EXPECTED[case["id"]]


def test_multithreaded_concurrent_checks():
    """多线程判定与单线程逐字节一致；并用屏障保证判定确实并发（≥2 线程同时在判定中）。"""
    cases = [c for c in CASES if c["dialect"] in ("postgres", "mysql")][:64]
    engines = {c["dialect"]: build(c)[0] for c in cases}
    policies = {c["dialect"]: build(c)[1] for c in cases}

    single = [
        canonical(engines[c["dialect"]].check(c["sql"], policies[c["dialect"]]))
        for c in cases
    ]

    n_threads = 4
    barrier = threading.Barrier(n_threads)
    results = {}
    errors = []
    # 「同时在判定中的最大线程数」计数器：所有线程到齐屏障后同时进入判定，
    # 屏障释放即证明 ≥2 个线程处于判定中。
    max_concurrent = {"value": 0, "lock": threading.Lock()}
    current = {"value": 0}

    def worker(tid):
        try:
            barrier.wait(timeout=10)
            with max_concurrent["lock"]:
                current["value"] += 1
                max_concurrent["value"] = max(max_concurrent["value"], current["value"])
            try:
                got = [
                    canonical(engines[c["dialect"]].check(c["sql"], policies[c["dialect"]]))
                    for c in cases
                ]
                results[tid] = got
            finally:
                with max_concurrent["lock"]:
                    current["value"] -= 1
        except Exception as e:  # noqa: BLE001
            errors.append(e)

    threads = [threading.Thread(target=worker, args=(i,)) for i in range(n_threads)]
    for t in threads:
        t.start()
    for t in threads:
        t.join(timeout=60)
    assert not errors, errors
    assert max_concurrent["value"] >= 2, "判定没有真正并发"
    for tid, got in results.items():
        assert got == single, f"线程 {tid} 与单线程不一致"


def test_cli_entry_matches_library_output():
    """Python 命令入口的输出与库接口序列化逐字节一致（与 Rust 命令行同一份比对）。"""
    # 直接调 cli_main（main() 涉及真实标准输入输出，pytest 捕获下不适用）
    for sql, want_verdict in [("SELECT 1", "PASS"), ("DELETE FROM t", "BLOCKED")]:
        code, out, err = liannu._liannu.cli_main(["check", "--dialect", "postgres", sql], "")
        assert code == (0 if want_verdict == "PASS" else 1), err
        engine = liannu.Engine("postgres")
        want = engine.check(sql, liannu.Policy({}, dialect="postgres"))
        assert out.strip() == canonical(want)
