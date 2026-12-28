//! Spark 计划适配器（018 research）：`EXPLAIN FORMATTED`/`EXTENDED`/`COST`
//! 的文本输出。逻辑计划、优化逻辑计划与物理计划是不同阶段；扫描与 shuffle
//! 风险只从物理计划节点报告（逻辑计划节点保留为普通事实，不映射物理操作）。

//! 与 databricks.rs 的复制关系（有明文背书的防御性复制）：循环骨架逐行同构，
//! 但三处行为差异是本轮廓的有意口径——段头用 `== "Physical Plan =="`（精确
//! 比较，Spark EXPLAIN 无 Photon 段）、操作符识别用整段前缀匹配、物理段不
//! 要求命中已识别算子。databricks.rs 文件头有三处差异的完整说明。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 段头（`== Physical Plan ==` 等）；段的算子只在物理段计为物理节点。
fn section_of(line: &str) -> Option<&'static str> {
    const SECTIONS: &[&str] = &[
        "== Parsed Logical Plan ==",
        "== Analyzed Logical Plan ==",
        "== Optimized Logical Plan ==",
        "== Physical Plan ==",
    ];
    SECTIONS.iter().find(|name| line.contains(*name)).copied()
}

/// 物理段里识别的算子；未识别的保留原标签标 unknown。
const PHYSICAL_OPERATORS: &[&str] = &[
    "FileScan",
    "BatchScan",
    "InMemoryTableScan",
    "HiveTableScan",
    "V2ScanRelation",
    "Scan",
    "Project",
    "Filter",
    "HashAggregate",
    "SortAggregate",
    "ObjectHashAggregate",
    "Exchange",
    "BroadcastExchange",
    "ShuffleQueryStage",
    "BroadcastQueryStage",
    "SortMergeJoin",
    "BroadcastHashJoin",
    "ShuffledHashJoin",
    "BroadcastNestedLoopJoin",
    "CartesianProduct",
    "Sort",
    "Union",
    "Window",
    "TakeOrderedAndProject",
    "Generate",
    "Expand",
    "HashPartition",
    "ColumnPruning",
    "InputAdapter",
    "WholeStageCodegen",
    "AdaptiveSparkPlan",
    "AQEShuffleRead",
    "Coalesce",
    "CollectLimit",
];

