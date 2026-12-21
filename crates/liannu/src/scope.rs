//! guard：判定可不可以注入、生成注入计划（code-design 3.4 的 ④）。
//!
//! 判定层只产出「要注入什么」，不认识语法树；渲染是适配层的本职
//! （`parse::render`）。不可注入的形态一律拒绝，结果里没有 SQL 文本。

use crate::model::StatementModel;
use crate::report::{Params, RowFilter};

/// 不可注入的原因（params.reason 的取值）。026 收口后的口径：
/// 只给过滤条件（001 临时规则）而语句定位不到可注入的主表形态
/// （集合运算、VALUES 根、派生表/CTE 主表、表函数、无 FROM）一律按
/// MAIN_TABLE_NOT_FOUND 拒绝（guard-cli 与 row-injection 规格的枚举口径）；
/// 策略行级规则的逐表注入路径上，命中规则的站点落在不可包装形态
/// （ONLY / TABLESAMPLE / PIVOT / UNPIVOT / 表达式位置 IN 表引用）用
/// UNSUPPORTED_TABLE_FORM，目录标视图且无对应规则用 VIEW_WITHOUT_RULE；
/// 列级放行通道的不可改写形态维持 UNSUPPORTED_BODY（fail-closed）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeReason {
    MultiStatement,
    UnsupportedTableForm,
    ViewWithoutRule,
    UnsupportedBody,
    MainTableNotFound,
}

impl ScopeReason {
    pub fn word(self) -> &'static str {
        match self {
            ScopeReason::MultiStatement => "MULTI_STATEMENT",
            ScopeReason::UnsupportedTableForm => "UNSUPPORTED_TABLE_FORM",
            ScopeReason::ViewWithoutRule => "VIEW_WITHOUT_RULE",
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

/// 「只给过滤条件」路径（001 口径）的注入前置判定：过滤条件是主表的临时
/// 行级规则，主表定位不到就注入不了。定位不到 = 最外层不是「单个 SELECT 且
/// FROM 首项为基表」——集合运算、VALUES 根、TABLE 简写、派生表/CTE 主表、
/// 表函数、无 FROM 一律按 MAIN_TABLE_NOT_FOUND（guard-cli 规格的枚举口径）。
/// 多条语句按 MULTI_STATEMENT 先拦。
/// 前提：判定的结论是 PASS（不是 PASS 时 guard 已在 ② 返回 Blocked）。
pub(crate) fn why_not_filter(models: &[&StatementModel]) -> Option<ScopeReason> {
    if models.len() > 1 {
        return Some(ScopeReason::MultiStatement);
    }
    let model = models.first()?;
    // 最外层有效查询体必须是单个 SELECT；其余形态（集合运算、TABLE 简写、
    // VALUES、写语句在 PASS 前提下不可达）定位不到主表
    let root = model.queries.first()?;
    match root.body {
        crate::model::BodyKind::Select => {}
        _ => return Some(ScopeReason::MainTableNotFound),
    }
    // FROM 首项必须是基表；主表定位不到（无 FROM）同因拒绝（006 任务 6.3）
    let Some(main) = model.main_table.as_ref() else {
        return Some(ScopeReason::MainTableNotFound);
    };
    match main.kind {
        crate::model::TableKind::Base => {}
        crate::model::TableKind::Cte | crate::model::TableKind::Function => {
            return Some(ScopeReason::MainTableNotFound)
        }
    }
    None
}

/// 生成注入计划：限定名（别名优先、无别名时用主表名）、列名、参数名列表。
/// 别名的引号形态由调用方从语法树取（render::main_table_alias）；
/// 无别名时主表名按方言的标识符引用符补引号形态。`first` 为参数编号起点
/// （注入编号避开语句里用户自带的 `:ds_N`：从用户最大序号 +1 起编，无用户
/// 占位符传 0）——与逐表注入路径同一撞名避让口径。
pub(crate) fn plan(
    model: &StatementModel,
    alias: Option<Qualifier>,
    fallback_quote: char,
    filter: &RowFilter,
    first: usize,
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
    let params = (first..first + count).map(|i| format!("ds_{i}")).collect();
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
    use crate::model::StmtKind;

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
    fn filter_path_injectable_select_with_base_main_table() {
        let m = base_model("goods", crate::model::BodyKind::Select);
        assert_eq!(why_not_filter(&[&m]), None);
    }

    #[test]
    fn filter_path_multi_statement_rejected() {
        let m = base_model("goods", crate::model::BodyKind::Select);
        assert_eq!(why_not_filter(&[&m, &m]), Some(ScopeReason::MultiStatement));
    }

    #[test]
    fn filter_path_set_operation_reports_main_table_not_found() {
        // 026 口径：只给过滤条件而最外层是集合运算 → 定位不到主表
        // （guard-cli 与 row-injection 规格的枚举；scope-guard 旧场景
        // SET_OPERATION 与本节冲突，按多数口径收敛，见 HANDOFF 勘误记录）
        let mut m = base_model("goods", crate::model::BodyKind::SetOperation);
        m.kind = StmtKind::SetOperation;
        m.main_table = None;
        assert_eq!(why_not_filter(&[&m]), Some(ScopeReason::MainTableNotFound));
    }

    #[test]
    fn filter_path_derived_and_function_main_reports_main_table_not_found() {
        // 派生表 / CTE 主表 / 表函数：过滤临时规则无处安放
        for kind in [
            crate::model::TableKind::Cte,
            crate::model::TableKind::Function,
        ] {
            let mut m = base_model("goods", crate::model::BodyKind::Select);
            if let Some(t) = m.main_table.as_mut() {
                t.kind = kind;
            }
            assert_eq!(why_not_filter(&[&m]), Some(ScopeReason::MainTableNotFound));
        }
        // 无 FROM
        let mut m = base_model("goods", crate::model::BodyKind::Select);
        m.main_table = None;
        assert_eq!(why_not_filter(&[&m]), Some(ScopeReason::MainTableNotFound));
    }

    #[test]
    fn filter_path_values_root_reports_main_table_not_found() {
        let mut m = base_model("goods", crate::model::BodyKind::Values);
        m.kind = StmtKind::Values;
        m.main_table = None;
        m.tables.clear();
        assert_eq!(why_not_filter(&[&m]), Some(ScopeReason::MainTableNotFound));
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
            0,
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
            2,
        );
        assert_eq!(injected2.qualifier_text, "goods");
        assert_eq!(injected2.params, vec!["ds_2"]);
    }
}
