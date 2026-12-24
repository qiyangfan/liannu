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


def _run_cli_main_with_text_stdin(monkeypatch, args, text):
    import sys

    stdin = io.StringIO(text)
    stdout = io.StringIO()
    stderr = io.StringIO()
    monkeypatch.setattr(sys, "stdin", stdin)
    monkeypatch.setattr(sys, "stdout", stdout)
    monkeypatch.setattr(sys, "stderr", stderr)
    code = liannu.main(args)
    return code, stdout.getvalue(), stderr.getvalue()


def test_python_cli_main_uses_custom_sql_stdin_limit(monkeypatch):
    limit = 100_000
    text = "SELECT 1" + " " * (liannu._liannu.DEFAULT_MAX_SQL_LENGTH + 1) + "; SELECT 1"
    code, stdout, stderr = _run_cli_main_with_text_stdin(
        monkeypatch,
        ["check", "--dialect", "postgres", "--max-length", str(limit)],
        text,
    )
    assert code == 0, stderr
    assert '"statement_count":2' in stdout


def test_python_cli_main_uses_custom_model_limit_and_keeps_ddl_unbounded(monkeypatch):
    model_args = [
        "redis",
        "--product",
        "Redis",
        "--declared-version",
        "8.12",
        "--max-input-bytes",
        "100000",
    ]
    model_text = " " * (liannu._liannu.DEFAULT_MAX_SQL_LENGTH + 1) + '["GET","k"]'
    expected_model = liannu._liannu.cli_main(model_args, model_text)
    actual_model = _run_cli_main_with_text_stdin(monkeypatch, model_args, model_text)
    assert actual_model == expected_model

    ddl_args = ["catalog", "--dialect", "postgres"]
    ddl_text = " " * (liannu._liannu.DEFAULT_MAX_SQL_LENGTH + 1) + "CREATE TABLE wide_input (id INTEGER)"
    code, stdout, stderr = _run_cli_main_with_text_stdin(monkeypatch, ddl_args, ddl_text)
    assert code == 0, stderr
    assert "wide_input" in stdout


def test_python_cli_main_does_not_read_stdin_when_sql_is_an_argument(monkeypatch):
    code, stdout, stderr = _run_cli_main_with_text_stdin(
        monkeypatch, ["check", "--dialect", "postgres", "SELECT 1"], "unused"
    )
    assert code == 0, stderr
    assert '"verdict":"PASS"' in stdout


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


def _model_expected(kind):
    expected = {}
    for line in (ROOT / f"corpus/{kind}/expected.jsonl").read_text().splitlines():
        if line.strip():
            e = json.loads(line)
            expected[e["id"]] = e["expected"]
    return expected


def _model_cases(kind):
    return [
        json.loads(line)
        for line in (ROOT / f"corpus/{kind}/cases.jsonl").read_text().splitlines()
        if line.strip()
    ]


def test_mongo_corpus_replays_byte_identical():
    expected = _model_expected("mongo")
    for c in _model_cases("mongo"):
        actual = liannu.mongo(c["raw"], c["product"], c["declared_version"])
        assert actual.to_json() == expected[c["id"]], f'{c["id"]} mongo 不一致'
        assert actual.contract_version == "model-envelope/1"


def test_es_corpus_replays_byte_identical():
    expected = _model_expected("es")
    for c in _model_cases("es"):
        actual = liannu.es(c["raw"], c["product"], c["declared_version"], c.get("targets"))
        assert actual.to_json() == expected[c["id"]], f'{c["id"]} es 不一致'
        assert actual.contract_version == "model-envelope/1"


def test_redis_corpus_replays_byte_identical():
    expected = _model_expected("redis")
    for c in _model_cases("redis"):
        actual = liannu.redis(c["raw"], c["product"], c["declared_version"])
        assert actual.to_json() == expected[c["id"]], f'{c["id"]} redis 不一致'
        assert actual.contract_version == "model-envelope/1"


def test_milvus_corpus_replays_byte_identical():
    expected = _model_expected("milvus")
    for c in _model_cases("milvus"):
        actual = liannu.milvus(c["raw"], c["endpoint"], c["product"], c["declared_version"])
        assert actual.to_json() == expected[c["id"]], f'{c["id"]} milvus 不一致'
        assert actual.contract_version == "model-envelope/1"


def test_memcached_corpus_replays_byte_identical_with_cli():
    expected = _model_expected("memcached")
    for c in _model_cases("memcached"):
        actual = liannu.memcached(c["raw"], c["product"], c["declared_version"])
        assert actual.to_json() == expected[c["id"]], f'{c["id"]} memcached 不一致'
        assert actual.contract_version == "model-envelope/1"

        args = [
            "memcached",
            "--product",
            c["product"],
            "--declared-version",
            c["declared_version"],
        ]
        code, stdout, stderr = liannu._liannu.cli_main(args, c["raw"])
        assert stdout.strip() == expected[c["id"]], f'{c["id"]} CLI 不一致'
        assert not stderr, f'{c["id"]}: {stderr}'
        assert code == (0 if actual.verdict == "PASS" else 1)


