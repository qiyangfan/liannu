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
        max_depth: int = 32,
        max_length: int = 64 * 1024,
    ) -> None:
        self._dialect = dialect
        self._inner = _liannu.PyEngine(
            dialect,
            max_depth=max_depth,
            max_length=max_length,
        )

    def check(self, sql: str, policy: Policy | None = None) -> dict[str, Any]:
        """判定：返回报告 dict（规范序列化的结构化形态）。"""
        # 默认策略跟随引擎方言（评审发现 E-P1-2：回退到 postgres 会让
        # MySQL 引擎漏拦方言默认清单里的函数）
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.check(sql, p._inner))

    def guard(
        self, sql: str, filter: str, policy: Policy | None = None
    ) -> dict[str, Any]:
        """带行级过滤放行：可执行返回 ``plan/1`` 计划；拒绝抛 :class:`BlockedError`。"""
        p = policy or Policy({}, dialect=self._dialect)
        text = self._inner.guard(sql, p._inner, filter)
        report = _json.loads(text)
        # 判定报告（guard.schema 的 Report）必有 verdict；执行计划（ExecutePlan）
        # 从 018 迁移起不再含 status 字段，成功判据不能沿用旧形态。
        if report.get("verdict") in ("BLOCKED", "ERROR"):
            raise BlockedError(text)
        return report

    def guard_with_catalog(
        self,
        sql: str,
        filter: str,
        policy: Policy | None = None,
        catalog: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        """同时应用行级过滤和列级规则；拒绝时抛 BlockedError。"""
        p = policy or Policy({}, dialect=self._dialect)
        text = self._inner.guard_with_catalog(sql, p._inner, filter, catalog)
        report = _json.loads(text)
        if report.get("verdict") in ("BLOCKED", "ERROR"):
            raise BlockedError(text)
        return report

    def release_with_catalog(
        self,
        sql: str,
        policy: Policy | None = None,
        catalog: dict[str, Any] | None = None,
    ) -> dict[str, Any]:
        """无行级过滤地应用列级规则；拒绝时抛 BlockedError。"""
        p = policy or Policy({}, dialect=self._dialect)
        text = self._inner.release_with_catalog(sql, p._inner, catalog)
        report = _json.loads(text)
        if report.get("verdict") in ("BLOCKED", "ERROR"):
            raise BlockedError(text)
        return report

    def advisory(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """生成 advisory/1 只读审核报告。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.advisory(sql, p._inner, catalog))

    def interpret(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """语义解释报告（018 迁移；契约 ``interpretation/1``）。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.interpret(sql, p._inner, catalog))

    def workload(self, input: dict[str, Any] | str) -> dict[str, Any]:
        """工作负载分析（019；契约 ``workload-analysis/1``）。

        ``input`` 是规范化工作负载输入（dialect / observations / policy）；
        不连接数据库——只分析调用方导入的执行样本与聚合观测。
        """
        return _json.loads(self._inner.workload(input))

    def explain(self, plan_input: dict[str, Any] | str) -> dict[str, Any]:
        """查询计划分析（018；契约 ``query-plan-analysis/1``）。

        ``plan_input`` 是计划输入信封（dialect / format_id / product_version /
        source_kind / payload）；载荷畸形或格式不识别时得到 ``status=ERROR``
        的报告 dict（不抛异常——状态在报告里）。内核不连接数据库、不执行 SQL。
        """
        return _json.loads(self._inner.explain(plan_input))


class Policy:
    """策略（构造即校验；不可变，跨调用复用）。"""

    def __init__(self, doc: dict[str, Any] | str | None = None, *, dialect: str | None = None):
        # 缺省方言按 postgres 构造：结构校验与方言无关，但默认清单内容随方言变——
        # 调用方应显式传 dialect（评审发现 E-P1-2 的注释修正）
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
    """方言默认清单（与 CLI ``policy show-default --json`` 同一实现，形状一致）。"""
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
