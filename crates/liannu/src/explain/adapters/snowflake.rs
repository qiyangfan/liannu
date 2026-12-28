//! Snowflake 计划适配器（018 research）：`EXPLAIN USING JSON`。
//!
//! `partitionsAssigned`/`partitionsTotal` 是编译期剪枝后的运行上界
//! （运行时 join pruning 可进一步减少实际读取）——只报计划分区范围，
//! 不声称运行时实际读取量。Operations 是扁平数组（父子由 `parentOperators`
//! 引用表达），逐条映射。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 识别的操作类型；其余保留原标签标 unknown。
const KNOWN_OPERATIONS: &[&str] = &[
    "TableScan",
    "ExternalScan",
    "ColumnarScan",
    "Aggregate",
    "Sort",
    "Filter",
    "Join",
    "UnionAll",
    "GroupingSets",
    "Result",
    "SortWithLimit",
    "WindowFunction",
    "OrderBy",
    "Distinct",
    "Flatten",
    "MatchRecognize",
    "InternalObject",
    "Calculate",
    "GreaterThanJoin",
];

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(global) = value.get("GlobalStats").filter(|g| g.is_object()) else {
        return Err(malformed("missing \"GlobalStats\" object"));
    };
    let ops_list = value
        .get("Operations")
        .and_then(|v| v.as_array())
        .ok_or_else(|| malformed("missing \"Operations\" array"))?;
    // 编译期分区上界：assigned/total 齐备时按上界措辞报（相等也只报上界）。
    let assigned = global
        .get("partitionsAssigned")
        .and_then(model::dec_from_json);
    let total = global.get("partitionsTotal").and_then(model::dec_from_json);
    let global_node = PlanNode {
        node_id: "global".to_string(),
        operator: "GlobalStats".to_string(),
        access: match (&assigned, &total) {
            (Some(assigned), Some(total)) => Some(model::AccessFact::PartitionBound {
                assigned: assigned.clone(),
                total: total.clone(),
            }),
            _ => None,
        },
        partitions_assigned: assigned,
        partitions_total: total,
        ..Default::default()
    };
    let mut ops = Vec::with_capacity(ops_list.len());
    for (i, op) in ops_list.iter().enumerate() {
        budget.enter(0)?;
        budget.take()?;
        let operation = op
            .get("operation")
            .and_then(|x| x.as_str())
            .unwrap_or_default();
        let known = KNOWN_OPERATIONS.contains(&operation);
        // 扫描类操作只证明逻辑计划读取路径（不是物理执行统计）。
        let access = if matches!(
            operation,
            "TableScan" | "ExternalScan" | "ColumnarScan" | "InternalObject"
        ) {
            Some(model::AccessFact::ReadPath {
                path: operation.to_string(),
            })
        } else {
            None
        };
        let estimates = op.get("estimates");
        ops.push(PlanNode {
            node_id: op
                .get("id")
                .and_then(model::dec_from_json)
                .unwrap_or_else(|| i.to_string()),
            operator: operation.to_string(),
            access,
            estimated_rows: estimates
                .and_then(|e| e.get("records"))
                .and_then(model::dec_from_json),
            cost: estimates
                .and_then(|e| e.get("cost"))
                .and_then(model::dec_from_json),
            partitions_assigned: op.get("partitionsAssigned").and_then(model::dec_from_json),
            partitions_total: op.get("partitionsTotal").and_then(model::dec_from_json),
            unknown: !known || operation.is_empty(),
            ..Default::default()
        });
    }
    // 顺序固定：GlobalStats 在前，Operations 按源序。
    let mut nodes = vec![global_node];
    nodes.extend(ops);
    if nodes.iter().skip(1).all(|n| n.unknown) {
        return Err(malformed("no recognizable operations"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "snowflake-explain-json",
    dialect: "snowflake",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: None,
    version_required: false,
    parse,
};

#[cfg(test)]
mod plan_snowflake_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "snowflake".into(),
            format_id: "snowflake-explain-json".into(),
            product_version: None,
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
    fn plan_snowflake_unpruned_partitions_reported_as_upper_bound_only() {
        // partitionsAssigned == partitionsTotal：只报编译期未剪枝的计划分区范围，
        // 注明是实际读取量的上界（规格场景）。
        let payload = r#"{"GlobalStats":{"partitionsTotal":8,"partitionsAssigned":8,"bytesAssigned":1048576},"Operations":[{"id":0,"operation":"TableScan","objects":["DB.SC.T"],"estimates":{"records":100,"cost":10}},{"id":1,"operation":"Aggregate","parentOperators":[0],"estimates":{"records":1,"cost":12}}]}"#;
        let report = run(payload);
        let finding = report
            .findings
            .iter()
            .find(|f| param_str(f, "access") == Some("partition_upper_bound"))
            .expect("upper bound finding");
        assert_eq!(finding.rule, "PLAN.001");
        assert!(finding.message.contains("upper bound"));
        assert!(finding.message.contains("not the actual amount read"));
        // 不生成实测耗时（逻辑计划）。
        assert!(report.nodes.iter().all(|n| n.actual_rows.is_none()));
        assert_eq!(
            report
                .nodes
                .iter()
                .find(|n| n.operator == "TableScan")
                .expect("scan")
                .estimated_rows
                .as_deref(),
            Some("100")
        );
        // 服务版本未提供：稳定轮廓无需版本，product_version 省略。
        assert!(report.product_version.is_none());
    }

    #[test]
    fn plan_snowflake_pruned_partitions_still_upper_bound() {
        // assigned < total：剪枝生效，但仍是上界口径。
        let payload = r#"{"GlobalStats":{"partitionsTotal":8,"partitionsAssigned":2},"Operations":[{"id":0,"operation":"TableScan"}]}"#;
        let report = run(payload);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "TableScan")
            .expect("scan");
        assert_eq!(scan.access, Some("read_path"));
        assert!(report
            .findings
            .iter()
            .any(|f| param_str(f, "access") == Some("partition_upper_bound")));
    }

    #[test]
    fn plan_snowflake_shape_drift_rejected() {
        let report = run(r#"{"GlobalStats":{}}"#);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        let report = run(r#"{"Operations":[]}"#);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_snowflake_per_operation_partitions_and_unknown_gate() {
        // 杀: snowflake.rs:98:13 delete field partitions_total from struct PlanNode expression in parse
        // 杀: snowflake.rs:99:13 delete field unknown from struct PlanNode expression in parse
        // 98 删的是 Operations 逐节点的 partitions_total（GlobalStats 的同名字段在
        // 另一构造里，不受影响）——现测试只有 GlobalStats 级分区，逐节点分区零覆盖。
        // 99 删 unknown → skip(1).all(|n| n.unknown) 恒 false →「no recognizable
        // operations」死、完整度恒 Complete，全未知载荷冒充 PASS。
        let payload = r#"{"GlobalStats":{"partitionsTotal":8,"partitionsAssigned":2},"Operations":[{"id":0,"operation":"TableScan","objects":["DB.SC.T"],"partitionsTotal":16,"partitionsAssigned":4}]}"#;
        let report = run(payload);
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "TableScan")
            .expect("scan");
        assert_eq!(
            scan.partitions_total.as_deref(),
            Some("16"),
            "逐节点分区总数必须保留: {report:?}"
        );
        assert_eq!(scan.partitions_assigned.as_deref(), Some("4"));

        let report = run(
            r#"{"GlobalStats":{"partitionsTotal":1,"partitionsAssigned":1},"Operations":[{"id":0,"operation":"MysteryBox"}]}"#,
        );
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed),
            "全不认识的操作必须 ERROR: {report:?}"
        );
        // 变异（98: delete partitions_total）：TableScan 节点缺该字段
        // 变异（99: delete unknown）：全未知 → PASS
    }
}
