//! 骨架生成：把语句内容树物化成「每字符携带来源」的骨架，再压缩成片表。
//!
//! 规则（design D5，全部对应 MyBatis 运行时行为的静态保守近似）：
//! - `<if>` 内容恒纳入（不判 OGNL）；`<bind>` 不产出 SQL，name 记入绑定域；
//! - `<where>/<set>/<trim>` 精确模拟：内容 trim 后剥**首个**命中 override
//!   （大小写不敏感、空白敏感），内容为空连关键字都不输出；
//! - `<foreach>` 按 open/separator/close 属性形状展开两轮（separator 属性文本
//!   进骨架被内核分析；重复 finding 由上层按 (code, 文件, 字节段) 去重）；
//! - `<choose>` 互斥：主骨架取每个 choose 的首个分支，其余分支产有界变体；
//! - `#{}` → 合成 `?`（锚 = 原 `#{}` 字节段）；`${}` 原样保留并按
//!   text/bind/wrapper/path 四类出注入点 finding；
//! - 未知元素报 finding 并跳过内容（MyBatis 装载期拒绝）。

use std::collections::{BTreeMap, BTreeSet, HashMap};

use liannu::mapper_report::MapperCode;
use liannu::{ParamValue, Params};

use crate::expand::param1;
use crate::position::LineIndex;
use crate::tokens;
use crate::xml::{Elem, MNode, TextBuf};

/// 每个骨架字符的来源。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SrcChar {
    /// 原文页字节。
    File { file: u32, offset: u32 },
    /// 合成文本（关键字、`?`）→ 锚元素/原 token 的字节段。
    Synth { file: u32, anchor: (u32, u32) },
}

/// 压缩后的片表：骨架字节区间 → 来源。LSP/报告的全部位置换算经此完成。
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub sk_start: u32,
    pub sk_end: u32,
    pub src: SrcChar,
}

/// 一条骨架：文本 + 片表。
#[derive(Debug, Clone, PartialEq)]
pub struct Skeleton {
    pub text: String,
    pub pieces: Vec<Piece>,
}

/// 物化期间产出的 finding（位置还是原始字节，行索引换算在上层做）。
#[derive(Debug, Clone, PartialEq)]
pub struct RawFinding {
    pub code: MapperCode,
    pub file: u32,
    /// 元素/token 的原始字节段。
    pub range: (u32, u32),
    pub params: Params,
}

/// materialize 的结果：骨架与物化期 finding。
pub struct Materialized {
    pub skeleton: Skeleton,
    pub findings: Vec<RawFinding>,
}

/// choose 分支选择的键 = (file, 元素起始字节)。
pub type Selection = HashMap<(u32, u32), usize>;

/// 收集 choose 分支数（决定变体总数）：`1 + Σ(分支数 − 1)`。
pub fn choose_branches(children: &[MNode], out: &mut Vec<((u32, u32), usize)>) {
    for node in children {
        let MNode::Elem(e) = node else { continue };
        if e.name == "choose" {
            let count = e
                .children
                .iter()
                .filter(
                    |c| matches!(c, MNode::Elem(x) if x.name == "when" || x.name == "otherwise"),
                )
                .count()
                .max(1);
            out.push(((e.file, e.range.0), count));
        }
        if let MNode::Elem(x) = node {
            choose_branches(&x.children, out);
        }
    }
}

/// 变体 v 的选择表：v=0 全主分支；v=k>0 → 第 k 个 (choose, 分支>0) 换枝，其余主分支。
pub fn selection_for(branches: &[((u32, u32), usize)], variant: usize) -> Selection {
    let mut sel = Selection::new();
    if variant == 0 {
        return sel;
    }
    let mut k = variant;
    for (key, count) in branches {
        if k == 0 {
            break;
        }
        if *count > 1 {
            let take = k.min(count - 1);
            if take > 0 {
                sel.insert(*key, take);
                k -= take;
            }
        }
    }
    sel
}

