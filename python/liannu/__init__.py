"""连弩 Python 薄门面：类型转换、异常与命令入口；判定逻辑全部在 Rust 内核。

用法::

    import liannu

    engine = liannu.Engine("postgres")
    policy = liannu.Policy({}, dialect="postgres")
    report = engine.check("SELECT * FROM goods", policy)
"""

from __future__ import annotations

import json as _json
import sys as _sys
from typing import Any

from . import _liannu
from ._liannu import (
    EngineError,
    InputError,
    PolicyError,
)

__version__ = _liannu.__version__
CONTRACT_VERSION = "2.0.0"

__all__ = [
    "Engine",
    "Policy",
    "EngineError",
    "InputError",
    "PolicyError",
    "BlockedError",
    "check",
    "guard",
    "dialects",
    "default_policy_doc",
    "self_check",
    "main",
    "__version__",
    "CONTRACT_VERSION",
]


class BlockedError(Exception):
    """带行级过滤放行被拒绝：报告文本在 ``report_json``。"""

    def __init__(self, report_json: str) -> None:
        self.report_json = report_json
        self.report: dict[str, Any] = _json.loads(report_json)
        super().__init__(f"{self.report.get('verdict')}: {self.report.get('reason', '')}")


class Engine:
    """判定引擎（构造后不可变，可跨线程共享）。"""

    def __init__(
        self,
        dialect: str,
        *,
        enable_experimental: bool = False,
        max_depth: int = 32,
        max_length: int = 64 * 1024,
    ) -> None:
        self._inner = _liannu.PyEngine(
            dialect,
            enable_experimental=enable_experimental,
            max_depth=max_depth,
            max_length=max_length,
        )

    def check(self, sql: str, policy: Policy | None = None) -> dict[str, Any]:
        """判定：返回报告 dict（规范序列化的结构化形态）。"""
        p = policy or Policy({}, dialect=None)
        return _json.loads(self._inner.check(sql, p._inner))

    def guard(
        self, sql: str, filter: str, policy: Policy | None = None
    ) -> dict[str, Any]:
        """带行级过滤放行：可执行返回 {"status": "execute", ...}；拒绝抛 :class:`BlockedError`。"""
        p = policy or Policy({}, dialect=None)
        text = self._inner.guard(sql, p._inner, filter)
        report = _json.loads(text)
        if report.get("status") == "execute":
            return report
        raise BlockedError(text)


class Policy:
    """策略（构造即校验；不可变，跨调用复用）。"""

    def __init__(self, doc: dict[str, Any] | str | None = None, *, dialect: str | None = None):
        # 无方言时按 postgres 校验结构（清单内容与方言无关）
        self._inner = _liannu.PyPolicy(doc, dialect=dialect or "postgres")


def check(
    sql: str,
    dialect: str = "postgres",
    policy_doc: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """一步判定：构造引擎与策略后调用 check。"""
    engine = Engine(dialect)
    policy = Policy(policy_doc or {}, dialect=dialect)
    return engine.check(sql, policy)


def guard(
    sql: str,
    filter: str,
    dialect: str = "postgres",
    policy_doc: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """一步带行级过滤放行；拒绝抛 :class:`BlockedError`。"""
    engine = Engine(dialect)
    policy = Policy(policy_doc or {}, dialect=dialect)
    return engine.guard(sql, filter, policy)


def dialects() -> list[dict[str, Any]]:
    """方言清单：名称、档位、是否默认可用。"""
    return _json.loads(_liannu.dialects())


def default_policy_doc(dialect: str) -> dict[str, Any]:
    """方言默认清单（与 ``liannu policy show-default`` 一致）。"""
    return _json.loads(_liannu.default_policy_doc(dialect))


def self_check() -> bool:
    """绑定链路自检。"""
    return _liannu.self_check()


def main(argv: list[str] | None = None) -> int:
    """``liannu`` 命令入口：转调命令行库函数（与 Rust 二进制同一份代码）。"""
    args = list(_sys.argv[1:] if argv is None else argv)
    # 只在非交互管道下读标准输入（与命令行二进制一致）
    stdin = ""
    try:
        if not _sys.stdin.isatty():
            stdin = _sys.stdin.read()
    except OSError:
        stdin = ""
    code, out, err = _liannu.cli_main(args, stdin)
    _sys.stdout.write(out)
    _sys.stderr.write(err)
    return code
