//! 列级权限改写（006）：脱敏表达式替换与星号展开（树消费边界）。
//!
//! 替换按「列引用的 (行,列) span」精确对齐——span 来自解析器 token，与名称解析
//! 产出的位置同源，不做名字猜配。谓词位置（WHERE/GROUP BY/ORDER BY/HAVING/
//! 窗口）不改写：改写后幸存的脱敏列引用由引擎对产物重解析，判
//! MASKED_IN_PREDICATE（fail-closed，绝不在谓词里静默遮盖）。
//! 星号展开按引擎给定的显式列表文本整体替换；不可解析的替换文本按
//! 「展开失败」处理（返回 None，调用方 fail-closed 拒绝）。

use std::collections::HashMap;

use sqlparser::ast::{
    Expr, ObjectNamePart, Query, Select, SelectItem, SetExpr, Statement, Visit, Visitor, VisitorMut,
};
use sqlparser::tokenizer::Span;

/// 脱敏替换：目标列引用 span（行1,列1,行2,列2）→ 完整替换表达式文本；
/// alias 存在时（裸列引用）替换发生在 select 项层级，补 `AS 别名` 保住输出列名。
#[derive(Clone)]
pub(crate) struct MaskSpec {
    pub span: (u64, u64, u64, u64),
    pub expr_sql: String,
    pub alias: Option<String>,
}

/// 星号展开：展开后的显式选择列表文本（引擎按目录列序与动作剔除/包装生成）。
pub(crate) struct StarSpec {
    pub items_sql: String,
}

/// CTE 名对应的定义体投影文本（外层星号展开用）：克隆内层选择列表，
/// 内层自身的脱敏替换按 span 独立生效（克隆项同 span 命中同一改写）。
pub(crate) fn cte_projection_text(stmt: &Statement, cte_name: &str) -> Option<String> {
    let Statement::Query(query) = stmt else {
        return None;
    };
    let with = query.with.as_ref()?;
    for cte in &with.cte_tables {
        if cte.alias.name.value.eq_ignore_ascii_case(cte_name) {
            let items: Vec<String> = match &*cte.query.body {
                SetExpr::Select(select) => select
                    .projection
                    .iter()
                    .map(|item| item.to_string())
                    .collect(),
                _ => return None,
            };
            return Some(items.join(", "));
        }
    }
    None
}

/// 星号项扫描（整棵树，只读遍历）：个数与各限定名（None = 裸 `*`）。
pub(crate) fn scan_stars(stmt: Option<&Statement>) -> Vec<Option<String>> {
    let mut stars = Vec::new();
    if let Some(stmt) = stmt {
        let _ = stmt.visit(&mut StarScanner { stars: &mut stars });
    }
    stars
}

struct StarScanner<'a> {
    stars: &'a mut Vec<Option<String>>,
}

