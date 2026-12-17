//! 计划树规范事实模型（018）：适配器把源格式映射成有限的公共事实，
//! 规则只消费这些带来源的事实，不分支解析器类型。
//!
//! 序列化确定性（红线 3/5）：数值一律十进制字符串（源字面量保真，禁止浮点舍入），
//! 报告里的节点事实不携带对象名与谓词文本（只出节点 ID、操作符标签、结构化指标）。

use serde::Serialize;

/// 十进制数值（源字面量保真）。适配器从 JSON 数字（serde_json `arbitrary_precision`
/// 保原始字面量）或文本计划里截取，不做任何数值转换。
pub(crate) type Dec = String;

/// 从 JSON 值取十进制字面量（数字直取；字符串数字也接受——文本投影形态常用）。
pub(crate) fn dec_from_json(v: &serde_json::Value) -> Option<Dec> {
    match v {
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        _ => None,
    }
}

/// 从 JSON 值取整数（loops、计数等整数量；非整数或负数按无证据处理）。
pub(crate) fn int_from_json(v: &serde_json::Value) -> Option<i64> {
    match v {
        serde_json::Value::Number(n) => n.as_i64(),
        serde_json::Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

/// 访问路径事实（适配器证明；规则按变体决定 PLAN.001 的措辞）。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AccessFact {
    /// 计划明确选择的全表/顺序扫描路径（`path` = 源操作符标签）。
    FullScan { path: String },
    /// 读取路径（列存/分析仓库的读取节点、索引扫描节点等）：
    /// 证明访问路径但不证明全量读取；措辞不含「全表」。
    ReadPath { path: String },
    /// 编译期分区剪枝上界（assigned/total 相等时也只报上界，不称运行时实际读取量）。
    PartitionBound { assigned: Dec, total: Dec },
    /// 索引查找路径（seek/lookup；非扫描风险，只作节点事实）。
    IndexPath { path: String },
}

/// 优化器建议（PLAN.005 只转述存在性与来源，不展开对象/列名——报告不回显标识符）。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OptimizerHint {
    /// 建议涉及的列数（MISSING INDEX 建议的列清单长度）。
    pub columns: usize,
    /// 是否指明了目标对象（表名本身不回显）。
    pub has_object: bool,
}

/// 适配器产出的单个计划节点事实（内部形态；报告只投影出可核实子集）。
#[derive(Debug, Clone, Default)]
pub(crate) struct PlanNode {
    /// 源节点 ID（源格式自带；没有的格式由适配器按深度优先路径稳定编号）。
    pub node_id: String,
    /// 原操作符标签（保留原文；未知节点也是原文标签）。
    pub operator: String,
    pub access: Option<AccessFact>,
    /// 候选索引集合（非空且无已选索引 → PLAN.002；名字不出报告）。
    pub candidate_indexes: Vec<String>,
    pub selected_index: Option<String>,
    pub estimated_rows: Option<Dec>,
    pub actual_rows: Option<Dec>,
    pub loops: Option<i64>,
    pub cost: Option<Dec>,
    pub actual_time_ms: Option<Dec>,
    pub partitions_assigned: Option<Dec>,
    pub partitions_total: Option<Dec>,
    /// 显式 spill 量（字节/行/页/次数——单位随格式；大于零才触发 PLAN.004）。
    pub spill_events: Option<Dec>,
    pub hint: Option<OptimizerHint>,
    /// 轮廓不认识的节点（保留原标签，完整度降为 partial）。
    pub unknown: bool,
}

