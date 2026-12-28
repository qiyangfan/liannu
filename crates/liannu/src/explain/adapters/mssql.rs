//! SQL Server 计划适配器（018 research）：Showplan XML（`SET SHOWPLAN_XML`
//! 估算计划与实际 Showplan XML；schema 版本从 XML 属性读取）。
//!
//! 证据：`PhysicalOp="Table Scan"`（堆/表扫描）、`Index Scan`/`Index Seek` 分开
//! 标记；实际计划带 `ActualRows`；`MissingIndexes` 是优化器建议（PLAN.005）；
//! `SpillToTempDb` 类警告是显式 spill 证据（PLAN.004）。

use super::malformed;
use crate::explain::model::{self, Budget, OptimizerHint, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError};

/// 收集 RelOp 节点事实：显式栈迭代，不递归。每个元素出栈时消耗深度预算，
/// XML 嵌套深度受 `PlanLimits.max_depth` 约束，超深载荷按 PLAN_DEPTH_EXCEEDED
/// 拒绝——16 MiB 限额内的任意深嵌套都不会打爆栈（回归：曾按 enter(0) 无界
/// 递归）。子元素逆序压栈使弹出序 = 文档序，与旧递归的 DFS 前序逐节点一致，
/// MissingIndexes/Spill「挂到最近一个已产出节点」的归属语义不变。
fn collect_relops(
    root: roxmltree::Node<'_, '_>,
    budget: &mut Budget,
    nodes: &mut Vec<PlanNode>,
) -> Result<(), PlanError> {
    let mut stack = vec![(root, 0usize)];
    while let Some((node, depth)) = stack.pop() {
        budget.enter(depth)?;
        if !is_tag(node, "RelOp") {
            // MissingIndexes：优化器建议（PLAN.005）。
            if is_tag(node, "MissingIndexes") {
                let columns = node
                    .descendants()
                    .filter(|d: &roxmltree::Node| is_tag(*d, "Column"))
                    .count();
                let has_object = node.descendants().any(|d| is_tag(d, "MissingIndex"));
                if let Some(last) = nodes.last_mut() {
                    last.hint = Some(OptimizerHint {
                        columns,
                        has_object,
                    });
                }
            }
            // spill 警告（SpillToTempDb / SpillWarnings）：显式 spill 事件（PLAN.004）。
            if is_tag(node, "SpillToTempDb") || is_tag(node, "SpillWarnings") {
                let occurred = node
                    .attributes()
                    .any(|a| a.name() == "SpillOccurred" && matches!(a.value(), "true" | "1"))
                    || is_tag(node, "SpillToTempDb");
                if occurred {
                    if let Some(last) = nodes.last_mut() {
                        last.spill_events = Some("1".to_string());
                    }
                }
            }
        } else {
            budget.take()?;
            let physical_op = node.attribute("PhysicalOp").unwrap_or_default().to_string();
            let node_id = node
                .attribute("NodeId")
                .map(String::from)
                .unwrap_or_default();
            let access = match physical_op.as_str() {
                "Table Scan" | "Clustered Index Scan" | "Columnstore Index Scan" => {
                    Some(model::AccessFact::FullScan {
                        path: physical_op.clone(),
                    })
                }
                "Index Scan" | "RID Lookup" => Some(model::AccessFact::ReadPath {
                    path: physical_op.clone(),
                }),
                "Index Seek" | "Clustered Index Seek" => Some(model::AccessFact::IndexPath {
                    path: physical_op.clone(),
                }),
                _ => None,
            };
            let mut fact = PlanNode {
                node_id,
                operator: physical_op.clone(),
                access,
                estimated_rows: node.attribute("EstimateRows").map(String::from),
                cost: node
                    .attribute("EstimatedTotalSubtreeCost")
                    .map(String::from),
                unknown: physical_op.is_empty(),
                ..Default::default()
            };
            // 实际计划：RunTimeInformation 里的 ActualRows / ActualElapsedms。
            // 只从直属子树取（RelOp > RunTimeInformation > RunTimeCountersPerThread）：
            // 全子树扫描会把嵌套内层 RelOp 的实际行数误挂到外层（回归修复）。
            for run in node
                .children()
                .filter(|c: &roxmltree::Node| is_tag(*c, "RunTimeInformation"))
            {
                for info in run
                    .children()
                    .filter(|c: &roxmltree::Node| is_tag(*c, "RunTimeCountersPerThread"))
                {
                    if let Some(actual) = info.attribute("ActualRows") {
                        fact.actual_rows = Some(actual.to_string());
                    }
                    if let Some(elapsed) = info.attribute("ActualElapsedms") {
                        fact.actual_time_ms = Some(elapsed.to_string());
                    }
                }
            }
            nodes.push(fact);
        }
        // 子元素逆序压栈：LIFO 弹出即文档序（DFS 前序不变）。
        let children: Vec<_> = node.children().collect();
        for child in children.into_iter().rev() {
            stack.push((child, depth + 1));
        }
    }
    Ok(())
}

