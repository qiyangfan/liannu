//! Hive 计划适配器（018 research）：普通/`EXTENDED`、CBO 与 `ANALYZE` 计划文本
//! 使用独立格式 ID。`FORMATTED` 的 JSON 输出是 `AUTHORIZATION`/`LOCKS` 元数据，
//! 不是查询计划——拒绝（规格场景）。
//!
//! `TableScan` 与明确的分区裁剪信息可报告；缺少总分区基数时不声称全分区扫描。
//! ANALYZE 轮廓（Hive 2.2.0+）在节点上给出估算/实际行数（运行后证据）。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 认识的算子；未识别的行保留原标签标 unknown。
const KNOWN_OPERATORS: &[&str] = &[
    "TableScan",
    "Filter Operator",
    "Select Operator",
    "Group By Operator",
    "Reduce Output Operator",
    "Reduce Sink Operator",
    "Map Join Operator",
    "Common Join Operator",
    "Merge Join Operator",
    "Map Side Join Operator",
    "SMB Join Operator",
    "File Output Operator",
    "Limit",
    "Extract Operator",
    "Union Operator",
    "PTF Operator",
    "Hash Operator",
    "Spark Hash Join",
    "Sort Merge Join",
    "List Sink Operator",
];

fn parse_hive_tree(
    payload: &str,
    budget: &mut Budget,
    analyze: bool,
    cbo: bool,
) -> Result<Vec<PlanNode>, PlanError> {
    // 授权/锁元数据 JSON 不作为计划（规格场景：返回不支持的格式错误）。
    let trimmed_all = payload.trim();
    if trimmed_all.starts_with('{')
        && (trimmed_all.contains("\"authMethod\"")
            || trimmed_all.contains("\"authorization\"")
            || trimmed_all.contains("\"locks\""))
    {
        return Err(malformed(
            "hive AUTHORIZATION/LOCKS metadata JSON is not a query plan",
        ));
    }
    let mut nodes: Vec<PlanNode> = Vec::new();
    let mut id_seq = 0usize;
    // 单趟扫描：算子行建节点；属性行（Statistics:/actual rows:）归属最近的算子节点。
    for line in payload.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("STAGE") {
            continue;
        }
        // `Statistics: Num rows: 100 Data size: 80 ...` → 估算行数；
        // ANALYZE 轮廓给出 `估算/实际` 形式（research：Hive 2.2.0+）。
        if let Some(rest) = trimmed.strip_prefix("Statistics: Num rows:") {
            let value = rest.split("Data size:").next().unwrap_or("").trim();
            let Some(node) = nodes.last_mut() else {
                continue;
            };
            match value.split_once('/') {
                Some((est, act)) if analyze => {
                    node.estimated_rows = Some(est.trim().to_string());
                    node.actual_rows = Some(act.trim().to_string());
                }
                _ => node.estimated_rows = Some(value.to_string()),
            }
            continue;
        }
        // `actual rows: N`（ANALYZE 轮廓的运行后行数）。
        if let Some(rest) = trimmed.strip_prefix("actual rows:") {
            if let Some(node) = nodes.last_mut() {
                node.actual_rows = Some(rest.trim().to_string());
            }
            continue;
        }
        let known_operator = KNOWN_OPERATORS.iter().any(|k| trimmed.starts_with(k));
        let cost_line = trimmed.starts_with("cost:");
        if !known_operator && !cost_line {
            continue;
        }
        let depth = line.len() - line.trim_start().len();
        budget.enter(depth / 2)?;
        budget.take()?;
        let mut node = PlanNode {
            node_id: format!("h{id_seq}"),
            operator: trimmed
                .split_whitespace()
                .next()
                .unwrap_or(trimmed)
                .to_string(),
            ..Default::default()
        };
        id_seq += 1;
        if cost_line && cbo {
            // CBO 轮廓的 cost 行：相对成本按源值保留。
            node.operator = "CBO cost".to_string();
            node.cost = trimmed.split("cost:").nth(1).map(|v| v.trim().to_string());
        } else if known_operator && trimmed.starts_with("TableScan") {
            // TableScan 只证明读取路径；没有总分区基数，不声称全分区扫描。
            node.access = Some(model::AccessFact::ReadPath {
                path: "TableScan".to_string(),
            });
        }
        nodes.push(node);
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized operators"));
    }
    Ok(nodes)
}

