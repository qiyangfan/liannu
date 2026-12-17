#!/bin/sh
# 002 任务 3.3 / judge-adapters「裁定不执行语句」场景的机器证明：
# 构建含 duckdb 2.0.1 + chdb 4.5.1 的本地镜像，在 --network none（容器没有任何网络
# 路径）下裁定含 url() 的 ClickHouse 语料——若裁定过程发起网络请求必然失败；
# 全部给出 valid 且条数一致即为证明。构建镜像时的 pip 安装需要网络，那是装运行时，
# 不是裁定行为；裁定发生在 --network none 的运行阶段。
set -eu
cd "$(dirname "$0")/../.."
IMG=liannu-judge-embedded:local

CTX=$(mktemp -d)
trap 'rm -rf "$CTX"' EXIT
cat > "$CTX/Dockerfile" <<'DOCKERFILE'
FROM docker.m.daocloud.io/library/python:3.12-slim
RUN pip install --no-cache-dir duckdb==2.0.1 chdb==4.5.1
DOCKERFILE
docker build -q -t "$IMG" "$CTX"

# 组装输入：语料里含 url( 的 ClickHouse 用例
python3 -I - > "$CTX/input.ndjson" <<'PY'
import json, sys
from pathlib import Path
n = 0
for f in sorted(Path("corpus/cases").glob("*.jsonl")):
    for line in f.read_text(encoding="utf-8").splitlines():
        if line.strip() and "url(" in line:
            c = json.loads(line)
            if c["dialect"] == "clickhouse":
                print(json.dumps({"id": c["id"], "dialect": "clickhouse", "sql": c["sql"]},
                                 ensure_ascii=False))
                n += 1
print(f"含 url( 的 ClickHouse 用例 {n} 条", file=sys.stderr)
PY

# 无网络容器内裁定（仓只读挂载；chdb 内嵌引擎只跑 formatQuery）
docker run -i --rm --network none -v "$PWD":/repo:ro "$IMG" \
    python3 -I /repo/corpus/judges/judge_embedded.py clickhouse \
    < "$CTX/input.ndjson" > "$CTX/output.ndjson"

TOTAL=$(grep -c . "$CTX/output.ndjson")
VALID=$(grep -c '"syntax": "valid"' "$CTX/output.ndjson")
echo "output: $TOTAL lines, $VALID valid"
[ "$TOTAL" = "$(grep -c . "$CTX/input.ndjson")" ]
[ "$TOTAL" = "$VALID" ]
echo "隔离证明通过：--network none 下 url() 语料全部判合法，裁定未发起任何网络请求"
