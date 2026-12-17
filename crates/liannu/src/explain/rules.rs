//! 计划风险规则（018）：`PLAN.001`–`.005`，只消费规范事实，不知道方言。
//!
//! 措辞边界（规格）：发现只说计划选择了什么、统计差多少，不说「必然慢」、
//! 不把编译期上界说成运行时读取量、不把优化器建议说成连弩的建索引结论。

use super::model::{AccessFact, PlanNode};
use crate::report::Params;

/// 估算偏差比较用的比例：max(est, act) / min(est, act)，纯整数精确比较
/// （规格：不转换为浮点数）。行数只有整数值（含 `100.0` 形式的零小数）才可
/// 可靠配对；小数或负数视作无证据。任一值为零按无限偏差处理（另一值非零时）。
fn deviation_ratio(est: &str, act: &str) -> Option<u128> {
    let e = parse_rows(est)?;
    let a = parse_rows(act)?;
    Some(match (e, a) {
        (0, 0) => 0,
        (0, _) | (_, 0) => u128::MAX,
        (e, a) => e.max(a) / e.min(a),
    })
}

/// 行数值解析：十进制整数（或整数加全零小数）；其余形态不可靠配对。
fn parse_rows(s: &str) -> Option<u128> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = t.parse::<u128>() {
        return Some(v);
    }
    let (int_part, frac) = t.split_once('.')?;
    let int_part = if int_part.is_empty() { "0" } else { int_part };
    if !frac.bytes().all(|b| b == b'0') {
        return None;
    }
    int_part.parse::<u128>().ok()
}

/// 单条计划发现。
#[derive(Debug, Clone, PartialEq, serde::Serialize, schemars::JsonSchema)]
pub struct PlanFinding {
    /// 规则编号（`PLAN.001`–`.005`）。
    pub rule: &'static str,
    /// 英文说明（对外文本英文；只陈述计划事实）。
    pub message: String,
    /// 命中节点（来源节点 ID；报告没有全节点清单时可省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_id: Option<String>,
    /// 结构化参数（观测值；有序容器）。
    pub params: Params,
}

/// 计划规则的证据能力声明（适配器按格式字段声明；缺证据的编号进 skipped_rules）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct RuleCapability {
    pub candidate_selected_pairs: bool,
    pub paired_estimated_actual: bool,
    pub explicit_spill: bool,
    pub optimizer_hints: bool,
}

impl RuleCapability {
    /// 全空能力（静态注册表用：const 上下文不能走 Default::default()）。
    pub(crate) const fn none() -> Self {
        Self {
            candidate_selected_pairs: false,
            paired_estimated_actual: false,
            explicit_spill: false,
            optimizer_hints: false,
        }
    }
}

/// 规则求值输入。
pub(crate) struct RuleContext<'a> {
    pub nodes: &'a [PlanNode],
    /// `PLAN.003` 的最小偏差比例（调用方配置；未配置则规则停用）。
    pub plan003_ratio_min: Option<u64>,
}

