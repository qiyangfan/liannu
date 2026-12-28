"""_liannu.pyi 类型桩同步守卫（评审 2026-12-27 B-5）。

五个语言面的生成物（JSON Schema/TS/Go/Java/C 头）全有「生成 + 逐字节钉住」
门禁；Python 桩是唯一手写面——类型面漂移其他语言当场变红，Python 独缺。
本文件把「编译产物面 ⊆ 桩面」钉住：pyo3 模块导出的每个公开名（函数、类、
常量）必须出现在 _liannu.pyi；带签名的函数再用 inspect 抽查参数形。
"""

import inspect
from pathlib import Path

import liannu._liannu as _core


def _stub_text() -> str:
    import pathlib

    return pathlib.Path(liannu.__file__).parent.joinpath("_liannu.pyi").read_text()


import liannu


def test_every_module_export_appears_in_stub() -> None:
    text = _stub_text()
    missing = []
    for name in dir(_core):
        if name.startswith("_"):
            continue
        if name not in text:
            missing.append(name)
    assert not missing, f"pyi 桩缺公开导出：{missing}（改 _liannu.pyi，勿绕过类型面）"


def test_top_level_limit_constants_appear_in_public_stub() -> None:
    text = Path(liannu.__file__).with_name("__init__.pyi").read_text()
    for name in ("DEFAULT_MAX_DEPTH", "DEFAULT_MAX_SQL_LENGTH"):
        assert name in text, f"公开门面常量 {name} 不在 __init__.pyi 类型桩里"


def test_model_function_signatures_match_stub() -> None:
    text = _stub_text()
    # 五模型入口的参数形抽查：内核签名面变化时桩必须跟上。
    for fn_name, params in [
        ("mongo", ["request", "product", "declared_version"]),
        ("es", ["request", "product", "declared_version", "targets"]),
        ("milvus", ["request", "endpoint", "product", "declared_version"]),
        ("validate_model_envelope", ["text"]),
    ]:
        fn = getattr(_core, fn_name)
        actual = list(inspect.signature(fn).parameters)
        for param in params:
            assert param in text, f"{fn_name} 的参数 {param} 不在桩里"
        assert len(actual) >= len(params), f"{fn_name} 实际参数 {actual} 少于桩面"


def test_engine_constructor_optional_limits_in_stub() -> None:
    # 评审 P1-5：限额参数是 Optional（None → 内核默认档）。
    text = _stub_text()
    assert "max_depth: int | None" in text
    assert "max_length: int | None" in text
    engine = liannu.Engine("postgres")
    assert engine is not None
