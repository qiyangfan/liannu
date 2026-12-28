//! include 展开与 include 期属性替换。
//!
//! MyBatis 语义（`XMLIncludeTransformer`，已按源码核实）：
//! 1. refid 先经 include 自身的 property 上下文做 `${}` 替换；含 `.` 即全限定
//!    （跨 namespace），否则拼当前 namespace 前缀。
//! 2. 被引用片段**深拷贝**后，其文本节点、CDATA 与**元素属性值**都过属性替换；
//!    命中的 `${}` 被 property 值消费，未命中的原样保留（运行时再求值）。
//! 3. 嵌套 include 递归展开，内层 property 在继承上下文上合并（同名内层胜）；
//!    同一 include 内同名 property 声明两次是装载期错误。
//! 4. MyBatis 对展开环**无保护**（运行时栈溢出）——这里自建环检测，报 finding。
//!
//! `#{}` 不是属性替换的关注点（PropertyParser 只处理 `${}`），原样保留。

use std::collections::BTreeMap;

use liannu::mapper_report::MapperCode;
use liannu::mapper_report::MapperFinding;
use liannu::{ParamValue, Params};

use crate::position::LineIndex;
use crate::tokens;
use crate::xml::{Elem, MNode, TextBuf};

/// 片段注册表：`(namespace, id)` → 同 id 的 databaseId 变体。
/// 解析规则与语句同构：同 databaseId 优先，无 databaseId 兜底。
/// `(namespace, id)` → 同 id 的 databaseId 变体列表。
type FragmentVariants = Vec<(Option<String>, Elem)>;

/// 重复变体清单条目（018）：`(ns, id, databaseId)` → 该组合下的全部出现（按登记序）。
type DuplicateVariants<'a> = Vec<((String, String, Option<String>), Vec<&'a Elem>)>;

#[derive(Default)]
pub struct Fragments {
    map: BTreeMap<(String, String), FragmentVariants>,
}

impl Fragments {
    pub fn add(&mut self, ns: &str, id: &str, database_id: Option<String>, elem: Elem) {
        self.map
            .entry((ns.to_string(), id.to_string()))
            .or_default()
            .push((database_id, elem));
    }

    /// 合并另一张注册表（全部文件的片段收集完成后统一持有）。
    pub fn extend(&mut self, other: &Fragments) {
        for ((ns, id), variants) in &other.map {
            for (dbid, elem) in variants {
                self.add(ns, id, dbid.clone(), elem.clone());
            }
        }
    }

    /// 按 MyBatis 的 databaseId 消歧规则取片段。
    pub fn resolve(&self, ns: &str, id: &str, context_dbid: Option<&str>) -> Option<&Elem> {
        let variants = self.map.get(&(ns.to_string(), id.to_string()))?;
        let exact = context_dbid.and_then(|d| {
            variants
                .iter()
                .find(|(dbid, _)| dbid.as_deref() == Some(d))
                .map(|(_, e)| e)
        });
        exact.or_else(|| {
            variants
                .iter()
                .find(|(dbid, _)| dbid.is_none())
                .map(|(_, e)| e)
        })
    }

    /// 重复变体清单（018）：同 (ns, id, databaseId) 出现多于一次时返回
    /// 全部出现（按登记序）；databaseId 不同的同名变体是 MyBatis 既有语义，
    /// 不在清单内。遍历按 BTreeMap 键序，结果确定。
    pub fn duplicates(&self) -> DuplicateVariants<'_> {
        let mut out = Vec::new();
        for ((ns, id), variants) in &self.map {
            let mut by_dbid: BTreeMap<Option<&String>, Vec<&Elem>> = BTreeMap::new();
            for (dbid, elem) in variants {
                by_dbid.entry(dbid.as_ref()).or_default().push(elem);
            }
            for (dbid, elems) in by_dbid {
                if elems.len() > 1 {
                    out.push(((ns.clone(), id.clone(), dbid.cloned()), elems));
                }
            }
        }
        out
    }
}

