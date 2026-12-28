//! PostgreSQL 计划适配器（018 research：`EXPLAIN (FORMAT JSON)` 顶层计划数组）。
//!
//! 估算与 `ANALYZE` 实测字段分开：`Plan Rows`/`Total Cost` 是估算；
//! `Actual Rows`/`Actual Loops`/`Actual Total Time` 只在 ANALYZE 载荷出现。
//! 计划没有候选索引清单，PLAN.002 不适用。版本下限 9.0（JSON FORMAT 引入）。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError};

/// 认识的操作符集合；不在集合内的节点保留原标签并标 unknown（完整度 partial）。
const KNOWN_OPERATORS: &[&str] = &[
    "Seq Scan",
    "Parallel Seq Scan",
    "Sample Scan",
    "Bitmap Heap Scan",
    "Bitmap Index Scan",
    "Index Scan",
    "Index Only Scan",
    "Tid Scan",
    "Tid Range Scan",
    "Function Scan",
    "Values Scan",
    "WorkTable Scan",
    "Foreign Scan",
    "Custom Scan",
    "Subquery Scan",
    "CTE Scan",
    "Named Tuplestore Scan",
    "Result",
    "ModifyTable",
    "Nested Loop",
    "Merge Join",
    "Hash Join",
    "Hash",
    "Sort",
    "Incremental Sort",
    "Aggregate",
    "Group",
    "WindowAgg",
    "Unique",
    "SetOp",
    "Recursive Union",
    "Limit",
    "Append",
    "MergeAppend",
    "Gather",
    "Gather Merge",
    "Materialize",
    "Memoize",
    "BitmapAnd",
    "BitmapOr",
    "ProjectSet",
];

