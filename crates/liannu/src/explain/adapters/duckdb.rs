//! DuckDB 计划适配器（018 research）：`EXPLAIN (FORMAT JSON)`、
//! `EXPLAIN ANALYZE (FORMAT JSON)` 与 profiling JSON 是三种独立轮廓，
//! JSON 语法相同也不互相套用解析器。
//!
//! 轮廓契约（冻结夹具即已验证形态；调研日 2026-12-16）：
//! - explain-json：节点 `{name, children?, extra_info?}`，估算规模在
//!   `extra_info["Estimated Cardinality"]`。
//! - analyze-json：同树 + 每节点 `cardinality`/`timing`（实测；会执行查询）。
//! - profiling-json：`enable_profiling='json'` 输出，顶层对象携带 `root`
//!   节点（或对象本身即根节点），节点键 `{operator, children?, cardinality?, timing?}`。
//!
//! 措辞边界：扫描操作符只证明读取路径；只有载荷明确给出完整输入范围才称全量扫描。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// EXPLAIN/ANALYZE JSON 的节点子数组（`children`）。
fn children_of(value: &serde_json::Value) -> Vec<serde_json::Value> {
    value
        .get("children")
        .and_then(|v| v.as_array())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

/// 识别的扫描/读取类操作符（分析仓库措辞：读取路径，不证明全量）。
const SCAN_OPERATORS: &[&str] = &[
    "SEQ_SCAN",
    "PARQUET_SCAN",
    "CSV_SCAN",
    "JSON_SCAN",
    "ICEBERG_SCAN",
    "DELTA_SCAN",
    "TABLE_SCAN",
    "ART_INDEX_SCAN",
];

fn visit_explain_node(value: &serde_json::Value, node_id: &str, analyze: bool) -> PlanNode {
    let name = value
        .get("name")
        .or_else(|| value.get("operator"))
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let unknown = name.is_empty();
    let access = if SCAN_OPERATORS.iter().any(|k| name.starts_with(k)) {
        Some(model::AccessFact::ReadPath {
            path: name.to_string(),
        })
    } else if name.starts_with("IDX_SCAN") {
        Some(model::AccessFact::IndexPath {
            path: name.to_string(),
        })
    } else {
        None
    };
    let estimated_rows = value
        .get("extra_info")
        .and_then(|e| e.get("Estimated Cardinality"))
        .and_then(model::dec_from_json);
    let (actual_rows, actual_time_ms) = if analyze {
        (
            value.get("cardinality").and_then(model::dec_from_json),
            value.get("timing").and_then(model::dec_from_json),
        )
    } else {
        (None, None)
    };
    PlanNode {
        node_id: node_id.to_string(),
        operator: name.to_string(),
        access,
        estimated_rows,
        actual_rows,
        actual_time_ms,
        unknown,
        ..Default::default()
    }
}

/// explain/analyze 共用树解析；`require_marker` 保证只吃登记形态。
fn parse_explain_tree(
    payload: &str,
    budget: &mut Budget,
    analyze: bool,
) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(items) = value.as_array() else {
        return Err(malformed("top level must be an array of plan nodes"));
    };
    let root = items.first().ok_or_else(|| malformed("empty plan array"))?;
    if root.get("name").and_then(|v| v.as_str()).is_none() {
        return Err(malformed("plan nodes must carry \"name\""));
    }
    let visit: fn(&serde_json::Value, &str) -> PlanNode = if analyze {
        visit_analyze_node
    } else {
        visit_explain_node_est
    };
    let mut path = Vec::new();
    super::walk_json_tree(root, 0, &mut path, budget, children_of, visit)
}

fn visit_explain_node_est(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_explain_node(value, node_id, false)
}

fn visit_analyze_node(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_explain_node(value, node_id, true)
}

pub(super) fn parse_explain(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    parse_explain_tree(payload, budget, false)
}

pub(super) fn parse_analyze(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    let nodes = parse_explain_tree(payload, budget, true)?;
    // analyze 轮廓必须带实测字段；估算形态误投进来按「不同格式不混解析」拒绝。
    if nodes
        .iter()
        .all(|n| n.actual_rows.is_none() && n.actual_time_ms.is_none())
    {
        return Err(malformed(
            "no measured cardinality/timing fields; submit estimates under duckdb-explain-json",
        ));
    }
    Ok(nodes)
}

/// profiling JSON：顶层对象，节点树在 `root`（或对象本身即根节点，带 `operator`）。
fn visit_profiling_node(value: &serde_json::Value, node_id: &str) -> PlanNode {
    let name = value
        .get("operator")
        .and_then(|x| x.as_str())
        .unwrap_or_default();
    let access = if SCAN_OPERATORS.iter().any(|k| name.starts_with(k)) {
        Some(model::AccessFact::ReadPath {
            path: name.to_string(),
        })
    } else if name.starts_with("IDX_SCAN") {
        Some(model::AccessFact::IndexPath {
            path: name.to_string(),
        })
    } else {
        None
    };
    PlanNode {
        node_id: node_id.to_string(),
        operator: name.to_string(),
        access,
        actual_rows: value.get("cardinality").and_then(model::dec_from_json),
        actual_time_ms: value.get("timing").and_then(model::dec_from_json),
        unknown: name.is_empty(),
        ..Default::default()
    }
}

