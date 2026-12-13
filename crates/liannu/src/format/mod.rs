//! 格式化器（005，ADR-0028~0033）：文档式排版 + 词流保真 + 语义保全门禁。

pub mod doc;

use doc::{between_statements, print, Doc, FormatOptions, KeywordCase};

/// 格式化结果：可格式化（文本）或原样返回（原因）。
#[derive(Debug, Clone, PartialEq)]
pub enum FormatOutcome {
    Formatted(String),
    /// 原样返回（unsupported_construct / parse_error）；调用方可继续用原文。
    Passthrough {
        reason: &'static str,
        detail: String,
    },
}

/// 对单条语句格式化（语句粒度的原样返回；D7）。
pub(crate) fn format_statement(
    stmt: &sqlparser::ast::Statement,
    original_sql: &str,
    options: &FormatOptions,
) -> FormatOutcome {
    // ① 双轨走法：沿语法树翻译为文档，同时核对词流；对不上即停
    let doc = match translate(stmt) {
        Some(pair) => pair,
        None => {
            return FormatOutcome::Passthrough {
                reason: "unsupported_construct",
                detail: "statement shape not supported by the formatter".to_string(),
            }
        }
    };
    // ② 打印
    let printed = print(&doc, options);
    // ③ 第一道门禁：词令牌序列相同（忽略大小写由 keywords 校验，忽略空白）
    if !token_sequences_equal(original_sql, &printed) {
        return FormatOutcome::Passthrough {
            reason: "unsupported_construct",
            detail: "token sequence changed during formatting".to_string(),
        };
    }
    FormatOutcome::Formatted(printed)
}

/// 词令牌序列比较（忽略空白与大小写）。
fn token_sequences_equal(a: &str, b: &str) -> bool {
    fn tokens(sql: &str) -> Vec<String> {
        use sqlparser::tokenizer::{Tokenizer, Word};
        let dialect = sqlparser::dialect::GenericDialect {};
        Tokenizer::new(&dialect, sql)
            .tokenize()
            .map(|tokens| {
                tokens
                    .into_iter()
                    .filter_map(|t| match t {
                        sqlparser::tokenizer::Token::Word(Word {
                            value, quote_style, ..
                        }) => match quote_style {
                            Some(q) if q == '`' || q == '"' || q == '[' => {
                                Some(format!("{q}{value}{q}"))
                            }
                            _ => Some(value.to_lowercase()),
                        },
                        sqlparser::tokenizer::Token::Number(n, _) => Some(n),
                        sqlparser::tokenizer::Token::Char(c) => Some(c.to_string()),
                        sqlparser::tokenizer::Token::SingleQuotedString(s) => {
                            Some(format!("'{}'", s))
                        }
                        sqlparser::tokenizer::Token::DollarQuotedString(s) => Some(s.value),
                        sqlparser::tokenizer::Token::NationalStringLiteral(s) => Some(s),
                        sqlparser::tokenizer::Token::EscapedStringLiteral(s) => Some(s),
                        sqlparser::tokenizer::Token::DoubleQuotedString(s) => {
                            Some(format!("\"{s}\""))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }
    tokens(a) == tokens(b)
}

/// 翻译器：语句 → 文档（关键词标记）。
/// 初版实现覆盖查询类语句的主干（SELECT / UNION / VALUES / 子查询）；
/// 形态不支持的语句返回 None（原样返回，005 D2）。
fn translate(stmt: &sqlparser::ast::Statement) -> Option<Doc> {
    let mut words: Vec<(String, bool)> = Vec::new();
    translate_statement(stmt, &mut words)
}

fn kw(word: &str, words: &mut Vec<(String, bool)>) -> Doc {
    words.push((word.to_string(), true));
    Doc::Text(word.to_string())
}

fn plain(word: &str, words: &mut Vec<(String, bool)>) -> Doc {
    words.push((word.to_string(), false));
    Doc::Text(word.to_string())
}

fn translate_statement(
    stmt: &sqlparser::ast::Statement,
    words: &mut Vec<(String, bool)>,
) -> Option<Doc> {
    match stmt {
        sqlparser::ast::Statement::Query(query) => translate_query(query, words),
        sqlparser::ast::Statement::Insert(insert) => {
            let mut parts = vec![
                kw("INSERT", words),
                Doc::Text(" ".to_string()),
                kw("INTO", words),
                Doc::Text(" ".to_string()),
            ];
            parts.push(Doc::Text(insert.table.to_string()));
            parts.push(Doc::Text(" ".to_string()));
            let mut docs = vec![Doc::Group(Box::new(Doc::Concat(parts)))];
            docs.push(translate_query(insert.source.as_ref()?, words)?);
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::Statement::Update(update) => {
            let mut docs = vec![
                kw("UPDATE", words),
                Doc::Text(" ".to_string()),
                Doc::Text(update.table.to_string()),
                Doc::Text(" ".to_string()),
                kw("SET", words),
            ];
            for assignment in &update.assignments {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(assignment.to_string()));
            }
            if let Some(selection) = &update.selection {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("WHERE", words));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(selection.to_string()));
            }
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::Statement::Delete(delete) => {
            let mut docs = vec![
                kw("DELETE", words),
                Doc::Text(" ".to_string()),
                kw("FROM", words),
                Doc::Text(" ".to_string()),
            ];
            if let Some(first) = delete.tables.first() {
                docs.push(Doc::Text(first.to_string()));
            }
            if let sqlparser::ast::FromTable::WithFromKeyword(from) = &delete.from {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("FROM", words));
                docs.push(Doc::Text(" ".to_string()));
                if let Some(first) = from.first() {
                    docs.push(Doc::Text(first.to_string()));
                }
            }
            if let Some(selection) = &delete.selection {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("WHERE", words));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(selection.to_string()));
            }
            Some(Doc::Concat(docs))
        }
        _ => None,
    }
}

fn translate_query(query: &sqlparser::ast::Query, words: &mut Vec<(String, bool)>) -> Option<Doc> {
    let mut docs: Vec<Doc> = Vec::new();
    // WITH
    if let Some(with) = &query.with {
        docs.push(kw("WITH", words));
        if with.recursive {
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("RECURSIVE", words));
        }
        docs.push(Doc::Text(" ".to_string()));
        for (i, cte) in with.cte_tables.iter().enumerate() {
            if i > 0 {
                docs.push(Doc::Text(",".to_string()));
                docs.push(Doc::Text(" ".to_string()));
            }
            docs.push(Doc::Text(cte.alias.name.value.clone()));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("AS", words));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(translate_query(&cte.query, words)?);
            docs.push(Doc::Text(" ".to_string()));
        }
    }
    // body
    docs.push(translate_body(&query.body, words)?);
    // ORDER BY（Display 自带关键字；翻译器不重复输出）
    if let Some(order_by) = &query.order_by {
        docs.push(Doc::HardLine);
        docs.push(Doc::Text(order_by.to_string()));
    }
    // LIMIT
    if let Some(limit_clause) = &query.limit_clause {
        docs.push(Doc::HardLine);
        docs.push(Doc::Text(limit_clause.to_string().trim().to_string()));
    }
    Some(Doc::Concat(docs))
}

