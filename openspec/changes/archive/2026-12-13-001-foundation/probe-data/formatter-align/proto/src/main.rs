// 双轨走法对齐率原型：语法树沿词序消费词流，量出每条语句的对齐情况。
// 只用量数字，不做产品。
use std::env;
use std::fs;
use std::fmt::Write as _;

use sqlparser::ast::*;
use sqlparser::dialect::*;
use sqlparser::keywords::ALL_KEYWORDS;
use sqlparser::tokenizer::{Token, Tokenizer};

/// 走法失败：对不上 / 没实现的节点
#[derive(Debug)]
enum Fail {
    Mismatch { node: String, expected: String, found: String },
    Uncovered(String),
}
type R = Result<(), Fail>;

fn cov_name<T: std::fmt::Debug>(v: &T) -> String {
    let dbg = format!("{:?}", v);
    let cut = dbg.find(" {").map(|i| &dbg[..i]).unwrap_or(&dbg);
    // 嵌套枚举的 Debug 形如 Function(Function，取最后一个括号后的名字
    cut.rsplit(['(', ' ']).next().unwrap_or(cut).to_string()
}

/// 有意义的词（跳过空白与注释）
fn significant(t: &Token) -> bool {
    !matches!(t, Token::Whitespace(_))
}

fn tok_text(t: &Token) -> String {
    match t {
        Token::Word(w) => w.value.clone(),
        _ => t.to_string(),
    }
}

/// 词元分类，用于判断是否是「可当关键字的词」
fn is_word(t: &Token) -> bool {
    matches!(t, Token::Word(_))
}

/// 解析输入 JSON（手写小解析器，避免引 serde 依赖树）
fn parse_probes(text: &str) -> Vec<(String, String, String)> {
    let b: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    let n = b.len();
    fn skip_ws(b: &[char], i: &mut usize) {
        while *i < b.len() && b[*i].is_whitespace() { *i += 1; }
    }
    fn parse_str(b: &[char], i: &mut usize) -> String {
        // 调用前 b[*i] == '"'
        assert_eq!(b[*i], '"');
        *i += 1;
        let mut s = String::new();
        while b[*i] != '"' {
            let c = b[*i];
            if c == '\\' {
                *i += 1;
                match b[*i] {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    'b' => s.push('\u{8}'),
                    'f' => s.push('\u{c}'),
                    '/' => s.push('/'),
                    '\\' => s.push('\\'),
                    '"' => s.push('"'),
                    'u' => {
                        let hex: String = b[*i+1..*i+5].iter().collect();
                        let cp = u32::from_str_radix(&hex, 16).unwrap();
                        // 简化处理：不处理代理对组合
                        if let Some(ch) = char::from_u32(cp) { s.push(ch); }
                        *i += 4;
                    }
                    other => s.push(other),
                }
                *i += 1;
            } else {
                s.push(c);
                *i += 1;
            }
        }
        *i += 1;
        s
    }
    skip_ws(&b, &mut i);
    assert_eq!(b[i], '[', "input must be a JSON array");
    i += 1;
    loop {
        skip_ws(&b, &mut i);
        if i >= n { break; }
        if b[i] == ']' { break; }
        if b[i] == ',' { i += 1; continue; }
        assert_eq!(b[i], '{');
        i += 1;
        let mut dialect = String::new();
        let mut sql = String::new();
        let mut tag = String::new();
        loop {
            skip_ws(&b, &mut i);
            if b[i] == '}' { i += 1; break; }
            if b[i] == ',' { i += 1; continue; }
            let key = parse_str(&b, &mut i);
            skip_ws(&b, &mut i);
            assert_eq!(b[i], ':');
            i += 1;
            skip_ws(&b, &mut i);
            let val = parse_str(&b, &mut i);
            match key.as_str() {
                "dialect" => dialect = val,
                "sql" => sql = val,
                "tag" => tag = val,
                _ => {}
            }
        }
        out.push((dialect, sql, tag));
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => { let _ = write!(o, "\\u{:04x}", c as u32); }
            c => o.push(c),
        }
    }
    o
}

/// 走法主体：一个只进不退的词游标
struct W<'a> {
    toks: &'a [Token],
    pos: usize,
    ctx: String,
    /// 消费记录：(词文本, 角色 kw/punct/value)
    log: Vec<(String, &'static str)>,
}

