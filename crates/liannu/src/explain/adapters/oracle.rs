//! Oracle 计划适配器（018 research）：`DBMS_XPLAN.DISPLAY` 输出的计划表格文本，
//! 以及调用方按计划行字段导出的结构化行 JSON 投影。
//!
//! DBMS_XPLAN 输出列随展示格式变化；文本轮廓以表头行为格式声明——表头不认识
//! 即 ERROR，不把任意对齐文本猜成另一格式。`TABLE ACCESS FULL` 证明全表访问路径。

use super::malformed;
use crate::explain::model::{self, Budget, PlanNode};
use crate::explain::{rules, FormatProfile, PlanError, PlanSourceKind};

/// 认识的表头形态（DBMS_XPLAN typical/all 系列；basic 系列列更少也覆盖）。
const KNOWN_HEADERS: &[&str] = &[
    "| Id  | Operation",
    "| Id | Operation",
    "| Id | Operation                 | Name",
];

// ---------- 文本轮廓 ----------

pub(super) fn parse_text(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let mut in_table = false;
    let mut idx_rows: Option<usize> = None;
    let mut idx_cost: Option<usize> = None;
    let mut nodes = Vec::new();
    for line in payload.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("| Id") {
            // 表头即格式声明：认识的列形态才解析（格式列声明），并从表头
            // 记录 Rows/Cost 两列的格位——列序随展示格式漂移。
            if !KNOWN_HEADERS.iter().any(|h| line.starts_with(h)) {
                return Err(malformed(format!(
                    "unrecognized DBMS_XPLAN column layout: \"{}\"",
                    line.trim()
                )));
            }
            let header_cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
            idx_rows = header_cells.iter().position(|c| c.starts_with("Rows"));
            idx_cost = header_cells.iter().position(|c| c.starts_with("Cost"));
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        // 分隔线只是表格式的一部分；表格在头一个非分隔、非行行处结束。
        if trimmed.starts_with("---") {
            continue;
        }
        if !trimmed.starts_with('|') {
            if nodes.is_empty() {
                continue;
            }
            break;
        }
        let cells: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        // cells[0] 为空（行首 |）；cells[1]=Id，cells[2]=Operation，其后 Name/Rows/Bytes/Cost/Time。
        if cells.len() < 3 {
            continue;
        }
        let id_text = cells[1].trim_start_matches('*').trim();
        let Ok(id) = id_text.parse::<usize>() else {
            continue;
        };
        budget.enter(0)?;
        budget.take()?;
        let operation = cells[2];
        let access = if operation.contains("TABLE ACCESS FULL") || operation.contains("FULL SCAN") {
            Some(model::AccessFact::FullScan {
                path: "TABLE ACCESS FULL".to_string(),
            })
        } else if operation.contains("INDEX")
            && (operation.contains("RANGE SCAN") || operation.contains("UNIQUE SCAN"))
        {
            Some(model::AccessFact::IndexPath {
                path: "INDEX SCAN".to_string(),
            })
        } else {
            None
        };
        // 估算行数与成本按表头声明的格位取值（Cost (%CPU) 列形如 "3 (0)"：
        // 取括号前的成本数字）；缺列时按无证据处理。
        let cell_at = |idx: Option<usize>| -> Option<&str> {
            let idx = idx?;
            cells.get(idx).map(|c| c.trim()).filter(|c| !c.is_empty())
        };
        let estimated_rows = cell_at(idx_rows)
            .and_then(|c| model::dec_from_json(&serde_json::Value::String(c.to_string())))
            .filter(|v| v.parse::<u128>().is_ok());
        let cost = cell_at(idx_cost)
            .and_then(|c| {
                let cost_part = c.split('(').next().unwrap_or("").trim();
                if cost_part.is_empty() {
                    return None;
                }
                Some(cost_part.to_string())
            })
            .and_then(|c| model::dec_from_json(&serde_json::Value::String(c)))
            .filter(|v| v.parse::<u128>().is_ok());
        nodes.push(PlanNode {
            node_id: id.to_string(),
            operator: operation.to_string(),
            access,
            estimated_rows,
            cost,
            unknown: operation.is_empty(),
            ..Default::default()
        });
    }
    if nodes.is_empty() {
        return Err(malformed(
            "no plan table rows (declare the DBMS_XPLAN display text)",
        ));
    }
    Ok(nodes)
}

// ---------- 结构化行投影 ----------

