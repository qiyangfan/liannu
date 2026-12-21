//! MySQL 计划适配器（018 research）：JSON v1、JSON v2 与 `EXPLAIN ANALYZE`
//! 的 TREE 输出分别解析——字段不同，不能按同一结构解释，也不互相混解析。
//!
//! 证据边界：`possible_keys` 非空 + `key` 为空是 PLAN.002 的唯一登记来源；
//! `access_type=ALL` 是全表访问（PLAN.001）。TREE 是 ANALYZE 输出（实测）。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

// ---------- JSON（v1 与 v2 共用树遍历；字段标记在 visit 内区分） ----------

fn children_of(value: &serde_json::Value) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    if let Some(table) = value.get("table") {
        out.push(table.clone());
    }
    if let Some(loop_children) = value.get("nested_loop").and_then(|v| v.as_array()) {
        // nested_loop 元素是含 "table" 的对象；作为子树整体下传。
        for item in loop_children {
            out.push(item.clone());
        }
    }
    for key in ["ordering_operation", "grouping_operation", "duplicated"] {
        if let Some(op) = value.get(key) {
            out.push(op.clone());
        }
    }
    // 嵌套 query_block（子查询）。
    if let Some(block) = value.get("query_block") {
        out.push(block.clone());
    }
    out
}

fn visit_v2(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_table(value, node_id, true)
}

fn visit_v1(value: &serde_json::Value, node_id: &str) -> PlanNode {
    visit_table(value, node_id, false)
}

/// 对象分派：带 `access_type` 的对象就是表访问节点；其余是 query_block/包装层
/// （认识的结构节点，无可核实的访问事实）。
fn visit_table(value: &serde_json::Value, node_id: &str, v2: bool) -> PlanNode {
    let Some(access_type) = value.get("access_type").and_then(|v| v.as_str()) else {
        return PlanNode {
            node_id: node_id.to_string(),
            operator: "query_block".to_string(),
            ..Default::default()
        };
    };
    let access = match access_type {
        "ALL" => Some(model::AccessFact::FullScan {
            path: "access_type=ALL".to_string(),
        }),
        "index" | "range" | "ref" | "eq_ref" | "ref_or_null" | "unique_subquery"
        | "index_subquery" | "const" | "system" => Some(model::AccessFact::IndexPath {
            path: format!("access_type={access_type}"),
        }),
        // 访问类型词表之外的形态按结构漂移保留（unknown）。
        _ => {
            return PlanNode {
                node_id: node_id.to_string(),
                operator: "table".to_string(),
                unknown: true,
                ..Default::default()
            };
        }
    };
    let candidates: Vec<String> = value
        .get("possible_keys")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|k| k.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let selected = value
        .get("key")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(String::from);
    let estimated_rows = if v2 {
        // v2：rows_examined_per_scan 是本次访问读取规模估计（扫描风险相关口径）。
        value
            .get("rows_examined_per_scan")
            .and_then(model::dec_from_json)
    } else {
        value.get("rows").and_then(model::dec_from_json)
    };
    let cost = value
        .get("cost_info")
        .and_then(|c| c.get("query_cost"))
        .or_else(|| value.get("cost_info").and_then(|c| c.get("read_cost")))
        .and_then(model::dec_from_json);
    PlanNode {
        node_id: node_id.to_string(),
        operator: "table".to_string(),
        access,
        candidate_indexes: candidates,
        selected_index: selected,
        estimated_rows,
        cost,
        ..Default::default()
    }
}

