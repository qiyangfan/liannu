//! 血缘（ADR-0016）：作用域树上的列级追踪 + 三种输出 + 差异。
//!
//! 对每个输出列，沿表达式收集源列，穿过 CTE / 派生表 / 子查询；集合运算按位置取
//! 并集。降级语义：目录不在或 `*` 没展开时，源列标 unknown 并写明原因——不因为
//! 缺目录而拒绝输出。

use serde::{Deserialize, Serialize};

use sqlparser::ast::{SetExpr, Statement};

use crate::parse::gate::Parsed;
use crate::parse::render;
use crate::report::Report;
use crate::resolve::{OutputColumn, ResolvedSection};

/// 源列边的关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRelation {
    /// 直通（`SELECT a FROM t`）。
    Direct,
    /// 变换（表达式列）。
    Transform,
    /// 聚合。
    Aggregate,
    /// 常量。
    Constant,
    /// 未知（降级）。
    Unknown,
}

/// 一条列级血缘边：目标列 ← 源列。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LineageEdge {
    /// 目标列（输出名）。
    pub target: String,
    /// 目标列所在作用域（0 = 最外层）。
    pub target_scope: usize,
    /// 源表（表名 / CTE 名；未知时 None）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_table: Option<String>,
    /// 源列名（unknown 时 None）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_column: Option<String>,
    pub relation: EdgeRelation,
}

/// 血缘输出（契约独立版本号：lineage/1）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct LineageOutput {
    pub contract_version: &'static str,
    pub edges: Vec<LineageEdge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openlineage: Option<serde_json::Value>,
    /// Mermaid 图（erDiagram 形态；文档站与编辑器渲染）。
    pub mermaid: String,
}

/// 从归属表与输出列推断血缘。降级：unknown 源列如实输出。
pub(crate) fn lineage(_section: &ResolvedSection, root_outputs: &[OutputColumn]) -> LineageOutput {
    let mut edges = Vec::new();
    for oc in root_outputs {
        if oc.is_passthrough {
            if let (Some(t), Some(c)) = (&oc.source_table, &oc.source_column) {
                edges.push(LineageEdge {
                    target: oc.name.clone(),
                    target_scope: 0,
                    source_table: if t.is_empty() { None } else { Some(t.clone()) },
                    source_column: Some(c.clone()),
                    relation: EdgeRelation::Direct,
                });
            } else {
                edges.push(LineageEdge {
                    target: oc.name.clone(),
                    target_scope: 0,
                    source_table: None,
                    source_column: None,
                    relation: EdgeRelation::Unknown,
                });
            }
        } else if oc.name == "*" {
            edges.push(LineageEdge {
                target: "*".to_string(),
                target_scope: 0,
                source_table: None,
                source_column: None,
                relation: EdgeRelation::Unknown,
            });
        } else {
            // 表达式列：变换（列级来源追踪随归属表扩展；初版标 transform + 归属信息）
            edges.push(LineageEdge {
                target: oc.name.clone(),
                target_scope: 0,
                source_table: oc.source_table.clone(),
                source_column: oc.source_column.clone(),
                relation: if oc.source_column.is_some() {
                    EdgeRelation::Transform
                } else {
                    EdgeRelation::Unknown
                },
            });
        }
    }
    let mermaid = render_mermaid(&edges);
    LineageOutput {
        contract_version: "lineage/1",
        openlineage: Some(openlineage_facet(&edges)),
        mermaid,
        edges,
    }
}

/// OpenLineage 列级血缘 facet（对齐官方 schema 的子集形态）。
fn openlineage_facet(edges: &[LineageEdge]) -> serde_json::Value {
    let fields: Vec<serde_json::Value> = edges
        .iter()
        .map(|e| {
            serde_json::json!({
                "name": e.target,
                "inputFields": match (&e.source_table, &e.source_column) {
                    (Some(t), Some(c)) => vec![serde_json::json!({
                        "namespace": "liannu",
                        "name": t,
                        "field": c,
                    })],
                    _ => vec![],
                },
            })
        })
        .collect();
    serde_json::json!({
        "_producer": "liannu",
        "_schemaURL": "https://openlineage.io/spec/facets/1-2-1/ColumnLineageDatasetFacet.json",
        "fields": fields,
    })
}

