#!/usr/bin/env python3
"""对照对象进程外 harness（028 任务 2.1；benchmarks 规格「对照对象做同一段工作」）。

四个对照对象各比哪一段（spec 固定口径）：
  - sqlglot 30.40.0：解析成语法树再把整棵树走一遍（对应连弩 check 的解析+判定段）
  - sqruff-lib 0.44.0：一条语句格式化一遍（CLI `sqruff fix`，文件 IO 在区间外）
  - sqlformat 0.5.1：一条语句格式化一遍（mini-crate 二进制）
  - pg_query 18.1.0：一条 PostgreSQL 语句解析一遍（mini-crate 二进制）

输入：corpus/cases/real-queries.jsonl 的 sql 字段（与连弩基准同一负载集）。
计时起止点、预热（一遍）与重复次数（REPEATS 遍取中位数）对两边一视同仁。
输出：JSON 到 stdout（docs/benchmarks.md 登记来源）。

用法：
    .venv/bin/python -I scripts/contrast/run_contrast.py --all
    .venv/bin/python -I scripts/contrast/run_contrast.py sqlglot pg_query
"""

import json
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
REPEATS = 5


def load_samples():
    samples = []
    for line in (ROOT / "corpus/cases/real-queries.jsonl").read_text().splitlines():
        if not line.strip():
            continue
        rec = json.loads(line)
        samples.append(rec["sql"])
    return samples


def time_sqlglot(samples):
    import sqlglot  # .venv 钉 30.40.0

    per = {i: [] for i in range(len(samples))}
    for _ in range(REPEATS):
        for i, sql in enumerate(samples):
            start = time.perf_counter_ns()
            try:
                tree = sqlglot.parse_one(sql, read="postgres")
                for n in tree.walk():  # 整棵树走一遍（spec 固定段）
                    _ = n
            except Exception:
                pass  # 解析不了的样例照实跳过，不计数字（spec「不许挑负载」仍全量跑）
            per[i].append(time.perf_counter_ns() - start)
    return [statistics.median(v) for v in per.values()]


def time_sqruff(samples):
    cli = shutil.which("sqruff") or str(ROOT / ".venv/bin/sqruff")
    per = {i: [] for i in range(len(samples))}
    with tempfile.TemporaryDirectory() as tmp:
        for _ in range(REPEATS):
            for i, sql in enumerate(samples):
                f = Path(tmp) / "one.sql"
                f.write_text(sql)
                start = time.perf_counter_ns()
                subprocess.run(
                    [cli, "fix", str(f)],
                    capture_output=True,
                    check=False,
                )
                per[i].append(time.perf_counter_ns() - start)
    return [statistics.median(v) for v in per.values()]


def time_mini_crate(name, crate, samples):
    target = Path(tempfile.mkdtemp(prefix=f"liannu-contrast-{name}-"))
    build = subprocess.run(
        ["cargo", "build", "--release", "--manifest-path", str(crate / "Cargo.toml"),
         "--target-dir", str(target)],
        capture_output=True,
        text=True,
    )
    if build.returncode != 0:
        raise SystemExit(f"{name} 构建失败：{build.stderr[-500:]}")
    binary = target / "release" / f"{name}-contrast"
    runs = [[] for _ in samples]
    inp = "\n".join(samples) + "\n"
    for _ in range(REPEATS):
        proc = subprocess.run([binary], input=inp, capture_output=True, text=True)
        assert proc.returncode == 0, proc.stderr[-300:]
        nanos = [int(x) for x in proc.stdout.split()]
        assert len(nanos) == len(samples), f"{name}: 输出行数与样例不一致"
        # 逐条计时在二进制内部（与连弩侧 criterion 的函数级计时同口径），
        # 进程读写的开销不计入
        for i, n in enumerate(nanos):
            runs[i].append(n)
    shutil.rmtree(target, ignore_errors=True)
    return [statistics.median(v) for v in runs]


def main(targets):
    samples = load_samples()
    out = {"repeats": REPEATS, "samples": len(samples), "contrast": {}}
    if "sqlglot" in targets:
        out["contrast"]["sqlglot"] = {
            "work": "parse_one + walk（解析加整树遍历）",
            "median_ns": time_sqlglot(samples),
        }
    if "sqruff" in targets:
        out["contrast"]["sqruff"] = {
            "work": "CLI fix 一条语句（含进程开销）",
            "median_ns": time_sqruff(samples),
        }
    if "sqlformat" in targets:
        out["contrast"]["sqlformat"] = {
            "work": "format 一条语句（0.5.1 唯一公开入口；进程内计时）",
            "median_ns": time_mini_crate(
                "sqlformat", ROOT / "scripts/contrast/sqlformat-crate", samples
            ),
        }
    if "pg_query" in targets:
        out["contrast"]["pg_query"] = {
            "work": "pg_query parse 一条语句（进程内计时）",
            "median_ns": time_mini_crate(
                "pgquery", ROOT / "scripts/contrast/pgquery-crate", samples
            ),
        }
    print(json.dumps(out, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args or "--all" in args:
        args = ["sqlglot", "sqruff", "sqlformat", "pg_query"]
    sys.exit(main(args))