pub(super) fn parse_profiling(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(obj) = value.as_object() else {
        return Err(malformed("profiling JSON must be an object"));
    };
    let root = obj.get("root").unwrap_or(&value);
    if root.get("operator").and_then(|v| v.as_str()).is_none() {
        return Err(malformed("profiling tree must carry \"operator\" names"));
    }
    let mut path = Vec::new();
    let nodes = super::walk_json_tree(
        root,
        0,
        &mut path,
        budget,
        children_of,
        visit_profiling_node,
    )?;
    if nodes.iter().all(|n| n.operator.is_empty()) {
        return Err(malformed("profiling tree carries no operators"));
    }
    Ok(nodes)
}

pub(super) static PROFILE_EXPLAIN: FormatProfile = FormatProfile {
    id: "duckdb-explain-json",
    dialect: "duckdb",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("0.10.0"),
    version_required: true,
    parse: parse_explain,
};

pub(super) static PROFILE_ANALYZE: FormatProfile = FormatProfile {
    id: "duckdb-analyze-json",
    dialect: "duckdb",
    kind_evidence: Some(PlanSourceKind::Actual),
    capability: rules::RuleCapability {
        paired_estimated_actual: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("0.10.0"),
    version_required: true,
    parse: parse_analyze,
};

pub(super) static PROFILE_PROFILING: FormatProfile = FormatProfile {
    id: "duckdb-profiling-json",
    dialect: "duckdb",
    kind_evidence: Some(PlanSourceKind::Actual),
    capability: rules::RuleCapability::none(),
    version_floor: Some("0.10.0"),
    version_required: true,
    parse: parse_profiling,
};

#[cfg(test)]
mod plan_duckdb_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "duckdb".into(),
            format_id: format_id.into(),
            product_version: Some("1.1.0".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_duckdb_three_formats_stay_separate() {
        let explain_payload = r#"[{"name":"PROJECTION","children":[{"name":"SEQ_SCAN","extra_info":{"Estimated Cardinality":"1000"}}]}]"#;
        // 估算轮廓：只出估算规模。
        let report = run("duckdb-explain-json", explain_payload);
        assert_eq!(report.source_kind, PlanSourceKind::Estimated);
        assert!(report.source_verified);
        let node = report
            .nodes
            .iter()
            .find(|n| n.operator == "SEQ_SCAN")
            .expect("scan");
        assert_eq!(node.estimated_rows.as_deref(), Some("1000"));
        assert!(node.actual_rows.is_none());
        // 读取路径措辞：PLAN.001 命中但不称全量扫描。
        assert!(report.findings.iter().any(|f| {
            f.rule == "PLAN.001" && f.message.contains("does not establish a full-input read")
        }));
        // ANALYZE 轮廓拒收估算形态（无实测字段）。
        let rejected = run("duckdb-analyze-json", explain_payload);
        assert_eq!(
            rejected.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        // analyze：cardinality/timing 是实测字段，来源由格式证明。
        let analyze_payload =
            r#"[{"name":"SEQ_SCAN","cardinality":"1000","timing":"0.002","children":[]}]"#;
        let report = run("duckdb-analyze-json", analyze_payload);
        assert_eq!(report.source_kind, PlanSourceKind::Actual);
        assert!(report.source_verified);
        assert_eq!(report.nodes[0].actual_rows.as_deref(), Some("1000"));
        assert_eq!(report.nodes[0].actual_time_ms.as_deref(), Some("0.002"));
        // profiling 轮廓收自己的对象形态；explain 数组误投被拒。
        let rejected = run("duckdb-profiling-json", analyze_payload);
        assert_eq!(
            rejected.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        let profiling_payload = r#"{"root":{"operator":"HASH_GROUP_BY","cardinality":"10","timing":"0.01","children":[{"operator":"SEQ_SCAN","cardinality":"1000","timing":"0.02","children":[]}]}}"#;
        let report = run("duckdb-profiling-json", profiling_payload);
        assert_eq!(report.source_kind, PlanSourceKind::Actual);
        assert_eq!(report.nodes.len(), 2);
        assert_eq!(report.nodes[1].actual_rows.as_deref(), Some("1000"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
    }

    #[test]
    fn plan_duckdb_analyze_plan003_capability_declared() {
        // 杀: duckdb.rs:206:9 delete field paired_estimated_actual from struct rules::RuleCapability expression
        // duckdb-analyze-json 的 PLAN.003 能力声明删除后：配置了阈值也进 skipped_rules
        // （format_not_applicable）且永不产 PLAN.003。现 duckdb 测试从不配置
        // plan003_ratio_min，杀不动。
        let payload = r#"[{"name":"SEQ_SCAN","extra_info":{"Estimated Cardinality":"10"},"cardinality":"1000","timing":"0.002","children":[]}]"#;
        let report = run_analyze_with_threshold(payload, 10);
        assert!(
            report.findings.iter().any(|f| f.rule == "PLAN.003"),
            "100/10=100 ≥ 阈值 10，必须命中: {report:?}"
        );
        assert!(
            !report.skipped_rules.iter().any(|s| s.rule == "PLAN.003"),
            "能力已声明，PLAN.003 不得进 skipped: {report:?}"
        );
        // 变异（206: delete paired_estimated_actual）：只有 skipped 条目、无 PLAN.003
    }

    // —— S12 追加的 helper ——

    fn run_analyze_with_threshold(payload: &str, ratio_min: u64) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "duckdb".into(),
            format_id: "duckdb-analyze-json".into(),
            product_version: Some("1.1.0".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(
            &input,
            &PlanOptions {
                plan003_ratio_min: Some(ratio_min),
                ..PlanOptions::default()
            },
        )
    }
}