/// 展开上下文：变量表（name → 值文本，值字符来源是 property value 的字节段）。
pub type Vars = BTreeMap<String, TextBuf>;

/// 便捷构造：单键 params。
pub fn param1(key: &str, value: impl Into<String>) -> Params {
    Params::from([(key.to_string(), ParamValue::Str(value.into()))])
}

/// 位置换算前的 finding 构造（location 由行索引换算成内核 Span）。
pub fn finding_at(
    code: MapperCode,
    file: u32,
    params: Params,
    elem: &Elem,
    files: &[&str],
    lines: &[LineIndex],
) -> MapperFinding {
    let span = lines[file as usize].span(files[file as usize], elem.range.0, elem.range.1);
    MapperFinding::new(code, file, params).with_location(span)
}

/// 收集 mapper 根下 `<sql id>` 片段；缺 id 按 MyBatis 装载期行为报结构性错误。
pub fn collect_fragments(
    root: &Elem,
    ns: &str,
    findings: &mut Vec<MapperFinding>,
    files: &[&str],
    lines: &[LineIndex],
) -> Fragments {
    let mut frags = Fragments::default();
    for child in &root.children {
        let MNode::Elem(e) = child else { continue };
        if e.name != "sql" {
            continue;
        }
        let Some(id) = e.attr("id") else {
            findings.push(finding_at(
                MapperCode::XmlUnparsable,
                e.file,
                param1("detail", "<sql> fragment without id attribute"),
                e,
                files,
                lines,
            ));
            continue;
        };
        let dbid = e.attr("databaseId").map(|v| v.text());
        frags.add(ns, &id.text(), dbid, e.clone());
    }
    frags
}

/// 展开期的只读上下文（可变借用 findings/path 单列，避免拆借）。
pub struct ExpandCx<'a> {
    pub frags: &'a Fragments,
    pub files: &'a [&'a str],
    pub lines: &'a [LineIndex],
}

/// 对一列子节点递归展开 include；返回新树（片段克隆 + 属性替换后的文本）。
/// `container_ns` / `container_dbid` 是**承载者**（语句或片段）的 namespace 与
/// databaseId——refid 缺点号时拼 container_ns，片段消歧按 container_dbid。
pub fn expand_children(
    children: &[MNode],
    container_ns: &str,
    container_dbid: Option<&str>,
    vars: &Vars,
    cx: &ExpandCx<'_>,
    path: &mut Vec<(String, String)>,
    findings: &mut Vec<MapperFinding>,
) -> Vec<MNode> {
    expand_children_inner(
        children,
        container_ns,
        container_dbid,
        vars,
        cx,
        path,
        findings,
        &mut true,
    )
}

pub(crate) fn expand_children_checked(
    children: &[MNode],
    container_ns: &str,
    container_dbid: Option<&str>,
    vars: &Vars,
    cx: &ExpandCx<'_>,
    path: &mut Vec<(String, String)>,
    findings: &mut Vec<MapperFinding>,
) -> (Vec<MNode>, bool) {
    let mut complete = true;
    let nodes = expand_children_inner(
        children,
        container_ns,
        container_dbid,
        vars,
        cx,
        path,
        findings,
        &mut complete,
    );
    (nodes, complete)
}

#[allow(clippy::too_many_arguments)]
fn expand_children_inner(
    children: &[MNode],
    container_ns: &str,
    container_dbid: Option<&str>,
    vars: &Vars,
    cx: &ExpandCx<'_>,
    path: &mut Vec<(String, String)>,
    findings: &mut Vec<MapperFinding>,
    complete: &mut bool,
) -> Vec<MNode> {
    let mut out = Vec::new();
    for node in children {
        match node {
            MNode::Text(buf) => out.push(MNode::Text(substitute(buf, vars))),
            MNode::Elem(e) => {
                if e.name == "include" {
                    expand_include(
                        e,
                        container_ns,
                        container_dbid,
                        vars,
                        cx,
                        path,
                        findings,
                        complete,
                        &mut out,
                    );
                } else {
                    // 非 include 元素：属性值先过 include 期属性替换（片段内的
                    // foreach/trim 属性等），再递归子节点。
                    let mut ne = e.clone();
                    for buf in &mut ne.attrs {
                        buf.1 = substitute(&buf.1, vars);
                    }
                    ne.children = expand_children_inner(
                        &e.children,
                        container_ns,
                        container_dbid,
                        vars,
                        cx,
                        path,
                        findings,
                        complete,
                    );
                    out.push(MNode::Elem(ne));
                }
            }
        }
    }
    out
}

