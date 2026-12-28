//! Teradata 计划适配器（018 research）：静态 `EXPLAIN` 英文文本与官方 XML 文本
//! 输出分别登记（`teradata-explain-text` / `teradata-explain-xml`）。
//!
//! 证据边界：计划明确标示「all-rows scan」或「full table scan」时报告该路径；
//! 「all-AMPs」数量不能单独证明全表读取。静态 EXPLAIN 不运行 SQL；动态来源
//! 在入口层拒绝（`PLAN_SOURCE_UNSUPPORTED`），不冒充静态估算。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 步骤行形如 `1) First, we do an all-AMPs RETRIEVE step from ...`。
/// 认识的动词形态之外保留原文本标 unknown。
const STEP_VERBS: &[&str] = &[
    "RETRIEVE",
    "SEND",
    "JOIN",
    "MERGE",
    "SUMMARY",
    "SORT",
    "AGGREGATE",
    "DISTRIBUTED",
    "LOAD",
    "UPDATE",
    "INSERT",
    "DELETE",
    "EXECUTE",
    "HASH",
    "REDISTRIBUTE",
    "LOCAL",
    "DUP",
    "MDIF",
    "SUM",
];

fn visit_step(line: &str, index: usize, budget: &mut Budget) -> Result<PlanNode, PlanError> {
    let trimmed = line.trim();
    budget.enter(0)?;
    budget.take()?;
    // 步骤编号 `N)` 前缀保留进节点 ID；操作符标签保留原动词段。
    let (id_part, rest) = match trimmed.split_once(')') {
        Some((n, rest)) if n.trim().parse::<usize>().is_ok() => (n.trim().to_string(), rest),
        _ => (index.to_string(), trimmed),
    };
    let verb = rest
        .split_whitespace()
        .find(|w| STEP_VERBS.iter().any(|v| v.eq_ignore_ascii_case(w)))
        .unwrap_or("")
        .to_ascii_uppercase();
    let unknown = verb.is_empty();
    // 全表/全 AMP 扫描：官方文本以 "all-rows scan" / "full table scan" 标示；
    // 仅 "all-AMPs"（AMP 数）不构成全表读取证据。
    let access = if rest.contains("all-rows scan") || rest.contains("full table scan") {
        Some(model::AccessFact::FullScan {
            path: "all-rows scan".to_string(),
        })
    } else if rest.contains("by way of an index") || rest.contains("by way of a primary index") {
        Some(model::AccessFact::IndexPath {
            path: "index access".to_string(),
        })
    } else if rest.contains("all-AMPs") {
        // 读取路径（AMP 数不证明全表）：保留访问事实但措辞受限。
        Some(model::AccessFact::ReadPath {
            path: "all-AMPs access".to_string(),
        })
    } else {
        None
    };
    Ok(PlanNode {
        node_id: id_part,
        operator: if verb.is_empty() {
            trimmed.to_string()
        } else {
            verb
        },
        access,
        unknown,
        ..Default::default()
    })
}

pub(super) fn parse_text(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    // 步骤行以 `N)` 开头；续行并进上一个步骤（官方文本折行常见）。
    let mut steps: Vec<String> = Vec::new();
    for line in payload.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "Explanation" || trimmed.starts_with("---") {
            continue;
        }
        let starts_step = trimmed
            .split_once(')')
            .map(|(n, _)| n.trim().parse::<usize>().is_ok())
            .unwrap_or(false)
            || trimmed.starts_with("->");
        if starts_step {
            steps.push(trimmed.to_string());
        } else if let Some(last) = steps.last_mut() {
            last.push(' ');
            last.push_str(trimmed);
        }
    }
    if steps.is_empty() {
        return Err(malformed("empty explain text"));
    }
    let mut nodes = Vec::with_capacity(steps.len());
    for (i, step) in steps.iter().enumerate() {
        nodes.push(visit_step(step, i, budget)?);
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized EXPLAIN steps"));
    }
    Ok(nodes)
}

