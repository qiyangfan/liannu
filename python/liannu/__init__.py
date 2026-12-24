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
from dataclasses import dataclass
from types import MappingProxyType
from typing import Any, Iterable, Mapping, cast

from . import _liannu
from ._liannu import (
    EngineError,
    InputError,
    PolicyError,
    es as _es,
    memcached as _memcached,
    milvus as _milvus,
    mongo as _mongo,
    redis as _redis,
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
    "mongo",
    "es",
    "redis",
    "milvus",
    "memcached",
    "ModelEnvelope",
    "__version__",
    "CONTRACT_VERSION",
]


class BlockedError(Exception):
    """带行级过滤放行被拒绝：报告文本在 ``report_json``。"""

    def __init__(self, report_json: str) -> None:
        self.report_json = report_json
        self.report: dict[str, Any] = _json.loads(report_json)
        super().__init__(f"{self.report.get('verdict')}: {self.report.get('reason', '')}")


def _freeze_json(value: Any, *, key_order: tuple[str, ...] = ()) -> Any:
    if isinstance(value, Mapping):
        mapping_source = cast(Mapping[Any, Any], value)
        if any(not isinstance(key, str) for key in mapping_source):
            raise TypeError("JSON object keys must be strings")
        ordered_keys = [key for key in key_order if key in mapping_source]
        ordered_keys.extend(sorted(key for key in mapping_source if key not in key_order))
        frozen = {
            key: _freeze_json(mapping_source[key]) for key in ordered_keys
        }
        return MappingProxyType(frozen)
    if isinstance(value, (list, tuple)):
        items = cast(Iterable[Any], value)
        return tuple(_freeze_json(item) for item in items)
    if isinstance(value, float):
        # 已知边界（登记待办）：Rust 侧 arbitrary_precision 保留数值原 token（如
        # "1e0"），Python 的 json 解析把它变成 float——指数形整数的跨入口逐字节
        # 一致只由冻结语料（纯整数）守护；出现真消费者时按 Decimal 解析独立立项。
        if not value.is_integer():
            raise ValueError("model envelope payload numbers must be integers")
        return value
    if value is None or isinstance(value, (str, int, bool)):
        return value
    raise TypeError(f"unsupported JSON value type: {type(value).__name__}")


def _thaw_json(value: Any) -> Any:
    if isinstance(value, Mapping):
        mapping_source = cast(Mapping[str, Any], value)
        return {key: _thaw_json(item) for key, item in mapping_source.items()}
    if isinstance(value, tuple):
        tuple_source = cast(tuple[Any, ...], value)
        return [_thaw_json(item) for item in tuple_source]
    return value


@dataclass(frozen=True)
class ModelEnvelope:
    """不可变的多模型报告外壳；``to_dict`` 返回可序列化的独立副本。"""

    contract_version: str
    model: str
    product: str
    declared_version: str
    evidence: str
    completeness: str
    verdict: str
    payload: Any
    time_window: Mapping[str, Any] | None = None

    def __post_init__(self) -> None:
        if self.contract_version != "model-envelope/1":
            raise ValueError("unsupported model envelope contract_version")
        if self.model not in ("mongodb", "elasticsearch", "redis", "milvus", "memcached"):
            raise ValueError("model must be a registered model kind")
        product: Any = self.product
        declared_version: Any = self.declared_version
        if not isinstance(product, str) or not product.strip():
            raise ValueError("product declaration must not be empty")
        if not isinstance(declared_version, str) or not declared_version.strip():
            raise ValueError("declared_version must not be empty")
        if self.evidence not in ("static_request", "plan", "runtime_sample", "aggregate"):
            raise ValueError("evidence must be a registered evidence category")
        if self.completeness not in ("complete", "sampled", "unknown"):
            raise ValueError("completeness must be a registered sampling value")
        if self.verdict not in ("PASS", "BLOCKED", "ERROR"):
            raise ValueError("verdict must be a registered verdict")
        object.__setattr__(self, "payload", _freeze_json(self.payload))
        if self.time_window is not None:
            time_window: Any = self.time_window
            if not isinstance(time_window, Mapping):
                raise TypeError("time_window must be a mapping")
            window: dict[str, Any] = dict(cast(Mapping[str, Any], time_window))
            if set(window) != {"start", "end", "unit"}:
                raise ValueError("time_window must contain start, end, and unit only")
            start = window["start"]
            end = window["end"]
            if type(start) is not int or type(end) is not int:
                raise TypeError("time_window start and end must be integers")
            if not -(2**63) <= start <= 2**63 - 1 or not -(2**63) <= end <= 2**63 - 1:
                raise ValueError("time_window bounds must fit signed 64-bit integers")
            if window["unit"] not in ("ms", "s", "m", "h", "d"):
                raise ValueError("time_window unit must be registered")
            if end < start:
                raise ValueError("time_window end must not be before start")
            object.__setattr__(
                self,
                "time_window",
                _freeze_json(window, key_order=("start", "end", "unit")),
            )

    def to_dict(self) -> dict[str, Any]:
        """返回契约字段顺序固定的可序列化副本。"""
        result: dict[str, Any] = {
            "contract_version": self.contract_version,
            "model": self.model,
            "product": self.product,
            "declared_version": self.declared_version,
            "evidence": self.evidence,
            "completeness": self.completeness,
        }
        if self.time_window is not None:
            result["time_window"] = _thaw_json(self.time_window)
        result["verdict"] = self.verdict
        result["payload"] = _thaw_json(self.payload)
        return result

    def to_json(self) -> str:
        """序列化为与内核相同字段顺序的紧凑 JSON。"""
        return _json.dumps(self.to_dict(), separators=(",", ":"), ensure_ascii=False)


