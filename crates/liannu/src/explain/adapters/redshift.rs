//! Redshift 计划适配器（018 research）：`EXPLAIN` / `EXPLAIN VERBOSE` 文本。
//!
//! 估算成本是同一计划内的相对量：以源值保真保留，不换算成时间、不与
//! 其他方言的成本比大小。`Seq Scan` 证明顺序扫描路径。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 认识的操作符词；未识别的行保留原标签标 unknown。
const KNOWN_OPERATORS: &[&str] = &[
    "Seq Scan",
    "Index Scan",
    "Bitmap Index Scan",
    "Bitmap Heap Scan",
    "Hash Join",
    "Hash Left Join",
    "Hash Right Join",
    "Hash Full Join",
    "Hash Inner Join",
    "Hash Semi Join",
    "Nested Loop",
    "Merge Join",
    "XN Hash Aggregate",
    "HashAggregate",
    "XN Hash Join",
    "Gather Merge",
    "Gather",
    "Sort",
    "Result",
    "Unique",
    "Window",
    "WindowAggregate",
    "Subquery Scan",
    "Network Quorum",
    "Compute Scalar",
];

/// 缩进树行：`前缀 操作符... (cost=a..b rows=N width=W)`。
fn visit_line(line: &str, index: usize, budget: &mut Budget) -> Result<PlanNode, PlanError> {
    let depth = line.len() - line.trim_start().len();
    let trimmed = line.trim();
    budget.enter(depth / 2)?;
    budget.take()?;
    let (operator, annotations) = match trimmed.find('(') {
        Some(pos) => (trimmed[..pos].trim(), &trimmed[pos..]),
        None => (trimmed, ""),
    };
    let known = KNOWN_OPERATORS
        .iter()
        .any(|k| operator.starts_with(k.split_whitespace().next().unwrap_or(k)));
    let access = if operator.contains("Seq Scan") {
        Some(model::AccessFact::FullScan {
            path: "Seq Scan".to_string(),
        })
    } else if operator.contains("Index Scan") || operator.contains("Bitmap") {
        Some(model::AccessFact::IndexPath {
            path: operator.to_string(),
        })
    } else {
        None
    };
    // rows=N 在 cost 组内找（`cost=0.00..1.5 rows=100 width=8`）。
    let estimated_rows = annotations.split("rows=").nth(1).and_then(|rest| {
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(rest.len());
        Some(rest[..end].to_string()).filter(|v| !v.is_empty())
    });
    let cost = annotations
        .split("cost=")
        .nth(1)
        .and_then(|rest| {
            let end = rest
                .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '.')
                .unwrap_or(rest.len());
            Some(rest[..end].to_string()).filter(|v| !v.is_empty())
        })
        .map(|v| match v.rsplit_once("..") {
            Some((_, last)) => last.to_string(),
            None => v,
        });
    Ok(PlanNode {
        node_id: format!("r{index}"),
        operator: operator.to_string(),
        access,
        estimated_rows,
        cost,
        unknown: !known || operator.is_empty(),
        ..Default::default()
    })
}

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let lines: Vec<&str> = payload.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return Err(malformed("empty plan text"));
    }
    let mut nodes = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        nodes.push(visit_line(line, i, budget)?);
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized operators"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "redshift-explain-text",
    dialect: "redshift",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: None,
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_redshift_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "redshift".into(),
            format_id: "redshift-explain-text".into(),
            product_version: Some("1.0.12345".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_redshift_seq_scan_reports_relative_cost_as_is() {
        // Seq Scan → PLAN.001；相对成本按源值保留，不换算成时间。
        let text = "Gather Merge  (cost=1000000.85..1000002.03 rows=8 width=30)\n  ->  Sort  (cost=1000000.83..1000000.85 rows=8 width=30)\n        Sort Key: (sum(candidate_count))\n        ->  XN Seq Scan on listing  (cost=1000000.00..1000000.01 rows=100 width=30)\n";
        let report = run(text);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator.contains("Seq Scan"))
            .expect("scan");
        assert_eq!(scan.access, Some("full_scan"));
        // 相对成本以源值保真（区间尾值），没有时间单位。
        assert_eq!(scan.cost.as_deref(), Some("1000000.01"));
        assert_eq!(scan.estimated_rows.as_deref(), Some("100"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        assert_eq!(report.status, crate::explain::PlanStatus::Blocked);
    }

    #[test]
    fn plan_redshift_unrecognized_text_is_error() {
        // 全部行不认识 → 结构漂移（ERROR），不猜。
        let report = run("completely unknown text");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        // 版本必填。
        let input = PlanInput {
            dialect: "redshift".into(),
            format_id: "redshift-explain-text".into(),
            product_version: None,
            source_kind: PlanSourceKind::Estimated,
            payload: "Seq Scan on t  (cost=0.0 rows=1)".into(),
            sql: None,
        };
        let report = explain(&input, &PlanOptions::default());
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
    }
}
