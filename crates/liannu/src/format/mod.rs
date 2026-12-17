//! 格式化器（005，ADR-0028~0033）：文档式排版 + 词流保真 + 语义保全门禁。

pub mod doc;

use doc::{between_statements, print, Doc, FormatOptions, KeywordCase};
use sqlparser::tokenizer::{Token as RawToken, Tokenizer};

/// 原样返回原因的白名单枚举（任务基准 4）：字符串形态与历史一致。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PassthroughReason {
    /// 翻译器不支持的语法形态（或语句边界不可恢复）。
    UnsupportedConstruct,
    /// 解析失败。
    ParseError,
    /// 选项非法。
    InvalidOptions,
    /// 输入超过字节上限。
    InputTooLarge,
    /// 嵌套深度超限。
    DepthExceeded,
}

impl PassthroughReason {
    pub fn as_str(self) -> &'static str {
        match self {
            PassthroughReason::UnsupportedConstruct => "unsupported_construct",
            PassthroughReason::ParseError => "parse_error",
            PassthroughReason::InvalidOptions => "invalid_options",
            PassthroughReason::InputTooLarge => "input_too_large",
            PassthroughReason::DepthExceeded => "depth_exceeded",
        }
    }
}

impl std::fmt::Display for PassthroughReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 格式化结果：可格式化（文本）或原样返回（原因）。
#[derive(Debug, Clone, PartialEq)]
pub enum FormatOutcome {
    Formatted(String),
    /// 原样返回（调用方可继续用原文；语句级粒度的原样返回见 D7）。
    Passthrough {
        reason: PassthroughReason,
        detail: String,
    },
}

/// 对单条语句格式化（语句粒度的原样返回；D7）。
pub(crate) fn format_statement(
    stmt: &sqlparser::ast::Statement,
    original_sql: &str,
    options: &FormatOptions,
) -> FormatOutcome {
    // ① 双轨走法：沿语法树翻译为文档；对不上即停
    let Some(doc) = translate(stmt, options) else {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "statement shape not supported by the formatter".to_string(),
        };
    };
    // ② 打印
    let printed = print(&doc, options);
    // ③ 词流门禁：词令牌序列相同（忽略大小写由词归一承担，忽略空白与注释）
    if !token_sequences_equal(original_sql, &printed) {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "token sequence changed during formatting".to_string(),
        };
    }
    FormatOutcome::Formatted(printed)
}

/// 词令牌归一：词折叠小写（引号标识符保留引号形态）、字符串按形态定界、
/// 其余令牌（操作符/标点/占位符）用 Display 作规范形——门禁不丢弃任何
/// 有语义的令牌（评审发现 D-1：此前操作符/逗号/括号/占位符全被丢弃，
/// 两条活输入产出「格式化成功」的非法 SQL）。
fn canonical_token(token: &sqlparser::tokenizer::Token) -> String {
    use sqlparser::tokenizer::Token;
    match token {
        Token::Word(w) => match w.quote_style {
            Some(q) if q == '`' || q == '"' || q == '[' => format!("{q}{}{q}", w.value),
            _ => w.value.to_lowercase(),
        },
        Token::Number(n, _) => n.clone(),
        Token::Char(c) => c.to_string(),
        Token::SingleQuotedString(s) => format!("'{s}'"),
        Token::DollarQuotedString(s) => s.value.clone(),
        Token::NationalStringLiteral(s) => s.clone(),
        Token::EscapedStringLiteral(s) => s.clone(),
        // 空白与注释（0.64 里注释是 Whitespace 子类型）不参与比较；
        // 其余一律 Display 规范形——不静默丢弃任何令牌
        Token::Whitespace(_) => String::new(),
        other => other.to_string(),
    }
}