def _model_envelope(text: str) -> ModelEnvelope:
    value = _json.loads(text)
    return ModelEnvelope(
        contract_version=value["contract_version"],
        model=value["model"],
        product=value["product"],
        declared_version=value["declared_version"],
        evidence=value["evidence"],
        completeness=value["completeness"],
        time_window=value.get("time_window"),
        verdict=value["verdict"],
        payload=value["payload"],
    )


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
        return _json.loads(self._inner.check(sql, getattr(p, "_inner")))

    def guard(
        self, sql: str, filter: str, policy: Policy | None = None
    ) -> dict[str, Any]:
        """带行级过滤放行：可执行返回 ``plan/1`` 计划；拒绝抛 :class:`BlockedError`。"""
        p = policy or Policy({}, dialect=self._dialect)
        text = self._inner.guard(sql, getattr(p, "_inner"), filter)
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
        text = self._inner.guard_with_catalog(sql, getattr(p, "_inner"), filter, catalog)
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
        text = self._inner.release_with_catalog(sql, getattr(p, "_inner"), catalog)
        report = _json.loads(text)
        if report.get("verdict") in ("BLOCKED", "ERROR"):
            raise BlockedError(text)
        return report

    def advisory(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """生成 advisory/1 只读审核报告。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.advisory(sql, getattr(p, "_inner"), catalog))

    def analyze(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """统一分析信封：判定 + 审核 + 血缘 + 画像（023；与 Node analyze 同口径）。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.analyze(sql, getattr(p, "_inner"), catalog))

    def lineage(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """血缘输出：表↔列引用图（``lineage/1``，与 CLI lineage 同一实现）。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.lineage(sql, getattr(p, "_inner"), catalog))

    def catalog(self, sql: str) -> dict[str, Any] | None:
        """由建表语句生成目录；输入不含 DDL 时为 None（与 CLI catalog 同口径）。"""
        return _json.loads(self._inner.catalog(sql))

    def format(self, sql: str, options: dict[str, Any] | None = None) -> dict[str, Any]:
        """格式化报告（``format/1``）；options 为 FormatOptions schema 的 dict。"""
        return _json.loads(self._inner.format(sql, options))

    def interpret(
        self, sql: str, policy: Policy | None = None, catalog: dict[str, Any] | None = None
    ) -> dict[str, Any]:
        """语义解释报告（018 迁移；契约 ``interpretation/1``）。"""
        p = policy or Policy({}, dialect=self._dialect)
        return _json.loads(self._inner.interpret(sql, getattr(p, "_inner"), catalog))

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


def mongo(request: str, product: str, declared_version: str) -> ModelEnvelope:
    """MongoDB 请求静态分析：返回不可变的 model-envelope/1 报告对象。"""
    return _model_envelope(_mongo(request, product, declared_version))


def es(
    request: str,
    product: str,
    declared_version: str,
    targets: list[str] | None = None,
) -> ModelEnvelope:
    """Elasticsearch search body 静态分析：返回不可变的 model-envelope/1 报告对象。"""
    return _model_envelope(_es(request, product, declared_version, targets))


def redis(request: str, product: str, declared_version: str) -> ModelEnvelope:
    """Redis 命令静态分析：返回不可变的 model-envelope/1 报告对象。"""
    return _model_envelope(_redis(request, product, declared_version))


def milvus(
    request: str, endpoint: str, product: str, declared_version: str
) -> ModelEnvelope:
    """Milvus 向量检索请求静态分析：返回不可变的 model-envelope/1 报告对象。"""
    return _model_envelope(_milvus(request, endpoint, product, declared_version))


def memcached(request: str, product: str, declared_version: str) -> ModelEnvelope:
    """Memcached 命令静态分析：返回不可变的 model-envelope/1 报告对象。"""
    return _model_envelope(_memcached(request, product, declared_version))


def dialects() -> list[dict[str, Any]]:
    """方言清单：名称、档位、是否默认可用。"""
    return _json.loads(_liannu.dialects())


def default_policy_doc(dialect: str) -> dict[str, Any]:
    """方言默认清单（与 CLI ``policy show-default --json`` 同一实现，形状一致）。"""
    return _json.loads(_liannu.default_policy_doc(dialect))


def self_check() -> bool:
    """绑定链路自检。"""
    return _liannu.self_check()


def _read_stdin(stream: Any, limit: int | None) -> str:
    buffer = getattr(stream, "buffer", None)
    if buffer is not None:
        raw = buffer.read() if limit is None else buffer.read(min(limit + 1, _sys.maxsize))
        if limit is not None and len(raw) > limit:
            return raw.decode("utf-8", "replace")
        return raw.decode("utf-8")
    if limit is None:
        return stream.read()
    # Text streams count characters; limit+1 characters are always over a UTF-8 byte limit.
    return stream.read(min(limit + 1, _sys.maxsize))


def main(argv: list[str] | None = None) -> int:
    """``liannu`` 命令入口：转调命令行库函数（与 Rust 二进制同一份代码）。"""
    args = list(_sys.argv[1:] if argv is None else argv)
    stdin = ""
    limits = _liannu.cli_input_limits(args)
    try:
        if limits is not None:
            needs_stdin, input_limit = limits
            if needs_stdin and not _sys.stdin.isatty():
                stdin = _read_stdin(_sys.stdin, input_limit)
    except (OSError, UnicodeDecodeError, OverflowError):
        stdin = ""
    code, out, err = _liannu.cli_main(args, stdin)
    _sys.stdout.write(out)
    _sys.stderr.write(err)
    return code