/// 逐节点求值 `PLAN.001`–`.005`（顺序：编号递增、节点源顺序——序列化确定）。
pub(crate) fn evaluate(ctx: &RuleContext<'_>) -> Vec<PlanFinding> {
    let mut findings = Vec::new();
    for node in ctx.nodes {
        // PLAN.001：访问路径/扫描范围事实（索引查找路径不算）。
        if let Some(access) = &node.access {
            if access.is_scan_risk() {
                let (message, scope_note): (String, Option<&'static str>) = match access {
                    AccessFact::FullScan { path } => (
                        format!(
                            "the plan selects a full scan path at this node ({path}); \
                             a scan path alone does not mean the query must be slow"
                        ),
                        None,
                    ),
                    AccessFact::ReadPath { path } => (
                        format!(
                            "the plan selects a scan/read path at this node ({path}); \
                             the evidence does not establish a full-input read"
                        ),
                        None,
                    ),
                    AccessFact::PartitionBound { .. } => (
                        "the plan reports an unpruned partition range at compile time; \
                         this is an upper bound on the runtime read, not the actual amount read"
                            .to_string(),
                        Some("compile_time_upper_bound"),
                    ),
                    AccessFact::IndexPath { .. } => continue,
                };
                let mut params = Params::new();
                params.insert("access".to_string(), access_label(access).into());
                if let Some(note) = scope_note {
                    params.insert("scope".to_string(), note.into());
                }
                findings.push(PlanFinding {
                    rule: "PLAN.001",
                    message,
                    node_id: Some(node.node_id.clone()),
                    params,
                });
            }
        }
        // PLAN.002：候选索引非空且已选索引为空（同节点共同证明）。
        if !node.candidate_indexes.is_empty() && node.selected_index.is_none() {
            let mut params = Params::new();
            params.insert(
                "candidate_count".to_string(),
                (node.candidate_indexes.len() as i64).into(),
            );
            findings.push(PlanFinding {
                rule: "PLAN.002",
                message: format!(
                    "the plan lists {} candidate indexes but selects none at this node; \
                     this is a plan fact for this execution, not a verdict on schema design",
                    node.candidate_indexes.len()
                ),
                node_id: Some(node.node_id.clone()),
                params,
            });
        }
        // PLAN.003：同节点估算与实际行数按配置阈值比较。
        if let (Some(est), Some(act)) = (&node.estimated_rows, &node.actual_rows) {
            if let Some(min_ratio) = ctx.plan003_ratio_min {
                if let Some(ratio) = deviation_ratio(est, act) {
                    if ratio >= min_ratio as u128 {
                        let mut params = Params::new();
                        params.insert("estimated_rows".to_string(), est.clone().into());
                        params.insert("actual_rows".to_string(), act.clone().into());
                        params.insert("threshold".to_string(), (min_ratio as i64).into());
                        findings.push(PlanFinding {
                            rule: "PLAN.003",
                            message: format!(
                                "estimated rows ({est}) and actual rows ({act}) at this node \
                                 deviate by at least the configured ratio ({min_ratio})"
                            ),
                            node_id: Some(node.node_id.clone()),
                            params,
                        });
                    }
                }
            }
        }
        // PLAN.004：显式 spill 且数值大于零。
        if node.spill_positive() {
            let mut params = Params::new();
            if let Some(spill) = &node.spill_events {
                params.insert("spill_events".to_string(), spill.clone().into());
            }
            findings.push(PlanFinding {
                rule: "PLAN.004",
                message: "the plan reports an explicit disk spill with a positive quantity"
                    .to_string(),
                node_id: Some(node.node_id.clone()),
                params,
            });
        }
        // PLAN.005：优化器 missing-index 建议只转述存在性与来源。
        if let Some(hint) = &node.hint {
            let mut params = Params::new();
            params.insert("source".to_string(), "optimizer".into());
            params.insert("columns".to_string(), (hint.columns as i64).into());
            findings.push(PlanFinding {
                rule: "PLAN.005",
                message: "the input plan carries a missing-index recommendation from the \
                          database optimizer; this is relayed as-is, not a liannu recommendation"
                    .to_string(),
                node_id: Some(node.node_id.clone()),
                params,
            });
        }
    }
    findings
}