/// 混解析守卫：整树递归扫描——每个表访问条目必须携带所声明格式的行数标记
/// （v1 用 `rows`，v2 用 `rows_examined_per_scan`）；互相混入即整载荷拒绝
///（任务 2.2「不同格式不可混解析」）。
fn validate_table_markers(value: &serde_json::Value, want_v2: bool) -> Result<(), PlanError> {
    if let Some(table) = value.get("table").filter(|t| t.is_object()) {
        let has_declared = if want_v2 {
            table.get("rows_examined_per_scan").is_some()
        } else {
            table.get("rows").is_some()
        };
        if !has_declared {
            return Err(malformed(
                "table entries do not match the declared format (v1/v2 row fields are distinct)",
            ));
        }
    }
    match value {
        serde_json::Value::Object(map) => {
            for child in map.values() {
                validate_table_markers(child, want_v2)?;
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                validate_table_markers(child, want_v2)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn parse_json_format(
    payload: &str,
    budget: &mut Budget,
    v2: bool,
) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(root) = value.get("query_block").filter(|q| q.is_object()) else {
        return Err(malformed("missing \"query_block\" object"));
    };
    validate_table_markers(&value, v2)?;
    let visit: fn(&serde_json::Value, &str) -> PlanNode = if v2 { visit_v2 } else { visit_v1 };
    let mut path = Vec::new();
    let nodes = super::walk_json_tree(root, 0, &mut path, budget, children_of, visit)?;
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognizable table access entries"));
    }
    Ok(nodes)
}

pub(super) fn parse_v1(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    parse_json_format(payload, budget, false)
}

pub(super) fn parse_v2(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    parse_json_format(payload, budget, true)
}

// ---------- TREE（EXPLAIN ANALYZE 结构化文本） ----------

/// 一行 TREE：`-> 操作符 (标注)`，缩进代表层级；`→` 与 `->` 都收（客户端渲染差异）。
struct TreeLine<'a> {
    depth: usize,
    operator: &'a str,
    estimated_rows: Option<String>,
    actual_rows: Option<String>,
    loops: Option<i64>,
    actual_time_ms: Option<String>,
}

fn parse_tree_line(line: &str) -> Option<TreeLine<'_>> {
    let (indent, rest) = line.split_once("->").or_else(|| line.split_once("→"))?;
    let depth = indent.chars().filter(|c| *c == ' ').count() / 2;
    let (operator, annotations) = match rest.find('(') {
        Some(pos) => (&rest[..pos], &rest[pos..]),
        None => (rest, ""),
    };
    let operator = operator.trim();
    if operator.is_empty() {
        return None;
    }
    // 标注按括号分组归属：`(cost=...)` 是估算；`(actual ...)` 是实测。
    // `rows=` 只在所在分组里找——TREE 的实测组里同样写 `rows=`，不能全局搜。
    let cost_group = paren_group(annotations, "(cost");
    let actual_group = paren_group(annotations, "(actual");
    let estimated_rows = cost_group.and_then(|g| grab_field(g, "rows="));
    let actual_rows = actual_group.and_then(|g| grab_field(g, "rows="));
    let loops = actual_group
        .and_then(|g| grab_field(g, "loops="))
        .and_then(|v| v.parse::<i64>().ok());
    // actual time=a..b：耗时取最终值 b（首个时间是首行计时）。
    let actual_time_ms = actual_group
        .and_then(|g| grab_field(g, "time="))
        .and_then(|t| t.rsplit_once("..").map(|(_, last)| last.to_string()));
    Some(TreeLine {
        depth,
        operator,
        estimated_rows,
        actual_rows,
        loops,
        actual_time_ms,
    })
}

/// 取某个括号分组（如 `(cost=...)`、`(actual ...)`）的内部文本。
fn paren_group<'a>(annotations: &'a str, starts_with: &str) -> Option<&'a str> {
    let pos = annotations.find(starts_with)?;
    let rest = &annotations[pos..];
    let end = rest.find(')').unwrap_or(rest.len());
    Some(&rest[..end])
}

/// 从标注串里取 `key=value` 的 value（value 止于组内下一个已知键或组尾）。
fn grab_field(group: &str, key: &str) -> Option<String> {
    let pos = group.find(key)?;
    let rest = &group[pos + key.len()..];
    let mut end = rest.len();
    for other in [" rows=", " loops=", " cost=", " time=", " filtered="] {
        if let Some(p) = rest.find(other) {
            end = end.min(p);
        }
    }
    Some(rest[..end].trim().trim_end_matches(',').to_string())
}

/// 已识别的操作符前缀；不在集合里的整行按未知节点保留。
const TREE_OPERATORS: &[&str] = &[
    "Table scan on",
    "Index lookup on",
    "Covering index lookup on",
    "Index range scan on",
    "Index range scan (reverse) on",
    "Single row index lookup on",
    "Aggregate using temporary table",
    "Group aggregate",
    "Sort",
    "Filter",
    "Nested loop inner join",
    "Nested loop left outer join",
    "Inner hash join",
    "Left hash join",
    "Materialize",
    "Limit/offset",
    "Append",
    "Deduplicate",
    "Window aggregate",
    "Scanning temporary table",
];