impl PlanNode {
    /// 报告投影（脱敏：只出结构化指标，不出对象名与候选索引清单）。
    pub(crate) fn to_report_fact(&self) -> PlanNodeFact {
        PlanNodeFact {
            node_id: self.node_id.clone(),
            operator: self.operator.clone(),
            access: self.access.as_ref().map(|a| a.label()),
            estimated_rows: self.estimated_rows.clone(),
            actual_rows: self.actual_rows.clone(),
            loops: self.loops,
            cost: self.cost.clone(),
            actual_time_ms: self.actual_time_ms.clone(),
            partitions_assigned: self.partitions_assigned.clone(),
            partitions_total: self.partitions_total.clone(),
            spill_events: self.spill_events.clone(),
            candidate_index_count: if self.candidate_indexes.is_empty() {
                None
            } else {
                Some(self.candidate_indexes.len() as i64)
            },
            selected_index: if self.selected_index.is_some() {
                Some(true)
            } else {
                None
            },
            hint_columns: self.hint.as_ref().map(|h| h.columns as i64),
            unknown: if self.unknown { Some(true) } else { None },
        }
    }

    /// spill 数值是否大于零（十进制比较；非数字字面量视作无证据）。
    pub(crate) fn spill_positive(&self) -> bool {
        match &self.spill_events {
            Some(d) => d.trim().parse::<f64>().map(|v| v > 0.0).unwrap_or(false),
            None => false,
        }
    }
}

impl AccessFact {
    /// 节点事实里的访问路径类别词（稳定值，规格与回放共用）。
    pub(crate) fn label(&self) -> &'static str {
        match self {
            AccessFact::FullScan { .. } => "full_scan",
            AccessFact::ReadPath { .. } => "read_path",
            AccessFact::PartitionBound { .. } => "partition_upper_bound",
            AccessFact::IndexPath { .. } => "index_path",
        }
    }

    /// PLAN.001 是否以此事实为证据：全表/顺序扫描、读取路径与编译期分区上界算；
    /// 索引查找路径不算扫描风险。
    pub(crate) fn is_scan_risk(&self) -> bool {
        matches!(
            self,
            AccessFact::FullScan { .. }
                | AccessFact::ReadPath { .. }
                | AccessFact::PartitionBound { .. }
        )
    }
}

/// 节点事实的报告形态（脱敏投影；字段顺序=声明顺序，缺省字段省略）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PlanNodeFact {
    pub node_id: String,
    pub operator: String,
    /// 访问路径类别（`full_scan` / `read_path` / `partition_upper_bound` / `index_path`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_rows: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_rows: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loops: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_time_ms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partitions_assigned: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partitions_total: Option<String>,
    /// 显式 spill 量（源单位保真；未提供则省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spill_events: Option<String>,
    /// 候选索引个数（清单本身不回显）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_index_count: Option<i64>,
    /// 已选索引存在（true；名字不回显）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_index: Option<bool>,
    /// 优化器建议的列数（建议对象名不回显；018 PLAN.005）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint_columns: Option<i64>,
    /// 轮廓不认识的节点（保留原标签）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<bool>,
}

/// 节点数与深度预算（适配器构造树时逐节点消耗；超限返回 ERROR 错误码）。
pub(crate) struct Budget {
    nodes_left: usize,
    max_depth: usize,
}

impl Budget {
    pub(crate) fn new(max_nodes: usize, max_depth: usize) -> Self {
        Self {
            nodes_left: max_nodes,
            max_depth,
        }
    }

    /// 进入一层子树：深度超限即拒（防栈深失控）。
    pub(crate) fn enter(&mut self, depth: usize) -> Result<(), super::PlanError> {
        if depth > self.max_depth {
            return Err(super::PlanError {
                code: super::PlanErrorCode::PlanDepthExceeded,
                message: format!(
                    "plan nesting exceeds the configured depth limit ({})",
                    self.max_depth
                ),
            });
        }
        Ok(())
    }

