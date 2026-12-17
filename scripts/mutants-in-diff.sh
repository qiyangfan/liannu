#!/bin/sh
# 010 任务 2.3：按改动模块跑变异测试的分层调度入口。
#
# 变体范围 = 给定 diff 触及的函数（cargo-mutants --in-diff）；测试范围 = 命令行
# 传入的 cargo test 目标（每个变体只跑受影响包的相关测试，不跑全量）。
#
# 用法（仓根目录；`--` 后只写 cargo test 的参数，"cargo test" 字样由本工具自带）：
#   git diff -- crates/liannu/src/format/mod.rs > /tmp/round.diff
#   scripts/mutants-in-diff.sh /tmp/round.diff -- --locked --test formatter
#
# 结果与未抓到的变异逐条处理记录（任务 2.2）落在 mutants.out/（不入库）。
set -eu
DIFF="${1:?用法: mutants-in-diff.sh <diff文件> [-- cargo test 参数]}"
[ -f "$DIFF" ] || { echo "diff 文件不存在：$DIFF" >&2; exit 2; }
shift
# cargo-mutants 没有 --locked 旗标：其自身构建读仓内已提交的 Cargo.lock（依赖不变
# 即不改写）；`--locked` 加在 -- 之后的 cargo test 参数里（AGENTS.md 门禁口径）。
exec cargo mutants --in-diff "$DIFF" "$@"