pub(super) fn parse_text(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    parse_hive_tree(payload, budget, false, false)
}

pub(super) fn parse_cbo(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let nodes = parse_hive_tree(payload, budget, false, true)?;
    if !nodes.iter().any(|n| n.cost.is_some()) {
        return Err(malformed("CBO plan carries no cost lines"));
    }
    Ok(nodes)
}

pub(super) fn parse_analyze(
    payload: &str,
    budget: &mut Budget,
) -> Result<Vec<PlanNode>, PlanError> {
    let nodes = parse_hive_tree(payload, budget, true, false)?;
    // ANALYZE 轮廓必须带实测行数（估算形态误投按混轮廓拒绝）。
    if nodes.iter().all(|n| n.actual_rows.is_none()) {
        return Err(malformed(
            "no actual row counts; submit estimates under hive-explain-text",
        ));
    }
    Ok(nodes)
}

pub(super) static PROFILE_TEXT: FormatProfile = FormatProfile {
    id: "hive-explain-text",
    dialect: "hive",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("2.0"),
    version_required: true,
    parse: parse_text,
};

pub(super) static PROFILE_CBO: FormatProfile = FormatProfile {
    id: "hive-explain-cbo-text",
    dialect: "hive",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("4.0"),
    version_required: true,
    parse: parse_cbo,
};