/// 命名空间安全的标签比较（Showplan XML 有默认 xmlns；
/// roxmltree 的 `has_tag_name("X")` 不匹配带命名空间的元素）。
fn is_tag(node: roxmltree::Node<'_, '_>, name: &str) -> bool {
    node.tag_name().name() == name
}

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let doc = super::parse_xml(payload, budget)?;
    let root = doc.root_element();
    if !is_tag(root, "ShowPlanXML") {
        return Err(malformed("root element must be ShowPlanXML"));
    }
    let mut nodes = Vec::new();
    collect_relops(root, budget, &mut nodes)?;
    if nodes.is_empty() {
        return Err(malformed("no RelOp elements found"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "mssql-showplan-xml",
    dialect: "mssql",
    kind_evidence: None,
    capability: rules::RuleCapability {
        paired_estimated_actual: true,
        explicit_spill: true,
        optimizer_hints: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("13.0"),
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_mssql_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str, source: PlanSourceKind) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "mssql".into(),
            format_id: "mssql-showplan-xml".into(),
            product_version: Some("16.0".into()),
            source_kind: source,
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
    fn plan_mssql_estimated_showplan_reports_scan_and_hint() {
        let xml = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.561" Build="16.0.1000.6">
<BatchSequence><Batch><Statements>
<StmtSimple StatementText="SELECT 1" StatementEstRows="100">
<QueryPlan DegreeOfParallelism="1">
<RelOp NodeId="0" PhysicalOp="Select" LogicalOp="Sequence Project" EstimateRows="100" EstimatedTotalSubtreeCost="0.13">
<OutputList /></RelOp>
<MissingIndexes>
<MissingIndexGroup Impact="91.64">
<MissingIndex Database="[db]" Schema="[s]" Table="[t]">
<ColumnGroup Usage="EQUALITY"><Column Name="[a]" ColumnsetId="1" /></ColumnGroup>
<ColumnGroup Usage="INCLUDE"><Column Name="[b]" /></ColumnGroup>
</MissingIndex></MissingIndexGroup></MissingIndexes>
</QueryPlan></StmtSimple>
<StmtSimple StatementText="SELECT 2" StatementEstRows="2">
<QueryPlan><RelOp NodeId="1" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="2" EstimatedTotalSubtreeCost="0.0326">
<TableScan /></RelOp></QueryPlan>
</StmtSimple>
</Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let report = run(xml, PlanSourceKind::Estimated);
        // Table Scan → PLAN.001；MissingIndexes → PLAN.005（建议来自优化器）。
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        let hint_finding = report
            .findings
            .iter()
            .find(|f| f.rule == "PLAN.005")
            .expect("PLAN.005");
        assert_eq!(param_str(hint_finding, "source"), Some("optimizer"));
        assert_eq!(
            hint_finding.params.get("columns"),
            Some(&crate::report::ParamValue::Int(2))
        );
        // 节点事实：Table Scan 保留原标签；估算行数来自 EstimateRows。
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator == "Table Scan")
            .expect("scan");
        assert_eq!(scan.access, Some("full_scan"));
        assert_eq!(scan.estimated_rows.as_deref(), Some("2"));
        // 索引引用等标识符不回显。
        let text = report.to_canonical_json();
        assert!(!text.contains("[t]") && !text.contains("[a]"), "{text}");
    }

    #[test]
    fn plan_mssql_actual_showplan_and_spill() {
        let xml = r#"<ShowPlanXML Version="1.561" Build="16.0.1000.6">
<BatchSequence><Batch><Statements>
<StmtSimple StatementText="SELECT 3" StatementEstRows="10">
<QueryPlan>
<RelOp NodeId="0" PhysicalOp="Sort" LogicalOp="Sort" EstimateRows="10" EstimatedTotalSubtreeCost="0.5">
<RunTimeInformation>
<RunTimeCountersPerThread ActualRows="200" ActualElapsedms="12" ActualEndOfScans="1" />
</RunTimeInformation>
<Warnings><SpillToTempDb SpillOccurred="true" SpillMemoryLevel="1" /></Warnings>
</RelOp></QueryPlan></StmtSimple>
</Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let report = run(xml, PlanSourceKind::Actual);
        // 估算与实际行数都保留在同一节点（PLAN.003 配对证据）。
        let sort = report
            .nodes
            .iter()
            .find(|n| n.operator == "Sort")
            .expect("sort");
        assert_eq!(sort.estimated_rows.as_deref(), Some("10"));
        assert_eq!(sort.actual_rows.as_deref(), Some("200"));
        assert_eq!(sort.actual_time_ms.as_deref(), Some("12"));
        // SpillToTempDb = 显式 spill → PLAN.004。
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.004"));
        // 来源声明（actual）在 Showplan 携带 ActualRows 时可信度仍标为调用方声明：
        // 格式本身不区分估算/实际轮廓（kind_evidence=None）。
        assert!(!report.source_verified);
    }

    #[test]
    fn plan_mssql_deep_nesting_is_depth_error_not_crash() {
        let depth = 300;
        // 回归：collect_relops 曾按 enter(0) 无界递归——16 MiB 限额内的深嵌套
        // XML（每层 RelOp+物理算子元素）会打爆栈。现在超深按 PLAN_DEPTH_EXCEEDED
        // 的 ERROR 报告拒绝。

        let mut xml =
            String::from("<ShowPlanXML><BatchSequence><Batch><Statements><StmtSimple><QueryPlan>");
        for i in 0..depth {
            xml.push_str(&format!(
                "<RelOp NodeId=\"{i}\" PhysicalOp=\"Nested Loops\"><NestedLoops>"
            ));
        }
        xml.push_str("<RelOp NodeId=\"leaf\" PhysicalOp=\"Table Scan\"><TableScan /></RelOp>");
        for _ in 0..depth {
            xml.push_str("</NestedLoops></RelOp>");
        }
        xml.push_str(
            "</QueryPlan></StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>",
        );
        let report = run(&xml, PlanSourceKind::Estimated);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanDepthExceeded),
            "超深嵌套必须按深度超限拒绝: {:?}",
            report.status
        );
    }

    #[test]
    fn plan_mssql_runtime_counters_bind_to_own_relop_only() {
        // 回归：曾用全子树扫描找 RunTimeCountersPerThread——外层 RelOp 会把
        // 嵌套内层的实际行数误挂到自己头上。实际统计只属于带该直属子元素的节点。
        let xml = r#"<ShowPlanXML><BatchSequence><Batch><Statements>
<StmtSimple StatementText="SELECT 1"><QueryPlan>
<RelOp NodeId="0" PhysicalOp="Nested Loops" EstimateRows="10">
  <NestedLoops>
    <RelOp NodeId="1" PhysicalOp="Table Scan" EstimateRows="10">
      <RunTimeInformation><RunTimeCountersPerThread ActualRows="200" ActualElapsedms="12" /></RunTimeInformation>
      <TableScan />
    </RelOp>
  </NestedLoops>
</RelOp>
</QueryPlan></StmtSimple>
</Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let report = run(xml, PlanSourceKind::Actual);
        let outer = report
            .nodes
            .iter()
            .find(|n| n.node_id == "0")
            .expect("outer");
        let inner = report
            .nodes
            .iter()
            .find(|n| n.node_id == "1")
            .expect("inner");
        assert_eq!(outer.actual_rows, None, "外层不得继承内层实际行数");
        assert_eq!(inner.actual_rows.as_deref(), Some("200"));
        assert_eq!(inner.actual_time_ms.as_deref(), Some("12"));
    }

    #[test]
    fn plan_mssql_non_showplan_rejected() {
        let report = run("<OtherRoot/>", PlanSourceKind::Estimated);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
        let report = run("not xml at all", PlanSourceKind::Estimated);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_mssql_index_scan_rid_lookup_and_seek_paths() {
        // 杀: mssql.rs:65:17 delete match arm "Index Scan" | "RID Lookup" in collect_relops
        // 杀: mssql.rs:68:17 delete match arm "Index Seek" | "Clustered Index Seek" in collect_relops
        // 删除臂落入 `_ => None`：Index Scan/RID Lookup 丢 ReadPath（65）、
        // Index Seek/Clustered Index Seek 丢 IndexPath（68）。必须断言 access 本身——
        // 只看 findings 杀不动 68（access=None 同样不触发 PLAN.001，放行断言会假绿）。
        let xml = r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.561" Build="16.0.1000.6">
<BatchSequence><Batch><Statements>
<StmtSimple StatementText="SELECT 1" StatementEstRows="10">
<QueryPlan DegreeOfParallelism="1">
<RelOp NodeId="0" PhysicalOp="Index Scan" LogicalOp="Index Scan" EstimateRows="10" EstimatedTotalSubtreeCost="0.1"><OutputList /></RelOp>
<RelOp NodeId="1" PhysicalOp="RID Lookup" LogicalOp="RID Lookup" EstimateRows="1" EstimatedTotalSubtreeCost="0.02"><OutputList /></RelOp>
<RelOp NodeId="2" PhysicalOp="Index Seek" LogicalOp="Index Seek" EstimateRows="1" EstimatedTotalSubtreeCost="0.01"><OutputList /></RelOp>
<RelOp NodeId="3" PhysicalOp="Clustered Index Seek" LogicalOp="Clustered Index Seek" EstimateRows="1" EstimatedTotalSubtreeCost="0.01"><OutputList /></RelOp>
</QueryPlan></StmtSimple>
</Statements></Batch></BatchSequence></ShowPlanXML>"#;
        let report = run(xml, PlanSourceKind::Estimated);
        let access_of = |id: &str| {
            report
                .nodes
                .iter()
                .find(|n| n.node_id == id)
                .unwrap_or_else(|| panic!("RelOp {id}: {report:?}"))
                .access
        };
        assert_eq!(access_of("0"), Some("read_path"), "Index Scan: {report:?}");
        assert_eq!(access_of("1"), Some("read_path"), "RID Lookup: {report:?}");
        assert_eq!(access_of("2"), Some("index_path"), "Index Seek: {report:?}");
        assert_eq!(
            access_of("3"),
            Some("index_path"),
            "Clustered Index Seek: {report:?}"
        );
        assert!(
            report.findings.iter().any(|f| f.rule == "PLAN.001"),
            "ReadPath 是扫描风险: {report:?}"
        );
        // 变异（65: delete arm）：node0/1 → None；变异（68: delete arm）：node2/3 → None
    }
}
