#!/usr/bin/env python3
"""基准回退门禁（028 任务 3.1；benchmarks 规格「回退门禁」）：本地可跑，不进 CI。

口径：退化超过 20% 且超出测量噪声（criterion 的置信区间不相交）即失败。

criterion 两次运行各存基线（--save-baseline <name>），本脚本比对
target/criterion/<bench>/new 与 <base> 两组 estimates.json 的中位数：

用法：
    cargo bench -p liannu --bench core_workloads -- --save-baseline good
    # ……改动后……
    cargo bench -p liannu --bench core_workloads -- --save-baseline candidate
    .venv/bin/python -I scripts/bench_regression.py good candidate
退出码 1 = 检出退化。

人为注入退化时的验证口径（规格场景）：把 candidate 的 estimates.json 的
median 与置信区间整体放大 3 倍再比对，脚本必须红（放大倍数必须大到置信
区间下界越过基线上界——1.3 倍在本机噪声水平可能仍相交，属门禁口径本身的
「不超噪声不放行」，不是脚本失灵）。
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRITERION = ROOT / "target/criterion"
REGRESSION_THRESHOLD = 0.20


def load(baseline: str):
    """返回 {bench_path: (median_ns, ci_low, ci_high)}。

    criterion 实际布局是 <组>/<名>/<参数>/<基线>/estimates.json（多层），
    rglob 全量扫，键取基线目录之上的相对路径。
    """
    out = {}
    for est in CRITERION.rglob("estimates.json"):
        if est.parent.name != baseline:
            continue
        bench = est.parent.parent.relative_to(CRITERION).as_posix()
        data = json.loads(est.read_text())
        median = data["median"]["point_estimate"]
        low = data["median"]["confidence_interval"]["lower_bound"]
        high = data["median"]["confidence_interval"]["upper_bound"]
        out[bench] = (median, low, high)
    return out


def main(good: str, candidate: str):
    base = load(good)
    cand = load(candidate)
    # 任一侧空数据直接判错（基线/candidate 名打错时零比对仍绿的残余面）
    if not base:
        print(f"基线 {good} 下没有 estimates.json（先跑 --save-baseline {good}）")
        return 2
    if not cand:
        print(f"candidate {candidate} 下没有 estimates.json（先跑 --save-baseline {candidate}）")
        return 2
    missing = sorted(set(base) - set(cand))
    if missing:
        print(f"candidate 缺 {len(missing)} 个基准（先跑 --save-baseline {candidate}）")
        return 2
    common = sorted(set(base) & set(cand))
    print(f"比对 {len(common)} 个基准（基线 {good} vs {candidate}）")
    bad = []
    for name, (m0, lo0, hi0) in sorted(base.items()):
        if name not in cand:
            continue
        m1, lo1, hi1 = cand[name]
        if m1 > m0 * (1 + REGRESSION_THRESHOLD) and lo1 > hi0:
            ratio = m1 / m0
            bad.append((name, ratio, m0, m1))
    for name, ratio, m0, m1 in bad:
        print(f"退化超限：{name}  {m0:.0f}ns → {m1:.0f}ns（{ratio:.2f}×，噪声区间不相交）")
    if bad:
        print(f"{len(bad)} 个基准退化（>{REGRESSION_THRESHOLD:.0%} 且超出噪声区间）→ 红")
        return 1
    print("无退化（或退化在噪声区间内）→ 绿")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1], sys.argv[2]))