def test_engine_analyze_lineage_catalog_format_match_cli():
    """046：analyze/lineage/catalog/format 四方法与对应 CLI 子命令逐字节一致。"""
    engine = liannu.Engine("postgres")
    policy = liannu.Policy({}, dialect="postgres")

    # analyze：统一分析信封与 CLI analyze 逐字节一致，且判定部分与 check 一致。
    # （CLI analyze 有审核项时退出 1，字节对照用干净 SQL；pg_sleep 只验信封形状。）
    sql = "SELECT 1"
    binding = canonical(engine.analyze(sql, policy))
    code, stdout, stderr = liannu._liannu.cli_main(["analyze", "--dialect", "postgres", sql], "")
    assert code == 0, stderr
    assert stdout.strip() == binding
    analysis = engine.analyze("SELECT pg_sleep(1)", policy)
    assert analysis["report"]["verdict"] == engine.check("SELECT pg_sleep(1)", policy)["verdict"]
    assert {"report", "semantic", "advisory", "lineage", "profile"} <= set(analysis)

    # lineage：与 CLI lineage 逐字节一致。
    sql = "SELECT a FROM t JOIN u ON t.id = u.id"
    binding = canonical(engine.lineage(sql, policy))
    code, stdout, stderr = liannu._liannu.cli_main(["lineage", "--dialect", "postgres", sql], "")
    assert code == 0, stderr
    assert stdout.strip() == binding

    # catalog：与 CLI catalog 逐字节一致；非 DDL 输入为 None。
    ddl = "CREATE TABLE t (a INTEGER, b TEXT)"
    code, stdout, stderr = liannu._liannu.cli_main(["catalog", "--dialect", "postgres"], ddl)
    assert code == 0, stderr
    assert stdout.strip() == canonical(engine.catalog(ddl))
    assert engine.catalog("SELECT 1") is None

    # format：绑定契约 = format/1 报告（与 Node format_text 同一口径；CLI --json
    # 信封是命令行展示层形态，二者排版文本一致——012 design D2 登记的口径）。
    sql = "select 1"
    report = engine.format(sql)
    assert report["status"] == "formatted"
    assert report["text"] == "SELECT 1\n"
    assert report["changed"] is True
    assert engine.format(sql, {"newline": "crlf"})["text"] == "SELECT 1\r\n"


def test_model_api_surface_is_public():
    names = {"mongo", "es", "redis", "milvus", "memcached"}
    assert names <= set(liannu.__all__)
    assert all(callable(getattr(liannu, name)) for name in names)


def test_model_envelope_is_immutable():
    from dataclasses import FrozenInstanceError

    report = liannu.redis('["GET","k"]', "Redis", "8.12")
    with pytest.raises(FrozenInstanceError):
        report.model = "mongodb"
    with pytest.raises(TypeError):
        report.payload["contract_version"] = "changed"
    assert json.loads(report.to_json()) == report.to_dict()


def test_model_envelope_manual_construction_uses_canonical_mapping_order():
    envelope = liannu.ModelEnvelope(
        contract_version="model-envelope/1",
        model="redis",
        product="Redis",
        declared_version="8.12",
        evidence="static_request",
        completeness="complete",
        verdict="PASS",
        time_window={"unit": "ms", "end": 2, "start": 1},
        payload={"z": {"z": 1, "a": 2}, "a": 0},
    )
    assert envelope.to_json() == (
        '{"contract_version":"model-envelope/1","model":"redis",'
        '"product":"Redis","declared_version":"8.12",'
        '"evidence":"static_request","completeness":"complete",'
        '"time_window":{"start":1,"end":2,"unit":"ms"},'
        '"verdict":"PASS","payload":{"a":0,"z":{"a":2,"z":1}}}'
    )


def test_model_envelope_manual_construction_rejects_invalid_contract_values():
    from dataclasses import replace

    envelope = liannu.ModelEnvelope(
        contract_version="model-envelope/1",
        model="redis",
        product="Redis",
        declared_version="8.12",
        evidence="static_request",
        completeness="complete",
        verdict="PASS",
        payload={},
    )
    invalid_values = [
        {"contract_version": "model-envelope/2"},
        {"model": "unknown"},
        {"product": "  "},
        {"declared_version": "\t"},
        {"evidence": "unknown"},
        {"completeness": "unknown_value"},
        {"verdict": "UNKNOWN"},
        {"time_window": {"start": 2, "end": 1, "unit": "ms"}},
        {"time_window": {"start": 1, "end": 2, "unit": "fortnight"}},
        {"time_window": {"start": 1, "end": 2}},
    ]
    for changes in invalid_values:
        with pytest.raises(ValueError):
            replace(envelope, **changes)


def test_model_envelope_payload_accepts_arbitrary_precision_integer_and_integral_float():
    minimum = -(2**63)
    maximum = 2**64 - 1
    beyond_u64 = 2**64
    envelope = liannu.ModelEnvelope(
        contract_version="model-envelope/1",
        model="redis",
        product="Redis",
        declared_version="8.12",
        evidence="static_request",
        completeness="complete",
        verdict="PASS",
        payload=[minimum, maximum, beyond_u64, {"nested": [None, True, "text", 1.0]}],
    )
    expected = [minimum, maximum, beyond_u64, {"nested": [None, True, "text", 1.0]}]
    assert envelope.to_dict()["payload"] == expected
    assert json.loads(envelope.to_json())["payload"] == expected
    from dataclasses import replace

    scalar = replace(envelope, payload=7)
    assert json.loads(scalar.to_json())["payload"] == 7
    with pytest.raises(ValueError, match="integer"):
        replace(envelope, payload={"nested": [1.5]})
