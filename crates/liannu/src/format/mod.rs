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
    // ③ 词流门禁：词令牌序列相同（规格「只重排输入里已有的词」：忽略纯空白、
    //    注释的位置、关键字大小写与逗号位置；注释保留门禁——翻译器不携带注释，
    //    含注释语句必对不上 → 原样返回保注释）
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
/// 两条活输入产出「格式化成功」的非法 SQL）。纯空白由调用方过滤（规格
/// 「忽略空白」）；注释是 Whitespace 子类型，由调用方保留门禁。
fn canonical_token(token: &sqlparser::tokenizer::Token) -> String {
    use sqlparser::tokenizer::Token;
    match token {
        Token::Word(w) => match w.quote_style {
            // 引号形态回排：反引号/双引号两侧同符；方括号（MSSQL）闭侧是
            // ]——规范形必须与裸词可区分（tripwire 的单射性；闭侧若也用
            // [，裸词 "[x[" 会与引词 x 撞形）
            Some(q @ ('`' | '"' | '[')) => {
                let close = if q == '[' { ']' } else { q };
                format!("{q}{}{close}", w.value)
            }
            _ => w.value.to_lowercase(),
        },
        Token::Number(n, _) => n.clone(),
        Token::Char(c) => c.to_string(),
        Token::SingleQuotedString(s) => format!("'{s}'"),
        Token::DollarQuotedString(s) => s.value.clone(),
        Token::NationalStringLiteral(s) => s.clone(),
        Token::EscapedStringLiteral(s) => s.clone(),
        // 其余一律 Display 规范形——不静默丢弃任何令牌
        other => other.to_string(),
    }
}

