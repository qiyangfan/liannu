//! guard：判定可不可以注入、生成注入计划（code-design 3.4 的 ④）。
//!
//! 判定层只产出「要注入什么」，不认识语法树；渲染是适配层的本职
//! （`parse::render`）。不可注入的形态一律拒绝，结果里没有 SQL 文本。

use crate::model::{StatementModel, StmtKind};
use crate::report::{Params, RowFilter};

/// 不可注入的原因（params.reason 的取值）。规格定的四个原因之外，
/// CTE 主表按 DERIVED_TABLE 拒绝（CTE 可投影常量列、可遮蔽真表名——行级过滤
/// 谓词无法证明列来源，语义上是派生表，对抗评审缺陷 2）；括号包裹的 TABLE
/// 简写用 UNSUPPORTED_BODY（fail-closed：没有可注入的 WHERE 位）；
/// 语句通过可注入性检查但定位不到主表（无 FROM、别名不可用）用
/// MAIN_TABLE_NOT_FOUND（006 任务 6.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeReason {
    MultiStatement,
    SetOperation,
    DerivedTable,
    TableFunction,
    UnsupportedBody,
    MainTableNotFound,
}

impl ScopeReason {
    pub fn word(self) -> &'static str {
        match self {
            ScopeReason::MultiStatement => "MULTI_STATEMENT",
            ScopeReason::SetOperation => "SET_OPERATION",
            ScopeReason::DerivedTable => "DERIVED_TABLE",
            ScopeReason::TableFunction => "TABLE_FUNCTION",
            ScopeReason::UnsupportedBody => "UNSUPPORTED_BODY",
            ScopeReason::MainTableNotFound => "MAIN_TABLE_NOT_FOUND",
        }
    }
}

/// 注入计划：限定名（保留原引用的引号形态）、列名、参数名列表——纯数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InjectPlan {
    /// 谓词限定名文本（别名或主表名）。
    pub qualifier_text: String,
    /// 原引用的引号形态（None 表示不加引号）。
    pub quote_style: Option<char>,
    /// 过滤列名（已按合法标识符校验）。
    pub column: String,
    /// 参数名列表：ds_0 起按序编号；个数由 RowFilter 决定。
    pub params: Vec<String>,
}

/// 谓词限定名的取值（别名优先、无别名时用主表名）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Qualifier {
    pub text: String,
    pub quote_style: Option<char>,
}

/// 说注入不了的原因（code-design 3.4 的 ③）。
/// 前提：判定的结论是 PASS（不是 PASS 时 guard 已在 ② 返回 Blocked）。
pub(crate) fn why_not(models: &[&StatementModel]) -> Option<ScopeReason> {
    if models.len() > 1 {
        return Some(ScopeReason::MultiStatement);
    }
    let model = models.first()?;
    match model.kind {
        StmtKind::Query | StmtKind::SetOperation | StmtKind::Subquery => {}
        _ => return Some(ScopeReason::UnsupportedBody),
    }
    // 最外层有效查询体：集合运算直接拒绝；TABLE 简写没有 WHERE 位
    // （root kind 已保证 readonly，此处的非 SELECT 形态只剩集合运算与 TABLE 简写）
    let root = model.queries.first()?;
    match root.body {
        crate::model::BodyKind::Select => {}
        crate::model::BodyKind::SetOperation => return Some(ScopeReason::SetOperation),
        crate::model::BodyKind::Table => return Some(ScopeReason::UnsupportedBody),
        // Values 与 Write 在 PASS 的前提下不可达（防火墙已拦）
        _ => return Some(ScopeReason::UnsupportedBody),
    }
    // 最外层 FROM 首项：基表才可注入；CTE 与派生表同样拒绝（无法证明过滤列
    // 的来源——可投影常量列让谓词空转），表函数单独有原因；语句根本没有
    // 可定位的主表（无 FROM）按 MAIN_TABLE_NOT_FOUND（006 任务 6.3）。
    let Some(main) = model.main_table.as_ref() else {
        // 主表不可归属：语句里还有表引用（派生表等不可归属的来源）按派生表拒绝；
        // 连任何表引用都没有（如 SELECT 1）才是「定位不到主表」（006 任务 6.3）。
        return if model.tables.is_empty() {
            Some(ScopeReason::MainTableNotFound)
        } else {
            Some(ScopeReason::DerivedTable)
        };
    };
    match main.kind {
        crate::model::TableKind::Base => {}
        crate::model::TableKind::Cte => return Some(ScopeReason::DerivedTable),
        crate::model::TableKind::Function => return Some(ScopeReason::TableFunction),
    }
    None
}

