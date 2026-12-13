#!/opt/homebrew/bin/bash

# 路径可配：LIANNU_JUDGE_HOME 是本目录（inputs/ 在这里），LIANNU_JUDGE_WORK 是放下载物与中间产物的目录
LIANNU_JUDGE_HOME="$(cd "$(dirname "$0")/.." && pwd)"
: "${LIANNU_JUDGE_WORK:=/tmp/liannu-judge-work}"
export LIANNU_JUDGE_HOME LIANNU_JUDGE_WORK
mkdir -p "$LIANNU_JUDGE_WORK/out"
# 一键运行 Hive 官方语法裁判。
# 前提：依赖 jar 已由 Maven 下载到 jars 目录（下载命令见 NOTES.md；脚本末尾附自动补下载逻辑）。
#
# 用法：
#   ./run.sh                              # 默认跑 51 条探针 -> ${LIANNU_JUDGE_WORK}/out/hive_official.json
#   ./run.sh --sanity                     # 跑自检 -> ${LIANNU_JUDGE_WORK}/out/hive_sanity.json
#   ./run.sh <输入.json> <输出.json> <jars目录>
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
JARS_DIR="${LIANNU_JUDGE_WORK}/work-hive/jars"
export PYTHONDONTWRITEBYTECODE=1

if [ "${1:-}" = "--sanity" ]; then
  exec python3 -B "$HERE/run.py" \
    ${LIANNU_JUDGE_HOME}/inputs/sanity.json \
    ${LIANNU_JUDGE_WORK}/out/hive_sanity.json \
    "$JARS_DIR" --sanity
fi

IN="${1:-${LIANNU_JUDGE_HOME}/inputs/probes_hive.json}"
OUT="${2:-${LIANNU_JUDGE_WORK}/out/hive_official.json}"
exec python3 -B "$HERE/run.py" "$IN" "$OUT" "$JARS_DIR"
