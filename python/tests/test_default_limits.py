"""Engine 默认限额单点回归（评审 2026-12-27 P1-5）。

pyo3 签名曾经手抄内核默认档字面量（``32`` / ``64 * 1024``），4329e99「限额走
默认值」只修了 wasm/node/C，Python 与 CLI 漏网——默认构造路径跨入口逐字节一致
（红线 4）出现静默破口，且语料回放不覆盖默认限额，漂移不会被任何门禁发现。
本文件钉住：默认构造的引擎按内核 ``DEFAULT_MAX_SQL_LENGTH`` / ``DEFAULT_MAX_DEPTH``
拦截超限输入；显式覆盖仍然生效。
"""

import liannu
from liannu import DEFAULT_MAX_DEPTH, DEFAULT_MAX_SQL_LENGTH, Engine, Policy

PG_POLICY = Policy({}, dialect="postgres")


def test_default_length_limit_matches_kernel_constant() -> None:
    """默认构造拒绝超长输入：边界与内核导出常量一致（不手抄字面量）。"""
    engine = Engine("postgres")
    under = "SELECT " + "a" * 64 + " FROM t"
    assert len(under) < DEFAULT_MAX_SQL_LENGTH
    assert engine.check(under, PG_POLICY) is not None
    over = "SELECT " + "a" * DEFAULT_MAX_SQL_LENGTH + " FROM t"
    assert len(over) > DEFAULT_MAX_SQL_LENGTH
    report = engine.check(over, PG_POLICY)
    assert report["verdict"] in ("ERROR", "BLOCKED")


def test_default_depth_limit_matches_kernel_constant() -> None:
    """默认构造拒绝超深嵌套：档位与内核默认一致。"""
    engine = Engine("postgres")
    deep = "SELECT " + "(" * (DEFAULT_MAX_DEPTH + 8) + "1" + ")" * (DEFAULT_MAX_DEPTH + 8)
    report = engine.check(deep, PG_POLICY)
    assert report["verdict"] in ("ERROR", "BLOCKED")


def test_explicit_limits_override_defaults() -> None:
    """显式覆盖仍然生效：收紧后的长度档位即时生效。"""
    engine = Engine("postgres", max_length=64)
    over = "SELECT " + "a" * 200 + " FROM t"
    report = engine.check(over, PG_POLICY)
    assert report["verdict"] in ("ERROR", "BLOCKED")