/// 生成注入计划：限定名（别名优先、无别名时用主表名）、列名、参数名列表。
/// 别名的引号形态由调用方从语法树取（render::main_table_alias）；
/// 无别名时主表名按方言的标识符引用符补引号形态。
pub(crate) fn plan(
    model: &StatementModel,
    alias: Option<Qualifier>,
    fallback_quote: char,
    filter: &RowFilter,
) -> InjectPlan {
    let qualifier = alias.unwrap_or_else(|| {
        let name =
            model
                .main_table
                .as_ref()
                .map(|t| t.name.clone())
                .unwrap_or(crate::model::Ident {
                    text: String::new(),
                    quoted: false,
                    span: None,
                });
        Qualifier {
            text: name.text,
            quote_style: name.quoted.then_some(fallback_quote),
        }
    });
    let count = match filter {
        RowFilter::Eq { .. } => 1usize,
        RowFilter::In { values, .. } => *values,
    };
    let params = (0..count).map(|i| format!("ds_{i}")).collect();
    InjectPlan {
        qualifier_text: qualifier.text,
        quote_style: qualifier.quote_style,
        column: filter.column().to_string(),
        params,
    }
}

/// SCOPE_NOT_APPLIED 问题项的 params。
pub(crate) fn scope_finding_params(reason: ScopeReason) -> Params {
    let mut params = Params::new();
    params.insert("reason".to_string(), reason.word().into());
    params
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(text: &str) -> crate::model::Ident {
        crate::model::Ident {
            text: text.to_string(),
            quoted: false,
            span: None,
        }
    }

    fn base_model(main_name: &str, body: crate::model::BodyKind) -> StatementModel {
        StatementModel {
            sem005_drop_order: false,
            audit: Default::default(),
            kind: StmtKind::Query,
            queries: vec![crate::model::QueryNode {
                body,
                into: false,
                locks: vec![],
                is_root: true,
                has_limit: false,
                offset: None,
                order_by: Vec::new(),
                block_depth: 1,
                shape: None,
                dedup_set_op: false,
                set_op: None,
                canonical: String::new(),
                correlated: false,
                in_projection: false,
            }],
            tables: vec![crate::model::TableRef {
                catalog: None,
                schema: None,
                name: ident(main_name),
                kind: crate::model::TableKind::Base,
                remote: false,
                dynamic_name: false,
            }],
            funcs: vec![],
            main_table: Some(crate::model::TableRef {
                catalog: None,
                schema: None,
                name: ident(main_name),
                kind: crate::model::TableKind::Base,
                remote: false,
                dynamic_name: false,
            }),
            depth: 1,
        }
    }

    #[test]
    fn injectable_select_with_base_main_table() {
        let m = base_model("goods", crate::model::BodyKind::Select);
        assert_eq!(why_not(&[&m]), None);
    }

    #[test]
    fn multi_statement_rejected() {
        let m = base_model("goods", crate::model::BodyKind::Select);
        assert_eq!(why_not(&[&m, &m]), Some(ScopeReason::MultiStatement));
    }

    #[test]
    fn set_operation_rejected() {
        let mut m = base_model("goods", crate::model::BodyKind::SetOperation);
        m.kind = StmtKind::SetOperation;
        assert_eq!(why_not(&[&m]), Some(ScopeReason::SetOperation));
    }

    #[test]
    fn table_function_rejected() {
        let mut m = base_model("goods", crate::model::BodyKind::Select);
        if let Some(t) = m.main_table.as_mut() {
            t.kind = crate::model::TableKind::Function;
        }
        assert_eq!(why_not(&[&m]), Some(ScopeReason::TableFunction));
    }

    #[test]
    fn no_main_table_rejected() {
        let mut m = base_model("goods", crate::model::BodyKind::Select);
        m.main_table = None;
        assert!(why_not(&[&m]).is_some());
    }

    #[test]
    fn plan_param_numbering() {
        let m = base_model("goods", crate::model::BodyKind::Select);
        let alias = Some(Qualifier {
            text: "g".to_string(),
            quote_style: None,
        });
        let injected = plan(
            &m,
            alias,
            '"',
            &RowFilter::In {
                column: "dept_id".to_string(),
                values: 3,
            },
        );
        assert_eq!(injected.qualifier_text, "g");
        assert_eq!(injected.params, vec!["ds_0", "ds_1", "ds_2"]);
        let injected2 = plan(
            &m,
            None,
            '"',
            &RowFilter::Eq {
                column: "create_by".to_string(),
            },
        );
        assert_eq!(injected2.qualifier_text, "goods");
        assert_eq!(injected2.params, vec!["ds_0"]);
    }
}