/// 词令牌序列比较：任一侧分词失败即不相等（fail-closed；评审发现 D-2）。
fn token_sequences_equal(a: &str, b: &str) -> bool {
    fn tokens(sql: &str) -> Option<Vec<String>> {
        let dialect = sqlparser::dialect::GenericDialect {};
        let list = Tokenizer::new(&dialect, sql).tokenize().ok()?;
        Some(list.into_iter().map(|t| canonical_token(&t)).collect())
    }
    match (tokens(a), tokens(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// 按语句切分原文：区间与「是否以分号终止」由分词令牌判定——行注释以 `;`
/// 结尾不是终止符（二次评审 N5：按文本判断会被注释伪造）。
fn statement_slices(sql: &str, dialect: crate::dialect::Dialect) -> Option<Vec<(String, bool)>> {
    let toks = Tokenizer::new(crate::parse::parser_for(dialect), sql)
        .tokenize_with_location()
        .ok()?;
    let map = crate::engine::CharMap::new(sql);
    let mut slices: Vec<(String, bool)> = Vec::new();
    let mut start: Option<(u64, u64)> = None;
    for tws in &toks {
        match &tws.token {
            RawToken::SemiColon => {
                let (sl, sc) = start.take()?;
                let begin = exec_comment_start(sql, map.offset(sl as usize, sc as usize)?);
                let end = map.offset(tws.span.end.line as usize, tws.span.end.column as usize)?;
                slices.push((sql[begin..end].to_string(), true));
            }
            RawToken::Whitespace(_) => {}
            _ => {
                if start.is_none() {
                    start = Some((tws.span.start.line, tws.span.start.column));
                }
            }
        }
    }
    if let Some((sl, sc)) = start {
        let begin = exec_comment_start(sql, map.offset(sl as usize, sc as usize)?);
        slices.push((sql[begin..].to_string(), false));
    }
    Some(slices)
}

/// 可执行注释（`/*! … */`）在 MySQL 方言下被分词器重切成内容令牌，内容令牌的
/// span 指向注释内部（列口径偏移，可能落在 `/*!` 前缀字节里）——按首令牌 span
/// 起切会把 `/*!` 前缀切掉，产出非法 SQL（adv_010：`*! DROP TABLE t */` 被
/// MySQL 裁判判 1064）。起点向前回溯：最近的未闭合 `/*!`（含 begin 落在其前缀
/// 字节内的情形）时，从它的 `/` 起切；已闭合的不影响（查 `*/`）。
fn exec_comment_start(sql: &str, begin: usize) -> usize {
    let bound = (begin + 2).min(sql.len());
    let mut p = bound.saturating_sub(3);
    loop {
        if sql[p..].starts_with("/*!") && !sql[(p + 3).min(begin)..begin].contains("*/") {
            return p;
        }
        if p == 0 {
            return begin;
        }
        p -= 1;
    }
}

/// 翻译器：语句 → 文档（关键词标记）。形态度不支持的语句返回 None（005 D2）。
fn translate(stmt: &sqlparser::ast::Statement, options: &FormatOptions) -> Option<Doc> {
    translate_statement(stmt, options)
}

/// 关键词：按 keyword_case 变换（只作用于关键词位；列名等经 Text 原样输出，
/// 恰好与关键字拼写的标识符不受影响——formatter 测试 keyword_case 锁定）。
fn kw(word: &str, options: &FormatOptions) -> Doc {
    let text = match options.keyword_case {
        KeywordCase::Upper => word.to_uppercase(),
        KeywordCase::Lower => word.to_lowercase(),
        KeywordCase::Preserve => word.to_string(),
    };
    Doc::Text(text)
}

/// 列表分隔：逗号位置按选项（行尾=逗号后断行；行首=断行后逗号，005 D6）。
fn comma_docs(options: &FormatOptions) -> Vec<Doc> {
    match options.comma_position {
        doc::CommaPosition::Trailing => vec![Doc::Text(",".to_string()), Doc::SoftLine],
        doc::CommaPosition::Leading => vec![
            Doc::SoftLine,
            Doc::BreakableText(",".to_string(), ",".to_string()),
        ],
    }
}

fn translate_statement(stmt: &sqlparser::ast::Statement, options: &FormatOptions) -> Option<Doc> {
    match stmt {
        sqlparser::ast::Statement::Query(query) => translate_query(query, options),
        sqlparser::ast::Statement::Insert(insert) => {
            let mut parts = vec![
                kw("INSERT", options),
                Doc::Text(" ".to_string()),
                kw("INTO", options),
                Doc::Text(" ".to_string()),
            ];
            parts.push(Doc::Text(insert.table.to_string()));
            parts.push(Doc::Text(" ".to_string()));
            let mut docs = vec![Doc::Group(Box::new(Doc::Concat(parts)))];
            docs.push(translate_query(insert.source.as_ref()?, options)?);
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::Statement::Update(update) => {
            let mut docs = vec![
                kw("UPDATE", options),
                Doc::Text(" ".to_string()),
                Doc::Text(update.table.to_string()),
                Doc::Text(" ".to_string()),
                kw("SET", options),
            ];
            // 赋值之间必须带逗号（评审发现 D-1：缺逗号曾被残缺门禁放过）
            for (i, assignment) in update.assignments.iter().enumerate() {
                if i > 0 {
                    docs.push(Doc::Text(",".to_string()));
                }
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(assignment.to_string()));
            }
            if let Some(selection) = &update.selection {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("WHERE", options));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(selection.to_string()));
            }
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::Statement::Delete(delete) => {
            let mut docs = vec![
                kw("DELETE", options),
                Doc::Text(" ".to_string()),
                kw("FROM", options),
                Doc::Text(" ".to_string()),
            ];
            if let Some(first) = delete.tables.first() {
                docs.push(Doc::Text(first.to_string()));
            }
            if let sqlparser::ast::FromTable::WithFromKeyword(from) = &delete.from {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("FROM", options));
                docs.push(Doc::Text(" ".to_string()));
                if let Some(first) = from.first() {
                    docs.push(Doc::Text(first.to_string()));
                }
            }
            if let Some(selection) = &delete.selection {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("WHERE", options));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(selection.to_string()));
            }
            Some(Doc::Concat(docs))
        }
        _ => None,
    }
}

