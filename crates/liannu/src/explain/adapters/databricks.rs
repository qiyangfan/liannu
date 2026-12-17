//! Databricks 计划适配器（018 research）：独立于 Spark 的版本化计划文本适配器
//! （Databricks Runtime / SQL Warehouse）。不得仅因 Spark 语法相似就共用
//! 未经验证的解析器——本轮廓单独登记、单独冻结夹具。
//!
//! 证据边界：物理 scan、partition pruning 与已知分区总数齐备时报告扫描范围；
//! 单独 scan 节点不推全量（读取路径措辞）。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// Databricks 物理/Photon 段头与 Spark 段头并存（DBR 的 EXPLAIN 输出同构）。
fn section_of(line: &str) -> Option<&'static str> {
    const SECTIONS: &[&str] = &[
        "== Parsed Logical Plan ==",
        "== Analyzed Logical Plan ==",
        "== Optimized Logical Plan ==",
        "== Physical Plan ==",
        "== Photon Physical Plan ==",
    ];
    SECTIONS.iter().find(|name| line.contains(*name)).copied()
}

/// Databricks 物理/Photon 算子（含 Photon 特有节点）；未识别保留原标签。
const PHYSICAL_OPERATORS: &[&str] = &[
    "FileScan",
    "BatchScan",
    "PhotonScan",
    "InMemoryTableScan",
    "V2ScanRelation",
    "Scan parquet",
    "Scan delta",
    "Scan json",
    "Scan orc",
    "Scan csv",
    "Project",
    "Filter",
    "HashAggregate",
    "SortAggregate",
    "ObjectHashAggregate",
    "Exchange",
    "BroadcastExchange",
    "ShuffleQueryStage",
    "BroadcastQueryStage",
    "SortMergeJoin",
    "BroadcastHashJoin",
    "ShuffledHashJoin",
    "Sort",
    "Union",
    "Window",
    "TakeOrderedAndProject",
    "Generate",
    "Expand",
    "InputAdapter",
    "WholeStageCodegen",
    "PhotonProject",
    "PhotonHashAggregate",
    "PhotonBroadcastHashJoin",
    "PhotonShuffledHashJoin",
    "PhotonSort",
    "PhotonNativeScan",
    "AdaptiveSparkPlan",
    "AQEShuffleRead",
    "Coalesce",
];

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let mut nodes = Vec::new();
    let mut in_physical = false;
    let mut has_any_physical = false;
    let mut id_seq = 0usize;
    for line in payload.lines() {
        if let Some(section) = section_of(line) {
            in_physical = section.contains("Physical Plan");
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('[') {
            continue;
        }
        let depth = line.len() - line.trim_start().len();
        let mut operator_text = trimmed.trim_start_matches("+- ").trim_start_matches(":- ");
        if operator_text.starts_with('(') {
            if let Some(pos) = operator_text.find(')') {
                operator_text = operator_text[pos + 1..].trim_start();
            }
        }
        let operator_text = operator_text.trim_start_matches('*').trim();
        if operator_text.is_empty() {
            continue;
        }
        budget.enter(depth / 4)?;
        budget.take()?;
        let known = PHYSICAL_OPERATORS
            .iter()
            .any(|k| operator_text.starts_with(k.split_whitespace().next().unwrap_or(k)));
        let mut node = PlanNode {
            node_id: format!("d{id_seq}"),
            operator: operator_text
                .split_whitespace()
                .next()
                .unwrap_or(operator_text)
                .to_string(),
            unknown: !known,
            ..Default::default()
        };
        id_seq += 1;
        if in_physical && known {
            has_any_physical = true;
            // 物理/Photon scan 节点：读取路径（partition pruning 与已知分区总数
            // 齐备才报扫描范围；文本轮廓没有总分区基数时只保留读取路径事实）。
            if node.operator.starts_with("FileScan")
                || node.operator.starts_with("BatchScan")
                || node.operator.starts_with("PhotonScan")
                || node.operator.starts_with("InMemoryTableScan")
                || node.operator.starts_with("PhotonNativeScan")
            {
                node.access = Some(model::AccessFact::ReadPath {
                    path: node.operator.clone(),
                });
            }
        }
        nodes.push(node);
    }
    if !has_any_physical {
        return Err(malformed("no physical plan section"));
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized operators"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "databricks-explain-text",
    dialect: "databricks",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("13.0"),
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_databricks_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str, version: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "databricks".into(),
            format_id: "databricks-explain-text".into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_databricks_own_profile_reports_photon_scan() {
        // Photon 物理段里的 PhotonScan：读取路径事实（单独 scan 节点不推全量）。
        let text = "== Physical Plan ==\nAdaptiveSparkPlan isFinalPhase=false\n+- Sort [id ASC NULLS FIRST], true, 0\n   +- Exchange rangepartitioning(id ASC NULLS FIRST, 200), ENSURE_REQUIREMENTS\n      +- PhotonScan parquet [id] Batched: true\n";
        let report = run(text, "16.4");
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "PhotonScan")
            .expect("scan");
        assert_eq!(scan.access, Some("read_path"));
        assert!(
            report
                .findings
                .iter()
                .all(|f| f.message.contains("does not establish a full-input read")),
            "单独 scan 不推全量"
        );
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
    }

    #[test]
    fn plan_databricks_independent_format_id_and_version() {
        // 同一段文本必须走本轮廓：Spark 的 format_id 与本方言互不认领。
        let text = "== Physical Plan ==\nPhotonScan parquet [id]\n";
        let input = PlanInput {
            dialect: "spark".into(),
            format_id: "databricks-explain-text".into(),
            product_version: Some("16.4".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: text.to_string(),
            sql: None,
        };
        let report = explain(&input, &PlanOptions::default());
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanFormatUnknown)
        );
        // 版本低于 DBR 下限 → 不猜。
        let report = run(text, "12.2");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
    }
}