impl<'a> W<'a> {
    fn new(toks: &'a [Token]) -> Self {
        W { toks, pos: 0, ctx: "Statement".into(), log: Vec::new() }
    }
    fn cur(&self) -> Option<&Token> {
        self.toks.get(self.pos)
    }
    fn found_text(&self) -> String {
        match self.cur() {
            Some(t) => tok_text(t),
            None => "<EOF>".into(),
        }
    }
    fn mm(&self, expected: &str) -> Fail {
        Fail::Mismatch {
            node: self.ctx.clone(),
            expected: expected.to_string(),
            found: self.found_text(),
        }
    }
    fn take(&mut self) {
        if self.pos < self.toks.len() { self.pos += 1; }
    }
    /// 吃掉一个词，记为值
    fn value(&mut self, expected: &str) -> R {
        match self.cur() {
            None => Err(self.mm(expected)),
            Some(_) => {
                self.log.push((tok_text(self.cur().unwrap()), "value"));
                self.take();
                Ok(())
            }
        }
    }
    fn kw(&mut self, word: &str) -> R {
        match self.cur() {
            Some(Token::Word(w)) if w.quote_style.is_none()
                && w.value.eq_ignore_ascii_case(word) => {
                self.log.push((word.to_string(), "kw"));
                self.take();
                Ok(())
            }
            _ => Err(self.mm(word)),
        }
    }
    /// 可选关键字：在就算，不在就算（只用于确实可选的词）
    fn opt_kw(&mut self, word: &str) {
        if let Some(Token::Word(w)) = self.cur() {
            if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(word) {
                self.log.push((word.to_string(), "kw"));
                self.take();
            }
        }
    }
    fn punct(&mut self, p: &str) -> R {
        match self.cur() {
            Some(t) if !is_word(t) && tok_text(t) == p => {
                self.log.push((p.to_string(), "punct"));
                self.take();
                Ok(())
            }
            _ => Err(self.mm(p)),
        }
    }
    /// 多词关键字，按词逐个吃
    fn kws(&mut self, words: &str) -> R {
        for w in words.split_whitespace() {
            self.kw(w)?;
        }
        Ok(())
    }
    fn exprs(&mut self, exprs: &[Expr]) -> R {
        for (i, e) in exprs.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            self.expr(e)?;
        }
        Ok(())
    }
    fn ident(&mut self, i: &Ident) -> R {
        match self.cur() {
            Some(Token::Word(w)) => {
                // 引号风格要一致：`"x"` 不能匹配 x
                if w.quote_style != i.quote_style && i.quote_style.is_some() {
                    return Err(self.mm(&i.value));
                }
                if !w.value.eq(&i.value) && !w.value.eq_ignore_ascii_case(&i.value) {
                    return Err(self.mm(&i.value));
                }
                self.log.push((w.value.clone(), "value"));
                self.take();
                Ok(())
            }
            _ => Err(self.mm(&i.value)),
        }
    }
    fn object_name(&mut self, on: &ObjectName) -> R {
        for (i, part) in on.0.iter().enumerate() {
            if i > 0 { self.punct(".")?; }
            match part {
                ObjectNamePart::Identifier(id) => self.ident(id)?,
                ObjectNamePart::Function(f) => {
                    self.ident(&f.name)?;
                    self.punct("(")?;
                    self.fn_args(&f.args)?;
                    self.punct(")")?;
                }
            }
        }
        Ok(())
    }

    // ====== 表达式 ======
    fn expr(&mut self, e: &Expr) -> R {
        self.ctx = format!("Expr::{}", cov_name(e));
        match e {
            Expr::Identifier(i) => self.ident(i),
            Expr::CompoundIdentifier(ids) => {
                for (i, id) in ids.iter().enumerate() {
                    if i > 0 { self.punct(".")?; }
                    self.ident(id)?;
                }
                Ok(())
            }
            Expr::CompoundFieldAccess { root, access_chain } => {
                self.expr(root)?;
                for a in access_chain {
                    match a {
                        AccessExpr::Dot(x) => { self.punct(".")?; self.expr(x)?; }
                        AccessExpr::Subscript(s) => {
                            self.punct("[")?;
                            self.subscript(s)?;
                            self.punct("]")?;
                        }
                    }
                }
                Ok(())
            }
            Expr::JsonAccess { value, path } => {
                self.expr(value)?;
                self.json_path(path)
            }

            Expr::IsFalse(x) => { self.expr(x)?; self.kws("IS FALSE") }
            Expr::IsNotFalse(x) => { self.expr(x)?; self.kws("IS NOT FALSE") }
            Expr::IsTrue(x) => { self.expr(x)?; self.kws("IS TRUE") }
            Expr::IsNotTrue(x) => { self.expr(x)?; self.kws("IS NOT TRUE") }
            Expr::IsNull(x) => { self.expr(x)?; self.kws("IS NULL") }
            Expr::IsNotNull(x) => { self.expr(x)?; self.kws("IS NOT NULL") }
            Expr::IsUnknown(x) => { self.expr(x)?; self.kws("IS UNKNOWN") }
            Expr::IsNotUnknown(x) => { self.expr(x)?; self.kws("IS NOT UNKNOWN") }
            Expr::IsDistinctFrom(a, b) => { self.expr(a)?; self.kws("IS DISTINCT FROM")?; self.expr(b) }
            Expr::IsNotDistinctFrom(a, b) => { self.expr(a)?; self.kws("IS NOT DISTINCT FROM")?; self.expr(b) }
            Expr::In { expr, target, negated, global } => {
                if *global { self.kw("GLOBAL")?; }
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                self.kw("IN")?;
                match target {
                    InTarget::List(list) => {
                        self.punct("(")?;
                        self.exprs(list)?;
                        self.punct(")")
                    }
                    InTarget::Subquery(q) => { self.punct("(")?; self.query(q)?; self.punct(")") }
                    InTarget::Unnest(x) => { self.kw("UNNEST")?; self.punct("(")?; self.expr(x)?; self.punct(")") }
                    InTarget::Table { name, args } => {
                        self.object_name(name)?;
                        if let Some(args) = args {
                            self.punct("(")?;
                            self.fn_args(args)?;
                            self.punct(")")?;
                        }
                        Ok(())
                    }
                }
            }
            Expr::Between { expr, negated, low, high } => {
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                self.kw("BETWEEN")?;
                self.expr(low)?;
                self.kw("AND")?;
                self.expr(high)
            }
            Expr::BinaryOp { left, op, right } => {
                self.expr(left)?;
                self.binop(op)?;
                self.expr(right)
            }
            Expr::Like { negated, any, expr, pattern, escape_char } => {
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                if *any { self.kw("ANY")?; }
                self.kw("LIKE")?;
                self.expr(pattern)?;
                if let Some(esc) = escape_char { self.kw("ESCAPE")?; self.expr(esc)?; }
                Ok(())
            }
            Expr::ILike { negated, any, expr, pattern, escape_char } => {
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                if *any { self.kw("ANY")?; }
                self.kw("ILIKE")?;
                self.expr(pattern)?;
                if let Some(esc) = escape_char { self.kw("ESCAPE")?; self.expr(esc)?; }
                Ok(())
            }
            Expr::SimilarTo { negated, expr, pattern, escape_char } => {
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                self.kws("SIMILAR TO")?;
                self.expr(pattern)?;
                if let Some(esc) = escape_char { self.kw("ESCAPE")?; self.expr(esc)?; }
                Ok(())
            }
            Expr::RLike { negated, expr, pattern, regexp } => {
                self.expr(expr)?;
                if *negated { self.kw("NOT")?; }
                if *regexp { self.kw("REGEXP")?; } else { self.kw("RLIKE")?; }
                self.expr(pattern)
            }
            Expr::AnyOp { left, compare_op, right, is_some } => {
                self.expr(left)?;
                self.binop(compare_op)?;
                if *is_some { self.kw("SOME")?; } else { self.kw("ANY")?; }
                self.expr(right)
            }
            Expr::AllOp { left, compare_op, right } => {
                self.expr(left)?;
                self.binop(compare_op)?;
                self.kw("ALL")?;
                self.expr(right)
            }
            Expr::UnaryOp { op, expr } => {
                match op {
                    UnaryOperator::Not => self.kw("NOT")?,
                    UnaryOperator::Plus => self.punct("+")?,
                    UnaryOperator::Minus => self.punct("-")?,
                    UnaryOperator::BitwiseNot => self.punct("~")?,
                    UnaryOperator::Hash => self.punct("#")?,
                    UnaryOperator::PGAbs => self.punct("@")?,
                    UnaryOperator::PGSquareRoot => self.punct("|/")?,
                    UnaryOperator::PGCubeRoot => self.punct("||/")?,
                    UnaryOperator::PGPrefixFactorial => self.punct("!!")?,
                    UnaryOperator::AtDashAt => self.punct("@-@")?,
                    UnaryOperator::DoubleAt => self.punct("@@")?,
                    UnaryOperator::QuestionDash => self.punct("?-")?,
                    UnaryOperator::QuestionPipe => self.punct("?|")?,
                    UnaryOperator::BangNot => self.punct("!")?,
                    other => return Err(Fail::Uncovered(format!("UnaryOperator::{:?}", other))),
                }
                self.expr(expr)?;
                // PG 阶乘是后缀
                if matches!(op, UnaryOperator::PGPostfixFactorial) {
                    self.punct("!")?;
                }
                Ok(())
            }
            Expr::Convert { is_try, expr, data_type, charset, target_before_value, styles } => {
                if *is_try { self.kws("TRY_CONVERT")?; } else { self.kw("CONVERT")?; }
                self.punct("(")?;
                if charset.is_some() {
                    // MySQL: CONVERT(expr USING name)
                    self.expr(expr)?;
                    self.kw("USING")?;
                    self.object_name(charset.as_ref().unwrap())?;
                } else if *target_before_value {
                    self.data_type(data_type.as_ref().unwrap())?;
                    self.punct(",")?;
                    self.expr(expr)?;
                    for st in styles { self.punct(",")?; self.expr(st)?; }
                } else {
                    self.expr(expr)?;
                    if let Some(dt) = data_type { self.punct(",")?; self.data_type(dt)?; }
                    for st in styles { self.punct(",")?; self.expr(st)?; }
                }
                self.punct(")")
            }
            Expr::Cast { kind, expr, data_type, format } => match kind {
                CastKind::DoubleColon => {
                    self.expr(expr)?;
                    self.punct("::")?;
                    self.data_type(data_type)?;
                    if let Some(_f) = format { return Err(Fail::Uncovered("CastFormat(::)".into())); }
                    Ok(())
                }
                k => {
                    match k {
                        CastKind::Cast => self.kw("CAST")?,
                        CastKind::TryCast => self.kws("TRY_CAST")?,
                        CastKind::SafeCast => self.kws("SAFE_CAST")?,
                        _ => unreachable!(),
                    }
                    self.punct("(")?;
                    self.expr(expr)?;
                    self.kw("AS")?;
                    self.data_type(data_type)?;
                    if format.is_some() { self.kw("FORMAT")?; self.value("format-string")?; }
                    self.punct(")")
                }
            },
            Expr::AtTimeZone { timestamp, time_zone } => {
                self.expr(timestamp)?;
                self.kws("AT TIME ZONE")?;
                self.expr(time_zone)
            }
            Expr::Extract { field, syntax, expr } => {
                self.kw("EXTRACT")?;
                self.punct("(")?;
                self.datetime_field(field)?;
                match syntax {
                    ExtractSyntax::From => { self.kw("FROM")?; }
                    ExtractSyntax::Comma => { self.punct(",")?; }
                }
                self.expr(expr)?;
                self.punct(")")
            }
            Expr::Ceil { expr, field } | Expr::Floor { expr, field } => {
                if matches!(e, Expr::Ceil { .. }) { self.kw("CEIL")?; } else { self.kw("FLOOR")?; }
                self.punct("(")?;
                self.expr(expr)?;
                match field {
                    CeilFloorKind::DateTimeField(f) => { self.kw("TO")?; self.datetime_field(f)?; }
                    CeilFloorKind::Scale(v) => { self.punct(",")?; self.value_expr(&v.value)?; }
                }
                self.punct(")")
            }
            Expr::Position { expr, r#in } => {
                self.kw("POSITION")?;
                self.punct("(")?;
                self.expr(expr)?;
                self.kw("IN")?;
                self.expr(r#in)?;
                self.punct(")")
            }
            Expr::Substring { expr, substring_from, substring_for, special, shorthand } => {
                if *shorthand { self.kw("SUBSTR")?; } else { self.kw("SUBSTRING")?; }
                self.punct("(")?;
                self.expr(expr)?;
                if *special {
                    if let Some(f) = substring_from { self.punct(",")?; self.expr(f)?; }
                    if let Some(f) = substring_for { self.punct(",")?; self.expr(f)?; }
                } else {
                    if let Some(f) = substring_from { self.kw("FROM")?; self.expr(f)?; }
                    if let Some(f) = substring_for { self.kw("FOR")?; self.expr(f)?; }
                }
                self.punct(")")
            }
            Expr::Trim { trim_where, trim_what, expr, trim_characters } => {
                self.kw("TRIM")?;
                self.punct("(")?;
                if let Some(chars) = trim_characters {
                    self.expr(expr)?;
                    self.punct(",")?;
                    self.exprs(chars)?;
                } else {
                    if let Some(w) = trim_where {
                        match w {
                            TrimWhereField::Both => self.kw("BOTH")?,
                            TrimWhereField::Leading => self.kw("LEADING")?,
                            TrimWhereField::Trailing => self.kw("TRAILING")?,
                        }
                    }
                    if let Some(w) = trim_what { self.expr(w)?; self.kw("FROM")?; }
                    self.expr(expr)?;
                }
                self.punct(")")
            }
            Expr::Overlay { expr, overlay_what, overlay_from, overlay_for } => {
                self.kw("OVERLAY")?;
                self.punct("(")?;
                self.expr(expr)?;
                self.kw("PLACING")?;
                self.expr(overlay_what)?;
                self.kw("FROM")?;
                self.expr(overlay_from)?;
                if let Some(f) = overlay_for { self.kw("FOR")?; self.expr(f)?; }
                self.punct(")")
            }
            Expr::Collate { expr, collation } => {
                self.expr(expr)?;
                self.kw("COLLATE")?;
                self.object_name(collation)
            }
            Expr::Nested(x) => { self.punct("(")?; self.expr(x)?; self.punct(")") }
            Expr::Value(v) => self.value_expr(&v.value),
            Expr::Prefixed { prefix, value } => {
                self.ident(prefix)?;
                self.expr(value)
            }
            Expr::TypedString(ts) => {
                if ts.uses_odbc_syntax {
                    self.punct("{")?;
                    // 前缀词 d / t / ts
                    self.value("odbc-prefix")?;
                    self.string_lit()?;
                    self.punct("}")?;
                } else {
                    self.data_type(&ts.data_type)?;
                    self.string_lit()?;
                }
                Ok(())
            }
            Expr::Function(f) => self.function(f),
            Expr::Case { operand, conditions, else_result, .. } => {
                self.kw("CASE")?;
                if let Some(op) = operand { self.expr(op)?; }
                for cw in conditions {
                    self.kw("WHEN")?;
                    self.expr(&cw.condition)?;
                    self.kw("THEN")?;
                    self.expr(&cw.result)?;
                }
                if let Some(el) = else_result { self.kw("ELSE")?; self.expr(el)?; }
                self.kw("END")
            }
            Expr::Exists { subquery, negated } => {
                if *negated { self.kw("NOT")?; }
                self.kw("EXISTS")?;
                self.punct("(")?;
                self.query(subquery)?;
                self.punct(")")
            }
            Expr::Subquery(q) => {
                self.punct("(")?;
                self.query(q)?;
                self.punct(")")
            }
            Expr::GroupingSets(groups) => {
                self.kws("GROUPING SETS")?;
                self.punct("(")?;
                self.group_sets(groups)?;
                self.punct(")")
            }
            Expr::Cube(groups) => {
                self.kw("CUBE")?;
                self.punct("(")?;
                self.group_sets(groups)?;
                self.punct(")")
            }
            Expr::Rollup(groups) => {
                self.kw("ROLLUP")?;
                self.punct("(")?;
                self.group_sets(groups)?;
                self.punct(")")
            }
            Expr::Tuple(items) => {
                self.punct("(")?;
                self.exprs(items)?;
                self.punct(")")
            }
            Expr::Struct { values, fields } => {
                if !fields.is_empty() {
                    return Err(Fail::Uncovered("Expr::Struct<fields>".into()));
                }
                self.punct("(")?;
                self.exprs(values)?;
                self.punct(")")
            }
            Expr::Named { expr, name } => {
                self.expr(expr)?;
                self.kw("AS")?;
                self.ident(name)
            }
            Expr::Dictionary(fields) => {
                self.punct("{")?;
                for (i, f) in fields.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.string_lit()?;
                    self.punct(":")?;
                    self.expr(&f.value)?;
                }
                self.punct("}")
            }
            Expr::Map(m) => {
                self.kw("MAP")?;
                self.punct("{")?;
                for (i, entry) in m.entries.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.expr(&entry.key)?;
                    self.punct(":")?;
                    self.expr(&entry.value)?;
                }
                self.punct("}")
            }
            Expr::Array(arr) => {
                if arr.named { self.kw("ARRAY")?; }
                self.punct("[")?;
                self.exprs(&arr.elem)?;
                self.punct("]")
            }
            Expr::Interval(iv) => {
                self.kw("INTERVAL")?;
                self.expr(&iv.value)?;
                if let Some(f) = &iv.leading_field {
                    self.datetime_field(f)?;
                    if let Some(p) = iv.leading_precision {
                        self.punct("(")?;
                        self.value(&p.to_string())?;
                        self.punct(")")?;
                    }
                }
                if let Some(f) = &iv.last_field {
                    self.kw("TO")?;
                    self.datetime_field(f)?;
                    if let Some(p) = iv.fractional_seconds_precision {
                        self.punct("(")?;
                        self.value(&p.to_string())?;
                        self.punct(")")?;
                    }
                }
                Ok(())
            }
            Expr::MatchAgainst { columns, match_value, opt_search_modifier } => {
                self.kw("MATCH")?;
                self.punct("(")?;
                for (i, c) in columns.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.object_name(c)?;
                }
                self.punct(")")?;
                self.kw("AGAINST")?;
                self.punct("(")?;
                self.value_expr(&match_value.value)?;
                if let Some(m) = opt_search_modifier {
                    match m {
                        SearchModifier::InNaturalLanguageMode => self.kws("IN NATURAL LANGUAGE MODE")?,
                        SearchModifier::InBooleanMode => self.kws("IN BOOLEAN MODE")?,
                        SearchModifier::WithQueryExpansion => self.kws("WITH QUERY EXPANSION")?,
                        SearchModifier::InNaturalLanguageModeWithQueryExpansion =>
                            self.kws("IN NATURAL LANGUAGE MODE WITH QUERY EXPANSION")?,
                    }
                }
                self.punct(")")
            }
            Expr::Wildcard(_) => self.punct("*"),
            Expr::QualifiedWildcard(name, _) => {
                self.object_name(name)?;
                self.punct(".")?;
                self.punct("*")
            }
            Expr::OuterJoin(x) => {
                self.expr(x)?;
                self.punct("(")?;
                self.punct("+")?;
                self.punct(")")
            }
            Expr::Prior(x) => { self.kw("PRIOR")?; self.expr(x) }
            Expr::Lambda(lf) => {
                match &lf.params {
                    OneOrManyWithParens::One(p) => self.ident(&p.name)?,
                    OneOrManyWithParens::Many(ps) => {
                        self.punct("(")?;
                        for (i, p) in ps.iter().enumerate() {
                            if i > 0 { self.punct(",")?; }
                            self.ident(&p.name)?;
                        }
                        self.punct(")")?;
                    }
                }
                self.punct("->")?;
                self.expr(&lf.body)
            }
            other => Err(Fail::Uncovered(format!("Expr::{}", cov_name(other)))),
        }
    }

    fn subscript(&mut self, s: &Subscript) -> R {
        match s {
            Subscript::Index { index } => self.expr(index),
            Subscript::Slice { lower_bound, upper_bound, stride } => {
                if let Some(l) = lower_bound { self.expr(l)?; }
                self.punct(":")?;
                if let Some(u) = upper_bound { self.expr(u)?; }
                if let Some(st) = stride { self.punct(":")?; self.expr(st)?; }
                Ok(())
            }
        }
    }

    fn json_path(&mut self, p: &JsonPath) -> R {
        for (i, elem) in p.path.iter().enumerate() {
            match elem {
                JsonPathElem::Dot { key, .. } => {
                    if i == 0 { self.punct(":")?; } else { self.punct(".")?; }
                    self.value(key)?;
                }
                JsonPathElem::Bracket { key } => {
                    self.punct("[")?;
                    self.expr(key)?;
                    self.punct("]")?;
                }
                other => return Err(Fail::Uncovered(format!("JsonPath::{}", cov_name(&other)))),
            }
        }
        Ok(())
    }

    fn group_sets(&mut self, groups: &[Vec<Expr>]) -> R {
        for (i, g) in groups.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            if g.len() == 1 {
                // 单元素组可以带括号也可以不带，向前看一个词
                if matches!(self.cur(), Some(Token::LParen)) {
                    self.punct("(")?;
                    self.expr(&g[0])?;
                    self.punct(")")?;
                } else {
                    self.expr(&g[0])?;
                }
            } else {
                self.punct("(")?;
                self.exprs(g)?;
                self.punct(")")?;
            }
        }
        Ok(())
    }

    fn datetime_field(&mut self, f: &DateTimeField) -> R {
        match f {
            DateTimeField::Custom(id) => self.ident(id),
            other => {
                // 变体名大写即关键字（Year -> YEAR）
                let name = cov_name(&other).to_uppercase();
                self.kw(&name)
            }
        }
    }

    fn binop(&mut self, op: &BinaryOperator) -> R {
        let texts: &[&str] = match op {
            BinaryOperator::Plus => &["+"],
            BinaryOperator::Minus => &["-"],
            BinaryOperator::Multiply => &["*"],
            BinaryOperator::Divide => &["/"],
            BinaryOperator::Modulo => &["%"],
            BinaryOperator::StringConcat => &["||"],
            BinaryOperator::Gt => &[">"],
            BinaryOperator::Lt => &["<"],
            BinaryOperator::GtEq => &[">="],
            BinaryOperator::LtEq => &["<="],
            BinaryOperator::Spaceship => &["<=>"],
            BinaryOperator::Eq => &["="],
            BinaryOperator::NotEq => &["!=", "<>"],
            BinaryOperator::And => &["AND"],
            BinaryOperator::Or => &["OR"],
            BinaryOperator::Xor => &["XOR"],
            BinaryOperator::BitwiseOr => &["|"],
            BinaryOperator::BitwiseAnd => &["&"],
            BinaryOperator::BitwiseXor => &["^"],
            BinaryOperator::DuckIntegerDivide => &["//"],
            BinaryOperator::MyIntegerDivide => &["DIV"],
            BinaryOperator::Regexp => &["REGEXP"],
            BinaryOperator::Glob => &["GLOB"],
            BinaryOperator::PGRegexMatch => &["~"],
            BinaryOperator::PGRegexIMatch => &["~*"],
            BinaryOperator::PGRegexNotMatch => &["!~"],
            BinaryOperator::PGRegexNotIMatch => &["!~*"],
            BinaryOperator::PGLikeMatch => &["~~"],
            BinaryOperator::PGILikeMatch => &["~~*"],
            BinaryOperator::PGNotLikeMatch => &["!~~"],
            BinaryOperator::PGNotILikeMatch => &["!~~*"],
            BinaryOperator::PGStartsWith => &["^@"],
            BinaryOperator::PGOverlap => &["&&"],
            BinaryOperator::PGExp => &["^"],
            BinaryOperator::PGBitwiseXor => &["#"],
            BinaryOperator::PGBitwiseShiftLeft => &["<<"],
            BinaryOperator::PGBitwiseShiftRight => &[">>"],
            BinaryOperator::Arrow => &["->"],
            BinaryOperator::LongArrow => &["->>"],
            BinaryOperator::HashArrow => &["#>"],
            BinaryOperator::HashLongArrow => &["#>>"],
            BinaryOperator::AtAt => &["@@"],
            BinaryOperator::AtArrow => &["@>"],
            BinaryOperator::ArrowAt => &["<@"],
            BinaryOperator::HashMinus => &["#-"],
            BinaryOperator::AtQuestion => &["@?"],
            BinaryOperator::Question => &["?"],
            BinaryOperator::QuestionAnd => &["?&"],
            BinaryOperator::QuestionPipe => &["?|"],
            BinaryOperator::Overlaps => &["&&"],
            BinaryOperator::DoubleHash => &["##"],
            BinaryOperator::LtDashGt => &["<->"],
            BinaryOperator::AndLt => &["&<"],
            BinaryOperator::AndGt => &["&>"],
            BinaryOperator::LtCaret => &["<^"],
            BinaryOperator::GtCaret => &[">^"],
            BinaryOperator::TildeEq => &["~="],
            BinaryOperator::Is => &["IS"],
            BinaryOperator::IsNot => &["IS NOT"],
            other => return Err(Fail::Uncovered(format!("BinaryOperator::{:?}", other))),
        };
        // `!=` 与 `<>` 都进 NotEq：按实际词吃
        if texts.len() > 1 {
            for t in texts {
                if let Some(cur) = self.cur() {
                    let ok = if t.chars().all(|c| c.is_ascii_alphabetic()) {
                        matches!(cur, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(t))
                    } else {
                        !is_word(cur) && tok_text(cur) == *t
                    };
                    if ok {
                        self.log.push((t.to_string(), "punct"));
                        self.take();
                        return Ok(());
                    }
                }
            }
            return Err(self.mm(&texts.join(" 或 ")));
        }
        let t = texts[0];
        if t.chars().all(|c| c.is_ascii_alphabetic()) {
            self.kw(t)
        } else {
            self.punct(t)
        }
    }

    fn string_lit(&mut self) -> R {
        match self.cur() {
            Some(t) if matches!(t,
                Token::SingleQuotedString(_) | Token::DoubleQuotedString(_)
                | Token::EscapedStringLiteral(_) | Token::NationalStringLiteral(_)
                | Token::HexStringLiteral(_) | Token::UnicodeStringLiteral(_)
                | Token::DollarQuotedString(_)
                | Token::SingleQuotedByteStringLiteral(_) | Token::DoubleQuotedByteStringLiteral(_)
                | Token::TripleSingleQuotedString(_) | Token::TripleDoubleQuotedString(_)
                | Token::SingleQuotedRawStringLiteral(_) | Token::DoubleQuotedRawStringLiteral(_)
                | Token::TripleSingleQuotedRawStringLiteral(_) | Token::TripleDoubleQuotedRawStringLiteral(_)
            ) => {
                self.log.push((tok_text(t), "value"));
                self.take();
                Ok(())
            }
            _ => Err(self.mm("<string literal>")),
        }
    }

    /// 值字面量：按 AST 值的类型核对词元类型
    fn value_expr(&mut self, v: &Value) -> R {
        match v {
            Value::Number(_, _) => match self.cur() {
                Some(Token::Number(_, _)) => { self.log.push((self.found_text(), "value")); self.take(); Ok(()) }
                _ => Err(self.mm("<number>")),
            },
            Value::SingleQuotedString(_) => self.string_lit(),
            Value::DoubleQuotedString(_) => match self.cur() {
                Some(Token::DoubleQuotedString(_)) => { self.log.push((self.found_text(), "value")); self.take(); Ok(()) }
                _ => Err(self.mm("<dq-string>")),
            },
            Value::EscapedStringLiteral(_) | Value::UnicodeStringLiteral(_)
            | Value::NationalStringLiteral(_) | Value::HexStringLiteral(_)
            | Value::DollarQuotedString(_) | Value::QuoteDelimitedStringLiteral(_)
            | Value::NationalQuoteDelimitedStringLiteral(_)
            | Value::SingleQuotedByteStringLiteral(_) | Value::DoubleQuotedByteStringLiteral(_)
            | Value::TripleSingleQuotedByteStringLiteral(_) | Value::TripleDoubleQuotedByteStringLiteral(_)
            | Value::SingleQuotedRawStringLiteral(_) | Value::DoubleQuotedRawStringLiteral(_)
            | Value::TripleSingleQuotedRawStringLiteral(_) | Value::TripleDoubleQuotedRawStringLiteral(_)
            | Value::TripleSingleQuotedString(_) | Value::TripleDoubleQuotedString(_) => self.string_lit(),
            Value::Boolean(_) => self.kw("TRUE").or_else(|_| self.kw("FALSE")),
            Value::Null => self.kw("NULL"),
            Value::Placeholder(_) => match self.cur() {
                Some(Token::Placeholder(_)) => { self.log.push((self.found_text(), "value")); self.take(); Ok(()) }
                _ => Err(self.mm("<placeholder>")),
            },
        }
    }

    // ====== 函数调用 ======
    fn function(&mut self, f: &Function) -> R {
        if f.uses_odbc_syntax { self.punct("{")?; self.kw("fn")?; }
        self.object_name(&f.name)?;
        for group in [&f.parameters, &f.args] {
            match group {
                FunctionArguments::None => {}
                FunctionArguments::Subquery(q) => {
                    self.punct("(")?;
                    self.query(q)?;
                    self.punct(")")?;
                }
                FunctionArguments::List(l) => {
                    self.punct("(")?;
                    if let Some(dt) = &l.duplicate_treatment {
                        match dt {
                            DuplicateTreatment::Distinct => self.kw("DISTINCT")?,
                            DuplicateTreatment::All => self.kw("ALL")?,
                        }
                    }
                    self.fn_args(&l.args)?;
                    for clause in &l.clauses {
                        self.fn_arg_clause(clause)?;
                    }
                    self.punct(")")?;
                }
            }
        }
        if !f.within_group.is_empty() {
            self.kws("WITHIN GROUP")?;
            self.punct("(")?;
            self.kws("ORDER BY")?;
            self.order_by_exprs(&f.within_group)?;
            self.punct(")")?;
        }
        if let Some(fl) = &f.filter {
            self.kw("FILTER")?;
            self.punct("(")?;
            self.kw("WHERE")?;
            self.expr(fl)?;
            self.punct(")")?;
        }
        if let Some(nt) = &f.null_treatment {
            match nt {
                NullTreatment::IgnoreNulls => self.kws("IGNORE NULLS")?,
                NullTreatment::RespectNulls => self.kws("RESPECT NULLS")?,
            }
        }
        if let Some(over) = &f.over {
            self.kw("OVER")?;
            match over {
                WindowType::WindowSpec(spec) => {
                    self.punct("(")?;
                    self.window_spec(spec)?;
                    self.punct(")")?;
                }
                WindowType::NamedWindow(n) => self.ident(n)?,
            }
        }
        if f.uses_odbc_syntax { self.punct("}")?; }
        Ok(())
    }

    fn fn_arg_clause(&mut self, c: &FunctionArgumentClause) -> R {
        match c {
            FunctionArgumentClause::OrderBy(v) => {
                self.kws("ORDER BY")?;
                self.order_by_exprs(v)
            }
            FunctionArgumentClause::Limit(e) => { self.kw("LIMIT")?; self.expr(e) }
            FunctionArgumentClause::OnOverflow(o) => self.on_overflow(o),
            FunctionArgumentClause::Separator(s) => { self.kw("SEPARATOR")?; self.string_lit().map_err(|_| self.mm("SEPARATOR <str>")) }
            FunctionArgumentClause::IgnoreOrRespectNulls(nt) => match nt {
                NullTreatment::IgnoreNulls => self.kws("IGNORE NULLS"),
                NullTreatment::RespectNulls => self.kws("RESPECT NULLS"),
            },
            FunctionArgumentClause::Where(e) => { self.kw("WHERE")?; self.expr(e) }
            other => Err(Fail::Uncovered(format!("FunctionArgumentClause::{}", cov_name(&other)))),
        }
    }

    fn on_overflow(&mut self, o: &ListAggOnOverflow) -> R {
        self.kws("ON OVERFLOW")?;
        match o {
            ListAggOnOverflow::Error => self.kw("ERROR"),
            ListAggOnOverflow::Truncate { filler, with_count } => {
                self.kw("TRUNCATE")?;
                if let Some(f) = filler { self.expr(f)?; }
                if *with_count { self.kw("WITH")?; } else { self.kw("WITHOUT")?; }
                self.kw("COUNT")
            }
        }
    }

    fn fn_args(&mut self, args: &[FunctionArg]) -> R {
        for (i, a) in args.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            match a {
                FunctionArg::Unnamed(arg) => self.fn_arg_expr(arg)?,
                FunctionArg::Named { name, arg, operator } => {
                    self.ident(name)?;
                    match operator {
                        FunctionArgOperator::Equals => self.punct("=")?,
                        FunctionArgOperator::RightArrow => self.punct("=>")?,
                        FunctionArgOperator::Assignment => self.punct(":=")?,
                        FunctionArgOperator::Colon => self.punct(":")?,
                        FunctionArgOperator::Value => self.kw("VALUE")?,
                        FunctionArgOperator::Space => {}
                    }
                    self.fn_arg_expr(arg)?;
                }
                FunctionArg::ExprNamed { name, arg, operator } => {
                    self.expr(name)?;
                    match operator {
                        FunctionArgOperator::Equals => self.punct("=")?,
                        FunctionArgOperator::RightArrow => self.punct("=>")?,
                        FunctionArgOperator::Assignment => self.punct(":=")?,
                        FunctionArgOperator::Colon => self.punct(":")?,
                        FunctionArgOperator::Value => self.kw("VALUE")?,
                        FunctionArgOperator::Space => {}
                    }
                    self.fn_arg_expr(arg)?;
                }
            }
        }
        Ok(())
    }

    fn fn_arg_expr(&mut self, a: &FunctionArgExpr) -> R {
        match a {
            FunctionArgExpr::Expr(e) => self.expr(e),
            FunctionArgExpr::QualifiedWildcard(name) => {
                self.object_name(name)?;
                self.punct(".")?;
                self.punct("*")
            }
            FunctionArgExpr::Wildcard => self.punct("*"),
            FunctionArgExpr::WildcardWithOptions(_) =>
                Err(Fail::Uncovered("FunctionArgExpr::WildcardWithOptions".into())),
        }
    }

    fn window_spec(&mut self, w: &WindowSpec) -> R {
        if let Some(name) = &w.window_name { self.ident(name)?; }
        if !w.partition_by.is_empty() {
            self.kws("PARTITION BY")?;
            self.exprs(&w.partition_by)?;
        }
        if !w.order_by.is_empty() {
            self.kws("ORDER BY")?;
            self.order_by_exprs(&w.order_by)?;
        }
        if let Some(fr) = &w.window_frame {
            match fr.units {
                WindowFrameUnits::Rows => self.kw("ROWS")?,
                WindowFrameUnits::Range => self.kw("RANGE")?,
                WindowFrameUnits::Groups => self.kw("GROUPS")?,
            }
            if fr.end_bound.is_some() { self.kw("BETWEEN")?; }
            self.frame_bound(&fr.start_bound)?;
            if let Some(eb) = &fr.end_bound { self.kw("AND")?; self.frame_bound(eb)?; }
        }
        Ok(())
    }

    fn frame_bound(&mut self, b: &WindowFrameBound) -> R {
        match b {
            WindowFrameBound::CurrentRow => self.kws("CURRENT ROW"),
            WindowFrameBound::Preceding(None) => { self.kw("UNBOUNDED")?; self.kw("PRECEDING") }
            WindowFrameBound::Preceding(Some(e)) => { self.expr(e)?; self.kw("PRECEDING") }
            WindowFrameBound::Following(None) => { self.kw("UNBOUNDED")?; self.kw("FOLLOWING") }
            WindowFrameBound::Following(Some(e)) => { self.expr(e)?; self.kw("FOLLOWING") }
        }
    }

    fn order_by_exprs(&mut self, obs: &[OrderByExpr]) -> R {
        for (i, ob) in obs.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            self.expr(&ob.expr)?;
            match &ob.options.sort {
                Some(OrderBySort::Asc) => self.kw("ASC")?,
                Some(OrderBySort::Desc) => self.kw("DESC")?,
                Some(OrderBySort::Using(_)) => return Err(Fail::Uncovered("OrderBySort::Using".into())),
                None => {}
            }
            match ob.options.nulls_first {
                Some(true) => self.kws("NULLS FIRST")?,
                Some(false) => self.kws("NULLS LAST")?,
                None => {}
            }
            if ob.with_fill.is_some() {
                return Err(Fail::Uncovered("OrderByExpr::with_fill".into()));
            }
        }
        Ok(())
    }

    // ====== 数据类型：按 Display 字符串切成词元期望 ======
    fn data_type(&mut self, dt: &DataType) -> R {
        self.ctx = format!("DataType::{}", cov_name(dt));
        let s = dt.to_string();
        let mut chunks: Vec<(bool, String)> = Vec::new(); // (是否关键字, 文本)
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() { i += 1; continue; }
            if c.is_ascii_alphabetic() || c == '_' {
                let mut w = String::new();
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    w.push(chars[i]); i += 1;
                }
                chunks.push((true, w));
            } else if c.is_ascii_digit() {
                let mut w = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit()) {
                    w.push(chars[i]); i += 1;
                }
                chunks.push((false, format!("#{}", w))); // 数值
            } else if c == '\'' || c == '"' {
                // 类型里的字符串字面量（如 ENUM('a','b')）
                let q = c;
                let mut w = String::from("'");
                i += 1;
                while i < chars.len() && chars[i] != q {
                    w.push(chars[i]); i += 1;
                }
                i += 1;
                chunks.push((false, w));
            } else {
                chunks.push((false, c.to_string()));
                i += 1;
            }
        }
        for (is_kw, text) in chunks {
            if is_kw {
                self.kw(&text)?;
            } else if let Some(num) = text.strip_prefix('#') {
                match self.cur() {
                    Some(Token::Number(n, _)) if n == num => {
                        self.log.push((n.clone(), "value")); self.take();
                    }
                    _ => return Err(self.mm(num)),
                }
            } else if text == "'" {
                self.string_lit()?;
            } else {
                self.punct(&text)?;
            }
        }
        Ok(())
    }

    // ====== 查询 ======
    fn query(&mut self, q: &Query) -> R {
        self.ctx = "Query".into();
        if !q.pipe_operators.is_empty() {
            return Err(Fail::Uncovered("Query::pipe_operators".into()));
        }
        if let Some(w) = &q.with {
            self.kw("WITH")?;
            if w.recursive { self.kw("RECURSIVE")?; }
            for (i, cte) in w.cte_tables.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.cte(cte)?;
            }
        }
        self.set_expr(&q.body)?;
        if let Some(ob) = &q.order_by {
            self.kws("ORDER BY")?;
            match &ob.kind {
                OrderByKind::Expressions(exprs) => self.order_by_exprs(exprs)?,
                OrderByKind::All(_opts) => {
                    self.kw("ALL")?;
                    return Err(Fail::Uncovered("OrderByKind::All(options)".into()));
                }
            }
            if ob.interpolate.is_some() {
                return Err(Fail::Uncovered("OrderBy::interpolate".into()));
            }
        }
        if let Some(lc) = &q.limit_clause {
            match lc {
                LimitClause::LimitOffset { limit, offset, limit_by } => {
                    if let Some(l) = limit {
                        // LIMIT ALL 被解析成一个假装是数字的 "ALL"
                        let is_all = matches!(l, Expr::Value(v) if matches!(v.value, Value::Number(ref s, _) if s.eq_ignore_ascii_case("ALL")));
                        self.kw("LIMIT")?;
                        if is_all { self.kw("ALL")?; } else { self.expr(l)?; }
                    }
                    if let Some(o) = offset {
                        self.kw("OFFSET")?;
                        self.expr(&o.value)?;
                        match o.rows {
                            OffsetRows::None => {}
                            OffsetRows::Row => self.kw("ROW")?,
                            OffsetRows::Rows => self.kw("ROWS")?,
                        }
                    }
                    if !limit_by.is_empty() {
                        self.kw("BY")?;
                        self.exprs(&limit_by)?;
                    }
                }
                LimitClause::OffsetCommaLimit { offset, limit } => {
                    self.kw("LIMIT")?;
                    self.expr(offset)?;
                    self.punct(",")?;
                    self.expr(limit)?;
                }
            }
        }
        if let Some(st) = &q.settings {
            self.kw("SETTINGS")?;
            for (i, s) in st.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.ident(&s.key)?;
                self.punct("=")?;
                self.expr(&s.value)?;
            }
        }
        if let Some(fc) = &q.fetch {
            self.kw("FETCH")?;
            self.kw("FIRST")?;
            if let Some(quantity) = &fc.quantity {
                self.expr(quantity)?;
                if fc.percent { self.kw("PERCENT")?; }
                self.kw("ROWS")?;
            } else {
                self.kw("ROWS")?;
            }
            if fc.with_ties { self.kws("WITH TIES")?; } else { self.kw("ONLY")?; }
        }
        for lock in &q.locks {
            self.kw("FOR")?;
            match lock.lock_type {
                LockType::Share => self.kw("SHARE")?,
                LockType::Update => self.kw("UPDATE")?,
            }
            if let Some(of) = &lock.of { self.kw("OF")?; self.object_name(of)?; }
            match &lock.nonblock {
                Some(NonBlock::Nowait) => self.kw("NOWAIT")?,
                Some(NonBlock::SkipLocked) => self.kws("SKIP LOCKED")?,
                None => {}
            }
        }
        if q.for_clause.is_some() {
            return Err(Fail::Uncovered("Query::for_clause".into()));
        }
        if let Some(fmt) = &q.format_clause {
            self.kw("FORMAT")?;
            match fmt {
                FormatClause::Identifier(id) => self.ident(id)?,
                FormatClause::Null => self.kw("NULL")?,
            }
        }
        Ok(())
    }

    fn cte(&mut self, c: &Cte) -> R {
        self.table_alias(&c.alias)?;
        self.kw("AS")?;
        match &c.materialized {
            Some(CteAsMaterialized::Materialized) => self.kw("MATERIALIZED")?,
            Some(CteAsMaterialized::NotMaterialized) => { self.kw("NOT")?; self.kw("MATERIALIZED")?; }
            None => {}
        }
        self.punct("(")?;
        self.query(&c.query)?;
        self.punct(")")?;
        if let Some(fr) = &c.from { self.kw("FROM")?; self.ident(fr)?; }
        Ok(())
    }

    fn set_expr(&mut self, se: &SetExpr) -> R {
        self.ctx = format!("SetExpr::{}", cov_name(se));
        match se {
            SetExpr::Select(s) => self.select(s),
            SetExpr::Query(q) => { self.punct("(")?; self.query(q)?; self.punct(")") }
            SetExpr::SetOperation { left, op, set_quantifier, right } => {
                self.set_expr(left)?;
                match op {
                    SetOperator::Union => self.kw("UNION")?,
                    SetOperator::Except => self.kw("EXCEPT")?,
                    SetOperator::Intersect => self.kw("INTERSECT")?,
                    SetOperator::Minus => self.kw("MINUS")?,
                }
                match set_quantifier {
                    SetQuantifier::All => self.kw("ALL")?,
                    SetQuantifier::Distinct => self.kw("DISTINCT")?,
                    SetQuantifier::ByName => { self.kw("BY")?; self.kw("NAME")?; }
                    SetQuantifier::AllByName => { self.kw("ALL")?; self.kw("BY")?; self.kw("NAME")?; }
                    SetQuantifier::DistinctByName => { self.kw("DISTINCT")?; self.kw("BY")?; self.kw("NAME")?; }
                    SetQuantifier::None => {}
                }
                self.set_expr(right)
            }
            SetExpr::Values(v) => self.values(v),
            SetExpr::Table(t) => {
                self.kw("TABLE")?;
                if let Some(schema) = &t.schema_name { self.ident(schema)?; self.punct(".")?; }
                if let Some(name) = &t.table_name { self.ident(name)?; }
                Ok(())
            }
            SetExpr::Insert(stmt) => self.stmt(stmt),
            SetExpr::Update(stmt) => self.stmt(stmt),
            SetExpr::Delete(stmt) => self.stmt(stmt),
            SetExpr::Merge(stmt) => self.stmt(stmt),
        }
    }

    fn values(&mut self, v: &Values) -> R {
        if v.value_keyword { self.kw("VALUE")?; } else { self.kw("VALUES")?; }
        for (i, row) in v.rows.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            if v.explicit_row { self.kw("ROW")?; }
            self.punct("(")?;
            self.exprs(&row.content)?;
            self.punct(")")?;
        }
        Ok(())
    }

    fn select(&mut self, s: &Select) -> R {
        self.ctx = "Select".into();
        if s.flavor != SelectFlavor::Standard {
            return Err(Fail::Uncovered(format!("Select::flavor::{:?}", s.flavor)));
        }
        self.kw("SELECT")?;
        // 优化提示是注释，词流里没有
        if let Some(vtm) = s.value_table_mode {
            match vtm {
                ValueTableMode::AsStruct => { self.kw("AS")?; self.kw("STRUCT")?; }
                ValueTableMode::AsValue => { self.kw("AS")?; self.kw("VALUE")?; }
                ValueTableMode::DistinctAsStruct => { self.kw("DISTINCT")?; self.kw("AS")?; self.kw("STRUCT")?; }
                ValueTableMode::DistinctAsValue => { self.kw("DISTINCT")?; self.kw("AS")?; self.kw("VALUE")?; }
            }
        }
        if let Some(top) = &s.top {
            if s.top_before_distinct { self.top(top)?; }
        }
        match &s.distinct {
            Some(Distinct::All) => self.kw("ALL")?,
            Some(Distinct::Distinct) => self.kw("DISTINCT")?,
            Some(Distinct::On(exprs)) => {
                self.kw("DISTINCT")?;
                self.kw("ON")?;
                self.punct("(")?;
                self.exprs(exprs)?;
                self.punct(")")?;
            }
            None => {}
        }
        if let Some(top) = &s.top {
            if !s.top_before_distinct { self.top(top)?; }
        }
        if let Some(m) = &s.select_modifiers {
            if m.high_priority { self.kw("HIGH_PRIORITY")?; }
            if m.straight_join { self.kw("STRAIGHT_JOIN")?; }
            if m.sql_small_result { self.kw("SQL_SMALL_RESULT")?; }
            if m.sql_big_result { self.kw("SQL_BIG_RESULT")?; }
            if m.sql_buffer_result { self.kw("SQL_BUFFER_RESULT")?; }
            if m.sql_no_cache { self.kw("SQL_NO_CACHE")?; }
            if m.sql_calc_found_rows { self.kw("SQL_CALC_FOUND_ROWS")?; }
        }
        for (i, item) in s.projection.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            self.select_item(item)?;
        }
        if let Some(ex) = &s.exclude {
            match ex {
                ExcludeSelectItem::Single(c) => { self.kw("EXCLUDE")?; self.object_name(c)?; }
                ExcludeSelectItem::Multiple(cs) => {
                    self.kw("EXCLUDE")?;
                    self.punct("(")?;
                    for (i, c) in cs.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.object_name(c)?;
                    }
                    self.punct(")")?;
                }
            }
        }
        if let Some(into) = &s.into {
            self.kw("INTO")?;
            if into.temporary { self.kw("TEMPORARY")?; }
            if into.unlogged { self.kw("UNLOGGED")?; }
            if into.table { self.kw("TABLE")?; }
            self.exprs(&into.targets)?;
        }
        if !s.from.is_empty() {
            self.kw("FROM")?;
            for (i, twj) in s.from.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.table_with_joins(twj)?;
            }
        }
        for lv in &s.lateral_views {
            self.kw("LATERAL")?;
            self.kw("VIEW")?;
            if lv.outer { self.kw("OUTER")?; }
            self.expr(&lv.lateral_view)?;
            self.object_name(&lv.lateral_view_name)?;
            if !lv.lateral_col_alias.is_empty() {
                self.kw("AS")?;
                for (i, a) in lv.lateral_col_alias.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.ident(a)?;
                }
            }
        }
        if let Some(pw) = &s.prewhere {
            self.kw("PREWHERE")?;
            self.expr(pw)?;
        }
        if let Some(sel) = &s.selection {
            self.kw("WHERE")?;
            self.expr(sel)?;
        }
        for cb in &s.connect_by {
            match cb {
                ConnectByKind::ConnectBy { nocycle, relationships, .. } => {
                    self.kws("CONNECT BY")?;
                    if *nocycle { self.kw("NOCYCLE")?; }
                    self.exprs(relationships)?;
                }
                ConnectByKind::StartWith { condition, .. } => {
                    self.kws("START WITH")?;
                    self.expr(condition)?;
                }
            }
        }
        match &s.group_by {
            GroupByExpr::All(mods) => {
                self.kws("GROUP BY")?;
                self.kw("ALL")?;
                for m in mods { self.group_mod(m)?; }
            }
            GroupByExpr::Expressions(exprs, mods) => {
                if !exprs.is_empty() || !mods.is_empty() {
                    self.kws("GROUP BY")?;
                    self.exprs(exprs)?;
                    for m in mods { self.group_mod(m)?; }
                }
            }
        }
        if !s.cluster_by.is_empty() {
            self.kws("CLUSTER BY")?;
            self.exprs(&s.cluster_by)?;
        }
        if !s.distribute_by.is_empty() {
            self.kws("DISTRIBUTE BY")?;
            self.exprs(&s.distribute_by)?;
        }
        if !s.sort_by.is_empty() {
            self.kws("SORT BY")?;
            self.order_by_exprs(&s.sort_by)?;
        }
        if let Some(h) = &s.having {
            self.kw("HAVING")?;
            self.expr(h)?;
        }
        if s.window_before_qualify {
            if !s.named_window.is_empty() { self.named_windows(&s.named_window)?; }
            if let Some(q) = &s.qualify { self.kw("QUALIFY")?; self.expr(q)?; }
        } else {
            if let Some(q) = &s.qualify { self.kw("QUALIFY")?; self.expr(q)?; }
            if !s.named_window.is_empty() { self.named_windows(&s.named_window)?; }
        }
        Ok(())
    }

    fn group_mod(&mut self, m: &GroupByWithModifier) -> R {
        match m {
            GroupByWithModifier::Rollup => { self.kw("WITH")?; self.kw("ROLLUP") }
            GroupByWithModifier::Cube => { self.kw("WITH")?; self.kw("CUBE") }
            GroupByWithModifier::Totals => { self.kw("WITH")?; self.kw("TOTALS") }
            GroupByWithModifier::GroupingSets(e) => self.expr(e),
        }
    }

    fn named_windows(&mut self, windows: &[NamedWindowDefinition]) -> R {
        self.kw("WINDOW")?;
        for (i, w) in windows.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            self.ident(&w.0)?;
            self.kw("AS")?;
            match &w.1 {
                NamedWindowExpr::NamedWindow(id) => self.ident(id)?,
                NamedWindowExpr::WindowSpec(spec) => {
                    self.punct("(")?;
                    self.window_spec(spec)?;
                    self.punct(")")?;
                }
            }
        }
        Ok(())
    }

    fn top(&mut self, t: &Top) -> R {
        self.kw("TOP")?;
        if let Some(q) = &t.quantity {
            match q {
                TopQuantity::Expr(e) => { self.punct("(")?; self.expr(e)?; self.punct(")")?; }
                TopQuantity::Constant(n) => { self.value(&n.to_string())?; }
            }
            if t.percent { self.kw("PERCENT")?; }
            if t.with_ties { self.kws("WITH TIES")?; }
        }
        Ok(())
    }

    fn select_item(&mut self, item: &SelectItem) -> R {
        self.ctx = format!("SelectItem::{}", cov_name(item));
        match item {
            SelectItem::UnnamedExpr(e) => self.expr(e),
            SelectItem::ExprWithAlias { expr, alias } => {
                self.expr(expr)?;
                // AS 可有可无，向前看一个词
                self.opt_kw("AS");
                self.ident(alias)
            }
            SelectItem::ExprWithAliases { expr, aliases } => {
                self.expr(expr)?;
                self.opt_kw("AS");
                self.punct("(")?;
                for (i, a) in aliases.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.ident(a)?;
                }
                self.punct(")")
            }
            SelectItem::QualifiedWildcard(kind, opts) => {
                match kind {
                    SelectItemQualifiedWildcardKind::ObjectName(on) => self.object_name(on)?,
                    SelectItemQualifiedWildcardKind::Expr(e) => self.expr(e)?,
                }
                self.punct(".")?;
                self.punct("*")?;
                self.wildcard_opts(opts)
            }
            SelectItem::Wildcard(opts) => {
                self.punct("*")?;
                self.wildcard_opts(opts)
            }
        }
    }

    fn wildcard_opts(&mut self, opts: &WildcardAdditionalOptions) -> R {
        if let Some(il) = &opts.opt_ilike {
            self.kw("ILIKE")?;
            self.string_lit().map_err(|_| self.mm("ILIKE '<pattern>'"))?;
            let _ = il.pattern;
        }
        if let Some(ex) = &opts.opt_exclude {
            self.kw("EXCLUDE")?;
            match ex {
                ExcludeSelectItem::Single(c) => self.object_name(c)?,
                ExcludeSelectItem::Multiple(cs) => {
                    self.punct("(")?;
                    for (i, c) in cs.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.object_name(c)?;
                    }
                    self.punct(")")?;
                }
            }
        }
        if let Some(ex) = &opts.opt_except {
            self.kw("EXCEPT")?;
            self.punct("(")?;
            self.ident(&ex.first_element)?;
            for c in &ex.additional_elements {
                self.punct(",")?;
                self.ident(c)?;
            }
            self.punct(")")?;
        }
        if let Some(rp) = &opts.opt_replace {
            self.kw("REPLACE")?;
            self.punct("(")?;
            for (i, el) in rp.items.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.expr(&el.expr)?;
                if el.as_keyword { self.kw("AS")?; }
                self.ident(&el.column_name)?;
            }
            self.punct(")")?;
        }
        if let Some(rn) = &opts.opt_rename {
            match rn {
                RenameSelectItem::Single(ia) => { self.kw("RENAME")?; self.ident_with_alias(ia)?; }
                RenameSelectItem::Multiple(items) => {
                    self.kw("RENAME")?;
                    self.punct("(")?;
                    for (i, ia) in items.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.ident_with_alias(ia)?;
                    }
                    self.punct(")")?;
                }
            }
        }
        if let Some(al) = &opts.opt_alias {
            self.kw("AS")?;
            self.ident(al)?;
        }
        Ok(())
    }

    fn ident_with_alias(&mut self, ia: &IdentWithAlias) -> R {
        self.ident(&ia.ident)?;
        self.kw("AS")?;
        self.ident(&ia.alias)
    }

    fn table_with_joins(&mut self, twj: &TableWithJoins) -> R {
        self.table_factor(&twj.relation)?;
        for j in &twj.joins {
            self.join(j)?;
        }
        Ok(())
    }

    fn join(&mut self, j: &Join) -> R {
        self.ctx = "Join".into();
        if j.global { self.kw("GLOBAL")?; }
        let constraint = match &j.join_operator {
            JoinOperator::Join(c) => {
                if let JoinConstraint::Natural = c { self.kw("NATURAL")?; }
                self.kw("JOIN")?;
                Some(c)
            }
            JoinOperator::Inner(c) => { self.kw("INNER")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::Left(c) => {
                if let JoinConstraint::Natural = c { self.kw("NATURAL")?; }
                self.kw("LEFT")?; self.kw("JOIN")?; Some(c)
            }
            JoinOperator::LeftOuter(c) => { self.kw("LEFT")?; self.opt_kw("OUTER"); self.kw("JOIN")?; Some(c) }
            JoinOperator::Right(c) => {
                if let JoinConstraint::Natural = c { self.kw("NATURAL")?; }
                self.kw("RIGHT")?; self.kw("JOIN")?; Some(c)
            }
            JoinOperator::RightOuter(c) => { self.kw("RIGHT")?; self.opt_kw("OUTER"); self.kw("JOIN")?; Some(c) }
            JoinOperator::FullOuter(c) => { self.kw("FULL")?; self.opt_kw("OUTER"); self.kw("JOIN")?; Some(c) }
            JoinOperator::CrossJoin(c) => { self.kw("CROSS")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::Semi(c) => { self.kw("SEMI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::LeftSemi(c) => { self.kw("LEFT")?; self.kw("SEMI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::RightSemi(c) => { self.kw("RIGHT")?; self.kw("SEMI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::Anti(c) => { self.kw("ANTI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::LeftAnti(c) => { self.kw("LEFT")?; self.kw("ANTI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::RightAnti(c) => { self.kw("RIGHT")?; self.kw("ANTI")?; self.kw("JOIN")?; Some(c) }
            JoinOperator::CrossApply => { self.kw("CROSS")?; self.kw("APPLY")?; None }
            JoinOperator::OuterApply => { self.kw("OUTER")?; self.kw("APPLY")?; None }
            JoinOperator::AsOf { match_condition, constraint } => {
                self.kw("ASOF")?;
                self.kw("JOIN")?;
                self.table_factor(&j.relation)?;
                self.kws("MATCH_CONDITION")?;
                self.punct("(")?;
                self.expr(match_condition)?;
                self.punct(")")?;
                self.join_constraint(constraint)?;
                return Ok(());
            }
            JoinOperator::StraightJoin(c) => { self.kw("STRAIGHT_JOIN")?; Some(c) }
            JoinOperator::ArrayJoin => { self.kw("ARRAY")?; self.kw("JOIN")?; None }
            JoinOperator::LeftArrayJoin => { self.kw("LEFT")?; self.kw("ARRAY")?; self.kw("JOIN")?; None }
            JoinOperator::InnerArrayJoin => { self.kw("INNER")?; self.kw("ARRAY")?; self.kw("JOIN")?; None }
        };
        self.table_factor(&j.relation)?;
        if let Some(c) = constraint {
            self.join_constraint(c)?;
        }
        Ok(())
    }

    fn join_constraint(&mut self, c: &JoinConstraint) -> R {
        match c {
            JoinConstraint::On(e) => { self.kw("ON")?; self.expr(e) }
            JoinConstraint::Using(cols) => {
                self.kw("USING")?;
                self.punct("(")?;
                for (i, col) in cols.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.object_name(col)?;
                }
                self.punct(")")
            }
            JoinConstraint::UsingAlias(cols, alias) => {
                self.kw("USING")?;
                self.punct("(")?;
                for (i, col) in cols.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.object_name(col)?;
                }
                self.punct(")")?;
                self.kw("AS")?;
                self.ident(alias)
            }
            JoinConstraint::Natural | JoinConstraint::None => Ok(()),
        }
    }

    fn table_alias(&mut self, a: &TableAlias) -> R {
        if a.explicit { self.kw("AS")?; }
        self.ident(&a.name)?;
        if !a.columns.is_empty() {
            self.punct("(")?;
            for (i, c) in a.columns.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.ident(&c.name)?;
                if let Some(dt) = &c.data_type { self.data_type(dt)?; }
            }
            self.punct(")")?;
        }
        if let Some(at) = &a.at { self.kw("AT")?; self.ident(at)?; }
        Ok(())
    }

    fn table_factor(&mut self, tf: &TableFactor) -> R {
        self.ctx = format!("TableFactor::{}", cov_name(tf));
        match tf {
            TableFactor::Table { name, alias, args, with_hints, version, partitions, with_ordinality, json_path, sample, index_directives, inheritance } => {
                match inheritance {
                    Some(TableInheritance::Only { parenthesized: true }) => {
                        self.kw("ONLY")?; self.punct("(")?; self.object_name(name)?; self.punct(")")?;
                    }
                    Some(TableInheritance::Only { parenthesized: false }) => {
                        self.kw("ONLY")?; self.object_name(name)?;
                    }
                    Some(TableInheritance::IncludeDescendants) => {
                        self.object_name(name)?; self.punct("*")?;
                    }
                    None => self.object_name(name)?,
                }
                if json_path.is_some() { return Err(Fail::Uncovered("TableFactor::Table::json_path".into())); }
                if !partitions.is_empty() {
                    self.kw("PARTITION")?;
                    self.punct("(")?;
                    for (i, p) in partitions.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.ident(p)?;
                    }
                    self.punct(")")?;
                }
                if let Some(tfargs) = args {
                    self.punct("(")?;
                    for (i, a) in tfargs.args.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.fn_arg(a)?;
                    }
                    if let Some(st) = &tfargs.settings {
                        if !tfargs.args.is_empty() { self.punct(",")?; }
                        self.kw("SETTINGS")?;
                        for (i, s) in st.iter().enumerate() {
                            if i > 0 { self.punct(",")?; }
                            self.ident(&s.key)?;
                            self.punct("=")?;
                            self.expr(&s.value)?;
                        }
                    }
                    self.punct(")")?;
                }
                if *with_ordinality { self.kws("WITH ORDINALITY")?; }
                if matches!(sample, Some(TableSampleKind::BeforeTableAlias(_))) {
                    return Err(Fail::Uncovered("TableFactor::sample(before)".into()));
                }
                if let Some(a) = alias { self.table_alias(a)?; }
                if !index_directives.is_empty() {
                    return Err(Fail::Uncovered("TableFactor::index_directives".into()));
                }
                if !with_hints.is_empty() {
                    self.kw("WITH")?;
                    self.punct("(")?;
                    for (i, h) in with_hints.iter().enumerate() {
                        if i > 0 { self.punct(",")?; }
                        self.expr(h)?;
                    }
                    self.punct(")")?;
                }
                if let Some(v) = version {
                    match v {
                        TableVersion::ForSystemTimeAsOf(e) => {
                            self.kws("FOR SYSTEM_TIME AS OF")?;
                            self.expr(e)?;
                        }
                        other => return Err(Fail::Uncovered(format!("TableVersion::{}", cov_name(&other)))),
                    }
                }
                if matches!(sample, Some(TableSampleKind::AfterTableAlias(_))) {
                    return Err(Fail::Uncovered("TableFactor::sample(after)".into()));
                }
                Ok(())
            }
            TableFactor::Derived { lateral, subquery, alias, sample } => {
                if *lateral { self.kw("LATERAL")?; }
                self.punct("(")?;
                self.query(subquery)?;
                self.punct(")")?;
                if let Some(a) = alias { self.table_alias(a)?; }
                if sample.is_some() { return Err(Fail::Uncovered("TableFactor::Derived::sample".into())); }
                Ok(())
            }
            TableFactor::Function { lateral, name, args, with_ordinality, alias } => {
                if *lateral { self.kw("LATERAL")?; }
                self.object_name(name)?;
                self.punct("(")?;
                self.fn_args(args)?;
                self.punct(")")?;
                if *with_ordinality { self.kws("WITH ORDINALITY")?; }
                if let Some(a) = alias { self.table_alias(a)?; }
                Ok(())
            }
            TableFactor::TableFunction { expr, alias } => {
                self.kw("TABLE")?;
                self.punct("(")?;
                self.expr(expr)?;
                self.punct(")")?;
                if let Some(a) = alias { self.table_alias(a)?; }
                Ok(())
            }
            TableFactor::UNNEST { alias, array_exprs, with_offset, with_offset_alias, with_ordinality } => {
                self.kw("UNNEST")?;
                self.punct("(")?;
                self.exprs(array_exprs)?;
                self.punct(")")?;
                if *with_ordinality { self.kws("WITH ORDINALITY")?; }
                if *with_offset {
                    self.kws("WITH OFFSET")?;
                    if let Some(oa) = with_offset_alias { self.opt_kw("AS"); self.ident(oa)?; }
                }
                if let Some(a) = alias { self.table_alias(a)?; }
                Ok(())
            }
            TableFactor::NestedJoin { table_with_joins, alias } => {
                self.punct("(")?;
                self.table_with_joins(table_with_joins)?;
                self.punct(")")?;
                if let Some(a) = alias { self.table_alias(a)?; }
                Ok(())
            }
            other => Err(Fail::Uncovered(format!("TableFactor::{}", cov_name(other)))),
        }
    }

    fn fn_arg(&mut self, a: &FunctionArg) -> R {
        match a {
            FunctionArg::Unnamed(arg) => self.fn_arg_expr(arg),
            FunctionArg::Named { name, arg, operator } => {
                self.ident(name)?;
                match operator {
                    FunctionArgOperator::Equals => self.punct("=")?,
                    FunctionArgOperator::RightArrow => self.punct("=>")?,
                    FunctionArgOperator::Assignment => self.punct(":=")?,
                    FunctionArgOperator::Colon => self.punct(":")?,
                    FunctionArgOperator::Value => self.kw("VALUE")?,
                    FunctionArgOperator::Space => {}
                }
                self.fn_arg_expr(arg)
            }
            FunctionArg::ExprNamed { name, arg, operator } => {
                self.expr(name)?;
                match operator {
                    FunctionArgOperator::Equals => self.punct("=")?,
                    FunctionArgOperator::RightArrow => self.punct("=>")?,
                    FunctionArgOperator::Assignment => self.punct(":=")?,
                    FunctionArgOperator::Colon => self.punct(":")?,
                    FunctionArgOperator::Value => self.kw("VALUE")?,
                    FunctionArgOperator::Space => {}
                }
                self.fn_arg_expr(arg)
            }
        }
    }

    // ====== 语句 ======
    fn stmt(&mut self, st: &Statement) -> R {
        self.ctx = format!("Statement::{}", cov_name(st));
        match st {
            Statement::Query(q) => self.query(q),
            Statement::Insert(i) => self.insert(i),
            Statement::Update(u) => self.update(u),
            Statement::Delete(d) => self.delete(d),
            Statement::Merge(m) => self.merge(m),
            other => Err(Fail::Uncovered(format!("Statement::{}", cov_name(other)))),
        }
    }

    fn assignments(&mut self, assigns: &[Assignment]) -> R {
        for (i, a) in assigns.iter().enumerate() {
            if i > 0 { self.punct(",")?; }
            match &a.target {
                AssignmentTarget::ColumnName(on) => self.object_name(on)?,
                AssignmentTarget::Tuple(cols) => {
                    self.punct("(")?;
                    for (j, c) in cols.iter().enumerate() {
                        if j > 0 { self.punct(",")?; }
                        self.object_name(c)?;
                    }
                    self.punct(")")?;
                }
            }
            self.punct("=")?;
            self.expr(&a.value)?;
        }
        Ok(())
    }

    fn insert(&mut self, i: &Insert) -> R {
        self.ctx = "Statement::Insert".into();
        if !i.optimizer_hints.is_empty() { return Err(Fail::Uncovered("Insert::hints".into())); }
        if i.multi_table_insert_type.is_some()
            || !i.multi_table_into_clauses.is_empty()
            || !i.multi_table_when_clauses.is_empty()
            || i.multi_table_else_clause.is_some() {
            return Err(Fail::Uncovered("Insert::multi_table".into()));
        }
        if i.output.is_some() { return Err(Fail::Uncovered("Insert::output".into())); }
        if i.format_clause.is_some() { return Err(Fail::Uncovered("Insert::format_clause".into())); }
        if i.settings.is_some() { return Err(Fail::Uncovered("Insert::settings".into())); }
        if let Some(or) = i.or {
            self.kw("INSERT")?;
            self.kw(&format!("{:?}", or).to_uppercase())?;
            self.kw("INTO")?;
        } else {
            if i.replace_into { self.kw("REPLACE")?; } else { self.kw("INSERT")?; }
            if let Some(p) = i.priority {
                match p {
                    MysqlInsertPriority::LowPriority => self.kw("LOW_PRIORITY")?,
                    MysqlInsertPriority::Delayed => self.kw("DELAYED")?,
                    MysqlInsertPriority::HighPriority => self.kw("HIGH_PRIORITY")?,
                }
            }
            if i.ignore { self.kw("IGNORE")?; }
            if i.overwrite { self.kw("OVERWRITE")?; }
            if i.into { self.kw("INTO")?; }
            if i.has_table_keyword { self.kw("TABLE")?; }
        }
        match &i.table {
            TableObject::TableName(on) => self.object_name(on)?,
            other => return Err(Fail::Uncovered(format!("TableObject::{}", cov_name(&other)))),
        }
        if let Some(ta) = &i.table_alias {
            if ta.explicit { self.kw("AS")?; }
            self.ident(&ta.alias)?;
        }
        if !i.columns.is_empty() {
            self.punct("(")?;
            for (j, c) in i.columns.iter().enumerate() {
                if j > 0 { self.punct(",")?; }
                self.object_name(c)?;
            }
            self.punct(")")?;
        }
        if let Some(parts) = &i.partitioned {
            self.kw("PARTITION")?;
            self.punct("(")?;
            self.exprs(parts)?;
            self.punct(")")?;
        }
        if i.by_name { self.kw("BY")?; self.kw("NAME")?; }
        if !i.after_columns.is_empty() {
            self.punct("(")?;
            for (j, c) in i.after_columns.iter().enumerate() {
                if j > 0 { self.punct(",")?; }
                self.ident(c)?;
            }
            self.punct(")")?;
        }
        if let Some(ov) = &i.overriding {
            match ov {
                InsertOverriding::System => self.kws("OVERRIDING SYSTEM VALUE")?,
                InsertOverriding::User => self.kws("OVERRIDING USER VALUE")?,
            }
        }
        if let Some(src) = &i.source {
            self.query(src)?;
        } else if !i.assignments.is_empty() {
            self.kw("SET")?;
            self.assignments(&i.assignments)?;
        } else if i.columns.is_empty() {
            self.kws("DEFAULT VALUES")?;
        }
        if let Some(ia) = &i.insert_alias {
            self.kw("AS")?;
            self.object_name(&ia.row_alias)?;
            if let Some(cols) = &ia.col_aliases {
                if !cols.is_empty() {
                    self.punct("(")?;
                    for (j, c) in cols.iter().enumerate() {
                        if j > 0 { self.punct(",")?; }
                        self.ident(c)?;
                    }
                    self.punct(")")?;
                }
            }
        }
        if let Some(on) = &i.on {
            match on {
                OnInsert::DuplicateKeyUpdate(assigns) => {
                    self.kws("ON DUPLICATE KEY UPDATE")?;
                    self.assignments(assigns)?;
                }
                OnInsert::OnConflict(oc) => {
                    self.kw("ON")?;
                    self.kw("CONFLICT")?;
                    match &oc.conflict_target {
                        Some(ct) => match ct {
                            ConflictTarget::Columns { columns, predicate } => {
                                self.punct("(")?;
                                for (j, c) in columns.iter().enumerate() {
                                    if j > 0 { self.punct(",")?; }
                                    self.ident(c)?;
                                }
                                self.punct(")")?;
                                if let Some(pred) = predicate {
                                    self.kw("WHERE")?;
                                    self.expr(pred)?;
                                }
                            }
                            other => return Err(Fail::Uncovered(format!("ConflictTarget::{}", cov_name(&other)))),
                        },
                        None => {}
                    }
                    self.kw("DO")?;
                    match &oc.action {
                        OnConflictAction::DoNothing => self.kw("NOTHING")?,
                        OnConflictAction::DoUpdate(du) => {
                            self.kw("UPDATE")?;
                            self.kw("SET")?;
                            self.assignments(&du.assignments)?;
                            if du.selection.is_some() { self.kw("WHERE")?; self.expr(du.selection.as_ref().unwrap())?; }
                        }
                        other => return Err(Fail::Uncovered(format!("OnConflictAction::{}", cov_name(&other)))),
                    }
                }
                _ => return Err(Fail::Uncovered("OnInsert::other".into())),
            }
        }
        if let Some(ret) = &i.returning {
            self.kw("RETURNING")?;
            for (j, item) in ret.iter().enumerate() {
                if j > 0 { self.punct(",")?; }
                self.select_item(item)?;
            }
        }
        Ok(())
    }

    fn update(&mut self, u: &Update) -> R {
        self.ctx = "Statement::Update".into();
        if !u.optimizer_hints.is_empty() { return Err(Fail::Uncovered("Update::hints".into())); }
        if u.output.is_some() { return Err(Fail::Uncovered("Update::output".into())); }
        if u.settings.is_some() { return Err(Fail::Uncovered("Update::settings".into())); }
        self.kw("UPDATE")?;
        if let Some(or) = &u.or {
            self.kw(&format!("{:?}", or).to_uppercase())?;
        }
        self.table_with_joins(&u.table)?;
        if let Some(oc) = &u.on_cluster { self.kw("ON")?; self.kw("CLUSTER")?; self.ident(oc)?; }
        if let Some(UpdateTableFromKind::BeforeSet(from)) = &u.from {
            self.kw("FROM")?;
            for (i, twj) in from.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.table_with_joins(twj)?;
            }
        }
        if !u.assignments.is_empty() {
            self.kw("SET")?;
            self.assignments(&u.assignments)?;
        }
        if let Some(UpdateTableFromKind::AfterSet(from)) = &u.from {
            self.kw("FROM")?;
            for (i, twj) in from.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.table_with_joins(twj)?;
            }
        }
        if let Some(sel) = &u.selection {
            self.kw("WHERE")?;
            self.expr(sel)?;
        }
        if let Some(ret) = &u.returning {
            self.kw("RETURNING")?;
            for (j, item) in ret.iter().enumerate() {
                if j > 0 { self.punct(",")?; }
                self.select_item(item)?;
            }
        }
        if !u.order_by.is_empty() {
            self.kws("ORDER BY")?;
            self.order_by_exprs(&u.order_by)?;
        }
        if let Some(l) = &u.limit {
            self.kw("LIMIT")?;
            self.expr(l)?;
        }
        Ok(())
    }

    fn delete(&mut self, d: &Delete) -> R {
        self.ctx = "Statement::Delete".into();
        if !d.optimizer_hints.is_empty() { return Err(Fail::Uncovered("Delete::hints".into())); }
        if d.output.is_some() { return Err(Fail::Uncovered("Delete::output".into())); }
        if d.settings.is_some() { return Err(Fail::Uncovered("Delete::settings".into())); }
        self.kw("DELETE")?;
        if !d.tables.is_empty() {
            for (i, t) in d.tables.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.object_name(t)?;
            }
        }
        match &d.from {
            FromTable::WithFromKeyword(from) => {
                self.kw("FROM")?;
                for (i, twj) in from.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.table_with_joins(twj)?;
                }
            }
            FromTable::WithoutKeyword(from) => {
                for (i, twj) in from.iter().enumerate() {
                    if i > 0 { self.punct(",")?; }
                    self.table_with_joins(twj)?;
                }
            }
        }
        if let Some(oc) = &d.on_cluster { self.kw("ON")?; self.kw("CLUSTER")?; self.ident(oc)?; }
        if let Some(us) = &d.using {
            self.kw("USING")?;
            for (i, twj) in us.iter().enumerate() {
                if i > 0 { self.punct(",")?; }
                self.table_with_joins(twj)?;
            }
        }
        if let Some(sel) = &d.selection {
            self.kw("WHERE")?;
            self.expr(sel)?;
        }
        if let Some(ret) = &d.returning {
            self.kw("RETURNING")?;
            for (j, item) in ret.iter().enumerate() {
                if j > 0 { self.punct(",")?; }
                self.select_item(item)?;
            }
        }
        if !d.order_by.is_empty() {
            self.kws("ORDER BY")?;
            self.order_by_exprs(&d.order_by)?;
        }
        if let Some(l) = &d.limit {
            self.kw("LIMIT")?;
            self.expr(l)?;
        }
        Ok(())
    }

    fn merge(&mut self, m: &Merge) -> R {
        self.ctx = "Statement::Merge".into();
        if !m.optimizer_hints.is_empty() { return Err(Fail::Uncovered("Merge::hints".into())); }
        if m.output.is_some() { return Err(Fail::Uncovered("Merge::output".into())); }
        self.kw("MERGE")?;
        if m.into { self.kw("INTO")?; }
        self.table_factor(&m.table)?;
        self.kw("USING")?;
        self.table_factor(&m.source)?;
        self.kw("ON")?;
        self.expr(&m.on)?;
        for c in &m.clauses {
            self.kw("WHEN")?;
            match &c.clause_kind {
                MergeClauseKind::Matched => self.kw("MATCHED")?,
                MergeClauseKind::NotMatched => { self.kw("NOT")?; self.kw("MATCHED")?; }
                MergeClauseKind::NotMatchedByTarget => { self.kw("NOT")?; self.kw("MATCHED")?; self.kw("BY")?; self.kw("TARGET")?; }
                MergeClauseKind::NotMatchedBySource => { self.kw("NOT")?; self.kw("MATCHED")?; self.kw("BY")?; self.kw("SOURCE")?; }
            }
            if let Some(p) = &c.predicate { self.kw("AND")?; self.expr(p)?; }
            self.kw("THEN")?;
            match &c.action {
                MergeAction::Delete { .. } => self.kw("DELETE")?,
                MergeAction::DoNothing { .. } => { self.kw("DO")?; self.kw("NOTHING")?; }
                MergeAction::Update(upd) => {
                    self.kw("UPDATE")?;
                    match &upd.kind {
                        MergeUpdateKind::Set(assigns) => {
                            self.kw("SET")?;
                            self.assignments(assigns)?;
                        }
                        MergeUpdateKind::Wildcard => { self.kw("SET")?; self.punct("*")?; }
                    }
                    if let Some(p) = &upd.update_predicate { self.kw("WHERE")?; self.expr(p)?; }
                    if let Some(p) = &upd.delete_predicate {
                        self.kw("DELETE")?;
                        self.kw("WHERE")?;
                        self.expr(p)?;
                    }
                }
                MergeAction::Insert(ins) => {
                    self.kw("INSERT")?;
                    if !ins.columns.is_empty() {
                        self.punct("(")?;
                        for (j, c) in ins.columns.iter().enumerate() {
                            if j > 0 { self.punct(",")?; }
                            self.object_name(c)?;
                        }
                        self.punct(")")?;
                    }
                    match &ins.kind {
                        MergeInsertKind::Values(v) => {
                            self.kw("VALUES")?;
                            self.values(v)?;
                        }
                        MergeInsertKind::Row => { self.kw("ROW")?; }
                        MergeInsertKind::Wildcard => { self.punct("*")?; }
                    }
                }
            }
        }
        Ok(())
    }
}