/// 物化一条骨架。
pub fn materialize(children: &[MNode], selection: &Selection, lines: &[LineIndex]) -> Materialized {
    let mut out: Vec<(char, SrcChar)> = Vec::new();
    let mut findings: Vec<RawFinding> = Vec::new();
    let mut binds: BTreeSet<String> = BTreeSet::new();
    emit_children(
        children,
        selection,
        &mut binds,
        &mut out,
        &mut findings,
        lines,
    );
    // 合成 `?` 统一编号为 `$N`（探针实测：`?` 在 postgres/redshift 不解析，
    // `$N` 全 14 方言可解析；编号让每个占位符有独立身份）。
    let mut numbered: Vec<(char, SrcChar)> = Vec::with_capacity(out.len());
    let mut counter = 0usize;
    for (c, src) in out {
        if c == '?' && matches!(src, SrcChar::Synth { .. }) {
            counter += 1;
            for ch in format!("${counter}").chars() {
                numbered.push((ch, src));
            }
        } else {
            numbered.push((c, src));
        }
    }
    let skeleton = compress(numbered);
    Materialized { skeleton, findings }
}

fn emit_children(
    children: &[MNode],
    sel: &Selection,
    binds: &mut BTreeSet<String>,
    out: &mut Vec<(char, SrcChar)>,
    events: &mut Vec<RawFinding>,
    lines: &[LineIndex],
) {
    for node in children {
        match node {
            MNode::Text(buf) => emit_text(buf, binds, out, events),
            MNode::Elem(e) => emit_elem(e, sel, binds, out, events, lines),
        }
    }
}

fn emit_elem(
    e: &Elem,
    sel: &Selection,
    binds: &mut BTreeSet<String>,
    out: &mut Vec<(char, SrcChar)>,
    events: &mut Vec<RawFinding>,
    lines: &[LineIndex],
) {
    match e.name.as_str() {
        "where" | "set" | "trim" => {
            let (prefix, po, so): (Option<String>, Vec<String>, Vec<String>) = match e.name.as_str()
            {
                "where" => (
                    Some("WHERE".to_string()),
                    vec![
                        "AND ", "OR ", "AND\n", "OR\n", "AND\r", "OR\r", "AND\t", "OR\t",
                    ]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                    vec![],
                ),
                "set" => (Some("SET".to_string()), vec![], vec![",".to_string()]),
                _ => (
                    attr_text(e, "prefix"),
                    attr_text(e, "prefixOverrides")
                        .map(|s| split_overrides(&s))
                        .unwrap_or_default(),
                    attr_text(e, "suffixOverrides")
                        .map(|s| split_overrides(&s))
                        .unwrap_or_default(),
                ),
            };
            let inner = materialize_inner(e, sel, binds, events, lines);
            let m = trim_chars(inner);
            let m = strip_first(&m, &po, /*at_end*/ false);
            let m = strip_first(&m, &so, /*at_end*/ true);
            if !m.is_empty() {
                let anchor = (e.range.0, e.range.1);
                if let Some(p) = &prefix {
                    push_synth(p, e.file, anchor, out);
                    push_synth(" ", e.file, anchor, out);
                }
                out.extend(m);
                if let Some(sfx) = attr_text(e, "suffix") {
                    if !sfx.is_empty() {
                        push_synth(" ", e.file, anchor, out);
                        push_synth(&sfx, e.file, anchor, out);
                    }
                }
            }
        }
        "foreach" => {
            let open = attr_buf(e, "open");
            let sep = attr_buf(e, "separator");
            let close = attr_buf(e, "close");
            // 两轮：open + body + separator + body + close——separator 属性文本
            // 进骨架；重复的 body finding 由上层按 (code, file, 字节段) 去重。
            emit_buf(&open, out);
            emit_children(&e.children, sel, binds, out, events, lines);
            emit_buf(&sep, out);
            emit_children(&e.children, sel, binds, out, events, lines);
            emit_buf(&close, out);
        }
        "if" => {
            emit_children(&e.children, sel, binds, out, events, lines);
        }
        "choose" => {
            let key = (e.file, e.range.0);
            let branches: Vec<&Elem> = e
                .children
                .iter()
                .filter_map(|c| match c {
                    MNode::Elem(x) if x.name == "when" || x.name == "otherwise" => Some(x),
                    _ => None,
                })
                .collect();
            let otherwise_count = branches.iter().filter(|b| b.name == "otherwise").count();
            if otherwise_count > 1 {
                events.push(RawFinding {
                    code: MapperCode::OtherwiseDuplicate,
                    file: e.file,
                    range: e.range,
                    params: Params::default(),
                });
            }
            let idx = sel.get(&key).copied().unwrap_or(0);
            if let Some(branch) = branches.get(idx) {
                emit_children(&branch.children, sel, binds, out, events, lines);
            }
        }
        "bind" => {
            if let Some(name) = e.attr("name") {
                binds.insert(name.text());
            }
        }
        "include" | "selectKey" => {
            // include 已在展开期消解（未解析的也已被上层跳过）；selectKey 由
            // 语句层单独抽取，不出现在语句内容里。防御性跳过。
        }
        _ => {
            events.push(RawFinding {
                code: MapperCode::UnknownElement,
                file: e.file,
                range: e.range,
                params: param1("element", e.name.clone()),
            });
        }
    }
}