/// XML 轮廓（官方 IN XML 捕获形态）：`<Operation>` 步骤元素，属性携带估算；
/// 步骤文本行复用文本事实解析（任何元素里的 `N)` 行都算步骤）。
pub(super) fn parse_xml(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let doc = super::parse_xml(payload, budget)?;
    let root = doc.root_element();
    if root.tag_name().name() != "Plan" {
        return Err(malformed("root element must be Plan"));
    }
    let mut nodes = Vec::new();
    for (index, op) in root
        .descendants()
        .filter(|d| d.tag_name().name() == "Operation")
        .enumerate()
    {
        budget.enter(0)?;
        budget.take()?;
        let estimated = op
            .attribute("EstimatedRowCount")
            .map(String::from)
            .or_else(|| op.attribute("Cardinality").map(String::from));
        let text_lines: Vec<&str> = op
            .descendants()
            .flat_map(|d| d.text().unwrap_or_default().lines())
            .filter(|l| !l.trim().is_empty())
            .collect();
        if text_lines.is_empty() {
            return Err(malformed("Operation element carries no step text"));
        }
        let mut node = visit_step(text_lines[0], index, budget)?;
        node.estimated_rows = estimated;
        nodes.push(node);
    }
    if nodes.is_empty() {
        return Err(malformed("no Operation elements"));
    }
    Ok(nodes)
}

pub(super) static PROFILE_TEXT: FormatProfile = FormatProfile {
    id: "teradata-explain-text",
    dialect: "teradata",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("16.20"),
    version_required: true,
    parse: parse_text,
};

pub(super) static PROFILE_XML: FormatProfile = FormatProfile {
    id: "teradata-explain-xml",
    dialect: "teradata",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("16.20"),
    version_required: true,
    parse: parse_xml,
};

#[cfg(test)]
mod plan_teradata_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "teradata".into(),
            format_id: format_id.into(),
            product_version: Some("17.20".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_teradata_all_rows_scan_hits_but_amp_count_alone_does_not() {
        // "all-rows scan" → 全表路径命中；仅 "all-AMPs"（AMP 数）只保留读取路径措辞
        // （research：AMP 数量不能单独证明全表读取）。
        let text = "Explanation\n---------------------------------------------------------------------------\n   1) First, we do an all-AMPs RETRIEVE step from gdw.orders by way of an\n   all-rows scan with no residual conditions into Spool 1.\n   2) Next, we do a SUM step to aggregate Spool 1.\n   -> The contents of Spool 1 are sent back to the user.\n";
        let report = run("teradata-explain-text", text);
        let retrieve = report
            .nodes
            .iter()
            .find(|n| n.operator == "RETRIEVE")
            .expect("step 1");
        assert_eq!(retrieve.access, Some("full_scan"), "all-rows scan 证据");
        let agg = report
            .nodes
            .iter()
            .find(|n| n.operator == "SUM")
            .expect("step 2");
        assert_eq!(agg.access, None);
        assert_eq!(report.findings.len(), 1, "只有 all-rows scan 触发");
        assert_eq!(report.findings[0].rule, "PLAN.001");
    }

    #[test]
    fn plan_teradata_dynamic_source_is_not_a_static_profile() {
        // source_kind=dynamic 不套用静态轮廓（在入口层拒绝）。
        let input = PlanInput {
            dialect: "teradata".into(),
            format_id: "teradata-explain-text".into(),
            product_version: Some("17.20".into()),
            source_kind: PlanSourceKind::Dynamic,
            payload: "   1) First, we do an all-AMPs RETRIEVE step.".to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        let report = explain(&input, &PlanOptions::default());
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanSourceUnsupported)
        );
    }

    #[test]
    fn plan_teradata_xml_carries_estimated_rows() {
        // XML 轮廓：Operation 元素 + 估算行数属性；静态 XML 不标实测。
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Plan>
  <Operation Sequence="1" EstimatedRowCount="100">
    <OperationDetail>1) First, we do an all-AMPs RETRIEVE step from gdw.orders by way of an all-rows scan with no residual conditions into Spool 1.</OperationDetail>
  </Operation>