    /// 配置的深度上限（XML 预门控用）。
    pub(crate) fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// 消耗一个节点名额：超限即拒。
    pub(crate) fn take(&mut self) -> Result<(), super::PlanError> {
        if self.nodes_left == 0 {
            return Err(super::PlanError {
                code: super::PlanErrorCode::PlanNodeLimitExceeded,
                message: "plan node count exceeds the configured node limit".to_string(),
            });
        }
        self.nodes_left -= 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- plan_model：十进制保真、未知节点与三类超限（018 任务 1.2） ----------

    #[test]
    fn plan_model_decimal_strings_keep_source_literals() {
        // JSON 数字按原始字面量取（arbitrary_precision）：1.50 不折算成 1.5。
        let v: serde_json::Value = serde_json::from_str("1.50").expect("num");
        assert_eq!(dec_from_json(&v), Some("1.50".to_string()));
        // 字符串数字形态（文本投影常用）也按字面量保真。
        let s = serde_json::Value::String(" 298.31 ".to_string());
        assert_eq!(dec_from_json(&s), Some("298.31".to_string()));
        // 整数与字符串整数都按 i64 取。
        let big: serde_json::Value = serde_json::from_str("123456789012345").expect("int");
        assert_eq!(int_from_json(&big), Some(123_456_789_012_345));
        assert_eq!(
            int_from_json(&serde_json::Value::String("7".to_string())),
            Some(7)
        );
        // 小数不冒充整数：loops 只收整数值。
        let frac: serde_json::Value = serde_json::from_str("1.5").expect("frac");
        assert_eq!(int_from_json(&frac), None);
    }

    #[test]
    fn plan_model_node_fact_hides_identifiers() {
        // 报告投影不带对象名与候选索引清单：只出个数与「已选索引存在」。
        let mut node = PlanNode {
            node_id: "n3".to_string(),
            operator: "Seq Scan".to_string(),
            candidate_indexes: vec!["idx_a".into(), "idx_b".into()],
            selected_index: None,
            estimated_rows: Some("100".to_string()),
            ..Default::default()
        };
        let fact = node.to_report_fact();
        let text = serde_json::to_string(&fact).expect("serialize");
        assert!(!text.contains("idx_a") && !text.contains("idx_b"), "{text}");
        assert!(text.contains("\"candidate_index_count\":2"), "{text}");
        assert!(!text.contains("\"selected_index\""), "{text}");
        // 有已选索引时出现 true 布尔位。
        node.selected_index = Some("idx_a".into());
        let fact = node.to_report_fact();
        let text = serde_json::to_string(&fact).expect("serialize");
        assert!(text.contains("\"selected_index\":true"), "{text}");
    }

    #[test]
    fn plan_model_unknown_node_is_marked() {
        let node = PlanNode {
            node_id: "n1".to_string(),
            operator: "Custom Op".to_string(),
            unknown: true,
            ..Default::default()
        };
        let fact = node.to_report_fact();
        assert_eq!(fact.unknown, Some(true));
        assert_eq!(fact.operator, "Custom Op");
    }

    #[test]
    fn plan_model_budget_rejects_depth_and_nodes() {
        let mut budget = Budget::new(2, 3);
        // 节点名额用尽即拒。
        budget.take().expect("first");
        budget.take().expect("second");
        let err = budget.take().expect_err("third exceeds");
        assert_eq!(err.code, super::super::PlanErrorCode::PlanNodeLimitExceeded);
        // 深度超限即拒（0 基深度，max_depth=3 允许 0..=3 四层）。
        let mut budget = Budget::new(100, 3);
        for depth in 0..=3 {
            budget.enter(depth).expect("within depth");
        }
        let err = budget.enter(4).expect_err("depth exceeded");
        assert_eq!(err.code, super::super::PlanErrorCode::PlanDepthExceeded);
    }

    #[test]
    fn plan_model_spill_positive_needs_positive_number() {
        let mut node = PlanNode::default();
        assert!(!node.spill_positive(), "无 spill 字段不触发");
        node.spill_events = Some("0".to_string());
        assert!(!node.spill_positive(), "零值不触发");
        node.spill_events = Some("1.5e3".to_string());
        assert!(node.spill_positive(), "正数（科学计数）触发");
        node.spill_events = Some("4096".to_string());
        assert!(node.spill_positive());
        node.spill_events = Some("n/a".to_string());
        assert!(!node.spill_positive(), "非数字字面量按无证据处理");
    }
}