fn materialize_inner(
    e: &Elem,
    sel: &Selection,
    binds: &mut BTreeSet<String>,
    events: &mut Vec<RawFinding>,
    lines: &[LineIndex],
) -> Vec<(char, SrcChar)> {
    let mut inner = Vec::new();
    emit_children(&e.children, sel, binds, &mut inner, events, lines);
    inner
}

/// 属性字面输出（open/separator/close 等）：不扫 token——属性值不做运行时
/// `${}` 求值也不做注入点扫描（规格口径），字符带属性值字节段的来源。
fn emit_buf(buf: &TextBuf, out: &mut Vec<(char, SrcChar)>) {
    for (c, o) in &buf.chars {
        out.push((
            *c,
            SrcChar::File {
                file: buf.file,
                offset: *o,
            },
        ));
    }
}

/// 文本 → token 扫描 → 骨架字符与注入点 finding。
/// 单遍按 buf 逻辑顺序输出（替换后的文本字节偏移不单调，禁止按偏移重排）：
/// token 起点替换为合成 `?`（锚 = 原 token 字节段），其余字符带原文偏移。
fn emit_text(
    buf: &TextBuf,
    binds: &BTreeSet<String>,
    out: &mut Vec<(char, SrcChar)>,
    events: &mut Vec<RawFinding>,
) {
    let sc = tokens::scan(buf);
    // 先按当前 bind 状态分类出全部注入点与参数形态事件（文档序）。
    for d in &sc.dollars {
        let context = if d.nested {
            "path"
        } else if d.content == "ew.customSqlSegment" || d.content == "ew.sqlSegment" {
            "wrapper"
        } else if binds.contains(&d.content) {
            "bind"
        } else {
            "text"
        };
        let mut token_param = String::from("${");
        token_param.push_str(&d.content);
        token_param.push('}');
        let mut params = param1("token", token_param);
        params.insert("context".to_string(), ParamValue::Str(context.to_string()));
        events.push(RawFinding {
            code: MapperCode::Dollar,
            file: buf.file,
            range: (d.start, d.end),
            params,
        });
    }
    for h in &sc.hashes {
        if h.content.trim_start().starts_with('(') {
            let mut t = String::from("#{");
            t.push_str(&h.content);
            t.push('}');
            events.push(RawFinding {
                code: MapperCode::ParamExprInvalid,
                file: buf.file,
                range: (h.start, h.end),
                params: param1("token", t),
            });
        }
    }
    // 单遍输出：顶层 token（hash 与未嵌套 dollar）→ 合成 `?`；其余字符原样。
    // 跳读必须用 token 自带的字符索引段（end_idx 含闭 `}`，下一位置 = end_idx + 1），
    // 不得按字节偏移反查索引：include 展开后片段里的字符偏移来自 property 所在
    // 文件（tokens.rs 的 file 注记），数值可能与片段内其他字符的偏移相同，反查会
    // 落在 token 真实终点之前使 i 回退、emit 循环永不终止（对抗语料 include-offset）。
    let mut by_start: BTreeMap<usize, (u32, u32, usize)> = BTreeMap::new();
    for h in &sc.hashes {
        by_start.insert(h.start_idx, (h.start, h.end, h.end_idx + 1));
    }
    for d in &sc.dollars {
        if !d.nested {
            by_start.insert(d.start_idx, (d.start, d.end, d.end_idx + 1));
        }
    }
    let mut i = 0usize;
    while i < buf.chars.len() {
        if let Some((anchor_start, anchor_end, next_idx)) = by_start.get(&i) {
            out.push((
                '?',
                SrcChar::Synth {
                    file: buf.file,
                    anchor: (*anchor_start, *anchor_end),
                },
            ));
            // 跳过 token 的其余字符（嵌套 `${}` 的字符在外壳内，一并跳过）。
            i = *next_idx;
        } else {
            let (c, o) = buf.chars[i];
            out.push((
                c,
                SrcChar::File {
                    file: buf.file,
                    offset: o,
                },
            ));
            i += 1;
        }
    }
}

