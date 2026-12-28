//! BigQuery 计划适配器（018 research）：Jobs API `statistics.query.queryPlan` JSON。
//!
//! 该计划来自已完成的作业（运行后证据）；READ 阶段本身不证明扫描完整表——
//! queryPlan 没有总分区/总输入范围字段，不触发 `PLAN.001`。阶段的
//! `recordsRead` 是运行后实际行数。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    // 轮廓契约：作业统计的 queryPlan 数组（stages）；也接受包着 stages 的对象。
    let stages = match &value {
        serde_json::Value::Array(_) => Some(&value),
        _ => value.get("stages").filter(|v| v.is_array()),
    };
    let Some(stages) = stages.and_then(|v| v.as_array()) else {
        return Err(malformed(
            "expected queryPlan stages (array or {\"stages\": [...]})",
        ));
    };
    let mut nodes = Vec::with_capacity(stages.len());
    for (i, stage) in stages.iter().enumerate() {
        if !stage.is_object() {
            return Err(malformed("stages must be objects"));
        }
        budget.enter(0)?;
        budget.take()?;
        // 操作符标签取首个步骤 kind（READ/COMPUTE/...）；无步骤时用 stage。
        let operator = stage
            .get("steps")
            .and_then(|s| s.as_array())
            .and_then(|s| s.first())
            .and_then(|s| s.get("kind"))
            .and_then(|k| k.as_str())
            .map(|k| format!("stage {k}"))
            .unwrap_or_else(|| "stage".to_string());
        nodes.push(PlanNode {
            node_id: stage
                .get("id")
                .and_then(model::dec_from_json)
                .unwrap_or_else(|| i.to_string()),
            operator,
            // READ 阶段没有范围证据：不设 access 事实，不触发 PLAN.001（research 矩阵）。
            actual_rows: stage.get("recordsRead").and_then(model::dec_from_json),
            actual_time_ms: stage.get("waitMs").and_then(model::dec_from_json),
            estimated_rows: None,
            ..Default::default()
        });
    }
    if nodes.is_empty() {
        return Err(malformed("empty stages"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "bigquery-jobs-queryplan",
    dialect: "bigquery",
    // 作业计划是运行后证据：格式自身能确定（018 research 结论 2）。
    kind_evidence: Some(PlanSourceKind::Actual),
    capability: rules::RuleCapability::none(),
    version_floor: None,
    version_required: false,
    parse,
};

#[cfg(test)]
mod plan_bigquery_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "bigquery".into(),
            format_id: "bigquery-jobs-queryplan".into(),
            product_version: None,
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
            plan003_ratio_min: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_bigquery_is_post_run_and_never_fires_plan001_without_scope() {
        // READ 阶段 + 无总分区/总输入范围证据：不触发 PLAN.001（规格场景）。
        let payload = r#"[{"id":"s1","status":"COMPLETE","recordsRead":123,"waitMs":5,"steps":[{"kind":"READ","substeps":[]},{"kind":"OUTPUT","substeps":[]}]},{"id":"s2","status":"COMPLETE","recordsRead":7,"steps":[{"kind":"COMPUTE","substeps":[]}]}]"#;
        let report = run(payload);
        assert_eq!(
            report.source_kind,
            PlanSourceKind::Actual,
            "运行后证据由格式证明"
        );
        assert!(report.source_verified);
        assert!(report.findings.is_empty(), "{report:?}");
        assert_eq!(report.status, crate::explain::PlanStatus::Pass);
        // recordsRead 标为 actual（运行后），不冒充估算。
        let read = report
            .nodes
            .iter()
            .find(|n| n.node_id == "s1")
            .expect("stage");
        assert_eq!(read.operator, "stage READ");
        assert_eq!(read.actual_rows.as_deref(), Some("123"));
        assert!(read.estimated_rows.is_none());
        assert!(read.access.is_none(), "无扫描范围证据时无 access 事实");
    }

    #[test]
    fn plan_bigquery_shape_drift_rejected() {
        let report = run(r#"{"no_stages":true}"#);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }
}