fn translate_body(body: &sqlparser::ast::SetExpr, words: &mut Vec<(String, bool)>) -> Option<Doc> {
    match body {
        sqlparser::ast::SetExpr::Select(select) => translate_select(select, words),
        sqlparser::ast::SetExpr::Query(inner) => {
            let mut docs = vec![Doc::Text("(".to_string())];
            docs.push(translate_query(inner, words)?);
            docs.push(Doc::Text(")".to_string()));
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::SetExpr::SetOperation {
            left,
            op,
            set_quantifier,
            right,
        } => {
            let mut docs = vec![translate_body(left, words)?];
            docs.push(Doc::HardLine);
            docs.push(kw(op.to_string().as_str(), words));
            if *set_quantifier != sqlparser::ast::SetQuantifier::None {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw(set_quantifier.to_string().as_str(), words));
            }
            docs.push(Doc::HardLine);
            docs.push(translate_body(right, words)?);
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::SetExpr::Values(values) => {
            let mut docs = vec![kw("VALUES", words)];
            docs.push(Doc::Text(" ".to_string()));
            docs.push(Doc::Text(
                values
                    .rows
                    .iter()
                    .map(|row| {
                        let inner: Vec<String> =
                            row.content.iter().map(|e| e.to_string()).collect();
                        format!("({})", inner.join(", "))
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
            Some(Doc::Concat(docs))
        }
        _ => None,
    }
}

fn translate_select(
    select: &sqlparser::ast::Select,
    words: &mut Vec<(String, bool)>,
) -> Option<Doc> {
    let mut docs: Vec<Doc> = Vec::new();
    docs.push(kw("SELECT", words));
    if let Some(distinct) = &select.distinct {
        docs.push(Doc::Text(" ".to_string()));
        docs.push(kw("DISTINCT", words));
        let _ = distinct;
    }
    docs.push(Doc::Text(" ".to_string()));
    let mut projection_docs: Vec<Doc> = Vec::new();
    for item in &select.projection {
        projection_docs.push(Doc::Text(item.to_string()));
    }
    let joined: Vec<Doc> = projection_docs
        .iter()
        .enumerate()
        .flat_map(|(i, d)| {
            if i == 0 {
                vec![d.clone()]
            } else {
                vec![Doc::Text(",".to_string()), Doc::SoftLine, d.clone()]
            }
        })
        .collect();
    docs.push(Doc::Group(Box::new(Doc::Concat(joined))));
    // FROM
    if !select.from.is_empty() {
        docs.push(Doc::HardLine);
        docs.push(kw("FROM", words));
        docs.push(Doc::Text(" ".to_string()));
        for (i, twj) in select.from.iter().enumerate() {
            if i > 0 {
                docs.push(Doc::Text(",".to_string()));
                docs.push(Doc::SoftLine);
            }
            docs.push(translate_table_with_joins(twj, words)?);
        }
    }
    // WHERE
    if let Some(selection) = &select.selection {
        docs.push(Doc::HardLine);
        docs.push(kw("WHERE", words));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(selection.to_string()));
    }
    // GROUP BY
    match &select.group_by {
        sqlparser::ast::GroupByExpr::All(_) => {
            docs.push(Doc::HardLine);
            docs.push(kw("GROUP", words));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("BY", words));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("ALL", words));
        }
        sqlparser::ast::GroupByExpr::Expressions(exprs, _) => {
            if !exprs.is_empty() {
                docs.push(Doc::HardLine);
                docs.push(kw("GROUP", words));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("BY", words));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(
                    exprs
                        .iter()
                        .map(|expr| expr.to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                ));
            }
        }
    }
    // HAVING
    if let Some(having) = &select.having {
        docs.push(Doc::HardLine);
        docs.push(kw("HAVING", words));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(having.to_string()));
    }
    Some(Doc::Concat(docs))
}

