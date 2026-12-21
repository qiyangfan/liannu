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

impl SemanticSeverity {
    /// 对外词（与序列化形态一致；人读输出禁用 Debug 形态）。
    pub fn word(self) -> &'static str {
        match self {
            SemanticSeverity::Error => "error",
            SemanticSeverity::Warning => "warning",
            SemanticSeverity::Info => "info",
        }
    }
}

/// 语义问题项（沿用 001 问题项的字段结构：编号、级别、语句归属、位置、参数、建议）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SemanticFinding {
    pub rule: &'static str,
    pub severity: SemanticSeverity,
    pub message: String,
    /// 语句归属：逐语句检查的规则带真实序号；作用域级规则（合并段上判定）
    /// 为 0，表示归属跨语句（ADR-0072 批次评审 D-16）。
    pub statement: usize,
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
        statement: usize,
        message: String,
        params: Params,
    ) -> Self {
        Self {
            rule,
            severity,
            statement,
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
/// 表/列不存在的判定与目录匹配同口径（023）：方言事实 + 目录策略合成匹配模式，
/// 引用侧带引号标记——不再私设折叠。
pub(crate) fn check(
    statements: &[&StatementModel],
    section: &crate::resolve::ResolvedSection,
    dialect: crate::dialect::Dialect,
    catalog: Option<&Catalog>,
    out: &mut Vec<SemanticFinding>,
) {
    let Some(catalog) = catalog else {
        return;
    };
    // 表类口径一次合成（023 D2）；列类口径由 resolve 的归属结果承载
    let table_mode = dialect
        .pack()
        .identifier_matching
        .with_policy_stricter(catalog.case_sensitive)
        .table_mode();
    for (stmt_index, model) in statements.iter().enumerate() {
        for table_ref in &model.tables {
            // SEM.001 表不在目录里（完整性前提：所在 schema 完整才判）
            if table_ref.kind != crate::model::TableKind::Base || table_ref.remote {
                continue;
            }
            {
                // 未限定名按目录的默认 schema / 搜索路径解析（003 任务 2.x 的口径）。
                // default_schema 是目录自身的内部名，按 canonical 参与比较（不走
                // 引用侧折叠——否则折大写方言上 schema 过滤失配，SEM.001 被静默跳过）
                let schema_ref = table_ref
                    .schema
                    .as_ref()
                    .map(|s| (s.text.as_str(), s.quoted))
                    .or(catalog.default_schema.as_deref().map(|s| (s, true)));
                if let crate::catalog::TableLookup::NotFound = catalog.find_table(
                    schema_ref,
                    (&table_ref.name.text, table_ref.name.quoted),
                    table_mode,
                ) {
                    // 未限定名省略点号：".ghost_table" 是非法形态（评审发现 D-7）
                    let full = match table_ref.schema.as_ref() {
                        Some(s) => format!("{}.{}", s.text, table_ref.name.text),
                        None => table_ref.name.text.clone(),
                    };
                    let mut finding = SemanticFinding::new(
                        "SEM.001",
                        SemanticSeverity::Error,
                        stmt_index,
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
    // SEM.003/SEM.002 在合并作用域段上判定：语句归属未知，记 0（跨语句）
    for col in &section.columns {
        if col.status == crate::resolve::ResolveStatus::Ambiguous {
            out.push(
                SemanticFinding::new(
                    "SEM.003",
                    SemanticSeverity::Error,
                    0,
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
                        0,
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
    // SEM.013 CTE/派生表别名定义了没被引用（提示；来源标记见 resolve ScopeSummary）
    let mut referenced: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for col in &section.columns {
        if let Some(t) = &col.table {
            referenced.insert(t.to_ascii_lowercase());
        }
    }
    for scope in &section.scopes {
        if let Some(alias) = &scope.alias {
            if !referenced.contains(&alias.to_ascii_lowercase()) {
                let origin = match scope.origin {
                    Some(crate::resolve::ScopeOrigin::Cte) => "CTE",
                    _ => "derived table alias",
                };
                out.push(
                    SemanticFinding::new(
                        "SEM.013",
                        SemanticSeverity::Info,
                        0,
                        format!("{origin} \"{alias}\" is defined but never referenced."),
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

// 变异补漏（夜批 2026-12-20）：SemanticSeverity::word 词表此前零直测
// （消费出口在 interpret.rs 的人读输出）。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semantic_severity_words_match_serialized_form() {
        // 杀 semantic.rs:25:9（SemanticSeverity::word → ""，以及任何与 serde
        // snake_case 形态的漂移）。与 report.rs word 族同簇：逐变体精确断言 +
        // 一致性循环。
        assert_eq!(SemanticSeverity::Error.word(), "error");
        assert_eq!(SemanticSeverity::Warning.word(), "warning");
        assert_eq!(SemanticSeverity::Info.word(), "info");
        for v in [
            SemanticSeverity::Error,
            SemanticSeverity::Warning,
            SemanticSeverity::Info,
        ] {
            assert_eq!(
                serde_json::to_value(v).expect("severity serializes"),
                serde_json::Value::String(v.word().to_string()),
                "SemanticSeverity 对外词必须与 snake_case 序列化形态一致"
            );
        }
    }
}
