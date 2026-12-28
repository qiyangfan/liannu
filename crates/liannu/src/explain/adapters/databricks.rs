//! Databricks 计划适配器（018 research）：独立于 Spark 的版本化计划文本适配器
//! （Databricks Runtime / SQL Warehouse）。不得仅因 Spark 语法相似就共用
//! 未经验证的解析器——本轮廓单独登记、单独冻结夹具。
//!
//! 证据边界：物理 scan、partition pruning 与已知分区总数齐备时报告扫描范围；
//! 单独 scan 节点不推全量（读取路径措辞）。
//!
//! 与 spark.rs 的复制关系（有明文背书的防御性复制——循环骨架逐行同构，操作符
//! 表与冻结夹具各自独立验证）。骨架之外的三处行为差异均为本轮廓的有意口径，
//! 不是复制漂移：①段头用 `contains("Physical Plan")`（Photon 段头也含该词，
//! 功能需要）；②操作符识别取首个空白词（表内条目如 `Scan parquet` 带空格）；
//! ③物理段要求命中已识别算子（`in_physical && known` + all-unknown 拒绝），
//! Spark 版无此前置。第三个同族文本轮廓出现时再评估骨架共享。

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
            plan003_ratio_min: None,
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
            plan003_ratio_min: None,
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

    #[test]
    fn plan_databricks_bracket_note_lines_are_skipped() {
        // 杀: databricks.rs:78:31 replace || with && in parse
        // `[`-开头的注记行靠 `is_empty() || starts_with('[')` 跳过；换 && 后注记行
        // 被当成 unknown 节点收进 → 多一个节点且完整度降级。守卫本身就是为方括号
        // 注释/注记行设的。
        let text = "== Physical Plan ==\nPhotonScan parquet [id]\n[Plan note]\n";
        let report = run(text, "16.4");
        assert_eq!(report.nodes.len(), 1, "{report:?}");
        assert_eq!(report.completeness, crate::explain::Completeness::Complete);
        // 变异（78: &&）：nodes.len()==2 且 Partial
    }

    #[test]
    fn plan_databricks_depth_budget_divides_indent_by_four() {
        // 杀: databricks.rs:92:28 replace / with % in parse
        // `/`→`%` 后 enter(depth % 4) 恒 ≤3，默认限额 256 下永不禁用；紧限额下
        // 8 空格缩进（正确 8/4=2 > 1）必须 PlanDepthExceeded，取模 0 则通过。
        let report = run_with_limits(
            "== Physical Plan ==\nPhotonScan parquet [id]\n        Exchange rangepartitioning(id), ENSURE_REQUIREMENTS\n",
            "16.4",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanDepthExceeded),
            "{report:?}"
        );
        // 变异（92: %）：8%4=0 → 正常解析无错误
    }

    #[test]
    fn plan_databricks_all_unknown_operators_is_error_and_mixed_is_partial() {
        // 杀: databricks.rs:104:13 delete field unknown from struct PlanNode expression in parse
        // unknown≡false → `nodes.iter().all(|n| n.unknown)` 恒 false →「no recognized
        // operators」死掉，全不认识的载荷冒充 PASS。全未知必须 ERROR；混合已知+未知
        // 必须 Partial（同一字段的两面各补一半）。
        let report = run("== Physical Plan ==\nMysteryOp 42\n", "16.4");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed),
            "{report:?}"
        );
        let report = run(
            "== Physical Plan ==\nPhotonScan parquet [id]\nMysteryOp 42\n",
            "16.4",
        );
        assert_eq!(report.completeness, crate::explain::Completeness::Partial);
        assert_eq!(report.nodes[1].unknown, Some(true));
        // 变异（104）：全未知 → PASS/Complete；混合 → Complete
    }

    #[test]
    fn plan_databricks_logical_only_plan_is_error() {
        // 杀: databricks.rs:108:24 replace && with || in parse
        // `in_physical && known`→`||`：逻辑段里的已知算子也置 has_any_physical →
        // 「no physical plan section」死掉。只喂逻辑段必须 ERROR，不冒充 PASS。
        let report = run("== Parsed Logical Plan ==\nProject [id]\n", "16.4");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed),
            "{report:?}"
        );
        // 变异（108: ||）：PASS（Project 收进且计为物理段证据）
    }

    #[test]
    fn plan_databricks_scan_chain_arms_each_produce_read_path() {
        // 杀: databricks.rs:113:17 replace || with && in parse
        // 扫描链 `FileScan || BatchScan || PhotonScan || InMemoryTableScan ||
        // PhotonNativeScan`：首个 || 被换后 `FileScan && BatchScan` 对不可能为真，
        // FileScan/BatchScan 两臂丢 ReadPath（PhotonScan 臂保留——现测试只测它，
        // 故存活合理）。逐臂喂最小样本、各自断言 read_path。
        let text = "== Physical Plan ==\nFileScan parquet [id]\nBatchScan parquet [x]\nInMemoryTableScan storage\nPhotonNativeScan iceberg\n";
        let report = run(text, "16.4");
        for op in [
            "FileScan",
            "BatchScan",
            "InMemoryTableScan",
            "PhotonNativeScan",
        ] {
            let node = report
                .nodes
                .iter()
                .find(|n| n.operator == op)
                .unwrap_or_else(|| panic!("missing {op}: {report:?}"));
            assert_eq!(node.access, Some("read_path"), "{op}: {report:?}");
        }
        // 变异（113: &&）：FileScan/BatchScan 的 access 变 None
    }

    // —— S03 追加的 helper（与既有 run 并列）——

    fn run_with_limits(
        payload: &str,
        version: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "databricks".into(),
            format_id: "databricks-explain-text".into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions { limits })
    }
}