/// 展开 `<include>`：property 变量表 → refid 解析 → 片段替换 + 子变量合并 → 递归。
// findings 与 out 是可变借用，无法并入只读的 ExpandCx——8 参是拆借的最小形态。
#[allow(clippy::too_many_arguments)]
fn expand_include(
    inc: &Elem,
    container_ns: &str,
    container_dbid: Option<&str>,
    vars: &Vars,
    cx: &ExpandCx<'_>,
    path: &mut Vec<(String, String)>,
    findings: &mut Vec<MapperFinding>,
    complete: &mut bool,
    out: &mut Vec<MNode>,
) {
    // 1. property 声明：值先对继承上下文解析，再合并（同名声明两次 = 装载期错误）。
    let mut own: Vars = BTreeMap::new();
    let mut dup = false;
    for child in &inc.children {
        let MNode::Elem(p) = child else { continue };
        if p.name != "property" {
            continue;
        }
        let Some(name) = p.attr("name") else {
            findings.push(finding_at(
                MapperCode::XmlUnparsable,
                p.file,
                param1("detail", "<property> without name attribute"),
                p,
                cx.files,
                cx.lines,
            ));
            continue;
        };
        let key = name.text();
        let value = p
            .attr("value")
            .map(|v| substitute(v, vars))
            .unwrap_or(TextBuf {
                file: p.file,
                chars: Vec::new(),
            });
        if own.insert(key, value).is_some() {
            dup = true;
        }
    }
    if dup {
        findings.push(finding_at(
            MapperCode::XmlUnparsable,
            inc.file,
            param1(
                "detail",
                "a property is defined twice in the same include definition",
            ),
            inc,
            cx.files,
            cx.lines,
        ));
    }
    let mut merged: Vars = vars.clone();
    merged.extend(own);

    // 2. refid：先经合并后的变量表替换，再按 MyBatis 规则解析（含 `.` = 全限定）。
    let Some(refid) = inc.attr("refid") else {
        findings.push(finding_at(
            MapperCode::XmlUnparsable,
            inc.file,
            param1("detail", "<include> without refid attribute"),
            inc,
            cx.files,
            cx.lines,
        ));
        return;
    };
    let refid_text = substitute(refid, &merged).text();
    let (ns, id) = match refid_text.rsplit_once('.') {
        Some((ns, id)) => (ns.to_string(), id.to_string()),
        None => (container_ns.to_string(), refid_text.clone()),
    };

    // 3. 环检测 + 解析 + 展开。
    let key = (ns.clone(), id.clone());
    if path.contains(&key) {
        *complete = false;
        findings.push(finding_at(
            MapperCode::IncludeCycle,
            inc.file,
            param1("fragment", format!("{}.{}", key.0, key.1)),
            inc,
            cx.files,
            cx.lines,
        ));
        return;
    }
    let Some(frag) = cx.frags.resolve(&key.0, &key.1, container_dbid) else {
        *complete = false;
        findings.push(finding_at(
            MapperCode::IncludeUnresolved,
            inc.file,
            param1("refid", refid_text.clone()),
            inc,
            cx.files,
            cx.lines,
        ));
        return;
    };
    path.push(key.clone());
    let expanded = expand_children_inner(
        &frag.children,
        &key.0,
        container_dbid,
        &merged,
        cx,
        path,
        findings,
        complete,
    );
    path.pop();
    out.extend(expanded);
}