impl Visitor for StarScanner<'_> {
    type Break = ();

    fn pre_visit_select(&mut self, select: &Select) -> std::ops::ControlFlow<()> {
        for item in &select.projection {
            match item {
                SelectItem::Wildcard(_) => self.stars.push(None),
                SelectItem::QualifiedWildcard(kind, _) => {
                    let qualifier = match kind {
                        sqlparser::ast::SelectItemQualifiedWildcardKind::ObjectName(name) => {
                            match name.0.last() {
                                Some(ObjectNamePart::Identifier(ident)) => {
                                    Some(ident.value.clone())
                                }
                                _ => None,
                            }
                        }
                        sqlparser::ast::SelectItemQualifiedWildcardKind::Expr(_) => None,
                    };
                    self.stars.push(qualifier);
                }
                _ => {}
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 选择列表内的列引用 span 集合（位置分类）：逐个 query 的 projection 项做
/// 叶子收集（嵌套查询由各自 pre_visit_query 钩子分类，不穿透）。
pub(crate) fn projection_ref_spans(
    stmt: Option<&Statement>,
) -> std::collections::HashSet<(u64, u64, u64, u64)> {
    let mut spans = std::collections::HashSet::new();
    if let Some(stmt) = stmt {
        let _ = stmt.visit(&mut ProjectionScanner { spans: &mut spans });
    }
    spans
}

struct ProjectionScanner<'a> {
    spans: &'a mut std::collections::HashSet<(u64, u64, u64, u64)>,
}

impl Visitor for ProjectionScanner<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        if let SetExpr::Select(select) = &*query.body {
            for item in &select.projection {
                match item {
                    SelectItem::UnnamedExpr(expr) | SelectItem::ExprWithAlias { expr, .. } => {
                        let _ = expr.visit(&mut LeafCollector { spans: self.spans });
                    }
                    _ => {}
                }
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 只收集叶子标识符 span，遇到嵌套查询立即停止（外层钩子已按 query 分类）。
struct LeafCollector<'a> {
    spans: &'a mut std::collections::HashSet<(u64, u64, u64, u64)>,
}

impl Visitor for LeafCollector<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, _query: &Query) -> std::ops::ControlFlow<()> {
        std::ops::ControlFlow::Break(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        match expr {
            Expr::Identifier(id) => {
                if let Some(key) = adapt(id.span) {
                    self.spans.insert(key);
                }
            }
            Expr::CompoundIdentifier(parts) => {
                if let Some(last) = parts.last() {
                    if let Some(key) = adapt(last.span) {
                        self.spans.insert(key);
                    }
                }
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// 替换 expr 的内部 span 全部清零：改写器按 span 匹配，清零保证替换体不被
/// 二次命中；产物里这些引用由脱敏表达式自身承载（不再参与位置判定）。
fn strip_spans(expr: &mut Expr) {
    match expr {
        Expr::Identifier(id) => id.span = Span::empty(),
        Expr::CompoundIdentifier(parts) => {
            for part in parts {
                part.span = Span::empty();
            }
        }
        Expr::BinaryOp { left, right, .. } => {
            strip_spans(left);
            strip_spans(right);
        }
        Expr::UnaryOp { expr, .. } => strip_spans(expr),
        Expr::Nested(expr) => strip_spans(expr),
        Expr::Function(func) => {
            // 0.64 FunctionArguments 的递归面收敛到子表达式集合
            if let sqlparser::ast::FunctionArguments::List(list) = &mut func.args {
                for arg in list.args.iter_mut() {
                    if let sqlparser::ast::FunctionArg::Unnamed(
                        sqlparser::ast::FunctionArgExpr::Expr(e),
                    ) = arg
                    {
                        strip_spans(e);
                    }
                }
            }
        }
        Expr::Cast { expr, .. } => strip_spans(expr),
        Expr::IsNull(expr) | Expr::IsNotNull(expr) => strip_spans(expr),
        _ => {}
    }
}

/// 在语句副本上应用脱敏替换与星号展开，返回改写后的语句。
/// 谓词注入不在此处（render::render 在改写产物上继续做）。
pub(crate) fn rewrite(
    stmt: &Statement,
    masks: &[MaskSpec],
    star: Option<&StarSpec>,
    dialect: crate::dialect::Dialect,
) -> Option<Statement> {
    let mut clone = stmt.clone();
    // 替换表达式按文本去重后预解析（同一形态多次出现共享一个 Expr 源）。
    let mut parsed: HashMap<String, Expr> = HashMap::new();
    for spec in masks {
        if !parsed.contains_key(&spec.expr_sql) {
            let expr = parse_single_expr(&spec.expr_sql, dialect)?;
            parsed.insert(spec.expr_sql.clone(), expr);
        }
    }
    let star_items = match star {
        Some(spec) => parse_projection(&spec.items_sql, dialect)?,
        None => Vec::new(),
    };
    let mut rewriter = ColumnRewriter {
        masks,
        parsed: &parsed,
        star_items: &star_items,
        star_applied: false,
    };
    let _ = sqlparser::ast::VisitMut::visit(&mut clone, &mut rewriter);
    if star.is_some() && !rewriter.star_applied {
        // 星号没能落位（结构不允许）——按展开失败处理。
        return None;
    }
    Some(clone)
}

fn adapt(span: Span) -> Option<(u64, u64, u64, u64)> {
    if span.start.line == 0 || span.end.line == 0 {
        return None;
    }
    Some((
        span.start.line,
        span.start.column,
        span.end.line,
        span.end.column,
    ))
}

/// 解析单个表达式文本（脱敏形态）。解析失败 = 形态不可用（fail-closed）。
fn parse_single_expr(text: &str, dialect: crate::dialect::Dialect) -> Option<Expr> {
    let wrapper = format!("SELECT {text}");
    let statements =
        sqlparser::parser::Parser::parse_sql(crate::parse::parser_for(dialect), &wrapper).ok()?;
    match statements.into_iter().next()? {
        Statement::Query(query) => match *query.body {
            SetExpr::Select(select) => match select.projection.into_iter().next()? {
                SelectItem::UnnamedExpr(expr) => Some(expr),
                SelectItem::ExprWithAlias { expr, .. } => Some(expr),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// 解析一段选择列表文本为 SelectItem 序列（星号展开用）。
fn parse_projection(items_sql: &str, dialect: crate::dialect::Dialect) -> Option<Vec<SelectItem>> {
    let wrapper = format!("SELECT {items_sql} FROM (SELECT 1) AS _liannu_star_probe");
    let statements =
        sqlparser::parser::Parser::parse_sql(crate::parse::parser_for(dialect), &wrapper).ok()?;
    match statements.into_iter().next()? {
        Statement::Query(query) => match *query.body {
            SetExpr::Select(select) => Some(select.projection),
            _ => None,
        },
        _ => None,
    }
}

struct ColumnRewriter<'a> {
    masks: &'a [MaskSpec],
    parsed: &'a HashMap<String, Expr>,
    star_items: &'a [SelectItem],
    star_applied: bool,
}

impl ColumnRewriter<'_> {
    fn lookup(&self, span: Option<(u64, u64, u64, u64)>) -> Option<&Expr> {
        let key = span?;
        let spec = self.masks.iter().find(|m| m.span == key)?;
        self.parsed.get(&spec.expr_sql)
    }
}

impl VisitorMut for ColumnRewriter<'_> {
    type Break = ();

    fn pre_visit_expr(&mut self, expr: &mut Expr) -> std::ops::ControlFlow<()> {
        match expr {
            Expr::Identifier(id) => {
                if let Some(replacement) = self.lookup(adapt(id.span)) {
                    let mut replacement = replacement.clone();
                    strip_spans(&mut replacement);
                    *expr = replacement;
                }
            }
            Expr::CompoundIdentifier(parts) => {
                if let Some(last) = parts.last() {
                    if let Some(replacement) = self.lookup(adapt(last.span)) {
                        let mut replacement = replacement.clone();
                        strip_spans(&mut replacement);
                        *expr = replacement;
                    }
                }
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &mut Select) -> std::ops::ControlFlow<()> {
        // 裸列引用的脱敏替换在 select 项层级进行：整项换成 ExprWithAlias，
        // 输出列名保持不变（006 规格）。
        if self.masks.iter().any(|m| m.alias.is_some()) {
            let mut projection = Vec::with_capacity(select.projection.len());
            for item in select.projection.drain(..) {
                // 裸列引用或限定列引用：span 命中时把整项换成带原列名的表达式。
                let bare_hit = match &item {
                    SelectItem::UnnamedExpr(Expr::Identifier(id)) => self
                        .masks
                        .iter()
                        .find(|m| m.alias.is_some() && Some(m.span) == adapt(id.span))
                        .map(|spec| (spec.clone(), id.clone())),
                    SelectItem::UnnamedExpr(Expr::CompoundIdentifier(parts)) => {
                        parts.last().and_then(|id| {
                            self.masks
                                .iter()
                                .find(|m| m.alias.is_some() && Some(m.span) == adapt(id.span))
                                .map(|spec| (spec.clone(), id.clone()))
                        })
                    }
                    _ => None,
                };
                match bare_hit {
                    Some((spec, mut alias)) => {
                        let mut expr = self
                            .parsed
                            .get(&spec.expr_sql)
                            .expect("mask expression pre-parsed")
                            .clone();
                        strip_spans(&mut expr);
                        alias.span = Span::empty();
                        projection.push(SelectItem::ExprWithAlias { expr, alias });
                    }
                    None => projection.push(item),
                }
            }
            select.projection = projection;
        }
        if self.star_items.is_empty() || self.star_applied {
            return std::ops::ControlFlow::Continue(());
        }
        let mut has_star = false;
        for item in &select.projection {
            if matches!(
                item,
                SelectItem::Wildcard(_) | SelectItem::QualifiedWildcard(_, _)
            ) {
                has_star = true;
            }
        }
        if !has_star {
            return std::ops::ControlFlow::Continue(());
        }
        let mut projection = Vec::with_capacity(select.projection.len() + self.star_items.len());
        for item in select.projection.drain(..) {
            match item {
                SelectItem::Wildcard(_) | SelectItem::QualifiedWildcard(_, _) => {
                    projection.extend(self.star_items.iter().cloned());
                    self.star_applied = true;
                }
                other => projection.push(other),
            }
        }
        select.projection = projection;
        std::ops::ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;
    use crate::parse::parser_for;

    fn parse_pg(sql: &str) -> Statement {
        let mut statements =
            sqlparser::parser::Parser::parse_sql(parser_for(Dialect::Postgres), sql)
                .expect("postgres parse");
        assert_eq!(statements.len(), 1);
        statements.pop().expect("one statement")
    }

    /// 收集产物中全部 Expr::Identifier 的 span（COL-STRIP 结构断言用）。
    struct SpanCollector {
        spans: Vec<Span>,
    }

    impl Visitor for SpanCollector {
        type Break = ();

        fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
            if let Expr::Identifier(id) = expr {
                self.spans.push(id.span);
            }
            std::ops::ControlFlow::Continue(())
        }
    }

    /// 结构断言：输出中不存在等于 mask span 的标识符 span（正确实现下 strip
    /// 已清零；strip 缺 arm 时变异体在二次命中处套娃挂死，走不到这里）。
    fn assert_mask_span_absent(stmt: &Statement, mask: (u64, u64, u64, u64)) {
        let mut collector = SpanCollector { spans: Vec::new() };
        let _ = stmt.visit(&mut collector);
        assert!(
            collector
                .spans
                .iter()
                .all(|s| { (s.start.line, s.start.column, s.end.line, s.end.column,) != mask }),
            "替换体残留 mask span {mask:?}: {:?}",
            collector.spans
        );
    }

    /// 杀 crates/liannu/src/parse/columns.rs:74:17: delete match arm
    ///   SelectItem::QualifiedWildcard(kind, _) in StarScanner::pre_visit_select
    /// 杀 crates/liannu/src/parse/columns.rs:78:33: delete match arm
    ///   Some(ObjectNamePart::Identifier(ident)) in StarScanner::pre_visit_select
    /// 限定星号扫描：t.* → [Some("t")]（删 74 → 空 vec；删 78 → [None]）；
    /// 裸 * → [None] 对照（现有星号用例只有裸 *）。
    #[test]
    fn scan_stars_distinguishes_bare_and_qualified() {
        let bare = scan_stars(Some(&parse_pg("SELECT * FROM t")));
        assert_eq!(bare, vec![None]);
        let qualified = scan_stars(Some(&parse_pg("SELECT t.* FROM t")));
        assert_eq!(qualified, vec![Some("t".to_string())]);
    }

    /// 杀 crates/liannu/src/parse/columns.rs:148:13: delete match arm
    ///   Expr::CompoundIdentifier(parts) in LeafCollector::pre_visit_expr
    /// 限定列引用 span 必须入集：t.phone 的末段 phone 落 (1,10,1,15)；
    /// 裸列 phone (1,8,1,13) 对照（走 Identifier arm，不受该变异影响）。
    #[test]
    fn projection_ref_spans_include_compound_identifiers() {
        let spans = projection_ref_spans(Some(&parse_pg("SELECT t.phone FROM t")));
        assert!(spans.contains(&(1, 10, 1, 15)), "{spans:?}");
        let bare = projection_ref_spans(Some(&parse_pg("SELECT phone FROM t")));
        assert!(bare.contains(&(1, 8, 1, 13)), "{bare:?}");
    }

    /// 杀 crates/liannu/src/parse/columns.rs:302:13: delete match arm
    ///   Expr::CompoundIdentifier(parts) in ColumnRewriter::pre_visit_expr
    /// 限定列引用必须被改写（arm 删除 → 原样未改写被杀）。
    #[test]
    fn rewrite_replaces_compound_identifier() {
        let stmt = parse_pg("SELECT t.phone FROM t");
        let masks = [MaskSpec {
            span: (1, 10, 1, 15),
            expr_sql: "'***'".to_string(),
            alias: None,
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT '***' FROM t");
    }

    /// 杀 crates/liannu/src/parse/columns.rs:164:5: replace strip_spans with ()
    /// 杀 crates/liannu/src/parse/columns.rs:165:9: delete match arm
    ///   Expr::Identifier(id) in strip_spans
    /// 杀 crates/liannu/src/parse/columns.rs:171:9: delete match arm
    ///   Expr::BinaryOp { left, right, .. } in strip_spans
    /// COL-STRIP 形态 1：替换体 `phone + 1` 在 wrapper `SELECT phone + 1` 里的
    /// 左操作数恰落回 mask span (1,8,1,13)。strip 缺位 → 替换体残留 mask span →
    /// 遍历二次命中套娃挂死（超时杀）；正确实现输出干净。
    #[test]
    fn strip_clears_binaryop_replacement_spans() {
        let stmt = parse_pg("SELECT phone FROM t");
        let masks = [MaskSpec {
            span: (1, 8, 1, 13),
            expr_sql: "phone + 1".to_string(),
            alias: Some("phone".to_string()),
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT phone + 1 AS phone FROM t");
        assert_mask_span_absent(&out, (1, 8, 1, 13));
    }

    /// 杀 crates/liannu/src/parse/columns.rs:175:9: delete match arm
    ///   Expr::UnaryOp { expr, .. } in strip_spans
    /// COL-STRIP 形态 2：替换体 `-phone` 的内层 phone 落回 (1,9,1,14)。
    /// 渲染按 0.64：外层 Minus 套算符开头表达式补空格 → `- -phone`。
    #[test]
    fn strip_clears_unaryop_replacement_spans() {
        let stmt = parse_pg("SELECT -phone FROM t");
        let masks = [MaskSpec {
            span: (1, 9, 1, 14),
            expr_sql: "-phone".to_string(),
            alias: None,
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT - -phone FROM t");
        assert_mask_span_absent(&out, (1, 9, 1, 14));
    }

    /// 杀 crates/liannu/src/parse/columns.rs:176:9: delete match arm
    ///   Expr::Nested(expr) in strip_spans
    /// COL-STRIP 形态 3：替换体 `( phone )`（括号后补空格）使内层 phone 恰落
    /// (1,10,1,15)——报告原配 `(phone)` 落 (1,9,1,14) 不碰撞（见文件头第 3 条）。
    #[test]
    fn strip_clears_nested_replacement_spans() {
        let stmt = parse_pg("SELECT q(phone) FROM t");
        let masks = [MaskSpec {
            span: (1, 10, 1, 15),
            expr_sql: "( phone )".to_string(),
            alias: None,
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT q((phone)) FROM t");
        assert_mask_span_absent(&out, (1, 10, 1, 15));
    }

    /// 杀 crates/liannu/src/parse/columns.rs:177:9: delete match arm
    ///   Expr::Function(func) in strip_spans
    /// COL-STRIP 形态 4：替换体 `f(phone)` 的内层 phone 落回 (1,10,1,15)。
    #[test]
    fn strip_clears_function_replacement_spans() {
        let stmt = parse_pg("SELECT q(phone) FROM t");
        let masks = [MaskSpec {
            span: (1, 10, 1, 15),
            expr_sql: "f(phone)".to_string(),
            alias: None,
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT q(f(phone)) FROM t");
        assert_mask_span_absent(&out, (1, 10, 1, 15));
    }

    /// 杀 crates/liannu/src/parse/columns.rs:191:9: delete match arm
    ///   Expr::IsNull(expr) | Expr::IsNotNull(expr) in strip_spans
    /// COL-STRIP 形态 5：替换体 `phone IS NULL` 的内层 phone 落回 (1,8,1,13)，
    /// alias 路径（裸列项整项换 ExprWithAlias）。
    #[test]
    fn strip_clears_is_null_replacement_spans() {
        let stmt = parse_pg("SELECT phone FROM t");
        let masks = [MaskSpec {
            span: (1, 8, 1, 13),
            expr_sql: "phone IS NULL".to_string(),
            alias: Some("phone".to_string()),
        }];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT phone IS NULL AS phone FROM t");
        assert_mask_span_absent(&out, (1, 8, 1, 13));
    }

    /// 杀 crates/liannu/src/parse/columns.rs:252:17: delete match arm
    ///   SelectItem::ExprWithAlias { expr, .. } in parse_single_expr
    /// 别名列文本必须可解析为表达式（arm 删除 → None → rewrite fail-closed）；
    /// 星号对照仍 None（`_` arm 语义不变）。
    #[test]
    fn parse_single_expr_accepts_aliased_expression() {
        assert!(parse_single_expr("phone p", Dialect::Postgres).is_some());
        assert!(parse_single_expr("*", Dialect::Postgres).is_none());
    }

    /// 杀 crates/liannu/src/parse/columns.rs:327:53: replace && with || in
    ///   ColumnRewriter::pre_visit_select
    /// bare_hit 的 find 条件必须「有别名 且 span 命中」同时成立：|| 变异下
    /// other（无别名命中）被带别名的 phone mask 顶替 → 文本变化被杀。
    #[test]
    fn bare_hit_requires_both_alias_and_span() {
        let stmt = parse_pg("SELECT phone, other FROM t");
        let masks = [
            MaskSpec {
                span: (1, 8, 1, 13),
                expr_sql: "'***'".to_string(),
                alias: Some("phone".to_string()),
            },
            MaskSpec {
                span: (1, 15, 1, 20),
                expr_sql: "'###'".to_string(),
                alias: None,
            },
        ];
        let out = rewrite(&stmt, &masks, None, Dialect::Postgres).expect("rewrite");
        assert_eq!(out.to_string(), "SELECT '***' AS phone, '###' FROM t");
    }
}
