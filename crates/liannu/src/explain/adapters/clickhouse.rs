//! ClickHouse 计划适配器（018 research）：`EXPLAIN PLAN json=1` 的 JSON 计划树
//! （节点带 `Node Type`、`Node Id`、`Plans`）。
//!
//! 三个轮廓：
//! - `clickhouse-plan-json`：估算计划；携带 `Indexes`（indexes=1 输出）也不触发
//!   扫描范围发现——只有显式选用 `-indexes` 轮廓（即声明了官方要求的采集设置
//!   `use_query_condition_cache=0` 与 `use_skip_indexes_on_data_read=0`）才可据
//!   明确总量/剩余量报告计划范围。
//! - `clickhouse-plan-json-indexes`：索引分析轮廓（版本 ≥25.9；格式 ID 即采集
//!   设置声明——018 design D2）。
//! - `clickhouse-analyze-json`：`EXPLAIN ANALYZE`（版本 ≥26.7；实测来源由轮廓证明）。
//!
//! 实测字段为仓库冻结契约（官方尚未发布 ANALYZE JSON 字段清单；冻结夹具即轮廓）：
//! 节点可选携带 `Read Rows`/`Read Bytes`/`Elapsed Time` 数值键。措辞边界：
//! `ReadFrom*` 证明读取路径，不单独证明全量扫描。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 识别的步骤类型；未登记的保留原标签并标 unknown（完整度 partial）。
const KNOWN_NODE_TYPES: &[&str] = &[
    "ReadFromStorage",
    "ReadFromMergeTree",
    "ReadFromRemote",
    "ReadFromPreparedSource",
    "ReadFromTableFunction",
    "Expression",
    "Filter",
    "Aggregating",
    "MergingAggregated",
    "Sorting",
    "SortingByProperty",
    "Join",
    "Union",
    "IntersectOrExcept",
    "Limit",
    "Offset",
    "Distinct",
    "CreatingSets",
    "Window",
    "ArrayJoin",
    "TotalsHaving",
    "Filling",
    "Exchange",
];

fn children_of(value: &serde_json::Value) -> Vec<serde_json::Value> {
    value
        .get("Plans")
        .and_then(|v| v.as_array())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

/// 索引分析轮廓：`Indexes` 条目的 `Granules`/`Parts` 形如 "剩余/应用前"，
/// 取首条应用前的总量与末条应用后的剩余量构造编译期上界证据。
fn derive_bound(
    value: &serde_json::Value,
    assigned_out: &mut Option<model::Dec>,
    total_out: &mut Option<model::Dec>,
) -> Option<model::AccessFact> {
    let entries = value.get("Indexes")?.as_array()?;
    let mut total: Option<String> = None;
    let mut remaining: Option<String> = None;
    for entry in entries {
        let quantity_of = |key: &str| -> Option<(String, String)> {
            let raw = entry.get(key).and_then(model::dec_from_json)?;
            match raw.split_once('/') {
                // "4/5" 形态：斜杠后是应用前（总量），斜杠前是应用后（剩余）。
                Some((after, before)) => {
                    Some((after.trim().to_string(), before.trim().to_string()))
                }
                None => Some((raw.clone(), raw)),
            }
        };
        if total.is_none() {
            total = quantity_of("Granules")
                .or_else(|| quantity_of("Parts"))
                .map(|(_, before)| before);
        }
        let after = quantity_of("Granules")
            .or_else(|| quantity_of("Parts"))
            .map(|(after, _)| after);
        if after.is_some() {
            remaining = after;
        }
    }
    match (remaining, total) {
        (Some(assigned), Some(total)) => {
            *assigned_out = Some(assigned.clone());
            *total_out = Some(total.clone());
            Some(model::AccessFact::PartitionBound { assigned, total })
        }
        _ => None,
    }
}

fn visit_node(
    value: &serde_json::Value,
    node_id: &str,
    indexes_profile: bool,
    analyze: bool,
) -> PlanNode {
    let node_type = value
        .get("Node Type")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let source_node_id = value
        .get("Node Id")
        .and_then(|v| v.as_str())
        .unwrap_or(node_id);
    let unknown = !KNOWN_NODE_TYPES.contains(&node_type);
    // 读取路径：ReadFrom* 系列节点证明访问路径但不证明全量扫描。
    let read_path = if node_type.starts_with("ReadFrom") {
        Some(model::AccessFact::ReadPath {
            path: node_type.to_string(),
        })
    } else {
        None
    };
    // 索引分析轮廓：`Indexes` 条目的 `Granules`/`Parts` 形如 "剩余/应用前"，
    // 取首条应用前的总量与末条应用后的剩余量构造编译期上界证据。
    // 上界优先于普通读取路径（更具体的证据）。
    let mut partitions_assigned: Option<model::Dec> = None;
    let mut partitions_total: Option<model::Dec> = None;
    let access = if indexes_profile {
        derive_bound(value, &mut partitions_assigned, &mut partitions_total).or(read_path)
    } else {
        read_path
    };
    PlanNode {
        node_id: source_node_id.to_string(),
        operator: node_type.to_string(),
        access,
        partitions_assigned,
        partitions_total,
        actual_rows: if analyze {
            value.get("Read Rows").and_then(model::dec_from_json)
        } else {
            None
        },
        actual_time_ms: if analyze {
            value.get("Elapsed Time").and_then(model::dec_from_json)
        } else {
            None
        },
        unknown,
        ..Default::default()
    }
}

fn parse_tree(
    payload: &str,
    budget: &mut Budget,
    visit: fn(&serde_json::Value, &str) -> PlanNode,
) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(root) = value.get("Plan").filter(|p| p.is_object()) else {
        return Err(malformed("missing \"Plan\" object"));
    };
    let mut path = Vec::new();
    let nodes = super::walk_json_tree(root, 0, &mut path, budget, children_of, visit)?;
    if nodes.iter().all(|n| n.operator.is_empty()) {
        return Err(malformed("plan nodes carry no \"Node Type\""));
    }
    Ok(nodes)
}