</Plan>"#;
        let report = run("teradata-explain-xml", xml);
        assert_eq!(report.nodes.len(), 1);
        assert_eq!(report.nodes[0].estimated_rows.as_deref(), Some("100"));
        assert_eq!(report.nodes[0].operator, "RETRIEVE");
        assert_eq!(report.nodes[0].access, Some("full_scan"));
        assert_eq!(report.source_kind, PlanSourceKind::Estimated);
        assert!(
            report.source_verified,
            "静态 EXPLAIN 文本/XML 轮廓证明估算性质"
        );
        // 结构漂移：非 Plan 根、无 Operation → ERROR。
        let report = run("teradata-explain-xml", "<Other/>");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_teradata_non_numeric_step_prefix_falls_back_to_sequence() {
        // 杀: teradata.rs:42:28 replace match guard n.trim().parse::<usize>().is_ok() with true in visit_step
        // 守卫放真后首个 `)` 前缀非数字也切走：node_id 变整段前缀文本、动词只在
        // `)` 之后找。XML 轮廓最直接（Operation 文本无 `N)` 前缀约束）；
        // 文本轮廓用 `->` 步（parse_text 的编号步首个 `)` 恰是编号，不受影响）。
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Plan>
  <Operation Sequence="1">
    <OperationDetail>The contents of Spool 1 (Last Use) are sent back to the user.</OperationDetail>
  </Operation>
</Plan>"#;
        let report = run("teradata-explain-xml", xml);
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(
            report.nodes[0].node_id, "0",
            "非数字前缀回退到序号: {report:?}"
        );
        // 变异（42: guard→true）：node_id == "The contents of Spool 1 (Last Use"

        let text = "Explanation\n\
                    1) First, we do an all-AMPs RETRIEVE step from gdw.orders.\n\
                    -> The contents of Spool 1 (Last Use) are sent back to the user.\n";
        let report = run("teradata-explain-text", text);
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(report.nodes[0].node_id, "1", "编号步不受影响");
        assert_eq!(report.nodes[1].node_id, "1", "-> 步回退到序号: {report:?}");
        // 变异（42: guard→true）：nodes[1].node_id 变 "-> The contents of Spool 1 (Last Use"
    }

    #[test]
    fn plan_teradata_index_access_phrases_both_classified() {
        // 杀: teradata.rs:57:51 replace || with && in visit_step
        // `"by way of an index" && "by way of a primary index"` 互斥短语 AND →
        // IndexPath 死（还连带落入 all-AMPs 的 ReadPath）。两短语各一条、逐条精确
        // 断言 index_path；INDEX 路径不是扫描风险，PLAN.001 不触发。
        let text = "Explanation\n\
                    1) First, we do an all-AMPs RETRIEVE step from gdw.orders by way of an index with no residual conditions.\n\
                    2) Next, we do a MERGE step from gdw.orders by way of a primary index with a residual condition.\n";
        let report = run("teradata-explain-text", text);
        let retrieve = report
            .nodes
            .iter()
            .find(|n| n.operator == "RETRIEVE")
            .expect("step 1");
        assert_eq!(retrieve.access, Some("index_path"), "{report:?}");
        let merge = report
            .nodes
            .iter()
            .find(|n| n.operator == "MERGE")
            .expect("step 2");
        assert_eq!(merge.access, Some("index_path"), "{report:?}");
        assert!(
            !report.findings.iter().any(|f| f.rule == "PLAN.001"),
            "索引路径不触发扫描发现: {report:?}"
        );
        // 变异（57: &&）：两步 access 均失效（step1 变 read_path 且 PLAN.001 误报）
    }
}