pub(super) static PROFILE_ANALYZE: FormatProfile = FormatProfile {
    id: "hive-explain-analyze-text",
    dialect: "hive",
    kind_evidence: Some(PlanSourceKind::Actual),
    capability: rules::RuleCapability {
        paired_estimated_actual: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("2.2"),
    version_required: true,
    parse: parse_analyze,
};

#[cfg(test)]
mod plan_hive_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, version: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "hive".into(),
            format_id: format_id.into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_hive_tablescan_is_read_path_not_full_partition_claim() {
        // TableScan 证明读取路径；没有总分区基数，不声称全分区扫描。
        let text = "STAGE PLANS:\n  Stage: Stage-1\n    Map Reduce\n      Map Operator Tree:\n          TableScan\n            alias: orders\n            Statistics: Num rows: 100 Data size: 80 Basic stats: COMPLETE\n            Filter Operator\n              predicate: (id > 1)\n      Reduce Operator Tree:\n        Group By Operator\n";
        let report = run("hive-explain-text", "3.1.3", text);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "TableScan")
            .expect("scan");
        assert_eq!(scan.access, Some("read_path"));
        assert_eq!(scan.estimated_rows.as_deref(), Some("100"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        assert!(
            report
                .findings
                .iter()
                .all(|f| f.message.contains("does not establish a full-input read")),
            "Hive 扫描走读取路径措辞（不声称全量读取）"
        );
    }

    #[test]
    fn plan_hive_authorization_json_rejected() {
        // AUTHORIZATION 元数据 JSON 不是查询计划（规格场景）。
        let report = run(
            "hive-explain-text",
            "3.1.3",
            r#"{"authMethod":"NONE","authorization":[]}"#,
        );
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_hive_analyze_pairs_estimated_and_actual() {
        // ANALYZE（2.2.0+）：`估算/实际` 形式；来源由轮廓证明为 actual。
        let text = "STAGE PLANS:\n  Stage: Stage-1\n    Map Reduce\n      Map Operator Tree:\n          TableScan\n            Statistics: Num rows: 10/5 Data size: 80\n";
        let report = run("hive-explain-analyze-text", "4.0.0", text);
        assert_eq!(report.source_kind, PlanSourceKind::Actual);
        assert!(report.source_verified);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "TableScan")
            .expect("scan");
        assert_eq!(scan.estimated_rows.as_deref(), Some("10"));
        assert_eq!(scan.actual_rows.as_deref(), Some("5"));
    }

    #[test]
    fn plan_hive_cbo_carries_cost_lines() {
        // CBO（4.0+）：cost 行按源值保留。
        let text = "CBO PLAN\n  cost: 12.5\n\nSTAGE PLANS:\n  Stage: Stage-1\n      TableScan\n";
        let report = run("hive-explain-cbo-text", "4.0.0", text);
        assert!(report.nodes.iter().any(|n| n.cost.is_some()));
        let report = run("hive-explain-cbo-text", "4.0.0", "      TableScan\n");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_hive_authorization_rejection_covers_each_marker_alone() {
        // 杀: hive.rs:46:13 replace || with && in parse_hive_tree
        // 杀: hive.rs:47:13 replace || with && in parse_hive_tree
        // 拒收条件 `authMethod || authorization || locks`：两个 || 各自被换后只剩
        // 「相邻臂 AND 对」，单标记载荷落空走树解析。两条路都是 PlanInputMalformed，
        // 只断错误码杀不动——必须钉住消息（元数据拒收 vs 泛化 no recognized operators）。
        for payload in [r#"{"authMethod":"NONE"}"#, r#"{"authorization":[]}"#] {
            let report = run("hive-explain-text", "3.1.3", payload);
            let err = report
                .error
                .as_ref()
                .expect("元数据 JSON 必须按非计划载荷拒收");
            assert_eq!(err.code, crate::explain::PlanErrorCode::PlanInputMalformed);
            assert!(
                err.message.contains("is not a query plan"),
                "必须走 AUTHORIZATION/LOCKS 拒收消息: {err:?}"
            );
        }
        // 变异（46: &&）：{"authMethod":"NONE"} 落空 → 消息变 no recognized operators
        // 变异（47: &&）：{"authorization":[]} 落空 → 同上
    }

    #[test]
    fn plan_hive_text_profile_keeps_slash_form_statistics_verbatim() {
        // 杀: hive.rs:69:37 replace match guard analyze with true in parse_hive_tree
        // 守卫放真后文本轮廓也按 `估/实` 拆分。文本/CBO 轮廓的源字面量保真契约：
        // `10/5` 必须整体保留为估算值、实测保持无证据。
        let text = "TableScan orders\nStatistics: Num rows: 10/5 Data size: 80\n";
        let report = run("hive-explain-text", "3.1.3", text);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "TableScan")
            .expect("scan");
        assert_eq!(scan.estimated_rows.as_deref(), Some("10/5"), "{report:?}");
        assert!(
            scan.actual_rows.is_none(),
            "文本轮廓不得拆出实测: {report:?}"
        );
        // 变异（69: guard→true）：est="10"、act="5"
    }

    #[test]
    fn plan_hive_depth_budget_halves_indent() {
        // 杀: hive.rs:89:32 replace - with + in parse_hive_tree
        // 杀: hive.rs:90:28 replace / with * in parse_hive_tree
        // 紧限额（max_depth=1）+ 2 空格缩进（正确 depth=2，2/2=1 ≤ 1）必须正常解析：
        // `-`→`+` 放大深度（(11+9)/2=10 > 1）、`/`→`*`（2*2=4 > 1）都报
        // PlanDepthExceeded。现有测试全部默认限额 256，杀不动这两条算术变异。
        let report = run_text_with_limits(
            "  TableScan",
            "3.1.3",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(report.nodes[0].operator, "TableScan");
        assert_eq!(report.nodes[0].access, Some("read_path"));
        // 变异（89: + / 90: *）：PlanDepthExceeded
    }

    // —— S04 追加的 helper ——

    fn run_text_with_limits(
        payload: &str,
        version: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "hive".into(),
            format_id: "hive-explain-text".into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(
            &input,
            &PlanOptions {
                limits,
                plan003_ratio_min: None,
            },
        )
    }
}