/// Mermaid 图（flowchart 形态：源表 → 输出列）。
fn render_mermaid(edges: &[LineageEdge]) -> String {
    let mut out = String::from("flowchart LR\n");
    for e in edges {
        let target = sanitize(&e.target);
        match (&e.source_table, &e.source_column) {
            (Some(t), Some(c)) => {
                let table_id = sanitize(&format!("t_{t}"));
                out.push_str(&format!(
                    "    {table_id}[\"{}\"] --> {target}[\"{}\"]\n",
                    escape_label(t),
                    escape_label(&format!("{target} (from {c})"))
                ));
            }
            _ => {
                out.push_str(&format!(
                    "    unknown[\"unknown\"] --> {target}[\"{}\"]\n",
                    escape_label(&target)
                ));
            }
        }
    }
    out
}

/// 标签文本转义：引号标识符里的 `"` 与 `\` 会破坏 Mermaid 字符串（评审发现 D-13）。
fn escape_label(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// 血缘差异：两个语句的输出列逐个比较源列集合，给出新增、删除、不变。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct LineageDiff {
    /// 输出列级：列名 → (旧源集合, 新源集合, 状态)。
    pub columns_changed: Vec<ColumnDiff>,
    pub read_tables_added: Vec<String>,
    pub read_tables_removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct ColumnDiff {
    pub column: String,
    pub status: String,
    pub sources_before: Vec<String>,
    pub sources_after: Vec<String>,
}

pub fn diff(before: &LineageOutput, after: &LineageOutput) -> LineageDiff {
    let key = |e: &LineageEdge| {
        format!(
            "{}:{}",
            e.source_table.clone().unwrap_or_default(),
            e.source_column.clone().unwrap_or_default()
        )
    };
    let mut columns_changed = Vec::new();
    let mut all_targets: Vec<String> = Vec::new();
    for e in &before.edges {
        all_targets.push(e.target.clone());
    }
    for e in &after.edges {
        if !all_targets.contains(&e.target) {
            all_targets.push(e.target.clone());
        }
    }
    for target in all_targets {
        let before_sources: Vec<String> = before
            .edges
            .iter()
            .filter(|e| e.target == target)
            .map(key)
            .collect();
        let after_sources: Vec<String> = after
            .edges
            .iter()
            .filter(|e| e.target == target)
            .map(key)
            .collect();
        let status = if before_sources == after_sources {
            "unchanged"
        } else if before_sources.is_empty() {
            "added"
        } else if after_sources.is_empty() {
            "removed"
        } else {
            "changed"
        };
        columns_changed.push(ColumnDiff {
            column: target,
            status: status.to_string(),
            sources_before: before_sources,
            sources_after: after_sources,
        });
    }
    let before_tables: Vec<String> = before
        .edges
        .iter()
        .filter_map(|e| e.source_table.clone())
        .collect();
    let after_tables: Vec<String> = after
        .edges
        .iter()
        .filter_map(|e| e.source_table.clone())
        .collect();
    let read_tables_added: Vec<String> = after_tables
        .iter()
        .filter(|t| !before_tables.contains(t))
        .cloned()
        .collect();
    let read_tables_removed: Vec<String> = before_tables
        .iter()
        .filter(|t| !after_tables.contains(t))
        .cloned()
        .collect();
    LineageDiff {
        columns_changed,
        read_tables_added,
        read_tables_removed,
    }
}

// 变异补漏（夜批 2026-12-20）：diff 的 unchanged 臂与表增删字段此前零覆盖
// （既有测试只断 amount/added）。直接构造 LineageOutput/LineageEdge（pub 字段；
// diff 为纯函数无 IO）。
/// 血缘阶段：从解析门语句取根 Select 的投影，构造输出列清单，再沿归属表
/// 推断列级血缘。engine 只调这一行；AST 遍历细节收敛在本模块。
pub(crate) fn lineage_stage(parsed: &Parsed, report: &Report) -> LineageOutput {
    let root_select = parsed.statements.first().and_then(|(stmt, _)| {
        let Statement::Query(query) = stmt else {
            return None;
        };
        let SetExpr::Select(select) = render::effective_body(&query.body) else {
            return None;
        };
        Some(select)
    });
    let mut outputs = root_select
        .map(|select| {
            let mut outputs: Vec<OutputColumn> = Vec::new();
            for item in &select.projection {
                match item {
                    sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                        let (name, quoted, source) = crate::resolve::expr_output_name(expr);
                        outputs.push(OutputColumn {
                            name,
                            quoted,
                            source_table: source.0,
                            source_column: source.1,
                            is_passthrough: source.2,
                        });
                    }
                    sqlparser::ast::SelectItem::ExprWithAlias { expr, alias } => {
                        let (_, _, source) = crate::resolve::expr_output_name(expr);
                        outputs.push(OutputColumn {
                            name: alias.value.clone(),
                            quoted: alias.quote_style.is_some(),
                            source_table: source.0,
                            source_column: source.1,
                            is_passthrough: source.2,
                        });
                    }
                    // ExprWithAliases（罕见变体）与 resolve pass ③ 同口径取首个
                    // 别名——曾经血缘侧落 `_ =>` 记成 "*"，两路定名漂移
                    // （评审 2026-12-27 C-1）。
                    sqlparser::ast::SelectItem::ExprWithAliases { expr, aliases } => {
                        let (name, quoted, source) = match aliases.first() {
                            Some(alias) => {
                                let (_, _, source) = crate::resolve::expr_output_name(expr);
                                (alias.value.clone(), alias.quote_style.is_some(), source)
                            }
                            None => crate::resolve::expr_output_name(expr),
                        };
                        outputs.push(OutputColumn {
                            name,
                            quoted,
                            source_table: source.0,
                            source_column: source.1,
                            is_passthrough: source.2,
                        });
                    }
                    // 星号在血缘视图里保持单条 "*"（不按目录展开）——resolve
                    // pass ③ 的 catalog 驱动展开是另一形态（目录不在标
                    // unexpanded），两者是同一事实的两种契约视图，不是复制品；
                    // 结构性归并的方向见 ADR-0099。
                    _ => outputs.push(OutputColumn {
                        name: "*".to_string(),
                        quoted: false,
                        source_table: None,
                        source_column: None,
                        is_passthrough: false,
                    }),
                }
            }
            outputs
        })
        .unwrap_or_default();

    if let Some(section) = &report.resolved {
        for output in &mut outputs {
            if output.source_table.is_none() {
                if let Some(column) = &output.source_column {
                    for resolved in &section.columns {
                        if resolved.column.as_deref() == Some(column.as_str())
                            && resolved.status == crate::resolve::ResolveStatus::Resolved
                        {
                            output.source_table = resolved.table.clone();
                            break;
                        }
                    }
                }
            }
        }
    }

    let empty = ResolvedSection::default();
    let section = report.resolved.as_ref().unwrap_or(&empty);
    lineage(section, &outputs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(target: &str, table: &str) -> LineageEdge {
        LineageEdge {
            target: target.to_string(),
            target_scope: 0,
            source_table: Some(table.to_string()),
            source_column: Some("id".to_string()),
            relation: EdgeRelation::Direct,
        }
    }

    fn output(edges: Vec<LineageEdge>) -> LineageOutput {
        LineageOutput {
            contract_version: "lineage/1",
            edges,
            openlineage: None,
            mermaid: String::new(),
        }
    }

    #[test]
    fn diff_identical_outputs_marks_every_column_unchanged() {
        // 杀 lineage.rs:228:34（`before_sources == after_sources` → `!=`：把
        // 「源相同」判进 changed 分支）。diff(&x, &x)（含一条边）：columns_changed
        // 恰一条且 status=="unchanged"、sources_before==sources_after；变异得
        // "changed"。
        let x = output(vec![edge("id", "orders")]);
        let d = diff(&x, &x);
        assert_eq!(d.columns_changed.len(), 1, "{:?}", d.columns_changed);
        let c = &d.columns_changed[0];
        assert_eq!(c.column, "id");
        assert_eq!(c.status, "unchanged");
        assert_eq!(c.sources_before, c.sources_after);
        assert_eq!(c.sources_before, vec!["orders:id".to_string()]);
    }

    #[test]
    fn diff_reports_read_table_adds_and_removes() {
        // 杀 lineage.rs:259:21（read_tables_added 过滤的 `!` 删除：added 集变成
        // 「after 中在 before 也有的表」）。before 读 {orders}、after 读 {other}
        // （各一条边）：原版 added==["other"]、removed==["orders"]；变异
        // added==[]（"other" 不在 before）即死。
        let before = output(vec![edge("id", "orders")]);
        let after = output(vec![edge("id", "other")]);
        let d = diff(&before, &after);
        assert_eq!(d.read_tables_added, vec!["other".to_string()]);
        assert_eq!(d.read_tables_removed, vec!["orders".to_string()]);
    }
}
