//! 语义校验（ADR-0015）：15 条规则。语义问题项不进安全结论（verdict 不变）；
//! 严重级的门槛是「数据库一定执行失败」。方言差异是事实不是分支（方言事实表的
//! 严格版：没有核实的格按严格处理并标注）。

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::report::{Params, Position, Span};

/// 语义问题的四档级别（加「停用」由 004 的策略承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SemanticSeverity {
    /// 数据库一定执行失败。
    Error,
    /// 数据库可能接受（依方言或隐式转换）。
    Warning,
    /// 提示（不影响执行）。
    Info,
}

/// 语义问题项（沿用 001 问题项的字段结构：编号、级别、位置、参数、建议）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SemanticFinding {
    pub rule: &'static str,
    pub severity: SemanticSeverity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Span>,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

impl SemanticFinding {
    fn new(
        rule: &'static str,
        severity: SemanticSeverity,
        message: String,
        params: Params,
    ) -> Self {
        Self {
            rule,
            severity,
            message,
            location: None,
            params,
            suggestion: None,
        }
    }

    fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    fn with_location(mut self, loc: Option<(u64, u64, u64, u64)>) -> Self {
        if let Some((l1, c1, l2, c2)) = loc {
            self.location = Some(Span {
                start: Position {
                    line: l1 as usize,
                    column: c1 as usize,
                    offset: 0,
                },
                end: Position {
                    line: l2 as usize,
                    column: c2 as usize,
                    offset: 0,
                },
            });
        }
        self
    }
}

fn params_of(pairs: &[(&str, &str)]) -> Params {
    let mut params = Params::new();
    for (k, v) in pairs {
        params.insert((*k).to_string(), (*v).into());
    }
    params
}

/// 语义规则的完整版检查（依赖目录与归属表；目录不在的规则按完整性前提跳过）。
pub(crate) fn check(
    statements: &[StatementModel],
    section: &crate::resolve::ResolvedSection,
    catalog: Option<&Catalog>,
    out: &mut Vec<SemanticFinding>,
) {
    let Some(catalog) = catalog else {
        return;
    };
    for (stmt_index, model) in statements.iter().enumerate() {
        for table_ref in &model.tables {
            // SEM.001 表不在目录里（完整性前提：所在 schema 完整才判）
            if table_ref.kind != crate::model::TableKind::Base || table_ref.remote {
                continue;
            }
            {
                // 未限定名按目录的默认 schema / 搜索路径解析（003 任务 2.x 的口径）
                let schema_name = table_ref
                    .schema
                    .as_ref()
                    .map(|s| s.text.as_str())
                    .or(catalog.default_schema.as_deref());
                if let crate::catalog::TableLookup::NotFound =
                    catalog.find_table(schema_name, &table_ref.name.text)
                {
                    let full = format!(
                        "{}.{}",
                        table_ref
                            .schema
                            .as_ref()
                            .map(|s| s.text.clone())
                            .unwrap_or_default(),
                        table_ref.name.text
                    );
                    let mut finding = SemanticFinding::new(
                        "SEM.001",
                        SemanticSeverity::Error,
                        format!("Table \"{full}\" does not exist in the catalog."),
                        params_of(&[("table", full.as_str())]),
                    )
                    .with_suggestion("Check the table name against the catalog.");
                    if let Some(loc) = table_ref.name.span {
                        finding = finding.with_location(Some(loc));
                    }
                    out.push(finding);
                }
            }
        }
        let _ = stmt_index;
    }
    // SEM.003 列有歧义（归属表里的 ambiguous）
    for col in &section.columns {
        if col.status == crate::resolve::ResolveStatus::Ambiguous {
            out.push(
                SemanticFinding::new(
                    "SEM.003",
                    SemanticSeverity::Error,
                    format!("Column reference \"{}\" is ambiguous.", col.text),
                    params_of(&[("column", col.text.as_str())]),
                )
                .with_suggestion("Qualify the column with a table alias."),
            );
        }
        // SEM.002 列不在所属表里（目录命中来源但列不存在——not_found 且有表归属）
        if col.status == crate::resolve::ResolveStatus::NotFound {
            if let Some(table) = &col.table {
                out.push(
                    SemanticFinding::new(
                        "SEM.002",
                        SemanticSeverity::Error,
                        format!(
                            "Column \"{table}.{}\" does not exist in the catalog.",
                            col.text
                        ),
                        params_of(&[("table", table.as_str()), ("column", col.text.as_str())]),
                    )
                    .with_suggestion("Check the column name against the catalog."),
                );
            }
        }
    }
    // SEM.013 CTE 定义了没被引用（提示）
    let mut referenced: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for col in &section.columns {
        if let Some(t) = &col.table {
            referenced.insert(t.to_lowercase());
        }
    }
    for scope in &section.scopes {
        if let Some(alias) = &scope.alias {
            if !referenced.contains(&alias.to_lowercase()) {
                out.push(
                    SemanticFinding::new(
                        "SEM.013",
                        SemanticSeverity::Info,
                        format!("CTE \"{alias}\" is defined but never referenced."),
                        params_of(&[("cte", alias.as_str())]),
                    )
                    .with_suggestion("Remove the unused CTE or reference it."),
                );
            }
        }
    }
}

// 语义模块只依赖结构模型与归属表；StatementModel 的类型别名供签名整洁。
use crate::model::StatementModel;
