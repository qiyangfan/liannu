#!/usr/bin/env python3
"""Hive / Spark / BigQuery 官方裁判的协议包装器（judge-adapters；002 任务 3.9）。

裁判本体是各子目录下立项时的实现（Judge.java 与 run 脚本，原样晋升自
001-foundation/probe-data/judges/，验证记录与自检基线见归档 NOTES.md 与
sanity_results.json）：只解析不执行。本包装器把协议输入（NDJSON）转成各裁判
接受的数组输入，调 run 脚本（依赖 jar 缺了会按各自脚本引导下载，产物只落
${LIANNU_JUDGE_WORK:-/tmp/liannu-judge-work}），把 official（合法/不合法/其他）
翻回 valid/invalid，按位置一一对应输出 NDJSON。

用法：python3 -I judge_java.py <hive|spark|bigquery> < 输入 > 输出
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DIALECTS = ("hive", "spark", "bigquery")


def main(argv):
    if len(argv) != 2 or argv[1] not in DIALECTS:
        print(f"usage: judge_java.py <{'|'.join(DIALECTS)}>", file=sys.stderr)
        return 2
    dialect = argv[1]
    requests = []
    for line in sys.stdin:
        line = line.strip()
        if line:
            requests.append(json.loads(line))
    if not requests:
        return 0

    work = Path(os.environ.get("LIANNU_JUDGE_WORK", "/tmp/liannu-judge-work"))
    work.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=work, prefix="adapter-") as tmp:
        tmp = Path(tmp)
        inp = tmp / "in.json"
        out = tmp / "out.json"
        inp.write_text(
            json.dumps([{"idx": i, "tag": "probe", "sql": r["sql"]}
                        for i, r in enumerate(requests)], ensure_ascii=False),
            encoding="utf-8")
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        # spark 的 run.sh 无位置参数模式，走晋升时加的 custom 子命令；
        # hive / bigquery 的 run.sh 本来就吃 <输入> <输出>
        args = [str(HERE / dialect / "run.sh")]
        if dialect == "spark":
            args.append("custom")
        args += [str(inp), str(out)]
        # run 脚本的进度与统计摘要走 stderr，stdout 只留给本包装器的协议输出
        subprocess.run(args, check=True, env=env, stdout=sys.stderr)
        results = json.loads(out.read_text(encoding="utf-8"))
    if len(results) != len(requests):
        raise SystemExit(f"{dialect}: 结果条数 {len(results)} 与请求 {len(requests)} 不一致")

    for req, res in zip(requests, results):
        official = res.get("official", "其他")
        syntax = "valid" if official == "合法" else "invalid"
        detail = str(res.get("official_msg", "") or res.get("exception", ""))
        detail = detail.replace("\n", " ")[:160]
        row = {"id": req["id"], "syntax": syntax}
        if detail:
            row["detail"] = detail
        sys.stdout.write(json.dumps(row, ensure_ascii=False) + "\n")
    sys.stdout.flush()
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