pub(super) fn parse_tree(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let lines: Vec<TreeLine> = payload
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_tree_line)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| malformed("no tree lines (lines must carry \"->\" markers)"))?;
    let mut nodes = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        budget.enter(line.depth)?;
        budget.take()?;
        let known = TREE_OPERATORS.iter().any(|k| line.operator.starts_with(k));
        let access = match line.operator.split_whitespace().next().unwrap_or("") {
            "Table" => Some(model::AccessFact::FullScan {
                path: line.operator.to_string(),
            }),
            "Index" | "Covering" | "Single" => Some(model::AccessFact::IndexPath {
                path: line.operator.to_string(),
            }),
            _ => None,
        };
        nodes.push(PlanNode {
            node_id: format!("t{i}"),
            operator: line.operator.to_string(),
            access,
            estimated_rows: line.estimated_rows.clone(),
            actual_rows: line.actual_rows.clone(),
            loops: line.loops,
            actual_time_ms: line.actual_time_ms.clone(),
            unknown: !known,
            ..Default::default()
        });
    }
    if nodes.iter().all(|n| n.unknown) {
        return Err(malformed("no recognized operators"));
    }
    Ok(nodes)
}

// ---------- 轮廓注册 ----------

pub(super) static PROFILE_V1: FormatProfile = FormatProfile {
    id: "mysql-json-v1",
    dialect: "mysql",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability {
        candidate_selected_pairs: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("5.7.0"),
    version_required: true,
    parse: parse_v1,
};

pub(super) static PROFILE_V2: FormatProfile = FormatProfile {
    id: "mysql-json-v2",
    dialect: "mysql",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability {
        candidate_selected_pairs: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("8.0.0"),
    version_required: true,
    parse: parse_v2,
};

pub(super) static PROFILE_TREE: FormatProfile = FormatProfile {
    id: "mysql-tree",
    dialect: "mysql",
    kind_evidence: Some(PlanSourceKind::Actual),
    capability: rules::RuleCapability {
        paired_estimated_actual: true,
        ..rules::RuleCapability::none()
    },
    version_floor: Some("8.0.0"),
    version_required: true,
    parse: parse_tree,
};

#[cfg(test)]
mod plan_mysql_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, version: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "mysql".into(),
            format_id: format_id.into(),
            product_version: Some(version.into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_mysql_all_hits_and_possible_keys_pair_fires_002() {
        // access_type=ALL → PLAN.001；possible_keys 非空 + key 为空 → PLAN.002。
        let report = run(
            "mysql-json-v1",
            "5.7.40",
            r#"{"query_block":{"select_id":1,"cost_info":{"query_cost":"1.10"},"table":{"table_name":"t","access_type":"ALL","possible_keys":["k1","k2"],"key":null,"rows":100,"filtered":10.0}}}"#,
        );
        let rules_hit: Vec<&str> = report.findings.iter().map(|f| f.rule).collect();
        assert!(rules_hit.contains(&"PLAN.001"), "{report:?}");
        assert!(rules_hit.contains(&"PLAN.002"), "{report:?}");
        let f002 = report
            .findings
            .iter()
            .find(|f| f.rule == "PLAN.002")
            .expect("002");
        assert_eq!(
            f002.params.get("candidate_count"),
            Some(&crate::report::ParamValue::Int(2))
        );
        // 估算行数按 v1 `rows` 字段。
        assert_eq!(
            report
                .nodes
                .iter()
                .find(|n| n.access.is_some())
                .expect("node")
                .estimated_rows
                .as_deref(),
            Some("100")
        );
    }

    #[test]
    fn plan_mysql_selected_key_passes_002() {
        // 候选之一被选中：无 PLAN.002（规格放行场景）。
        let report = run(
            "mysql-json-v1",
            "8.0.34",
            r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"ref","possible_keys":["k1"],"key":"k1","rows":5}}}"#,
        );
        assert!(
            !report.findings.iter().any(|f| f.rule == "PLAN.002"),
            "{report:?}"
        );
        assert_eq!(report.status, crate::explain::PlanStatus::Pass);
    }

    #[test]
    fn plan_mysql_v2_fields_and_mixed_parse_rejected() {
        // v2 行数字段被识别。
        let report = run(
            "mysql-json-v2",
            "8.4.0",
            r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"ALL","possible_keys":[],"key":null,"rows_examined_per_scan":55,"rows_produced_per_join":5,"cost_info":{"read_cost":"2.05"}}}}"#,
        );
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        let node = report
            .nodes
            .iter()
            .find(|n| n.access.is_some())
            .expect("node");
        assert_eq!(node.estimated_rows.as_deref(), Some("55"));
        assert_eq!(node.cost.as_deref(), Some("2.05"));
        // v2 载荷塞进 v1 轮廓：不混解析 → 未知节点按结构漂移拒绝。
        let mixed = run(
            "mysql-json-v1",
            "8.4.0",
            r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"ALL","rows_examined_per_scan":55}}}"#,
        );
        assert_eq!(
            mixed.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_mysql_tree_pairs_estimated_and_actual() {
        // TREE：估算 rows 与 actual rows 在同一节点配对；来源类别由格式证明为 actual。
        let tree = "-> Limit: 10 row(s)  (actual rows=10 loops=1)\n    -> Table scan on t  (cost=1.1 rows=100) (actual time=0.5..1.2 rows=100 loops=1)\n";
        let report = run("mysql-tree", "8.4.0", tree);
        assert_eq!(
            report.source_kind,
            crate::explain::PlanSourceKind::Actual,
            "TREE 是 EXPLAIN ANALYZE 输出"
        );
        assert!(report.source_verified);
        let node = report
            .nodes
            .iter()
            .find(|n| n.operator.starts_with("Table scan"))
            .expect("scan node");
        assert_eq!(node.estimated_rows.as_deref(), Some("100"));
        assert_eq!(node.actual_rows.as_deref(), Some("100"));
        assert_eq!(node.loops, Some(1));
        assert_eq!(node.actual_time_ms.as_deref(), Some("1.2"));
        assert_eq!(node.access, Some("full_scan"));
    }

    #[test]
    fn plan_mysql_unknown_version_rejected() {
        // 低于 5.7 的版本没有已验证轮廓。
        let report = run(
            "mysql-json-v1",
            "5.6.40",
            r#"{"query_block":{"table":{"access_type":"ALL","rows":1}}}"#,
        );
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanVersionUnsupported)
        );
    }

    #[test]
    fn plan_mysql_unknown_access_type_keeps_walk_node_id() {
        // 杀: mysql.rs:65:17 delete field node_id from struct PlanNode expression in visit
        // visit_table 的「访问类型词表之外」臂删 node_id 后落 Default("")。
        // fulltext 是真实 MySQL access_type 而适配器词表未收——按结构漂移保留为
        // unknown 节点，节点必须带 walk 的稳定编号 n0（query_block 下的首个子树）。
        let report = run(
            "mysql-json-v1",
            "5.7.40",
            r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"fulltext","rows":5}}}"#,
        );
        assert!(report.error.is_none(), "{report:?}");
        let unknown = report
            .nodes
            .iter()
            .find(|n| n.unknown == Some(true))
            .expect("fulltext 保留为未知节点");
        assert_eq!(unknown.node_id, "n0", "{report:?}");
        assert_eq!(unknown.operator, "table");
        assert_eq!(report.completeness, crate::explain::Completeness::Partial);
        // 变异（65: delete node_id）：node_id == ""
    }

    #[test]
    fn plan_mysql_tree_depth_budget_halves_indent() {
        // 杀: mysql.rs:184:62 replace / with * in parse_tree_line
        // TREE 深度 = 缩进空格数 / 2；`/`→`*` 后 2 空格缩进（正确 depth=1）在
        // max_depth=1 下报 PlanDepthExceeded。现 mysql-tree 测试全是默认限额。
        let tree = "-> Limit: 10 row(s)  (actual rows=10 loops=1)\n  -> Table scan on t  (cost=1.1 rows=100) (actual time=0.5..1.2 rows=100 loops=1)\n";
        let report = run_tree_with_limits(tree, crate::explain::PlanLimits::new(64 * 1024, 1, 100));
        assert!(report.error.is_none(), "{report:?}");
        let scan = report
            .nodes
            .iter()
            .find(|n| n.operator.starts_with("Table scan"))
            .expect("scan");
        assert_eq!(scan.access, Some("full_scan"));
        // 变异（184: *）：2 空格 ×2 = depth 4 > 1 → PlanDepthExceeded
    }

    // —— S14 追加的 helper ——

    fn run_tree_with_limits(
        payload: &str,
        limits: crate::explain::PlanLimits,
    ) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "mysql".into(),
            format_id: "mysql-tree".into(),
            product_version: Some("8.4.0".into()),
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
