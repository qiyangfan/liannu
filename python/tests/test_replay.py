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


# ── 审核语料回放（017 任务 5.5）：CLI analyze 输出的 advisory 段与
# perf-expected.jsonl 逐字节一致。Python 绑定经 cli_main 走与命令行同一条路。

PERF_CASES = [
    json.loads(line)
    for line in (ROOT / "corpus/advisory/perf-cases.jsonl").read_text().splitlines()
    if line.strip()
]
PERF_EXPECTED = {
    json.loads(line)["id"]: json.loads(line)["expected"]
    for line in (ROOT / "corpus/advisory/perf-expected.jsonl").read_text().splitlines()
    if line.strip()
}


@pytest.mark.parametrize("case", PERF_CASES, ids=[c["id"] for c in PERF_CASES])
def test_perf_advisory_corpus_replay(case):
    import tempfile

    # analyze 的 SQL 是位置参数（无 --sql 旗标）；cli_main 不吃程序名
    args = ["analyze", "--dialect", case["dialect"], case["sql"]]
    catalog_file = None
    if case.get("catalog"):
        catalog_file = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
        catalog_file.write(case["catalog"])
        catalog_file.close()
        args += ["--catalog", catalog_file.name]
    code, stdout, _err = liannu._liannu.cli_main(args, "")
    assert code in (0, 1), f"{case['id']}: analyze exit {code}"
    analysis = json.loads(stdout)
    actual = json.dumps(analysis["advisory"], separators=(",", ":"), ensure_ascii=False)
    assert actual == PERF_EXPECTED[case["id"]], f"advisory mismatch for {case['id']}"


# ── 计划分析语料回放（018 任务 4.1 / 3.5）：corpus/plans/ 的样例经 Python 入口
# 与 Rust 内核输出逐字节一致。带 plan003_ratio_min 的样例依赖内核 PlanOptions
#（绑定面不暴露阈值配置），跨入口回放只覆盖不带阈值的样例。

PLAN_CASES = [
    json.loads(line)
    for line in (ROOT / "corpus/plans/cases.jsonl").read_text().splitlines()
    if line.strip()
]
PLAN_EXPECTED = {
    json.loads(line)["id"]: json.loads(line)["expected"]
    for line in (ROOT / "corpus/plans/expected.jsonl").read_text().splitlines()
    if line.strip()
}
PLAN_CROSS_ENTRY_CASES = [c for c in PLAN_CASES if not c.get("plan003_ratio_min")]


@pytest.mark.parametrize(
    "case", PLAN_CROSS_ENTRY_CASES, ids=[c["id"] for c in PLAN_CROSS_ENTRY_CASES]
)
def test_plan_corpus_replay(case):
    engine = liannu.Engine(case["dialect"])
    plan_input = {
        "dialect": case["dialect"],
        "format_id": case["format_id"],
        "source_kind": case["source_kind"],
        "payload": case["payload"],
    }
    if case.get("product_version") is not None:
        plan_input["product_version"] = case["product_version"]
    actual = engine.explain(plan_input)
    assert canonical(actual) == PLAN_EXPECTED[case["id"]]


def test_interpret_returns_interpretation_contract():
    """语义解释（018 迁移）：interpret 返回 interpretation/1，内容与判定一致。"""
    engine = liannu.Engine("postgres")
    report = engine.interpret("SELECT pg_sleep(1)")
    assert report["contract_version"] == "interpretation/1"
    # 问题项瘦身形态与判定报告对应：FORBIDDEN_FUNC 的问题项在。
    assert any(f["code"] == "FORBIDDEN_FUNC" for f in report["findings"])
    # 旧语义 explain 方法已删除（破坏性迁移不保留别名）。
    assert not hasattr(engine, "explain_sql")


# ── 工作负载语料回放（019：workload-analysis/1 十入口的 Python 侧）──

WORKLOAD_CASES = []
with open(ROOT / "corpus" / "workload" / "cases.jsonl", encoding="utf-8") as f:
    for line in f:
        if line.strip():
            WORKLOAD_CASES.append(json.loads(line))
WORKLOAD_EXPECTED = {}
with open(ROOT / "corpus" / "workload" / "expected.jsonl", encoding="utf-8") as f:
    for line in f:
        if line.strip():
            row = json.loads(line)
            WORKLOAD_EXPECTED[row["id"]] = row["expected"]


@pytest.mark.parametrize("case", WORKLOAD_CASES, ids=lambda c: c["id"])
def test_workload_corpus_replay(case):
    engine = liannu.Engine(case["dialect"])
    actual = engine.workload(json.loads(case["input"]))
    assert canonical(actual) == WORKLOAD_EXPECTED[case["id"]]


# ── 标识符匹配对抗语料回放（023 任务 3.3：十入口的 Python 侧）──
# 经 cli_main 走与命令行同一条路（analyze --catalog 文件），全量 Analysis
# 规范 JSON 与冻结期望逐字节一致。

IDENT_CASES = [
    json.loads(line)
    for line in (ROOT / "corpus/identifiers/cases.jsonl").read_text(encoding="utf-8").splitlines()
    if line.strip()
]
IDENT_EXPECTED = {
    json.loads(line)["id"]: json.loads(line)["expected"]
    for line in (ROOT / "corpus/identifiers/expected.jsonl").read_text(encoding="utf-8").splitlines()
    if line.strip()
}


@pytest.mark.parametrize("case", IDENT_CASES, ids=[c["id"] for c in IDENT_CASES])
def test_identifiers_corpus_replay(case):
    import tempfile

    catalog_file = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    catalog_file.write(json.dumps(case["catalog"], separators=(",", ":")))
    catalog_file.close()
    args = [
        "analyze",
        "--dialect",
        case["dialect"],
        "--catalog",
        catalog_file.name,
        "--format",
        "json",
        case["sql"],
    ]
    code, stdout, _err = liannu._liannu.cli_main(args, "")
    assert code == 0, f"{case['id']}: analyze exit {code}"
    assert stdout.strip() == IDENT_EXPECTED[case["id"]], f"{case['id']} 不一致"