fn access_label(access: &AccessFact) -> &'static str {
    access.label()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- plan_rules：每个编号至少一条命中与一条放行（018 任务 1.4） ----------

    fn ctx<'a>(nodes: &'a [PlanNode], threshold: Option<u64>) -> RuleContext<'a> {
        RuleContext {
            nodes,
            plan003_ratio_min: threshold,
        }
    }

    fn param_str<'a>(f: &'a crate::explain::PlanFinding, key: &str) -> Option<&'a str> {
        match f.params.get(key) {
            Some(crate::report::ParamValue::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    #[test]
    fn plan_rules_001_hits_full_scan_and_passes_on_index_path() {
        let nodes = vec![
            PlanNode {
                node_id: "n0".into(),
                operator: "Table Scan".into(),
                access: Some(AccessFact::FullScan {
                    path: "Table Scan".into(),
                }),
                ..Default::default()
            },
            PlanNode {
                node_id: "n1".into(),
                operator: "Index Seek".into(),
                access: Some(AccessFact::IndexPath {
                    path: "Index Seek".into(),
                }),
                ..Default::default()
            },
        ];
        let findings = evaluate(&ctx(&nodes, None));
        // 命中：全表扫描节点；放行：索引查找节点不触发。
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].rule, "PLAN.001");
        assert_eq!(findings[0].node_id.as_deref(), Some("n0"));
        assert!(findings[0]
            .message
            .contains("does not mean the query must be slow"));
    }

    #[test]
    fn plan_rules_001_partition_bound_words_only_upper_bound() {
        // 编译期分区上界：不得声称运行时实际读取量。
        let nodes = vec![PlanNode {
            node_id: "s0".into(),
            operator: "TableScan".into(),
            access: Some(AccessFact::PartitionBound {
                assigned: "100".into(),
                total: "100".into(),
            }),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&nodes, None));
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("upper bound"), "{findings:?}");
        assert!(findings[0].message.contains("not the actual amount read"));
        assert_eq!(
            param_str(&findings[0], "scope"),
            Some("compile_time_upper_bound")
        );
    }

    #[test]
    fn plan_rules_002_needs_candidates_nonempty_and_selected_empty() {
        // 命中：possible_keys 非空 + key 为空。
        let hit = vec![PlanNode {
            node_id: "t0".into(),
            operator: "table".into(),
            candidate_indexes: vec!["k1".into(), "k2".into()],
            selected_index: None,
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&hit, None));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "PLAN.002");
        assert_eq!(
            findings[0].params.get("candidate_count"),
            Some(&crate::report::ParamValue::Int(2))
        );
        // 放行 1：已选中候选之一。
        let selected = vec![PlanNode {
            candidate_indexes: vec!["k1".into()],
            selected_index: Some("k1".into()),
            ..hit[0].clone()
        }];
        assert!(evaluate(&ctx(&selected, None)).is_empty());
        // 放行 2：无候选字段（如 PostgreSQL Seq Scan 反推禁用）。
        let no_candidates = vec![PlanNode {
            node_id: "p0".into(),
            operator: "Seq Scan".into(),
            access: Some(AccessFact::FullScan {
                path: "Seq Scan".into(),
            }),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&no_candidates, None));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "PLAN.001", "只报扫描路径，不推索引失效");
    }

    #[test]
    fn plan_rules_003_requires_threshold_and_same_node_pair() {
        // 命中：est=10、act=200，阈值 10 倍（200/10=20 ≥ 10）。
        let hit = vec![PlanNode {
            node_id: "n0".into(),
            operator: "Seq Scan".into(),
            estimated_rows: Some("10".into()),
            actual_rows: Some("200".into()),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&hit, Some(10)));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "PLAN.003");
        assert_eq!(param_str(&findings[0], "estimated_rows"), Some("10"));
        assert_eq!(param_str(&findings[0], "actual_rows"), Some("200"));
        // 放行 1：未配置阈值 → 不判（skipped 由报告层标注）。
        assert!(evaluate(&ctx(&hit, None)).is_empty());
        // 放行 2：偏差在阈值内。
        let small = vec![PlanNode {
            estimated_rows: Some("100".into()),
            actual_rows: Some("105".into()),
            ..hit[0].clone()
        }];
        assert!(evaluate(&ctx(&small, Some(10))).is_empty());
        // 反方向偏差同样按 max/min 比较（est=1000、act=100 → 10 倍命中）。
        let reverse = vec![PlanNode {
            estimated_rows: Some("1000".into()),
            actual_rows: Some("100".into()),
            ..hit[0].clone()
        }];
        let findings = evaluate(&ctx(&reverse, Some(10)));
        assert_eq!(findings.len(), 1);
        // 实际行为零行：无限偏差命中（est=10、act=0）。
        let zero = vec![PlanNode {
            estimated_rows: Some("10".into()),
            actual_rows: Some("0".into()),
            ..hit[0].clone()
        }];
        assert_eq!(evaluate(&ctx(&zero, Some(10))).len(), 1);
    }

    #[test]
    fn plan_rules_004_needs_positive_spill() {
        let hit = vec![PlanNode {
            node_id: "n0".into(),
            operator: "Sort".into(),
            spill_events: Some("4096".into()),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&hit, None));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "PLAN.004");
        assert_eq!(param_str(&findings[0], "spill_events"), Some("4096"));
        // 放行：零值或无字段不触发。
        let zero = vec![PlanNode {
            spill_events: Some("0".into()),
            ..hit[0].clone()
        }];
        assert!(evaluate(&ctx(&zero, None)).is_empty());
        let none = vec![PlanNode {
            node_id: "n1".into(),
            operator: "Sort".into(),
            ..Default::default()
        }];
        assert!(evaluate(&ctx(&none, None)).is_empty());
    }

    #[test]
    fn plan_rules_005_relays_optimizer_hint_with_source() {
        let hit = vec![PlanNode {
            node_id: "s0".into(),
            operator: "StmtSimple".into(),
            hint: Some(super::super::model::OptimizerHint {
                columns: 3,
                has_object: true,
            }),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&hit, None));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "PLAN.005");
        assert_eq!(param_str(&findings[0], "source"), Some("optimizer"));
        // 放行：无建议不触发。
        let none = vec![PlanNode {
            node_id: "s1".into(),
            operator: "StmtSimple".into(),
            ..Default::default()
        }];
        assert!(evaluate(&ctx(&none, None)).is_empty());
    }

    #[test]
    fn plan_rules_rows_must_be_integer_valued_to_pair() {
        // 全零小数形式（"100.0"）可可靠配对并命中。
        let zero_frac = vec![PlanNode {
            node_id: "n0".into(),
            operator: "Scan".into(),
            estimated_rows: Some("10.0".into()),
            actual_rows: Some("200.0".into()),
            ..Default::default()
        }];
        let findings = evaluate(&ctx(&zero_frac, Some(10)));
        assert_eq!(findings.len(), 1, "{findings:?}");
        // 非整数行数（成本样的小数）不可靠配对：不判，也不臆测。
        let frac = vec![PlanNode {
            node_id: "n0".into(),
            operator: "Scan".into(),
            estimated_rows: Some("10.5".into()),
            actual_rows: Some("210.0".into()),
            ..Default::default()
        }];
        assert!(evaluate(&ctx(&frac, Some(10))).is_empty());
    }
}