fn visit_plan(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_node(value, node_id, false, false)
}

fn visit_plan_indexes(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_node(value, node_id, true, false)
}

fn visit_analyze_node(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_node(value, node_id, false, true)
}

pub(super) fn parse_plan(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    parse_tree(payload, budget, visit_plan)
}

pub(super) fn parse_plan_indexes(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    parse_tree(payload, budget, visit_plan_indexes)
}

pub(super) fn parse_analyze(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    parse_tree(payload, budget, visit_analyze_node)
}

pub(super) static PROFILE_PLAN: FormatProfile = FormatProfile {
    id: "clickhouse-plan-json",
    dialect: "clickhouse",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("22.0"),
    version_required: true,
    parse: parse_plan,
};

pub(super) static PROFILE_PLAN_INDEXES: FormatProfile = FormatProfile {
    id: "clickhouse-plan-json-indexes",
    dialect: "clickhouse",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("25.9"),
    version_required: true,
    parse: parse_plan_indexes,
};

pub(super) static PROFILE_ANALYZE: FormatProfile = FormatProfile {
    id: "clickhouse-analyze-json",
    dialect: "clickhouse",
    kind_evidence: Some(PlanSourceKind::Actual),
    // 适配器只抽取实测字段（Read Rows / Elapsed Time），不产估算行数：
    // PLAN.003 的配对证据不成立，阈值已配置时按 format_not_applicable 跳过，
    // 不虚报可配对能力（配对须同一节点同时给出估算与实际）。
    capability: rules::RuleCapability::none(),
    version_floor: Some("26.7"),
    version_required: true,
    parse: parse_analyze,
};