fn translate_query(query: &sqlparser::ast::Query, options: &FormatOptions) -> Option<Doc> {
    let mut docs: Vec<Doc> = Vec::new();
    // WITH：别名 AS (体)——括号是语法性的，AST 里没有，翻译器必须补回
    //（评审发现 D-1：CTE 体丢括号产出非法 SQL）
    if let Some(with) = &query.with {
        docs.push(kw("WITH", options));
        if with.recursive {
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("RECURSIVE", options));
        }
        docs.push(Doc::Text(" ".to_string()));
        for (i, cte) in with.cte_tables.iter().enumerate() {
            if i > 0 {
                docs.push(Doc::Text(",".to_string()));
                docs.push(Doc::Text(" ".to_string()));
            }
            docs.push(Doc::Text(cte.alias.name.value.clone()));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("AS", options));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(Doc::Text("(".to_string()));
            docs.push(translate_query(&cte.query, options)?);
            docs.push(Doc::Text(")".to_string()));
        }
    }
    // body
    docs.push(translate_body(&query.body, options)?);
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

fn translate_body(body: &sqlparser::ast::SetExpr, options: &FormatOptions) -> Option<Doc> {
    match body {
        sqlparser::ast::SetExpr::Select(select) => translate_select(select, options),
        sqlparser::ast::SetExpr::Query(inner) => {
            let mut docs = vec![Doc::Text("(".to_string())];
            docs.push(translate_query(inner, options)?);
            docs.push(Doc::Text(")".to_string()));
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::SetExpr::SetOperation {
            left,
            op,
            set_quantifier,
            right,
        } => {
            let mut docs = vec![translate_body(left, options)?];
            docs.push(Doc::HardLine);
            docs.push(kw(op.to_string().as_str(), options));
            if *set_quantifier != sqlparser::ast::SetQuantifier::None {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw(set_quantifier.to_string().as_str(), options));
            }
            docs.push(Doc::HardLine);
            docs.push(translate_body(right, options)?);
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::SetExpr::Values(values) => {
            let mut docs = vec![kw("VALUES", options)];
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

fn translate_select(select: &sqlparser::ast::Select, options: &FormatOptions) -> Option<Doc> {
    let mut docs: Vec<Doc> = Vec::new();
    docs.push(kw("SELECT", options));
    if let Some(distinct) = &select.distinct {
        docs.push(Doc::Text(" ".to_string()));
        docs.push(kw("DISTINCT", options));
        let _ = distinct;
    }
    docs.push(Doc::Text(" ".to_string()));
    let mut projection_docs: Vec<Doc> = Vec::new();
    for item in &select.projection {
        projection_docs.push(Doc::Text(item.to_string()));
    }
    let mut joined: Vec<Doc> = Vec::new();
    for (i, d) in projection_docs.iter().enumerate() {
        if i > 0 {
            joined.extend(comma_docs(options));
        }
        joined.push(d.clone());
    }
    docs.push(Doc::Group(Box::new(Doc::Concat(joined))));
    // FROM
    if !select.from.is_empty() {
        docs.push(Doc::HardLine);
        docs.push(kw("FROM", options));
        docs.push(Doc::Text(" ".to_string()));
        for (i, twj) in select.from.iter().enumerate() {
            if i > 0 {
                docs.push(Doc::Text(",".to_string()));
                docs.push(Doc::SoftLine);
            }
            docs.push(translate_table_with_joins(twj, options)?);
        }
    }
    // WHERE
    if let Some(selection) = &select.selection {
        docs.push(Doc::HardLine);
        docs.push(kw("WHERE", options));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(selection.to_string()));
    }
    // GROUP BY
    match &select.group_by {
        sqlparser::ast::GroupByExpr::All(_) => {
            docs.push(Doc::HardLine);
            docs.push(kw("GROUP", options));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("BY", options));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("ALL", options));
        }
        sqlparser::ast::GroupByExpr::Expressions(exprs, _) => {
            if !exprs.is_empty() {
                docs.push(Doc::HardLine);
                docs.push(kw("GROUP", options));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("BY", options));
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
        docs.push(kw("HAVING", options));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(having.to_string()));
    }
    Some(Doc::Concat(docs))
}

fn translate_table_with_joins(
    twj: &sqlparser::ast::TableWithJoins,
    options: &FormatOptions,
) -> Option<Doc> {
    let mut docs = vec![Doc::Text(match &twj.relation {
        sqlparser::ast::TableFactor::Table { name, .. } => name.to_string(),
        sqlparser::ast::TableFactor::Derived { subquery, .. } => {
            let mut inner = vec![Doc::Text("(".to_string())];
            inner.push(translate_query(subquery, options)?);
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

/// 多语句输入格式化：语句级原样返回；原文按语句区间保留（含终止分号），
/// 格式化语句补回原终止符（评审发现 D-3/D-4）。
pub fn format_sql(
    sql: &str,
    dialect: crate::dialect::Dialect,
    options: &FormatOptions,
) -> FormatOutcome {
    if let Err(e) = options.validate() {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::InvalidOptions,
            detail: e,
        };
    }
    // 输入上限与嵌套深度（评审发现 D-11：与判定通道同门槛；005 spec）
    let limits = crate::EngineOptions::default();
    if sql.len() > limits.max_length {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::InputTooLarge,
            detail: format!("input exceeds {} bytes", limits.max_length),
        };
    }
    let scan = crate::parse::depth::scan(sql, dialect.pack().lex);
    if scan.max_paren_depth as u32 > limits.max_depth {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::DepthExceeded,
            detail: format!(
                "parenthesis depth {} exceeds the limit {}",
                scan.max_paren_depth, limits.max_depth
            ),
        };
    }
    let parsed = match sqlparser::parser::Parser::parse_sql(crate::parse::parser_for(dialect), sql)
    {
        Ok(list) => list,
        Err(e) => {
            return FormatOutcome::Passthrough {
                reason: PassthroughReason::ParseError,
                detail: e.to_string(),
            }
        }
    };
    // 语句区间：首词到分号（含）；对不上则整段原样返回（fail-closed）
    let Some(slices) = statement_slices(sql, dialect) else {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "statement boundaries are not recoverable".to_string(),
        };
    };
    if slices.len() != parsed.len() {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "statement count does not match the source boundaries".to_string(),
        };
    }
    let mut parts: Vec<String> = Vec::new();
    for (i, stmt) in parsed.iter().enumerate() {
        let (slice, has_terminator) = &slices[i];
        let body = slice.trim_end().trim_end_matches(';').trim_end();
        match format_statement(stmt, body, options) {
            FormatOutcome::Formatted(text) => {
                let mut piece = text.trim_end().to_string();
                if *has_terminator {
                    piece.push(';');
                }
                parts.push(piece);
            }
            FormatOutcome::Passthrough { .. } => {
                // 原样返回：该语句用原文区间（D7：一条不影响其他）
                parts.push(slice.trim_end().to_string());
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

/// 格式化调用的结果报告（JS 绑定的契约类型，带 schema；`format_sql` 的展示层包装）。
/// 命令行 `format --json` 的信封是命令行自己的历史形态（字节契约由 formatter-cli
/// 测试冻结），二者承载的排版文本一致；信封差异是展示层口径，登记在 012 design D2。
#[derive(Debug, Clone, PartialEq, serde::Serialize, schemars::JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum FormatReport {
    /// 可格式化：产物文本与是否发生改动。
    Formatted { text: String, changed: bool },
    /// 原样返回：原因、细节与原文。
    Passthrough {
        reason: PassthroughReason,
        detail: String,
        text: String,
    },
}

/// 一次格式化调用，直接给出报告（changed 口径与命令行一致：去尾空白后比较）。
pub fn format_report(
    sql: &str,
    dialect: crate::dialect::Dialect,
    options: &FormatOptions,
) -> FormatReport {
    match format_sql(sql, dialect, options) {
        FormatOutcome::Formatted(text) => {
            let changed = text.trim_end() != sql.trim_end();
            FormatReport::Formatted { text, changed }
        }
        FormatOutcome::Passthrough { reason, detail } => FormatReport::Passthrough {
            reason,
            detail,
            text: sql.to_string(),
        },
    }
}