/// 调用方导出的计划行：`{"rows":[{"id":N,"parent_id":M|null,"operation":"...",
/// "object_name":"..."|null,"estimated_rows":N|null,"cost":N|null, ...}]}`。
/// 字段名即轮廓契约（列声明由导出方保证）。
pub(super) fn parse_rows(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError> {
    let value = super::parse_json(payload)?;
    let Some(rows) = value.get("rows").and_then(|v| v.as_array()) else {
        return Err(malformed("expected an object with a \"rows\" array"));
    };
    let mut nodes = Vec::new();
    for row in rows {
        let Some(operation) = row.get("operation").and_then(|v| v.as_str()) else {
            return Err(malformed("plan rows require an \"operation\" field"));
        };
        budget.enter(0)?;
        budget.take()?;
        let access = if operation.contains("TABLE ACCESS FULL") || operation.contains("FULL SCAN") {
            Some(model::AccessFact::FullScan {
                path: "TABLE ACCESS FULL".to_string(),
            })
        } else if operation.contains("INDEX")
            && (operation.contains("RANGE SCAN") || operation.contains("UNIQUE SCAN"))
        {
            Some(model::AccessFact::IndexPath {
                path: "INDEX SCAN".to_string(),
            })
        } else {
            None
        };
        nodes.push(PlanNode {
            node_id: row
                .get("id")
                .and_then(model::dec_from_json)
                .unwrap_or_default(),
            operator: operation.to_string(),
            access,
            estimated_rows: row.get("estimated_rows").and_then(model::dec_from_json),
            cost: row.get("cost").and_then(model::dec_from_json),
            ..Default::default()
        });
    }
    if nodes.is_empty() {
        return Err(malformed("empty plan rows"));
    }
    Ok(nodes)
}

pub(super) static PROFILE_TEXT: FormatProfile = FormatProfile {
    id: "oracle-dbms-xplan-text",
    dialect: "oracle",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("12.1"),
    version_required: true,
    parse: parse_text,
};

pub(super) static PROFILE_ROWS: FormatProfile = FormatProfile {
    id: "oracle-plan-rows",
    dialect: "oracle",
    kind_evidence: Some(PlanSourceKind::Estimated),
    capability: rules::RuleCapability::none(),
    version_floor: Some("12.1"),
    version_required: true,
    parse: parse_rows,
};

#[cfg(test)]
mod plan_oracle_tests {
    use crate::explain::{explain, PlanInput, PlanOptions, PlanSourceKind};

    fn run(format_id: &str, payload: &str) -> crate::explain::PlanReport {
        let input = PlanInput {
            dialect: "oracle".into(),
            format_id: format_id.into(),
            product_version: Some("19.22".into()),
            source_kind: PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: None,
        };
        explain(&input, &PlanOptions::default())
    }

    #[test]
    fn plan_oracle_text_full_scan_hits_and_layout_declared() {
        let text = "Plan hash value: 3717422920\n\
                    --------------------------------------------------------------------------\n\
                    | Id  | Operation         | Name     | Rows  | Bytes | Cost (%CPU)| Time     |\n\
                    --------------------------------------------------------------------------\n\
                    |   0 | SELECT STATEMENT  |          |     1 |    13 |     3   (0)| 00:00:01 |\n\
                    |*  1 |  TABLE ACCESS FULL| ORDERS   |     1 |    13 |     3   (0)| 00:00:01 |\n\
                    --------------------------------------------------------------------------\n";
        let report = run("oracle-dbms-xplan-text", text);
        // TABLE ACCESS FULL → PLAN.001，操作符保留。
        let full = report
            .nodes
            .iter()
            .find(|n| n.node_id == "1")
            .expect("row 1");
        assert_eq!(full.operator, "TABLE ACCESS FULL");
        assert_eq!(full.access, Some("full_scan"));
        assert_eq!(full.estimated_rows.as_deref(), Some("1"));
        assert_eq!(full.cost.as_deref(), Some("3"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        // 未声明的列形态被拒（不猜格式）。
        let report = run(
            "oracle-dbms-xplan-text",
            "| Id | Weird | Columns |\n|0|X|Y|\n",
        );
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }

    #[test]
    fn plan_oracle_rows_projection_keeps_operators() {
        let payload = r#"{"rows":[
            {"id":0,"parent_id":null,"operation":"SELECT STATEMENT","object_name":null,"estimated_rows":1,"cost":3},
            {"id":1,"parent_id":0,"operation":"TABLE ACCESS FULL","object_name":"ORDERS","estimated_rows":1,"cost":3}
        ]}"#;
        let report = run("oracle-plan-rows", payload);
        assert_eq!(report.nodes.len(), 2);
        assert_eq!(report.nodes[1].operator, "TABLE ACCESS FULL");
        assert_eq!(report.nodes[1].estimated_rows.as_deref(), Some("1"));
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.001"));
        // 缺 operation 字段 = 结构漂移。
        let report = run("oracle-plan-rows", r#"{"rows":[{"id":0}]}"#);
        assert_eq!(
            report.error.as_ref().map(|e| e.code),
            Some(crate::explain::PlanErrorCode::PlanInputMalformed)
        );
    }
}
