//! SQLite 计划适配器（018 research）：`EXPLAIN QUERY PLAN` 原始结构化行
//! （`node id`、`parent id`、辅助值、`detail`）；shell 的 ASCII 树只是展示形式，不收。
//!
//! 版本门控必填（官方声明展示细节可能随版本变化）；下限 3.24（四列输出形态）。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError};

/// detail 的已识别形态；其余保留原 detail 并标 unknown（官方声明格式可能漂移）。
fn visit(row: &serde_json::Value, node_id: &str) -> PlanNode {
    let Some(detail) = row.get("detail").and_then(|v| v.as_str()) else {
        return PlanNode {
            node_id: node_id.to_string(),
            operator: String::new(),
            unknown: true,
            ..Default::default()
        };
    };
    // EQP 没有 id 时用行内序号兜底（walk 的 dfs id 已是稳定编号）。
    let node_id = row
        .get("id")
        .and_then(model::int_from_json)
        .map(|v| v.to_string())
        .unwrap_or_else(|| node_id.to_string());
    let detail_trim = detail.trim();
    let access = if detail_trim.starts_with("SCAN") && !detail_trim.contains("USING") {
        // `SCAN t` / `SCAN t LEFT-JOIN`：遍历整表路径。
        Some(model::AccessFact::FullScan {
            path: "SCAN".to_string(),
        })
    } else if detail_trim.starts_with("SEARCH")
        || (detail_trim.starts_with("SCAN") && detail_trim.contains("USING"))
    {
        // 查找或索引扫描路径：不误称表扫描（research 措辞边界）。
        Some(model::AccessFact::IndexPath {
            path: if detail_trim.starts_with("SEARCH") {
                "SEARCH".to_string()
            } else {
                "SCAN USING INDEX".to_string()
            },
        })
    } else {
        None
    };
    let known = detail_trim.starts_with("SCAN")
        || detail_trim.starts_with("SEARCH")
        || detail_trim.starts_with("CO-ROUTINE")
        || detail_trim.starts_with("COMPOUND SUBQUERIES")
        || detail_trim.starts_with("USE TEMP B-TREE")
        || detail_trim.starts_with("LEFT-JOIN")
        || detail_trim.starts_with("LIST SUBQUERY")
        || detail_trim.starts_with("SCALAR SUBQUERY")
        || detail_trim.starts_with("CORRELATED SCALAR SUBQUERY")
        || detail_trim.starts_with("SUBQUERY");
    PlanNode {
        node_id,
        operator: detail_trim.to_string(),
        access,
        unknown: !known,
        ..Default::default()
    }
}

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(rows) = value.as_array() else {
        return Err(malformed("top level must be an array of EQP rows"));
    };
    let mut nodes = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        if !row.is_object() {
            return Err(malformed("EQP rows must be objects"));
        }
        budget.enter(0)?;
        budget.take()?;
        nodes.push(visit(row, &format!("r{i}")));
    }
    if nodes.iter().all(|n| n.operator.is_empty() && n.unknown) {
        return Err(malformed("EQP rows carry no \"detail\""));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "sqlite-eqp-rows",
    dialect: "sqlite",
    kind_evidence: None,
    capability: rules::RuleCapability::none(),
    version_floor: Some("3.24.0"),
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_sqlite_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str, version: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "sqlite".into(),
            format_id: "sqlite-eqp-rows".into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_sqlite_scan_and_search_distinguished() {
        // SCAN（无 USING）= 遍历路径；SEARCH/SCAN USING INDEX = 查找或索引路径，
        // 索引扫描不得误称表扫描（research 措辞边界）。
        let payload = r#"[
            {"id":4,"parent":0,"notused":0,"detail":"SCAN customers"},
            {"id":8,"parent":4,"notused":0,"detail":"SEARCH orders USING INDEX idx_cust (customer_id=?)"},
            {"id":10,"parent":4,"notused":0,"detail":"SCAN logs USING COVERING INDEX idx_logs"}
        ]"#;
        let report = run(payload, "3.45.0");
        assert_eq!(report.nodes.len(), 3);
        assert_eq!(report.nodes[0].access, Some("full_scan"));
        assert_eq!(report.nodes[1].access, Some("index_path"));
        assert_eq!(report.nodes[2].access, Some("index_path"));
        // 只有 SCAN 命中扫描发现；两个索引路径放行。
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].rule, "PLAN.001");
        assert_eq!(report.nodes[0].node_id, "4");
    }

    #[test]
    fn plan_sqlite_unknown_detail_stays_partial() {
        // 格式漂移：未知 detail 保留原文并降级（官方声明展示细节可能变）。
        let payload = r#"[{"id":1,"parent":0,"notused":0,"detail":"SOMETHING NEW"}]"#;
        let report = run(payload, "3.45.0");
        assert_eq!(report.completeness, crate::explain::Completeness::Partial);
        assert_eq!(report.status, crate::explain::PlanStatus::Blocked);
        assert_eq!(report.nodes[0].operator, "SOMETHING NEW");
        assert_eq!(report.nodes[0].unknown, Some(true));
    }

    #[test]
    fn plan_sqlite_version_gate_and_shape_errors() {
        // 版本必填且下限 3.24；行形态漂移按畸形拒绝。
        let report = run(r#"[{"id":1,"parent":0,"detail":"SCAN t"}]"#, "3.16.0");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
        let report = run(r#"{"rows":[]}"#, "3.45.0");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        let report = run(r#"[{"detail":"SCAN t"}]"#, "3.45.0");
        assert!(report.error.is_none(), "缺 id 用稳定兜底编号: {report:?}");
    }

    #[test]
    fn plan_sqlite_missing_detail_falls_back_to_walk_id() {
        // 杀: sqlite.rs:14:13 delete field node_id from struct PlanNode expression in visit
        // 无 detail 行的兜底 node_id 来自 walk 的稳定编号 `r{index}`；删除后落
        // Default("")。既有单测 `[{"detail":"SCAN t"}]` 全行无 detail，触发的是
        // 「EQP rows carry no detail」ERROR，读不到兜底 id——必须有 detail 行同场。
        let payload = r#"[
            {"id":1,"parent":0,"notused":0,"detail":"SCAN t"},
            {"id":2,"parent":1,"notused":0}
        ]"#;
        let report = run(payload, "3.45.0");
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(report.nodes[0].node_id, "1");
        assert_eq!(
            report.nodes[1].node_id, "r1",
            "无 detail 行按 walk 序号兜底"
        );
        assert_eq!(report.nodes[1].unknown, Some(true));
        // 变异（14: delete node_id）：nodes[1].node_id == ""
    }

    #[test]
    fn plan_sqlite_subquery_detail_forms_are_known() {
        // 杀: sqlite.rs:50:9 replace || with && in visit
        // 杀: sqlite.rs:53:9 replace || with && in visit
        // 杀: sqlite.rs:55:9 replace || with && in visit
        // known 链的三个 `||` 各自被换后，相邻两臂的 detail 形态丢 known：
        // 50 → `COMPOUND SUBQUERIES && USE TEMP B-TREE`；53 → `LIST SUBQUERY &&
        // SCALAR SUBQUERY`；55 → `CORRELATED SCALAR SUBQUERY && SUBQUERY`。
        // 六个形态各占一行、逐行断言 known（corpus case 6 只有 SCAN/SEARCH，杀不动）。
        let payload = r#"[
            {"id":1,"parent":0,"notused":0,"detail":"COMPOUND SUBQUERIES (u1)"},
            {"id":2,"parent":0,"notused":0,"detail":"USE TEMP B-TREE FOR ORDER BY"},
            {"id":3,"parent":0,"notused":0,"detail":"LIST SUBQUERY 1"},
            {"id":4,"parent":0,"notused":0,"detail":"SCALAR SUBQUERY 0"},
            {"id":5,"parent":0,"notused":0,"detail":"CORRELATED SCALAR SUBQUERY 0"},
            {"id":6,"parent":0,"notused":0,"detail":"SUBQUERY 1"}
        ]"#;
        let report = run(payload, "3.45.0");
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(
            report.completeness,
            crate::explain::Completeness::Complete,
            "六种 detail 形态都必须 known: {report:?}"
        );
        for node in &report.nodes {
            assert_eq!(node.unknown, None, "{}: {report:?}", node.node_id);
        }
        // 变异（50/53/55: &&）：对应两行 unknown=true → Partial
    }
}
