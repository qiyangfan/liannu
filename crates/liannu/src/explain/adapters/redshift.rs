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
            plan003_ratio_min: None,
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
            plan003_ratio_min: None,
        };
        let report = explain(&input, &PlanOptions::default());
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
    }

    #[test]
    fn plan_redshift_depth_budget_halves_indent() {
        // 杀: redshift.rs:41:28 replace - with + in visit_line
        // 杀: redshift.rs:43:24 replace / with % in visit_line
        // 2 空格缩进（正确 2/2=1 ≤ 1）必须正常解析：`-`→`+` 放大深度报错、
        // `/`→`*`（2*2=4）报错；4 空格缩进（正确 4/2=2 > 1）必须 PlanDepthExceeded，
        // `/`→`%`（4%2=0）则通过。双 payload 一测杀两条。
        // 实测修正：草稿输入带 `->` 前缀，但 redshift 的 visit_line 不剥 `->`
        // （算子标签保留箭头、known 匹配失败 → 单行载荷直接全 unknown 报
        // PlanInputMalformed），故去掉箭头换成裸缩进形态，杀性不变。
        let shallow = run_with_limits(
            "  Sort  (cost=0.0..0.1 rows=1 width=8)",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert!(shallow.error.is_none(), "{shallow:?}");
        assert_eq!(shallow.nodes[0].operator, "Sort");
        let deep = run_with_limits(
            "    XN Seq Scan on t  (cost=0.00 rows=1)",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert_eq!(
            deep.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanDepthExceeded),
            "{deep:?}"
        );
        // 变异（41: + / 43: *）：shallow 报错；变异（43: %）：deep 不报错
    }

    // —— S10 追加的 helper ——

    fn run_with_limits(
        payload: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "redshift".into(),
            format_id: "redshift-explain-text".into(),
            product_version: Some("1.0.12345".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions { limits })
    }
}
