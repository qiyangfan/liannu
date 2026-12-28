#!/bin/sh
# 形式化证明门禁（010 任务 4.4）：在隔离影子工作区跑 Kani，不动主工作区的依赖配置。
#
# Kani 自带的递归展平器和 sqlparser 默认启用的 recursive-protection（stacker）
# 冲突会触发编译器 ICE；影子清单只保留核心库并关闭该 feature，其余依赖沿用仓内
# Cargo.lock。当前证明范围只有 KP-05（fold_is_ascii_only）。
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
TOOLCHAIN="${KANI_TOOLCHAIN:-nightly-2026-08-21}"
command -v cargo-kani >/dev/null 2>&1 || {
    echo "缺少 Kani：先安装 kani-verifier 0.68.0 与 CBMC 6.11.0" >&2
    exit 2
}

SHADOW=$(mktemp -d "${TMPDIR:-/tmp}/liannu-kani.XXXXXX")
trap 'rm -rf "$SHADOW"' EXIT HUP INT TERM

cp "$ROOT/Cargo.lock" "$SHADOW/Cargo.lock"
cp -R "$ROOT/crates/liannu" "$SHADOW/liannu"
python3 - "$ROOT/Cargo.toml" "$SHADOW/Cargo.toml" <<'PY'
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
text = open(src, encoding="utf-8").read()
text, count = re.subn(
    r"members = \[[^\]]*\]",
    'members = ["liannu"]',
    text,
    count=1,
)
if count != 1:
    raise SystemExit("根 Cargo.toml 未找到 workspace members")
old = 'sqlparser = { version = "0.64.0", features = ["visitor"] }'
new = (
    'sqlparser = { version = "0.64.0", default-features = false, '
    'features = ["visitor", "std"] }'
)
if old not in text:
    raise SystemExit("根 Cargo.toml 的 sqlparser 依赖行已变化，需同步影子清单")
text = text.replace(old, new, 1)
open(dst, "w", encoding="utf-8").write(text)
PY

cd "$SHADOW"
exec cargo "+$TOOLCHAIN" kani -p liannu --harness kp05_fold_is_ascii_only --default-unwind 32