#[cfg(test)]
mod plan_clickhouse_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, version: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "clickhouse".into(),
            format_id: format_id.into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions::default())
    }

    fn param_str<'a>(f: &'a crate::explain::PlanFinding, key: &str) -> Option<&'a str> {
        match f.params.get(key) {
            Some(crate::report::ParamValue::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    #[test]
    fn plan_clickhouse_read_path_hits_without_full_scan_claim() {
        // ReadFrom* 证明读取路径；措辞不声称全量扫描（research 证据矩阵）。
        let report = run(
            "clickhouse-plan-json",
            "24.3",
            r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"ReadFromMergeTree_1","Plans":[]}}"#,
        );
        assert_eq!(report.findings.len(), 1);
        assert!(report.findings[0]
            .message
            .contains("does not establish a full-input read"));
        assert_eq!(report.nodes[0].node_id, "ReadFromMergeTree_1");
    }

    #[test]
    fn plan_clickhouse_indexes_need_declared_profile() {
        let payload = r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Indexes":[{"Type":"Partition","Granules":"11/12"},{"Type":"Skip","Name":"idx","Granules":"2/11"}],"Plans":[]}}"#;
        // 普通 plan-json：即使携带 Indexes 也不触发扫描范围发现（设置声明缺失）。
        let report = run("clickhouse-plan-json", "25.9", payload);
        assert_eq!(report.findings.len(), 1, "只有读取路径证据");
        assert_eq!(param_str(&report.findings[0], "access"), Some("read_path"));
        // 显式选用 -indexes 轮廓（即声明了采集设置）：按剩余/总量报编译期上界。
        let report = run("clickhouse-plan-json-indexes", "25.9", payload);
        assert!(report.findings.iter().any(
            |f| f.rule == "PLAN.001" && param_str(f, "access") == Some("partition_upper_bound")
        ));
        // 上界数值：总量 12、剩余 2。
        let bound = report
            .nodes
            .iter()
            .find(|n| n.access == Some("partition_upper_bound"))
            .expect("bound node");
        assert_eq!(bound.partitions_total, Some("12".to_string()));
    }

    #[test]
    fn plan_clickhouse_version_floors() {
        let payload = r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Plans":[]}}"#;
        // 索引轮廓要 25.9+。
        let report = run("clickhouse-plan-json-indexes", "25.8", payload);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
        // ANALYZE 轮廓要 26.7+。
        let report = run("clickhouse-analyze-json", "26.6", payload);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
        // ANALYZE 轮廓的实测字段（仓库冻结契约：Read Rows / Elapsed Time）。
        let report = run(
            "clickhouse-analyze-json",
            "26.7",
            r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Read Rows":500,"Elapsed Time":"27.18","Plans":[]}}"#,
        );
        assert_eq!(report.source_kind, PlanSourceKind::Actual);
        assert!(report.source_verified);
        assert_eq!(report.nodes[0].actual_rows.as_deref(), Some("500"));
        assert_eq!(report.nodes[0].actual_time_ms.as_deref(), Some("27.18"));
    }

    #[test]
    fn plan_clickhouse_analyze_skips_plan003_as_not_applicable() {
        // analyze 轮廓只产实测（Read Rows / Elapsed Time），无估算行数字段：
        // 配置了阈值也只能按 format_not_applicable 跳过，不虚报可配对能力。
        let input = PlanInput {
            dialect: "clickhouse".into(),
            format_id: "clickhouse-analyze-json".into(),
            product_version: Some("26.7".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Read Rows":500,"Plans":[]}}"#.into(),
            sql: None,
            plan003_ratio_min: None,
        };
        let mut input = input;
        input.plan003_ratio_min = Some(10);
        let report = explain(&input, &PlanOptions::default());
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PLAN.003" && s.reason == "format_not_applicable"));
    }

    #[test]
    fn plan_clickhouse_unknown_nodes_partial_and_malformed_json() {
        // 未知节点保留（partial）。
        let report = run(
            "clickhouse-plan-json",
            "24.3",
            r#"{"Plan":{"Node Type":"FancyStep","Node Id":"Fancy_1","Plans":[]}}"#,
        );
        assert_eq!(report.completeness, crate::explain::Completeness::Partial);
        assert_eq!(report.nodes[0].unknown, Some(true));
        assert_eq!(report.nodes[0].operator, "FancyStep");
        // malformed JSON → ERROR。
        let report = run("clickhouse-plan-json", "24.3", "{\"Plan\":");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }
}