fn attr_text(e: &Elem, name: &str) -> Option<String> {
    e.attr(name).map(|b| b.text())
}

fn attr_buf(e: &Elem, name: &str) -> TextBuf {
    e.attr(name).cloned().unwrap_or(TextBuf {
        file: e.file,
        chars: Vec::new(),
    })
}

fn split_overrides(s: &str) -> Vec<String> {
    s.split('|').map(|p| p.to_string()).collect()
}

fn trim_chars(m: Vec<(char, SrcChar)>) -> Vec<(char, SrcChar)> {
    let mut m = m;
    while m.first().is_some_and(|(c, _)| c.is_whitespace()) {
        m.remove(0);
    }
    while m.last().is_some_and(|(c, _)| c.is_whitespace()) {
        m.pop();
    }
    m
}

/// 剥**首个**命中的 override（MyBatis TrimSqlNode 语义：列表序、大小写不敏感、
/// 空白敏感——pattern 按原样参与匹配）。
fn strip_first(m: &[(char, SrcChar)], patterns: &[String], at_end: bool) -> Vec<(char, SrcChar)> {
    for pat in patterns {
        let p: Vec<char> = pat.chars().collect();
        if p.is_empty() || p.len() > m.len() {
            continue;
        }
        let hit = if at_end {
            m[m.len() - p.len()..]
                .iter()
                .zip(&p)
                .all(|((c, _), pc)| c.to_lowercase().eq(pc.to_lowercase()))
        } else {
            m[..p.len()]
                .iter()
                .zip(&p)
                .all(|((c, _), pc)| c.to_lowercase().eq(pc.to_lowercase()))
        };
        if hit {
            return if at_end {
                m[..m.len() - p.len()].to_vec()
            } else {
                m[p.len()..].to_vec()
            };
        }
    }
    m.to_vec()
}

fn push_synth(s: &str, file: u32, anchor: (u32, u32), out: &mut Vec<(char, SrcChar)>) {
    for c in s.chars() {
        out.push((c, SrcChar::Synth { file, anchor }));
    }
}

/// 字符流 → 文本 + 片表（同源连续字符合并成一片）。
fn compress(chars: Vec<(char, SrcChar)>) -> Skeleton {
    let mut text = String::with_capacity(chars.len());
    let mut pieces: Vec<Piece> = Vec::new();
    let mut sk = 0u32;
    // 压缩键：同 SrcChar 视为可合并（File 还要求字节连续）。
    let mut cur_start: u32 = 0;
    let mut cur: Option<SrcChar> = None;
    for (c, src) in &chars {
        let mergeable = match (cur.as_ref(), src) {
            (
                Some(SrcChar::File {
                    file: f1,
                    offset: o1,
                }),
                SrcChar::File {
                    file: f2,
                    offset: o2,
                },
            ) => f1 == f2 && (*o1 as u64 + c.len_utf8() as u64) == *o2 as u64,
            (
                Some(SrcChar::Synth {
                    file: f1,
                    anchor: a1,
                }),
                SrcChar::Synth {
                    file: f2,
                    anchor: a2,
                },
            ) => f1 == f2 && a1 == a2,
            _ => false,
        };
        if !mergeable {
            if let Some(prev) = cur {
                pieces.push(Piece {
                    sk_start: cur_start,
                    sk_end: sk,
                    src: prev,
                });
                cur_start = sk;
            }
            cur = Some(*src);
        }
        text.push(*c);
        sk += c.len_utf8() as u32;
    }
    if let Some(prev) = cur {
        pieces.push(Piece {
            sk_start: cur_start,
            sk_end: sk,
            src: prev,
        });
    }
    Skeleton { text, pieces }
}
