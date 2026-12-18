//! 修法草稿扫描（021 autofix）：token 级定位 STY.013 与 SEM.005 的修法区间。
//! 本版 sqlparser 的 tokenizer span 是行列（1 起、按字符计，坑册 #27）；
//! 字节化由 engine 的字符表完成。扫描是纯增益步骤：任何拿不准的形态一律
//! 不给修法（fail-closed），字符串/注释里的内容不是 token，天然排除。

use crate::advisory::{DraftSpan, FixCategory, FixDraft};
use crate::model::StatementModel;
use crate::report::Params;
use sqlparser::tokenizer::{Token, TokenWithSpan};

/// 全量扫描：STY.013 词法模式 + SEM.005 草稿配对。输出按语句序号稳定。
pub(crate) fn scan(tokens: &[TokenWithSpan], models: &[&StatementModel]) -> Vec<FixDraft> {
    let mut out = Vec::new();
    let slices = statement_slices(tokens);
    scan_sty013(tokens, &slices, &mut out);
    scan_sem005(tokens, &slices, models, &mut out);
    out
}

/// 语句 token 切片：[start, end) 半开区间；顶层分号分段（与解析器的常见
/// 切分一致；存储过程体内的分号在括号深度内不受影响），末段到 EOF。
fn statement_slices(tokens: &[TokenWithSpan]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut depth: i64 = 0;
    for (i, t) in tokens.iter().enumerate() {
        match &t.token {
            Token::LParen => depth += 1,
            Token::RParen => depth -= 1,
            Token::SemiColon if depth <= 0 => {
                out.push((start, i));
                start = i + 1;
                depth = 0;
            }
            _ => {}
        }
    }
    if start < tokens.len() {
        out.push((start, tokens.len()));
    }
    out
}

/// 未加引号的单词匹配（大小写不敏感）。
fn word_is(t: &TokenWithSpan, name: &str) -> bool {
    matches!(&t.token, Token::Word(w)
        if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(name))
}

/// 自 from 起第一个非空白 token（空白含注释——注释不是修法编辑对象）。
fn next_significant(tokens: &[TokenWithSpan], from: usize) -> Option<(usize, &TokenWithSpan)> {
    tokens[from..]
        .iter()
        .enumerate()
        .map(|(k, t)| (from + k, t))
        .find(|(_, t)| !matches!(&t.token, Token::Whitespace(_)))
}

/// STY.013：`COUNT ( 1 )` 的字面量参数 token（只认未加引号的 count 与整数 1）。
fn scan_sty013(tokens: &[TokenWithSpan], slices: &[(usize, usize)], out: &mut Vec<FixDraft>) {
    for (i, t) in tokens.iter().enumerate() {
        if !word_is(t, "count") {
            continue;
        }
        let Some((lparen_idx, t)) = next_significant(tokens, i + 1) else {
            continue;
        };
        if !matches!(t.token, Token::LParen) {
            continue;
        }
        // 字面量从括号之后起搜（起点写死 i+2 会在「COUNT (1)」的空白形态上
        // 落回括号自身——评审回归用例 count_fix_survives_space_between_function_and_paren）。
        let Some((lit_idx, lit)) =
            next_significant(tokens, lparen_idx + 1).filter(|(_, t)| is_literal_one(&t.token))
        else {
            continue;
        };
        let Some((_, t)) = next_significant(tokens, lit_idx + 1) else {
            continue;
        };
        if !matches!(t.token, Token::RParen) {
            continue;
        }
        let Some(statement) = slices.iter().position(|(s, e)| i >= *s && i < *e) else {
            continue;
        };
        let (l1, c1) = (lit.span.start.line, lit.span.start.column);
        let (l2, c2) = (lit.span.end.line, lit.span.end.column);
        if l1 == 0 || l2 == 0 {
            continue;
        }
        let mut params = Params::new();
        params.insert("function".to_string(), "count".into());
        out.push(FixDraft {
            rule: "STY.013",
            statement,
            message: "COUNT(1) can be written as COUNT(*).".to_string(),
            params,
            suggestion: Some(
                "Replace the literal 1 with * so all rows are counted; the result is identical."
                    .to_string(),
            ),
            fix: Some(DraftSpan {
                start: (l1, c1),
                end: (l2, c2),
                replacement: "*".to_string(),
                safety: FixCategory::Safe,
            }),
        });
    }
}

fn is_literal_one(tok: &Token) -> bool {
    match tok {
        Token::Number(n, _) => n == "1",
        Token::Word(w) => w.quote_style.is_none() && w.value == "1",
        _ => false,
    }
}

/// SEM.005：根层 ORDER BY 子句整段丢弃。前提条件由 adapt 的 AST 检查给出
/// （StatementModel.sem005_drop_order），这里只负责把第 N 个语句模型的条件
/// 配对到第 N 个语句切片里的根层 ORDER BY（子查询内的 ORDER BY 在括号深度
/// 内，不会被选中）。
fn scan_sem005(
    tokens: &[TokenWithSpan],
    slices: &[(usize, usize)],
    models: &[&StatementModel],
    out: &mut Vec<FixDraft>,
) {
    for (statement, model) in models.iter().enumerate() {
        if !model.sem005_drop_order {
            continue;
        }
        let Some((start, end)) = slices.get(statement).copied() else {
            continue;
        };
        // 根层 ORDER BY：切片内深度 0 的 ORDER（后随 BY）。
        let mut slice_depth: i64 = 0;
        let mut order_idx: Option<usize> = None;
        for k in start..end {
            match &tokens[k].token {
                Token::LParen => slice_depth += 1,
                Token::RParen => slice_depth -= 1,
                Token::Word(w)
                    if w.quote_style.is_none()
                        && w.value.eq_ignore_ascii_case("order")
                        && slice_depth == 0 =>
                {
                    if let Some((_, t2)) = next_significant(tokens, k + 1) {
                        if matches!(&t2.token, Token::Word(w2)
                            if w2.quote_style.is_none() && w2.value.eq_ignore_ascii_case("by"))
                        {
                            order_idx = Some(k);
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        let Some(order_idx) = order_idx else {
            continue;
        };
        // 丢弃区间：起点回吃到前一个非空白 token 的末尾（不吞注释），终点为
        // 语句最后一个非空白 token 的末尾；注释留在原地。
        let Some(prev_idx) = (start..order_idx)
            .rev()
            .find(|&k| !matches!(&tokens[k].token, Token::Whitespace(_)))
        else {
            continue;
        };
        let Some(last_idx) = (order_idx..end)
            .rev()
            .find(|&k| !matches!(&tokens[k].token, Token::Whitespace(_)))
        else {
            continue;
        };
        if last_idx <= order_idx {
            continue;
        }
        let (l1, c1) = (
            tokens[prev_idx].span.end.line,
            tokens[prev_idx].span.end.column,
        );
        let (l2, c2) = (
            tokens[last_idx].span.end.line,
            tokens[last_idx].span.end.column,
        );
        if l1 == 0 || l2 == 0 {
            continue;
        }
        out.push(FixDraft {
            rule: "SEM.005",
            statement,
            message: "ORDER BY items are not in the DISTINCT select list.".to_string(),
            params: Params::new(),
            suggestion: Some(
                "Drop the ORDER BY items that are not in the select list; ordering semantics \
                 change (requires --unsafe)."
                    .to_string(),
            ),
            fix: Some(DraftSpan {
                start: (l1, c1),
                end: (l2, c2),
                replacement: String::new(),
                safety: FixCategory::Unsafe,
            }),
        });
    }
}