/// 词令牌序列比较：任一侧分词失败即不相等（fail-closed；评审发现 D-2）。
fn token_sequences_equal(a: &str, b: &str) -> bool {
    fn tokens(sql: &str) -> Option<Vec<String>> {
        let dialect = sqlparser::dialect::GenericDialect {};
        let list = Tokenizer::new(&dialect, sql).tokenize().ok()?;
        Some(
            list.into_iter()
                .filter_map(|t| match t {
                    // 规格「忽略空白」：纯空白不参与词流比较（翻译器重排空白是
                    // 本职——此前空白映射成空串仍占槽位做位置比较，紧排输入
                    // 与 Display 译文的空白位次差被误判为词流变动，UPDATE 紧排/
                    // 多 CTE/规格「子句各占一行」紧排场景全部被误拦，行为发现 5）
                    RawToken::Whitespace(sqlparser::tokenizer::Whitespace::Space)
                    | RawToken::Whitespace(sqlparser::tokenizer::Whitespace::Newline)
                    | RawToken::Whitespace(sqlparser::tokenizer::Whitespace::Tab) => None,
                    // 注释（0.64 里是 Whitespace 子类型）保留门禁：翻译器不携带
                    // 注释，含注释语句必对不上 → 原样返回保注释（「注释一条不丢」
                    // 的保守实现）
                    RawToken::Whitespace(other) => Some(format!("<comment {other:?}>")),
                    other => Some(canonical_token(&other)),
                })
                .collect(),
        )
    }
    match (tokens(a), tokens(b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// 单条语句的切片。
struct StatementSlice {
    text: String,
    start: usize,
    end: usize,
    terminated: bool,
    /// 切片区域含可执行注释（`/*! … */`）的语法标记——这类语句被分词器重切为
    /// 内容令牌，门禁失明（分词同样重切，内容令牌恰好与译文对齐，如
    /// `/*! 1 */` → `SELECT 1`），由信封直接原样返回（行为发现 6；判定见
    /// `bearing_slice`）。
    comment_bearing: bool,
}

/// 语句切分产物：每条语句的切片，及末尾分号之后的尾注文本。
struct StatementSlices {
    items: Vec<StatementSlice>,
    /// 末尾分号之后只剩注释（或全文只有注释）时的原文——切片模型没有可依附的
    /// 语句，由信封兜底追加（行为发现 6：注释一条不丢，多重集语义不区分位置）。
    trailing: String,
}

/// 按语句切分原文：区间与「是否以分号终止」由分词令牌判定——行注释以 `;`
/// 结尾不是终止符（二次评审 N5：按文本判断会被注释伪造）。切片起点先于首令牌
/// （语句前有先导注释）时注释字节随切片进入门禁视野——先导注释是正常注释
/// 令牌，门禁失配即原样返回；可执行注释形态由 comment_bearing 兜住（区域起点
/// 定界 + `/*!` 字面标记，见 `region_begin` 与 `bearing_slice`）。
fn statement_slices(sql: &str, dialect: crate::dialect::Dialect) -> Option<StatementSlices> {
    let toks = Tokenizer::new(crate::parse::parser_for(dialect), sql)
        .tokenize_with_location()
        .ok()?;
    let map = crate::engine::CharMap::new(sql);
    let mut slices: Vec<StatementSlice> = Vec::new();
    // 首个非空白令牌的位置，以及它之前的语句区域注释起点（每条语句至多记第一个，
    // 起点取第一条即可让整段注释都落进切片）
    let mut start: Option<(u64, u64)> = None;
    let mut gap_comment: Option<(u64, u64)> = None;
    // 上一条语句的结束字节：exec_comment_start 回溯的下界——区域外的 `/*!`
    // 属于前一条语句（如字符串字面量内），不得劫持本语句切片起点
    let mut floor: usize = 0;
    for tws in &toks {
        match &tws.token {
            RawToken::SemiColon => {
                let (sl, sc) = start.take()?;
                let raw = match gap_comment.take() {
                    Some((cl, cc)) => map.offset(cl as usize, cc as usize)?,
                    None => map.offset(sl as usize, sc as usize)?,
                };
                let begin = region_begin(sql, raw, floor);
                let end = map.offset(tws.span.end.line as usize, tws.span.end.column as usize)?;
                let text = sql[begin..end].to_string();
                slices.push(StatementSlice {
                    comment_bearing: bearing_slice(&text),
                    text,
                    start: begin,
                    end,
                    terminated: true,
                });
                floor = end;
            }
            RawToken::Whitespace(w) => {
                if start.is_none()
                    && gap_comment.is_none()
                    && matches!(
                        w,
                        sqlparser::tokenizer::Whitespace::SingleLineComment { .. }
                            | sqlparser::tokenizer::Whitespace::MultiLineComment(_)
                    )
                {
                    gap_comment = Some((tws.span.start.line, tws.span.start.column));
                }
            }
            _ => {
                if start.is_none() {
                    start = Some((tws.span.start.line, tws.span.start.column));
                }
            }
        }
    }
    let mut trailing = String::new();
    if let Some((sl, sc)) = start {
        let raw = match gap_comment.take() {
            Some((cl, cc)) => map.offset(cl as usize, cc as usize)?,
            None => map.offset(sl as usize, sc as usize)?,
        };
        let begin = region_begin(sql, raw, floor);
        let text = sql[begin..].to_string();
        let end = sql.len();
        slices.push(StatementSlice {
            comment_bearing: bearing_slice(&text),
            text,
            start: begin,
            end,
            terminated: false,
        });
    } else {
        // 末分号后无语句：剩余区域只含注释与空白（真注释、被吞的可执行注释、
        // 纯空白），起点即 floor——切片模型没有可依附的语句，由信封兜底追加
        // （行为发现 6：注释一条不丢，多重集语义不区分位置）
        trailing = sql[floor..].trim_start().to_string();
    }
    Some(StatementSlices {
        items: slices,
        trailing,
    })
}

/// 语句区域起点定界：从首令牌/注释令牌的原始起点（raw）向前收编——
/// ① 区域内若有已闭合 `/*!` 的头（整体被吞形态，如 `/*!*/ SELECT 1`、
/// `/*!50110 */ SELECT 2`——sqlparser 对 `/*!…*/` 的重切产生伪 span：吞头、
/// 跳跃缺口，首令牌起点可能落在注释之后的字节上），把起点扩到它的 `/`；
/// ② 交给 `exec_comment_start` 救未闭合残段（adv_010：begin 落在 `/*!` 前缀
/// 字节内）。
fn region_begin(sql: &str, raw: usize, floor: usize) -> usize {
    let mut b = raw.max(floor);
    // 收编**最早**的可执行注释头（find 非 rfind）：多重集语义要求区域内全部
    // 注释保真，起点取第一条即让整段（含后续各条）都落进切片
    if let Some(pos) = sql[floor..b].find("/*!") {
        b = floor + pos;
    }
    exec_comment_start(sql, b, floor)
}

/// 字节回退对齐到字符边界（floor 必为边界，停点不越区域下界）。
fn align_back(sql: &str, mut p: usize, floor: usize) -> usize {
    while p > floor && !sql.is_char_boundary(p) {
        p -= 1;
    }
    p
}

/// 可执行注释（`/*! … */`）在 MySQL 方言下被分词器重切成内容令牌，内容令牌的
/// span 指向注释内部（列口径偏移，可能落在 `/*!` 前缀字节里）——按首令牌 span
/// 起切会把 `/*!` 前缀切掉，产出非法 SQL（adv_010：`*! DROP TABLE t */` 被
/// MySQL 裁判判 1064）。起点向前回溯：本语句区域（`floor` 之上）内最近的未闭合
/// `/*!`（含 begin 落在其前缀字节内的情形）时，从它的 `/` 起切；已闭合的不影响
/// （查 `*/`）。floor 之下的 `/*!` 属于前一条语句（如字符串字面量内），不回扫
/// （增量评审：无下界时劫持下一语句切片起点）。多字节字符内部不做字节切片，
/// 回退对齐到字符边界——逐字节回退会在 `SELECT '中文'; …` 的字节 13 panic
/// （增量评审实证），且 wasm 侧为 trap 而非可捕获 unwind。
fn exec_comment_start(sql: &str, begin: usize, floor: usize) -> usize {
    let bound = (begin + 2).min(sql.len());
    let mut p = align_back(sql, bound.saturating_sub(3), floor);
    loop {
        if p < floor {
            return begin;
        }
        if sql[p..].starts_with("/*!") {
            // 命中即证明 p..p+3 为 ASCII，p+3 必为字符边界
            let window = (p + 3).min(begin);
            if !sql[window..begin].contains("*/") {
                return p;
            }
        }
        if p == floor {
            return begin;
        }
        p = align_back(sql, p - 1, floor);
    }
}

/// 切片的 comment_bearing 终判：区域文本含可执行注释语法标记 `/*!` 即触发
/// 原样返回。重切形态多样（无空白紧跟 `SELECT/*!x*/`、纯版本号 `/*!50110 */`
/// 被分词器整体吞成空白令牌、伪 span 跳跃缺口），从令牌 span 间接推断不完备；
/// 字面标记完备覆盖全部可执行注释形态。误伤面（字符串字面量含 `/*!` 子串）
/// 落在保真安全侧——本可格式化的语句原样返回，不产生错误输出。
fn bearing_slice(text: &str) -> bool {
    text.contains("/*!")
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
            let mut docs = vec![kw("DELETE", options)];
            // MySQL 多表删除（DELETE t1, t2 FROM …）的删除目标在 tables；标准
            // 形态表在 from——绝不再补第二个 FROM（行为发现 5：双 FROM 译文恒被
            // 词流门禁拦下，DELETE 全形态恒 passthrough）
            if !delete.tables.is_empty() {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(
                    delete
                        .tables
                        .iter()
                        .map(|name| name.to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                ));
            }
            match &delete.from {
                sqlparser::ast::FromTable::WithFromKeyword(from) => {
                    docs.push(Doc::Text(" ".to_string()));
                    docs.push(kw("FROM", options));
                    docs.push(Doc::Text(" ".to_string()));
                    docs.push(Doc::Text(table_with_joins_list(from)));
                }
                sqlparser::ast::FromTable::WithoutKeyword(items) => {
                    if !items.is_empty() {
                        docs.push(Doc::Text(" ".to_string()));
                        docs.push(Doc::Text(table_with_joins_list(items)));
                    }
                }
            }
            // USING（Snowflake/Postgres/MySQL）：丢弃会被词流门禁拦下
            if let Some(using) = &delete.using {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw("USING", options));
                docs.push(Doc::Text(" ".to_string()));
                docs.push(Doc::Text(table_with_joins_list(using)));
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
    translate_query_layout(query, options, false)
}

fn query_line(cte_layout: bool) -> Doc {
    if cte_layout {
        Doc::SoftLine
    } else {
        Doc::HardLine
    }
}

fn translate_query_layout(
    query: &sqlparser::ast::Query,
    options: &FormatOptions,
    cte_layout: bool,
) -> Option<Doc> {
    let mut docs: Vec<Doc> = Vec::new();
    if let Some(with) = &query.with {
        docs.push(kw("WITH", options));
        if with.recursive {
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("RECURSIVE", options));
        }
        docs.push(Doc::Text(" ".to_string()));
        let mut ctes = Vec::new();
        for (index, cte) in with.cte_tables.iter().enumerate() {
            if index > 0 {
                ctes.extend(comma_docs(options));
            }
            ctes.push(Doc::Text(cte.alias.name.to_string()));
            ctes.push(Doc::Text(" ".to_string()));
            ctes.push(kw("AS", options));
            ctes.push(Doc::Text(" ".to_string()));
            ctes.push(Doc::Text("(".to_string()));
            let body = translate_query_layout(&cte.query, options, true)?;
            ctes.push(Doc::Group(Box::new(Doc::Indent(Box::new(Doc::Concat(
                vec![Doc::SoftLineOrEmpty, body, Doc::SoftLineOrEmpty],
            ))))));
            ctes.push(Doc::Text(")".to_string()));
        }
        docs.push(Doc::Group(Box::new(Doc::Concat(ctes))));
        docs.push(Doc::Text(" ".to_string()));
    }
    docs.push(translate_body(&query.body, options, cte_layout)?);
    if let Some(order_by) = &query.order_by {
        docs.push(query_line(cte_layout));
        docs.push(Doc::Text(order_by.to_string()));
    }
    if let Some(limit_clause) = &query.limit_clause {
        docs.push(query_line(cte_layout));
        docs.push(Doc::Text(limit_clause.to_string().trim().to_string()));
    }
    let doc = Doc::Concat(docs);
    if cte_layout {
        Some(Doc::Group(Box::new(doc)))
    } else {
        Some(doc)
    }
}

fn translate_body(
    body: &sqlparser::ast::SetExpr,
    options: &FormatOptions,
    cte_layout: bool,
) -> Option<Doc> {
    match body {
        sqlparser::ast::SetExpr::Select(select) => translate_select(select, options, cte_layout),
        sqlparser::ast::SetExpr::Query(inner) => {
            let mut docs = vec![Doc::Text("(".to_string())];
            docs.push(translate_query_layout(inner, options, cte_layout)?);
            docs.push(Doc::Text(")".to_string()));
            Some(Doc::Concat(docs))
        }
        sqlparser::ast::SetExpr::SetOperation {
            left,
            op,
            set_quantifier,
            right,
        } => {
            let mut docs = vec![translate_body(left, options, cte_layout)?];
            docs.push(query_line(cte_layout));
            docs.push(kw(op.to_string().as_str(), options));
            if *set_quantifier != sqlparser::ast::SetQuantifier::None {
                docs.push(Doc::Text(" ".to_string()));
                docs.push(kw(set_quantifier.to_string().as_str(), options));
            }
            docs.push(query_line(cte_layout));
            docs.push(translate_body(right, options, cte_layout)?);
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

fn translate_select(
    select: &sqlparser::ast::Select,
    options: &FormatOptions,
    cte_layout: bool,
) -> Option<Doc> {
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
        docs.push(query_line(cte_layout));
        docs.push(kw("FROM", options));
        docs.push(Doc::Text(" ".to_string()));
        for (i, twj) in select.from.iter().enumerate() {
            if i > 0 {
                docs.push(Doc::Text(",".to_string()));
                docs.push(Doc::SoftLine);
            }
            docs.push(translate_table_with_joins(twj, options, cte_layout)?);
        }
    }
    // WHERE
    if let Some(selection) = &select.selection {
        docs.push(query_line(cte_layout));
        docs.push(kw("WHERE", options));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(selection.to_string()));
    }
    // GROUP BY
    match &select.group_by {
        sqlparser::ast::GroupByExpr::All(_) => {
            docs.push(query_line(cte_layout));
            docs.push(kw("GROUP", options));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("BY", options));
            docs.push(Doc::Text(" ".to_string()));
            docs.push(kw("ALL", options));
        }
        sqlparser::ast::GroupByExpr::Expressions(exprs, _) => {
            if !exprs.is_empty() {
                docs.push(query_line(cte_layout));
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
        docs.push(query_line(cte_layout));
        docs.push(kw("HAVING", options));
        docs.push(Doc::Text(" ".to_string()));
        docs.push(Doc::Text(having.to_string()));
    }
    Some(Doc::Concat(docs))
}

/// 表引用清单回排（逗号连接；TableWithJoins Display 已含 JOIN/ON 整体渲染）。
fn table_with_joins_list(items: &[sqlparser::ast::TableWithJoins]) -> String {
    items
        .iter()
        .map(|twj| twj.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn translate_table_with_joins(
    twj: &sqlparser::ast::TableWithJoins,
    options: &FormatOptions,
    cte_layout: bool,
) -> Option<Doc> {
    let mut docs = vec![Doc::Text(match &twj.relation {
        sqlparser::ast::TableFactor::Table { name, .. } => name.to_string(),
        sqlparser::ast::TableFactor::Derived { subquery, .. } => {
            let mut inner = vec![Doc::Text("(".to_string())];
            inner.push(translate_query_layout(subquery, options, cte_layout)?);
            inner.push(Doc::Text(")".to_string()));
            return Some(Doc::Concat(inner));
        }
        other => other.to_string(),
    })];
    for join in &twj.joins {
        docs.push(Doc::Text(" ".to_string()));
        // JoinOperator 与 JoinConstraint（ON …/USING …）整体渲染：只渲染
        // relation 会丢掉 JOIN/ON 令牌，译文必然过不了词流门禁（行为发现 5）
        docs.push(Doc::Text(join.to_string()));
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
    let options = options.resolve_newline(sql);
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
    let Some(sliced) = statement_slices(sql, dialect) else {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "statement boundaries are not recoverable".to_string(),
        };
    };
    if sliced.items.len() != parsed.len() {
        return FormatOutcome::Passthrough {
            reason: PassthroughReason::UnsupportedConstruct,
            detail: "statement count does not match the source boundaries".to_string(),
        };
    }
    let mut parts: Vec<String> = Vec::new();
    for (i, stmt) in parsed.iter().enumerate() {
        let s = &sliced.items[i];
        let body = s.text.trim_end().trim_end_matches(';').trim_end();
        let piece = if s.comment_bearing {
            // 门禁对重切内容令牌失明：信封层直接原样返回（D7：一条不影响其他）
            None
        } else {
            match format_statement(stmt, body, &options) {
                FormatOutcome::Formatted(text) => {
                    let mut piece = text.trim_end().to_string();
                    if s.terminated {
                        piece.push(';');
                    }
                    Some(piece)
                }
                FormatOutcome::Passthrough { .. } => None,
            }
        };
        match piece {
            Some(piece) => parts.push(piece),
            None => parts.push(s.text.trim_end().to_string()),
        }
        if i + 1 < parsed.len() {
            parts.push(between_statements(&options));
        }
    }
    // 行为发现 6：末尾分号之后的尾注没有可依附的语句，信封兜底追加（多重集语义）
    let tail = sliced.trailing.trim_end().to_string();
    if !tail.is_empty() {
        if !parts.is_empty() {
            parts.push(between_statements(&options));
        }
        parts.push(tail);
    }
    let mut out = parts.join("");
    if !out.ends_with('\n') && !out.is_empty() {
        out.push_str(options.newline_str());
    }
    FormatOutcome::Formatted(out)
}

/// 一段可应用格式化改动（原文 UTF-8 字节区间，终点排他）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatEdit {
    pub start_byte: usize,
    pub end_byte: usize,
    pub replacement: String,
}

/// 返回有变化的语句区间；每条语句后的间隔归该语句所有。
pub fn format_edits(
    sql: &str,
    dialect: crate::dialect::Dialect,
    options: &FormatOptions,
) -> Result<Vec<FormatEdit>, String> {
    let options = options.resolve_newline(sql);
    if matches!(
        format_sql(sql, dialect, &options),
        FormatOutcome::Passthrough { .. }
    ) {
        return Ok(Vec::new());
    }
    let Some(sliced) = statement_slices(sql, dialect) else {
        return Err("statement boundaries are not recoverable".into());
    };
    let mut edits = Vec::new();
    for (index, statement) in sliced.items.iter().enumerate() {
        let mut replacement = match format_sql(&statement.text, dialect, &options) {
            FormatOutcome::Formatted(text) => text.trim_end().to_string(),
            FormatOutcome::Passthrough { .. } => statement.text.trim_end().to_string(),
        };
        if index + 1 < sliced.items.len() {
            replacement.push_str(&between_statements(&options));
        } else {
            if !sliced.trailing.trim_end().is_empty() {
                replacement.push_str(&between_statements(&options));
                replacement.push_str(sliced.trailing.trim_end());
            }
            if !replacement.ends_with(options.newline_str()) {
                replacement.push_str(options.newline_str());
            }
        }
        let end_byte = sliced
            .items
            .get(index + 1)
            .map(|next| next.start)
            .unwrap_or(sql.len());
        if sql[statement.start..end_byte] != replacement {
            edits.push(FormatEdit {
                start_byte: statement.start,
                end_byte,
                replacement,
            });
        }
    }
    Ok(edits)
}

/// Applies sorted, non-overlapping formatter edits without changing outside bytes.
pub fn apply_format_edits(sql: &str, edits: &[FormatEdit]) -> Result<String, String> {
    let mut output = String::with_capacity(sql.len());
    let mut cursor = 0;
    for edit in edits {
        if edit.start_byte < cursor
            || edit.start_byte > edit.end_byte
            || edit.end_byte > sql.len()
            || !sql.is_char_boundary(edit.start_byte)
            || !sql.is_char_boundary(edit.end_byte)
        {
            return Err(
                "format edits must be ordered, non-overlapping, and on UTF-8 boundaries".into(),
            );
        }
        output.push_str(&sql[cursor..edit.start_byte]);
        output.push_str(&edit.replacement);
        cursor = edit.end_byte;
    }
    output.push_str(&sql[cursor..]);
    Ok(output)
}

/// 只格式化与半开字节范围重叠的语句，范围外字节原样保留。
/// 范围端点必须位于输入内且对齐 UTF-8 字符边界；语句边界不可恢复时失败关闭。
pub fn format_sql_range(
    sql: &str,
    dialect: crate::dialect::Dialect,
    options: &FormatOptions,
    range_start: usize,
    range_end: usize,
) -> Result<String, String> {
    if range_start > range_end
        || range_end > sql.len()
        || !sql.is_char_boundary(range_start)
        || !sql.is_char_boundary(range_end)
    {
        return Err(
            "format range must be ordered, within the input, and on UTF-8 boundaries".into(),
        );
    }
    let edits = format_edits(sql, dialect, options)?;
    let selected: Vec<FormatEdit> = edits
        .into_iter()
        .filter(|edit| edit.start_byte < range_end && edit.end_byte > range_start)
        .collect();
    apply_format_edits(sql, &selected)
}

#[derive(serde::Serialize)]
struct CliStatementRecord {
    index: usize,
    status: &'static str,
    start_byte: usize,
    end_byte: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<PassthroughReason>,
}

#[derive(serde::Serialize)]
struct CliFormatOutput {
    statements: Vec<CliStatementRecord>,
}

/// Serializes the published `formatter-cli` per-statement JSON shape.
/// The optional half-open range selects which statement records are included.
pub fn format_cli_json(
    sql: &str,
    dialect: crate::dialect::Dialect,
    options: &FormatOptions,
    range: Option<(usize, usize)>,
) -> Result<String, String> {
    let options = options.resolve_newline(sql);
    if let Some((start, end)) = range {
        format_sql_range(sql, dialect, &options, start, end)?;
    }
    if let FormatOutcome::Passthrough { reason, .. } = format_sql(sql, dialect, &options) {
        return Ok(serde_json::to_string(&CliFormatOutput {
            statements: vec![CliStatementRecord {
                index: 0,
                status: "passthrough",
                start_byte: 0,
                end_byte: sql.len(),
                text: Some(sql.to_string()),
                reason: Some(reason),
            }],
        })
        .expect("formatter CLI JSON serialization"));
    }
    let sliced = statement_slices(sql, dialect)
        .ok_or_else(|| "statement boundaries are not recoverable".to_string())?;
    let parsed = sqlparser::parser::Parser::parse_sql(crate::parse::parser_for(dialect), sql)
        .map_err(|_| "statement boundaries are not recoverable".to_string())?;
    if sliced.items.len() != parsed.len() {
        return Err("statement count does not match the source boundaries".into());
    }
    let mut statements = Vec::new();
    for (index, statement) in sliced.items.iter().enumerate() {
        let end_byte = sliced
            .items
            .get(index + 1)
            .map(|next| next.start)
            .unwrap_or(sql.len());
        if range.is_some_and(|(start, end)| start >= end_byte || end <= statement.start) {
            continue;
        }
        let body = statement.text.trim_end().trim_end_matches(';').trim_end();
        let result = if statement.comment_bearing {
            FormatOutcome::Passthrough {
                reason: PassthroughReason::UnsupportedConstruct,
                detail: "statement contains a comment that cannot be safely moved".into(),
            }
        } else {
            format_statement(&parsed[index], body, &options)
        };
        let (status, text, reason) = match result {
            FormatOutcome::Formatted(text) => {
                let mut replacement = text.trim_end().to_string();
                if statement.terminated {
                    replacement.push(';');
                }
                if index + 1 < sliced.items.len() {
                    replacement.push_str(&between_statements(&options));
                } else {
                    if !sliced.trailing.trim_end().is_empty() {
                        replacement.push_str(&between_statements(&options));
                        replacement.push_str(sliced.trailing.trim_end());
                    }
                    if !replacement.ends_with(options.newline_str()) {
                        replacement.push_str(options.newline_str());
                    }
                }
                ("formatted", Some(replacement), None)
            }
            FormatOutcome::Passthrough { reason, .. } => ("passthrough", None, Some(reason)),
        };
        statements.push(CliStatementRecord {
            index,
            status,
            start_byte: statement.start,
            end_byte: statement.end,
            text,
            reason,
        });
    }
    Ok(serde_json::to_string(&CliFormatOutput { statements })
        .expect("formatter CLI JSON serialization"))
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

#[cfg(test)]
mod format_tests {
    use super::*;

    /// 杀 mod.rs:235:9（delete match arm Statement::Delete in translate_statement）。
    /// 行为发现 5 修复后 DELETE 标准形态可格式化（FROM 只出一次、译文过门禁）；
    /// 臂被删 → `_ => None` → passthrough，与 Formatted 可观察面必异。
    /// 钉的是 format_statement 面（tests/formatter.rs 钉 format_sql 信封字节）。
    #[test]
    fn delete_translate_arm_formats_byte_exact() {
        let sql = "delete from t where x=1";
        let parsed = sqlparser::parser::Parser::parse_sql(
            crate::parse::parser_for(crate::dialect::Dialect::Postgres),
            sql,
        )
        .expect("parses");
        let stmt = parsed.first().expect("one statement");
        match format_statement(stmt, sql, &FormatOptions::default()) {
            FormatOutcome::Formatted(text) => assert_eq!(text, "DELETE FROM t WHERE x = 1"),
            other => panic!("expected formatted, got {other:?}"),
        }
    }

    /// 钉 canonical_token 的引号保真契约：三种引号形态与裸词的规范形两两可分
    /// ——这是词流门禁识别「译文剥引号」的机制（评审发现 D-1 同族；CTE 别名
    /// 修复后译文也带引号，门禁两侧对称，该分支成为防回归 tripwire）。
    /// 杀 mod.rs:91 列的 quote 分支谓词变异（== → != / || → && / guard 恒假：
    /// 分支废/缩 → 裸值塌缩，断言必炸）。guard 恒真经分析级等价登记：对
    /// GenericDialect 可能产出的两种引号（`"`/`` ` ``）输出不变，分歧面只在
    /// 永不出现的形态。
    #[test]
    fn canonical_token_quote_forms_are_distinct_from_bare() {
        use sqlparser::keywords::Keyword;
        use sqlparser::tokenizer::Word;
        let quoted = |q: char| {
            canonical_token(&sqlparser::tokenizer::Token::Word(Word {
                value: "x".to_string(),
                quote_style: Some(q),
                keyword: Keyword::NoKeyword,
            }))
        };
        assert_eq!(quoted('"'), "\"x\"");
        assert_eq!(quoted('`'), "`x`");
        assert_eq!(quoted('['), "[x]");
        assert_ne!(quoted('"'), "x");
        assert_ne!(quoted('`'), "x");
        assert_ne!(quoted('['), "x");
    }

    /// 杀 mod.rs:40:9（impl Display for PassthroughReason 的 fmt 体被替换为
    /// Ok(Default::default())）。Display 的消费面：CLI `format` 命令 stderr
    /// `error: {reason}: {detail}` 与结果信封；五个原因文本逐字钉死。
    #[test]
    fn passthrough_reason_display_text() {
        let cases = [
            (
                PassthroughReason::UnsupportedConstruct,
                "unsupported_construct",
            ),
            (PassthroughReason::ParseError, "parse_error"),
            (PassthroughReason::InvalidOptions, "invalid_options"),
            (PassthroughReason::InputTooLarge, "input_too_large"),
            (PassthroughReason::DepthExceeded, "depth_exceeded"),
        ];
        for (reason, text) in cases {
            assert_eq!(reason.to_string(), text, "{reason:?}");
        }
    }
}