pub(super) fn parse(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let mut nodes = Vec::new();
    let mut in_physical = false;
    let mut has_any_physical = false;
    let mut id_seq = 0usize;
    for line in payload.lines() {
        if let Some(section) = section_of(line) {
            in_physical = section == "== Physical Plan ==";
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('[') {
            // 统计说明行不是算子节点本体。
            continue;
        }
        // 缩进树行：`+- 算子`、`:- 算子`、`*(N) 算子`（codegen 标记 + FORMATTED
        // 模式的编号）或裸缩进。
        let depth = line.len() - line.trim_start().len();
        let mut operator_text = trimmed.trim_start_matches("+- ").trim_start_matches(":- ");
        if operator_text.starts_with('(') {
            if let Some(pos) = operator_text.find(')') {
                operator_text = operator_text[pos + 1..].trim_start();
            }
        }
        let operator_text = operator_text.trim_start_matches('*').trim();
        if operator_text.is_empty() {
            continue;
        }
        budget.enter(depth / 4)?;
        budget.take()?;
        let known = PHYSICAL_OPERATORS
            .iter()
            .any(|k| operator_text.starts_with(k));
        let mut node = PlanNode {
            node_id: format!("s{id_seq}"),
            operator: operator_text
                .split_whitespace()
                .next()
                .unwrap_or(operator_text)
                .to_string(),
            unknown: !known,
            ..Default::default()
        };
        id_seq += 1;
        if in_physical {
            has_any_physical = true;
            // 物理扫描节点只从物理计划报告（research 矩阵）。
            if node.operator.starts_with("FileScan")
                || node.operator.starts_with("BatchScan")
                || node.operator.starts_with("Scan")
                || node.operator.starts_with("InMemoryTableScan")
                || node.operator.starts_with("HiveTableScan")
            {
                node.access = Some(model::AccessFact::ReadPath {
                    path: node.operator.clone(),
                });
            }
            // Exchange = shuffle 阶段：保留为读取路径事实之外的普通节点（PLAN 只
            // 有扫描类编号；shuffle 作为节点事实可见）。
        }
        nodes.push(node);
    }
    if !has_any_physical {
        return Err(malformed("no \"== Physical Plan ==\" section"));
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized operators"));
    }
    Ok(nodes)
}

pub(super) static PROFILE: FormatProfile = FormatProfile {
    id: "spark-explain-text",
    dialect: "spark",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("3.0"),
    version_required: true,
    parse,
};

#[cfg(test)]
mod plan_spark_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "spark".into(),
            format_id: "spark-explain-text".into(),
            product_version: Some("4.0.0".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_spark_scan_facts_only_from_physical_plan() {
        // 逻辑段的 FileScan 不是物理节点：只有物理段的扫描产生读取路径事实。
        let text = "== Parsed Logical Plan ==\n'Project [*]\n+- 'Filter ('id > 1)\n   +- 'UnresolvedRelation [t], [], false\n\n== Analyzed Logical Plan ==\nid: int\nFilter (id > 1)\n+- SubqueryAlias spark_catalog.t\n   +- Relation t[id] parquet\n\n== Optimized Logical Plan ==\nProject [id]\n+- Filter (id > 1)\n   +- Relation t[id] parquet\n\n== Physical Plan ==\n*(1) Project [id]\n+- *(1) Filter (isnotnull(id#0) AND (id#0 > 1))\n   +- *(1) ColumnarToRow\n      +- FileScan parquet [id] Batched: true, DataFilters: [], Format: Parquet, PartitionFilters: [], PushedFilters: [IsNotNull(id)], ReadSchema: struct<id:int>\n";
        let report = run(text);
        // 物理段唯一扫描节点（FileScan）命中读取路径事实。
        let scans: Vec<&crate::explain::model::PlanNodeFact> =
            report.nodes.iter().filter(|n| n.access.is_some()).collect();
        assert_eq!(scans.len(), 1, "只从物理计划产生扫描事实: {report:?}");
        assert_eq!(scans[0].operator, "FileScan");
        assert_eq!(scans[0].access, Some("read_path"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        // 逻辑段节点保留为普通事实（unknown 置位与否按算子表）。
        assert!(report.nodes.iter().any(|n| n.operator == "Filter"));
    }

    #[test]
    fn plan_spark_no_physical_section_is_error() {
        let report = run("== Parsed Logical Plan ==\n'Project [*]\n");
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_spark_depth_budget_divides_indent_by_four() {
        // 杀: spark.rs:75:32 replace - with + in parse
        // 杀: spark.rs:86:28 replace / with % in parse
        // 杀: spark.rs:86:28 replace / with * in parse
        // 三条深度算术变异共用双 payload：
        // ① 2 空格缩进（正确 2/4=0）：`-`→`+`（(12+10)/4=5）、`/`→`*`（2*4=8）在
        //    max_depth=1 下报 PlanDepthExceeded，正确行为正常解析；
        // ② 8 空格缩进（正确 8/4=2 > 1）：必须 PlanDepthExceeded，`/`→`%`（8%4=0）
        //    则通过。默认限额 256 下全部不可观测。
        let shallow = run_with_limits(
            "== Physical Plan ==\n  Exchange x\n",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert!(shallow.error.is_none(), "{shallow:?}");
        assert_eq!(shallow.nodes[0].operator, "Exchange");
        let deep = run_with_limits(
            "== Physical Plan ==\n        Exchange rangepartitioning(id), ENSURE_REQUIREMENTS\n",
            crate::explain::PlanLimits::new(64 * 1024, 1, 100),
        );
        assert_eq!(
            deep.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanDepthExceeded),
            "{deep:?}"
        );
        // 变异（75: + / 86: *）：①报错；变异（86: %）：②不报错
    }

    #[test]
    fn plan_spark_numbered_operator_prefix_is_stripped() {
        // 杀: spark.rs:79:51 replace + with * in parse
        // FORMATTED 编号形态 `(N) Op`：`operator_text[pos + 1..]`→`[pos * 1..]` 后
        // 算子名前多出 `)`，operator 变 ")" 全 unknown → 整载荷按 no recognized
        // operators 拒绝。
        let report = run("== Physical Plan ==\n(1) BroadcastHashJoin\n");
        assert!(report.error.is_none(), "{report:?}");
        assert_eq!(report.nodes[0].operator, "BroadcastHashJoin");
        assert_eq!(report.nodes[0].unknown, None);
        // 变异（79: *）：operator==")" 全 unknown → ERROR
    }

    #[test]
    fn plan_spark_scan_chain_arms_each_produce_read_path() {
        // 杀: spark.rs:108:17 replace || with && in parse
        // 杀: spark.rs:109:17 replace || with && in parse
        // 扫描链 `FileScan || BatchScan || Scan || InMemoryTableScan || HiveTableScan`：
        // 108（`Scan ||` 与 InMemoryTableScan 之间的 ||）→ `Scan && InMemoryTableScan`
        //   对不可能为真，Scan 与 InMemoryTableScan 丢 ReadPath；
        // 109（InMemoryTableScan 与 HiveTableScan 之间的 ||）→ `InMemoryTableScan &&
        //   HiveTableScan` 对，两臂均丢（&& 优先级高于 ||，只影响相邻两臂）。
        // 逐臂喂样本各自断言（现测试只有 FileScan，两臂杀不动）。
        let text = "== Physical Plan ==\nFileScan parquet [id]\nBatchScan orc [x]\nScan parquet [y]\nInMemoryTableScan storage\nHiveTableScan t\n";
        let report = run(text);
        for op in [
            "FileScan",
            "BatchScan",
            "Scan",
            "InMemoryTableScan",
            "HiveTableScan",
        ] {
            let node = report
                .nodes
                .iter()
                .find(|n| n.operator == op)
                .unwrap_or_else(|| panic!("missing {op}: {report:?}"));
            assert_eq!(node.access, Some("read_path"), "{op}: {report:?}");
        }
        // 变异（108: &&）：Scan/InMemoryTableScan access=None；变异（109: &&）：InMemoryTableScan/HiveTableScan access=None
    }

    // —— S05 追加的 helper ——

    fn run_with_limits(
        payload: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "spark".into(),
            format_id: "spark-explain-text".into(),
            product_version: Some("4.0.0".into()),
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
