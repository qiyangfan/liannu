//! 词法面（内核同一套底层分词器）：sqlparser `Tokenizer` + `TokenWithSpan`。
//!
//! 语义高亮、悬停取词、大纲的词元分类都从这里走——方言关键字用 sqlparser 的
//! 方言关键字表（与内核方言包同源），不手写关键词清单。
//! 图例按规格：关键字、标识符、字符串、注释、数字、函数（加 operator 供分隔）。

use liannu::dialect::Dialect;
use liannu::parser_for;
use sqlparser::tokenizer::{Token, TokenWithSpan};

/// 行首字节偏移表（把 Location 的 1 起 line/column 换算回字节）。
pub struct LineStarts {
    starts: Vec<usize>,
}

impl LineStarts {
    pub fn new(text: &str) -> Self {
        let mut starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        Self { starts }
    }

    /// (line 1 起, column 1 起按字符，含端点) → 字节偏移（含端点 = 该字符末字节 + 1）。
    pub fn byte_at(&self, text: &str, line: u64, column: u64) -> usize {
        let zero_line = (line as usize).saturating_sub(1);
        let Some(&line_start) = self.starts.get(zero_line) else {
            return text.len();
        };
        let line_end = text[line_start..]
            .find('\n')
            .map(|i| line_start + i)
            .unwrap_or(text.len());
        // column 1 起：跨过前 column-1 个字符。
        let mut byte = line_start;
        for c in text[line_start..line_end]
            .chars()
            .take((column as usize).saturating_sub(1))
        {
            byte += c.len_utf8();
        }
        byte
    }
}

/// 语义 token 类型图例（顺序即 LSP legend 顺序）。
pub const TOKEN_TYPES: &[&str] = &[
    "keyword", "variable", "string", "number", "comment", "function", "operator",
];

/// 词元分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexKind {
    Keyword,
    Variable,
    String,
    Number,
    Comment,
    Function,
    Operator,
}

impl LexKind {
    pub fn legend_index(self) -> u32 {
        match self {
            LexKind::Keyword => 0,
            LexKind::Variable => 1,
            LexKind::String => 2,
            LexKind::Number => 3,
            LexKind::Comment => 4,
            LexKind::Function => 5,
            LexKind::Operator => 6,
        }
    }
}

/// 一个词元：字节段（起讫）与分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LexSpan {
    pub start: usize,
    pub end: usize,
    pub kind: LexKind,
}

/// 对一段 SQL 按方言做词法分类；`Word` 后紧跟 `(` 提升为 Function。
pub fn classify(dialect: Dialect, sql: &str) -> Vec<LexSpan> {
    let parser_dialect = parser_for(dialect);
    let mut tokenizer = sqlparser::tokenizer::Tokenizer::new(parser_dialect, sql);
    let Ok(tokens) = tokenizer.tokenize_with_location() else {
        return Vec::new();
    };
    let lines = LineStarts::new(sql);
    // 先收集全部词元，再对 `Word (` 形态提升函数名。
    let mut spans = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let Some(mut span) = kind_of(t, sql, &lines) else {
            continue;
        };
        if span.kind == LexKind::Variable
            && matches!(t.token, Token::Word(_))
            && tokens
                .get(i + 1)
                .is_some_and(|next| next.token == Token::LParen)
        {
            span.kind = LexKind::Function;
        }
        spans.push(span);
    }
    spans
}

fn kind_of(t: &TokenWithSpan, sql: &str, lines: &LineStarts) -> Option<LexSpan> {
    let start = lines.byte_at(sql, t.span.start.line, t.span.start.column);
    // end Location 实测为排他语义（指向 token 后第一个字符）——悬停把 `(` 卷进词
    // 与语义 token 长度两路证据一致；字节终点 = byte_at（该字符起点）。
    let end = lines
        .byte_at(sql, t.span.end.line, t.span.end.column)
        .min(sql.len());
    let kind = match &t.token {
        Token::Word(w) => {
            if w.keyword == sqlparser::keywords::Keyword::NoKeyword {
                LexKind::Variable
            } else {
                LexKind::Keyword
            }
        }
        Token::Number(_, _) => LexKind::Number,
        Token::SingleQuotedString(_)
        | Token::DoubleQuotedString(_)
        | Token::NationalStringLiteral(_)
        | Token::HexStringLiteral(_) => LexKind::String,
        Token::Whitespace(
            sqlparser::tokenizer::Whitespace::SingleLineComment { .. }
            | sqlparser::tokenizer::Whitespace::MultiLineComment(_),
        ) => LexKind::Comment,
        Token::Eq
        | Token::Neq
        | Token::Lt
        | Token::Gt
        | Token::LtEq
        | Token::GtEq
        | Token::Plus
        | Token::Minus
        | Token::Mul
        | Token::Div
        | Token::Mod
        | Token::StringConcat
        | Token::Pipe
        | Token::Ampersand
        | Token::Caret
        | Token::Arrow
        | Token::LongArrow
        | Token::HashArrow
        | Token::HashLongArrow
        | Token::AtArrow
        | Token::ArrowAt
        | Token::HashMinus
        | Token::AtQuestion
        | Token::AtAt
        | Token::ExclamationMark
        | Token::Tilde
        | Token::DoubleTilde
        | Token::ShiftLeft
        | Token::ShiftRight => LexKind::Operator,
        _ => return None,
    };
    let _ = sql;
    Some(LexSpan { start, end, kind })
}
