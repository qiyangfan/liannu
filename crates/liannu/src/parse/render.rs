//! guard 专用：把谓词并进语法树并渲染成 SQL（适配层的「出」方向，code-design 3.4 的 ⑤）。
//!
//! 渲染归一差异（关键字大小写、空格形态）是允许的——契约只要求语义等价，
//! 产物自检（再判定 + 语句类型与表引用一致）守住了语义面。

use sqlparser::ast::{
    BinaryOperator, Expr, Ident as PIdent, InTarget, Query, SetExpr, Statement, TableFactor, Value,
};

use crate::scope::InjectPlan;

/// 最外层 Select 的 FROM 首项别名（模型里没存别名，计划阶段从这里取）。
pub(crate) fn main_table_alias(stmt: &Statement) -> Option<PIdent> {
    let Statement::Query(query) = stmt else {
        return None;
    };
    let SetExpr::Select(select) = effective_body(&query.body) else {
        return None;
    };
    let first = select.from.first()?;
    let TableFactor::Table { alias, .. } = &first.relation else {
        return None;
    };
    alias.as_ref().map(|a| a.name.clone())
}

/// 剥掉集合运算嵌套（`Query` 套娃）后的最外层查询体；全仓唯一的
/// 「取根 Select」入口，adapt / engine / render 共用。
pub(crate) fn effective_body(body: &SetExpr) -> &SetExpr {
    match body {
        SetExpr::Query(inner) => effective_body(&inner.body),
        other => other,
    }
}

fn placeholder(name: &str) -> Expr {
    // Value::Placeholder 按存储字符串原样渲染，直接带冒号即得 :name 形态
    Expr::Value(Value::Placeholder(format!(":{name}")).into())
}

fn build_predicate(plan: &InjectPlan) -> Expr {
    // 限定名保留原引用的引号形态（quote_style 原样带回）
    let qualifier = PIdent {
        value: plan.qualifier_text.clone(),
        quote_style: plan.quote_style,
        span: sqlparser::tokenizer::Span::empty(),
    };
    let column = PIdent {
        value: plan.column.clone(),
        quote_style: None,
        span: sqlparser::tokenizer::Span::empty(),
    };
    let col_expr = Expr::CompoundIdentifier(vec![qualifier, column]);
    let placeholders: Vec<Expr> = plan.params.iter().map(|p| placeholder(p)).collect();
    match placeholders.len() {
        1 => Expr::BinaryOp {
            left: Box::new(col_expr),
            op: BinaryOperator::Eq,
            right: Box::new(placeholders.into_iter().next().expect("exactly one")),
        },
        _ => Expr::In {
            expr: Box::new(col_expr),
            target: InTarget::List(placeholders),
            negated: false,
            global: false,
        },
    }
}

/// 在语句副本上把谓词 AND 进最外层 WHERE 并渲染成 SQL。
/// SQL 文本不含任何过滤值（值走绑定参数）；不可注入形态由调用方先经 scope::why_not 排除。
pub(crate) fn render(stmt: &Statement, plan: &InjectPlan) -> Option<String> {
    let Statement::Query(_) = stmt else {
        return None;
    };
    let mut clone = stmt.clone();
    let Statement::Query(qm) = &mut clone else {
        return None;
    };
    let qm = strip_parens_mut(qm);
    let SetExpr::Select(select) = &mut *qm.body else {
        return None;
    };
    let predicate = build_predicate(plan);
    select.selection = Some(match select.selection.take() {
        Some(existing) => Expr::BinaryOp {
            // 原条件整体加括号（优先级不受新谓词影响）
            left: Box::new(Expr::Nested(Box::new(existing))),
            op: BinaryOperator::And,
            right: Box::new(predicate),
        },
        None => predicate,
    });
    Some(clone.to_string())
}

/// 剥掉 mutable 侧的括号（与 adapt::effective_body 对应）。
fn strip_parens_mut(query: &mut Query) -> &mut Query {
    if matches!(*query.body, SetExpr::Query(_)) {
        let SetExpr::Query(inner) = &mut *query.body else {
            unreachable!("matched above")
        };
        strip_parens_mut(inner)
    } else {
        query
    }
}