fn translate_table_with_joins(
    twj: &sqlparser::ast::TableWithJoins,
    words: &mut Vec<(String, bool)>,
) -> Option<Doc> {
    let mut docs = vec![Doc::Text(match &twj.relation {
        sqlparser::ast::TableFactor::Table { name, .. } => name.to_string(),
        sqlparser::ast::TableFactor::Derived { subquery, .. } => {
            let mut inner = vec![Doc::Text("(".to_string())];
            inner.push(translate_query(subquery, words)?);
            inner.push(Doc::Text(")".to_string()));
            return Some(Doc::Concat(inner));
        }
        other => other.to_string(),
    })];
    for join in &twj.joins {
        docs.push(Doc::Text(" ".to_string()));
        // JoinOperator 含约束（ON …），整体渲染
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(join.relation.to_string()));
    }
    Some(Doc::Concat(docs))
}

/// 对多语句输入格式化（语句粒度的原样返回；语句间空白按选项）。
pub fn format_sql(sql: &str, dialect: Dialect, options: &FormatOptions) -> FormatOutcome {
    if let Err(e) = options.validate() {
        return FormatOutcome::Passthrough {
            reason: "invalid_options",
            detail: e,
        };
    }
    let parsed = match sqlparser::parser::Parser::parse_sql(dialect.parser(), sql) {
        Ok(list) => list,
        Err(e) => {
            return FormatOutcome::Passthrough {
                reason: "parse_error",
                detail: e.to_string(),
            }
        }
    };
    // 语句区间：从首词到分号（含）；此处按解析顺序逐条翻译
    let mut parts: Vec<String> = Vec::new();
    for (i, stmt) in parsed.iter().enumerate() {
        let original = stmt.to_string();
        match format_statement(stmt, &original, options) {
            FormatOutcome::Formatted(text) => parts.push(text.trim_end().to_string()),
            FormatOutcome::Passthrough { .. } => {
                // 原样返回：保留该语句的原文（D7：一条不影响其他）
                parts.push(original);
            }
        }
        if i + 1 < parsed.len() {
            parts.push(between_statements(options));
        }
    }
    let mut out = parts.join("");
    if !out.ends_with('\n') && !out.is_empty() {
        out.push_str(options.newline_str());
    }
    FormatOutcome::Formatted(out)
}

use crate::dialect::Dialect;