/// include 期属性替换：文本里命中的 `${name}` 被 property 值消费
/// （值字符的来源 = property value 的字节段），未命中的原样保留；
/// `#{}` 外壳与嵌套在其中的 `${}` 都原样保留（后者由骨架期按参数路径分类）。
pub fn substitute(buf: &TextBuf, vars: &Vars) -> TextBuf {
    if vars.is_empty() {
        return buf.clone();
    }
    let sc = tokens::scan(buf);
    // 按 offset 重放：字面段 + `#{}` 原样 + `${}`（命中→值，未命中→原样）。
    // 嵌套在 `#{}` 内的 `${}` 不单独重放（被外壳原样覆盖）。
    enum Piece {
        Raw(u32, u32),
        Value(TextBuf),
    }
    let mut pieces: Vec<(u32, Piece)> = Vec::new();
    for h in &sc.hashes {
        pieces.push((h.start, Piece::Raw(h.start, h.end)));
    }
    for d in &sc.dollars {
        if d.nested {
            continue; // 外壳原样覆盖
        }
        let piece = match vars.get(&d.content) {
            Some(v) => Piece::Value(v.clone()),
            None => Piece::Raw(d.start, d.end),
        };
        pieces.push((d.start, piece));
    }
    pieces.sort_by_key(|(off, _)| *off);
    let mut chars = Vec::new();
    let mut lit = sc.literals.iter().copied().peekable();
    for (off, piece) in pieces {
        while let Some(&(c, o)) = lit.peek() {
            if o < off {
                chars.push((c, o));
                lit.next();
            } else {
                break;
            }
        }
        let end = match piece {
            Piece::Raw(s, e) => {
                push_range(buf, s, e, &mut chars);
                e
            }
            Piece::Value(v) => {
                chars.extend(v.chars.iter().copied());
                // 值没有原 buffer 里的偏移上限；用起始 offset 防重放越界。
                off
            }
        };
        // 跳过落在已输出区间内的字面项（防御；正常扫描下 literals 不含 token 内字符）。
        while let Some(&(_, o)) = lit.peek() {
            if o <= end {
                lit.next();
            } else {
                break;
            }
        }
    }
    for (c, o) in lit {
        chars.push((c, o));
    }
    TextBuf {
        file: buf.file,
        chars,
    }
}

/// 按 [start, end]（含端点的字节偏移）回放原文页字符。
fn push_range(buf: &TextBuf, start: u32, end: u32, out: &mut Vec<(char, u32)>) {
    for &(c, o) in &buf.chars {
        if o >= start && o <= end {
            out.push((c, o));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(s: &str) -> TextBuf {
        TextBuf {
            file: 0,
            chars: s.char_indices().map(|(i, c)| (c, i as u32)).collect(),
        }
    }

    #[test]
    fn substitute_consumes_property_in_text() {
        let b = buf("${alias}.id, ${alias}.name");
        let mut vars = Vars::new();
        vars.insert(
            "alias".to_string(),
            TextBuf {
                file: 0,
                chars: vec![('u', 100)],
            },
        );
        let out = substitute(&b, &vars);
        assert_eq!(out.text(), "u.id, u.name");
    }

    #[test]
    fn substitute_keeps_unmatched_tokens() {
        let b = buf("${alias}.id, ${other}.name");
        let mut vars = Vars::new();
        vars.insert(
            "alias".to_string(),
            TextBuf {
                file: 0,
                chars: vec![('u', 100)],
            },
        );
        let out = substitute(&b, &vars);
        assert_eq!(out.text(), "u.id, ${other}.name");
    }

    #[test]
    fn substitute_keeps_hash_intact() {
        let b = buf("#{a} = ${alias}");
        let mut vars = Vars::new();
        vars.insert(
            "alias".to_string(),
            TextBuf {
                file: 0,
                chars: vec![('u', 50)],
            },
        );
        let out = substitute(&b, &vars);
        assert_eq!(out.text(), "#{a} = u");
    }
}
