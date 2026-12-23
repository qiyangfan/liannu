"""Engine.guard 门面行为回归：plan/1 计划与 BlockedError 语义。

3.0.0 门面缺陷（CHANGELOG 3.0.1）：guard 成功路径按旧 ``status`` 字段判定，
而 018 迁移后执行计划序列化不再含 ``status``，导致任何可执行放行都被误抛
``BlockedError``。本文件把门面判据与 plan/1 序列化钉住——此前 python/tests
无 guard 用例，构成本次漏抓的门禁缺口。

运行（wheel 安装后）：python -m pytest python/tests -q
"""

import pytest

import liannu
from liannu import BlockedError, Engine, Policy

PG_POLICY = Policy({}, dialect="postgres")
PG_ENGINE = Engine("postgres")


def test_guard_success_returns_plan() -> None:
    """可执行放行返回 plan/1 计划：参数名、注入谓词与 SQL 文本就位。"""
    plan = PG_ENGINE.guard(
        "SELECT * FROM goods WHERE id = 1", "create_by:eq", PG_POLICY
    )
    assert plan["plan_version"] == "plan/1"
    assert plan["params"] == ["ds_0"]
    assert "ds_0" in plan["sql"]
    assert "create_by" in plan["sql"]
    assert plan["injected"]["row_conditions"] == 1


def test_guard_blocked_raises_with_report() -> None:
    """拦截路径抛 BlockedError：报告 verdict/理由在档，消息不再出现 None。"""
    with pytest.raises(BlockedError) as excinfo:
        PG_ENGINE.guard("DELETE FROM goods", "create_by:eq", PG_POLICY)
    report = excinfo.value.report
    assert report["verdict"] == "BLOCKED"
    assert report.get("reason")
    assert excinfo.value.report_json
    assert str(excinfo.value).startswith("BLOCKED")


def test_guard_parse_error_raises_error_verdict() -> None:
    """语法非法输入走错误级报告，同样以 BlockedError 呈现（verdict=ERROR）。"""
    with pytest.raises(BlockedError) as excinfo:
        PG_ENGINE.guard("SELEC 1", "create_by:eq", PG_POLICY)
    assert excinfo.value.report["verdict"] == "ERROR"
    assert excinfo.value.report.get("code") == "PARSE_ERROR"


def test_module_exports_contract_version() -> None:
    """门面导出的契约版本与报告实际值一致（report/2.0.0）。"""
    report = PG_ENGINE.check("SELECT 1", PG_POLICY)
    assert report["contract_version"] == liannu.CONTRACT_VERSION


def _column_policy() -> Policy:
    """构造拒绝 ssn 列的策略供目录绑定回归测试使用。"""
    return Policy(
        {
            "use_dialect_defaults": False,
            "column_rules": [
                {
                    "select": {"kind": "column_pattern", "pattern": "ssn"},
                    "action": {"kind": "deny"},
                }
            ],
        },
        dialect="postgres",
    )


def _catalog() -> dict[str, object]:
    """提供包含敏感列的最小完整目录。"""
    return {
        "version": 1,
        "dialect": "postgres",
        "default_schema": "public",
        "schemas": [
            {
                "name": "public",
                "complete": True,
                "tables": [
                    {
                        "name": "goods",
                        "complete": True,
                        "columns": [
                            {"name": "id", "type": "integer", "nullable": False},
                            {"name": "ssn", "type": "text", "nullable": True, "tags": ["pii"]},
                        ],
                    }
                ],
            }
        ],
    }


def test_guard_with_catalog_returns_plan_and_binds_filter() -> None:
    """目录放行路径返回引擎计划并保留行级过滤参数。"""
    plan = PG_ENGINE.guard_with_catalog(
        "SELECT id FROM goods", "id:eq", PG_POLICY, _catalog()
    )
    assert plan["plan_version"] == "plan/1"
    assert plan["params"] == ["ds_0"]


def test_release_with_catalog_blocks_denied_column() -> None:
    """无行级过滤路径按目录拒绝敏感列。"""
    with pytest.raises(BlockedError) as excinfo:
        PG_ENGINE.release_with_catalog(
            "SELECT ssn FROM goods", _column_policy(), _catalog()
        )
    assert excinfo.value.report["verdict"] == "BLOCKED"
    assert any(f.get("code") == "COLUMN_DENIED" for f in excinfo.value.report["findings"])


def test_catalog_guard_fails_closed_without_catalog() -> None:
    """列规则缺少目录时返回 CATALOG_REQUIRED 拒绝。"""
    with pytest.raises(BlockedError) as excinfo:
        PG_ENGINE.release_with_catalog("SELECT id FROM goods", _column_policy())
    assert excinfo.value.report["verdict"] == "ERROR"
    assert any(f.get("code") == "CATALOG_REQUIRED" for f in excinfo.value.report["findings"])


def test_advisory_report_contract_version() -> None:
    """审核绑定返回 advisory/1 报告。"""
    report = PG_ENGINE.advisory("SELECT 1", PG_POLICY)
    assert report["contract_version"] == "advisory/1"
    assert isinstance(report["advisories"], list)
    assert isinstance(report["skipped_rules"], list)


def test_release_with_catalog_preserves_qualified_masked_column_name() -> None:
    """限定名脱敏后仍把原列名作为结果列名返回。"""
    policy = Policy(
        {
            "column_rules": [
                {
                    "select": {"kind": "column_pattern", "pattern": "email"},
                    "action": {"kind": "mask", "template": {"kind": "email"}},
                }
            ]
        },
        dialect="postgres",
    )
    catalog = {
        "version": 1,
        "dialect": "postgres",
        "default_schema": "public",
        "schemas": [
            {
                "name": "public",
                "complete": True,
                "tables": [
                    {
                        "name": "goods",
                        "complete": True,
                        "columns": [{"name": "email", "type": "text", "nullable": True}],
                    }
                ],
            }
        ],
    }

    plan = PG_ENGINE.release_with_catalog(
        'SELECT "goods"."email" FROM "goods"', policy, catalog
    )

    assert plan["injected"]["masked_columns"] == 1
    assert 'AS "email"' in plan["sql"]