fn children_of(value: &serde_json::Value) -> Vec<serde_json::Value> {
    value
        .get("Plans")
        .and_then(|v| v.as_array())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

fn visit(value: &serde_json::Value, node_id: &str) -> PlanNode {
    let node_type = value
        .get("Node Type")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let unknown = !KNOWN_OPERATORS.contains(&node_type);
    let access =
        match node_type {
            "Seq Scan" | "Parallel Seq Scan" => Some(model::AccessFact::FullScan {
                path: node_type.to_string(),
            }),
            "Index Scan" | "Index Only Scan" | "Bitmap Index Scan" | "Tid Scan"
            | "Tid Range Scan" => Some(model::AccessFact::IndexPath {
                path: node_type.to_string(),
            }),
            "Bitmap Heap Scan" | "CTE Scan" | "WorkTable Scan" | "Function Scan"
            | "Values Scan" => Some(model::AccessFact::ReadPath {
                path: node_type.to_string(),
            }),
            _ => None,
        };
    PlanNode {
        node_id: node_id.to_string(),
        operator: node_type.to_string(),
        access,
        estimated_rows: value.get("Plan Rows").and_then(model::dec_from_json),
        actual_rows: value.get("Actual Rows").and_then(model::dec_from_json),
        loops: value.get("Actual Loops").and_then(model::int_from_json),
        cost: value.get("Total Cost").and_then(model::dec_from_json),
        actual_time_ms: value
            .get("Actual Total Time")
            .and_then(model::dec_from_json),
        unknown: unknown || node_type.is_empty(),
        ..Default::default()
    }
}

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    // 轮廓契约：顶层是计划数组，首个元素含 "Plan" 对象（官方输出形态）。
    let Some(items) = value.as_array() else {
        return Err(malformed("top level must be a plan array"));
    };
    let Some(root) = items.first().and_then(|item| item.get("Plan")) else {
        return Err(malformed(
            "missing \"Plan\" object in the first array element",
        ));
    };
    let mut path = Vec::new();
    let nodes = super::walk_json_tree(root, 0, &mut path, budget, children_of, visit)?;
    // 根节点若为空标签（结构漂移）按畸形处理，不给伪报告。
    if nodes.iter().all(|n| n.operator.is_empty()) {
        return Err(malformed("plan nodes carry no \"Node Type\""));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "postgres-json",
    dialect: "postgres",
    kind_evidence: None,
    capability: rules::RuleCapability {
        paired_estimated_actual: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("9.0"),
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_postgres_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "postgres".into(),
            format_id: "postgres-json".into(),
            product_version: Some("16.4".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_postgres_estimated_fields_stay_separate_from_actual() {
        // 估算计划：只有 Plan Rows / Total Cost；不生成实际行数或耗时（规格场景）。
        let report = run(
            r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"orders","Plan Rows":847,"Plan Width":16,"Total Cost":55.10},"Planning Time":0.2}]"#,
        );
        assert_eq!(
            report.status,
            crate::explain::PlanStatus::Blocked,
            "Seq Scan 命中 PLAN.001"
        );
        let fact = &report.nodes[0];
        assert_eq!(fact.estimated_rows.as_deref(), Some("847"));
        assert_eq!(fact.cost.as_deref(), Some("55.10"));
        assert!(fact.actual_rows.is_none(), "估算计划不得生成实际行数");
        assert!(fact.actual_time_ms.is_none());
        assert_eq!(fact.access, Some("full_scan"));
    }

    #[test]
    fn plan_postgres_analyze_keeps_both_row_kinds() {
        // ANALYZE 计划：估算与实际行数分别保留在同一来源节点下（规格场景）。
        let report = run(
            r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0,"Actual Rows":10,"Actual Loops":1,"Actual Total Time":0.5,"Plans":[]}}]"#,
        );
        let fact = &report.nodes[0];
        assert_eq!(fact.estimated_rows.as_deref(), Some("10"));
        assert_eq!(fact.actual_rows.as_deref(), Some("10"));
        assert_eq!(fact.loops, Some(1));
        assert_eq!(fact.actual_time_ms.as_deref(), Some("0.5"));
    }

    #[test]
    fn plan_postgres_seq_scan_hits_and_index_scan_passes() {
        // 扫描命中（PLAN.001）；索引扫描只作节点事实、不触发扫描发现。
        let report = run(
            r#"[{"Plan":{"Node Type":"Index Scan","Plan Rows":1,"Total Cost":0.3,"Plans":[]}}]"#,
        );
        assert!(report.findings.is_empty(), "{report:?}");
        assert_eq!(report.nodes[0].access, Some("index_path"));
        assert_eq!(report.status, crate::explain::PlanStatus::Pass);
        // 估算/实测字段分离成立时 PLAN.003 才可能命中（此处只有估算）。
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PLAN.003" && s.reason == "not_configured"));
    }

    #[test]
    fn plan_postgres_unknown_operator_stays_partial() {
        // 未知操作符保留原标签并降级 partial（状态 BLOCKED）。
        let report = run(
            r#"[{"Plan":{"Node Type":"Custom Whiz","Plan Rows":1,"Total Cost":1.0,"Plans":[]}}]"#,
        );
        assert_eq!(report.completeness, crate::explain::Completeness::Partial);
        assert_eq!(report.status, crate::explain::PlanStatus::Blocked);
        assert_eq!(report.nodes[0].operator, "Custom Whiz");
        assert_eq!(report.nodes[0].unknown, Some(true));
    }

    #[test]
    fn plan_postgres_shape_drift_is_error() {
        // 结构漂移：非数组、缺 Plan、Node Type 缺失 → ERROR。
        assert_eq!(
            run(r#"{"Plan":{"Node Type":"Seq Scan"}}"#)
                .error
                .as_ref()
                .map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        assert_eq!(
            run(r#"[{"NotPlan":{}}]"#).error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        assert_eq!(
            run(r#"[{"Plan":{"Plan Rows":1}}]"#)
                .error
                .as_ref()
                .map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_postgres_version_gate() {
        // 版本下限 9.0：低版本不猜格式。
        let input = PlanInput {
            dialect: "postgres".into(),
            format_id: "postgres-json".into(),
            product_version: Some("8.4".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":1,"Total Cost":1.0}}]"#.into(),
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
    fn plan_postgres_nested_plans_are_visited() {
        // 杀: postgres.rs:57:5 replace children_of -> Vec<serde_json::Value> with vec![]
        // 子树遍历清零 → 只出根节点。现测试/corpus pg 用例全是单层 Plans。
        // 嵌套一层即杀：子 Seq Scan 必须带 full_scan 并触发 PLAN.001。
        let payload = r#"[{"Plan":{"Node Type":"Nested Loop","Plans":[{"Node Type":"Seq Scan","Relation Name":"t","Plan Rows":5,"Total Cost":1.0}]}}]"#;
        let report = run(payload);
        assert_eq!(report.nodes.len(), 2, "子树必须被访问: {report:?}");
        let child = report
            .nodes
            .iter()
            .find(|n| n.operator == "Seq Scan")
            .expect("child");
        assert_eq!(child.access, Some("full_scan"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        // 变异（57: →vec![]）：nodes.len()==1
    }

    #[test]
    fn plan_json_walk_depth_gate_covers_nested_plans() {
        // 杀: adapters/mod.rs:206:19 replace + with * in walk_json_tree
        // `depth + 1`→`depth * 1` 使 JSON 递归深度恒 0 → 嵌套预算死掉（该函数 doc
        // 明言防栈深；16 MiB 内深嵌套可打爆栈）。walk_json_tree 是 postgres / duckdb×3
        // / clickhouse / mysql 共享骨架，一条紧限额深嵌套测试护全族（放 postgres 段）。
        let payload = r#"[{"Plan":{"Node Type":"Nested Loop","Plans":[{"Node Type":"Nested Loop","Plans":[{"Node Type":"Nested Loop","Plans":[{"Node Type":"Seq Scan","Relation Name":"t","Plan Rows":1,"Total Cost":1.0}]}]}]}}]"#;
        let report = run_with_limits(payload, crate::explain::PlanLimits::new(64 * 1024, 2, 100));
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanDepthExceeded),
            "第 4 层（深度 3）超过限额 2 必须拒绝: {report:?}"
        );
        // 变异（206: *）：深度恒 0 → 正常解析无错误
    }

    // —— S13 追加的 helper ——

    fn run_with_limits(
        payload: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "postgres".into(),
            format_id: "postgres-json".into(),
            product_version: Some("16.4".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions { limits })
    }
}