fn dialect_of(name: &str) -> Option<&'static dyn sqlparser::dialect::Dialect> {
    Some(match name {
        "postgres" => &PostgreSqlDialect {},
        "mysql" => &MySqlDialect {},
        "oracle" => &OracleDialect {},
        "mssql" => &MsSqlDialect {},
        "sqlite" => &SQLiteDialect {},
        "duckdb" => &DuckDbDialect {},
        "clickhouse" => &ClickHouseDialect {},
        "snowflake" => &SnowflakeDialect {},
        "bigquery" => &BigQueryDialect {},
        "redshift" => &RedshiftSqlDialect {},
        "hive" => &HiveDialect {},
        "spark" => &SparkSqlDialect {},
        "databricks" => &DatabricksDialect {},
        "teradata" => &TeradataDialect {},
        _ => return None,
    })
}

fn main() {
    // 三个路径都可以用命令行参数覆盖；默认值按本原型的位置推算（proto/ 的上一级就是证据目录）
    const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let args: Vec<String> = env::args().collect();
    let probes_path = args.get(1).cloned().unwrap_or_else(|| format!("{BASE}/probes.json"));
    let out_path = args.get(2).cloned().unwrap_or_else(|| format!("{BASE}/results.jsonl"));
    let kw_path = args.get(3).cloned().unwrap_or_else(|| format!("{BASE}/keyword_values.jsonl"));

    let text = fs::read_to_string(&probes_path).expect("read probes");
    let probes = parse_probes(&text);
    eprintln!("probes: {}", probes.len());

    // 关键字集合（大小写不敏感比较）
    let kwset: std::collections::HashSet<String> =
        ALL_KEYWORDS.iter().map(|k| k.to_ascii_uppercase()).collect();

    let mut out = String::new();
    let mut kw_out = String::new();
    let mut counts: std::collections::BTreeMap<String, [usize; 4]> = Default::default();

    for (dialect, sql, _tag) in &probes {
        let d = dialect_of(dialect).unwrap_or_else(|| panic!("unknown dialect {}", dialect));
        let mut status = String::new();
        let mut node = String::new();
        let mut expected = String::new();
        let mut found = String::new();
        let mut consumed = 0usize;
        let mut total = 0usize;

        // 可执行注释：原型对含 /*! 的语句不做对齐，单独记一类。0.64.0 的词法器会展开这类注释的内容
        // （见 ../NOTES.md 第七节的更正），产品里要决定的是保留原注释文本、不按展开后的内容排版
        let is_exec_comment = dialect == "mysql" && sql.contains("/*!");

        let toks_result = Tokenizer::new(d, sql).tokenize();
        match toks_result {
            Err(e) => {
                status = "uncovered".into();
                node = "ParseError".into();
                expected = format!("tokenizer ok");
                found = e.to_string();
            }
            Ok(all_toks) => {
                let sig: Vec<Token> = all_toks.into_iter().filter(significant).collect();
                total = sig.len();
                let parse_result = sqlparser::parser::Parser::parse_sql(d, sql);
                match parse_result {
                    Err(e) => {
                        status = "uncovered".into();
                        node = "ParseError".into();
                        expected = "parse ok".into();
                        found = e.to_string();
                    }
                    Ok(stmts) => {
                        let mut w = W::new(&sig);
                        let mut result: Result<(), Fail> = Ok(());
                        for (i, st) in stmts.iter().enumerate() {
                            if i > 0 {
                                if let Err(e) = w.punct(";") { result = Err(e); break; }
                            }
                            if let Err(e) = w.stmt(st) { result = Err(e); break; }
                        }
                        if result.is_ok() {
                            // 末尾分号安静吃掉
                            if matches!(w.cur(), Some(Token::SemiColon)) { w.take(); }
                        }
                        consumed = w.pos;
                        match (is_exec_comment, result) {
                            (true, Ok(())) => {
                                status = "exec_comment".into();
                                node = "aligned-underneath".into();
                            }
                            (true, Err(Fail::Mismatch { node: n, expected: e2, found: f })) => {
                                status = "exec_comment".into();
                                node = n; expected = e2; found = f;
                            }
                            (true, Err(Fail::Uncovered(n))) => {
                                status = "exec_comment".into();
                                node = format!("uncovered:{}", n);
                            }
                            (false, Ok(())) => {
                                if consumed == total {
                                    status = "aligned".into();
                                } else {
                                    status = "mismatch".into();
                                    node = "incomplete".into();
                                    expected = "<EOF>".into();
                                    found = tok_text(&sig[consumed.min(total.saturating_sub(1))]);
                                }
                            }
                            (false, Err(Fail::Mismatch { node: n, expected: e2, found: f })) => {
                                status = "mismatch".into();
                                node = n; expected = e2; found = f;
                            }
                            (false, Err(Fail::Uncovered(n))) => {
                                status = "uncovered".into();
                                node = n;
                            }
                        }
                        // 第 4 项检查：值位置上拼写像关键字的词
                        let mut kw_words: Vec<String> = Vec::new();
                        for (text, role) in &w.log {
                            if *role == "value" && kwset.contains(&text.to_ascii_uppercase()) {
                                kw_words.push(text.clone());
                            }
                        }
                        if !kw_words.is_empty() {
                            kw_out.push_str(&format!(
                                "{{\"dialect\":\"{}\",\"sql\":\"{}\",\"words\":[{}]}}\n",
                                json_escape(dialect),
                                json_escape(sql),
                                kw_words.iter().map(|x| format!("\"{}\"", json_escape(x))).collect::<Vec<_>>().join(",")
                            ));
                        }
                    }
                }
            }
        }

        let idx = match status.as_str() {
            "aligned" => 0,
            "mismatch" => 1,
            "uncovered" => 2,
            _ => 3,
        };
        counts.entry(dialect.clone()).or_default()[idx] += 1;

        out.push_str(&format!(
            "{{\"dialect\":\"{}\",\"sql\":\"{}\",\"status\":\"{}\",\"node\":\"{}\",\"expected\":\"{}\",\"found\":\"{}\",\"tokens_total\":{},\"tokens_consumed\":{}}}\n",
            json_escape(dialect), json_escape(sql), json_escape(&status),
            json_escape(&node), json_escape(&expected), json_escape(&found),
            total, consumed
        ));
    }

    if let Some(dir) = std::path::Path::new(&out_path).parent() {
        fs::create_dir_all(dir).ok();
    }
    if let Some(dir) = std::path::Path::new(&kw_path).parent() {
        fs::create_dir_all(dir).ok();
    }
    fs::write(&out_path, &out).expect("write jsonl");
    fs::write(&kw_path, &kw_out).expect("write keyword jsonl");

    for (d, c) in &counts {
        eprintln!("{:12} aligned={} mismatch={} uncovered={} exec={}", d, c[0], c[1], c[2], c[3]);
    }
    eprintln!("done -> {}", out_path);
}
