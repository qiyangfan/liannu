//! XML 层：roxmltree 只取元素结构与属性位置；文本内容由自写的间隙扫描器逐字符解码，
//! 每个字符携带原文字节偏移。
//!
//! 为什么不直接用 roxmltree 的文本节点：上游 issue #156——文本与 CDATA 相邻合并时，
//! 合并节点的 range 只覆盖首段。因此元素的内部文本全部由「子元素边界之间的间隙」
//! 重新扫描得出（实体解码、CDATA 定界剥除、注释与 PI 跳过），字节偏移天然精确。

use roxmltree::ParsingOptions;

/// 一段解码后的文本：每个字符携带它在本文件中的字节偏移。
/// `file` 指向偏移所属文件（include 展开会拼接来自不同文件的文本）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextBuf {
    pub file: u32,
    pub chars: Vec<(char, u32)>,
}

impl TextBuf {
    pub fn text(&self) -> String {
        self.chars.iter().map(|(c, _)| c).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.chars.iter().all(|(c, _)| c.is_whitespace())
    }
}

/// 与 roxmltree 元素同构的树：名字、原始字节范围、解码后的属性值与子节点。
#[derive(Debug, Clone, PartialEq)]
pub struct Elem {
    pub name: String,
    pub file: u32,
    /// 元素的原始字节段（`<sql …>` 到 `</sql>`，含起止标签）。
    pub range: (u32, u32),
    pub attrs: Vec<(String, TextBuf)>,
    pub children: Vec<MNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MNode {
    Text(TextBuf),
    Elem(Elem),
}

impl Elem {
    pub fn attr(&self, name: &str) -> Option<&TextBuf> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

/// 文件解析失败的原因（进 `XML_UNPARSABLE` 的 detail）。
#[derive(Debug, Clone, PartialEq)]
pub struct ParseFail {
    pub detail: String,
}

/// 解析一个 mapper 文件：返回 `<mapper>` 根元素树。
pub fn parse_file(file: u32, src: &str) -> Result<Elem, ParseFail> {
    let doc = roxmltree::Document::parse_with_options(
        src,
        ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        },
    )
    .map_err(|e| ParseFail {
        detail: e.to_string(),
    })?;
    let root = doc.root_element();
    let name = root.tag_name().name().to_string();
    if name != "mapper" {
        return Err(ParseFail {
            detail: format!("root element is `<{name}>`, expected `<mapper>`"),
        });
    }
    Ok(build_elem(src, root, file))
}

/// 自闭合标签没有内部文本：`<include refid="x"/>` 的开标签尾即内容尾。
fn tag_bounds(src: &str, range: (u32, u32), name: &str) -> (usize, usize) {
    let start = range.0 as usize;
    let end = range.1 as usize;
    let bytes = src.as_bytes();
    // 开标签：从 `<` 扫到配对的 `>`（引号内不识别）；`/>` 即自闭合。
    let mut i = start + 1; // 跳过 '<'
    let mut self_closing = false;
    while i < end {
        match bytes[i] {
            b'"' | b'\'' => {
                let q = bytes[i];
                i += 1;
                while i < end && bytes[i] != q {
                    i += 1;
                }
            }
            b'>' => {
                self_closing = bytes[i - 1] == b'/';
                break;
            }
            _ => {}
        }
        i += 1;
    }
    let open_end = i + 1; // 越过 '>'
    if self_closing {
        return (open_end, open_end);
    }
    // 闭标签：从末尾 `>` 回扫 `</name`（闭标签内无引号；名字与 `>` 之间的空白容忍）。
    let mut j = end - 1; // 指向 '>'
    j -= 1;
    while j > open_end && bytes[j].is_ascii_whitespace() {
        j -= 1;
    }
    let name_end = j;
    while j > open_end && !bytes[j].is_ascii_whitespace() && bytes[j] != b'/' && bytes[j] != b'<' {
        j -= 1;
    }
    let name_start = j + 1;
    debug_assert_eq!(&src[name_start..=name_end], name, "close tag name matches");
    debug_assert!(name_start >= 2 && &src[name_start - 2..name_start] == "</");
    (open_end, name_start - 2) // '</' 的 '<' 位置
}

/// 构建元素树：文本由子元素之间的间隙重新解码（绕开 roxmltree #156）。
fn build_elem(src: &str, node: roxmltree::Node, file: u32) -> Elem {
    let name = node.tag_name().name().to_string();
    let r = node.range();
    let range = (r.start as u32, r.end as u32);
    let attrs = node
        .attributes()
        .map(|a| {
            let vr = a.range_value();
            (
                a.name().to_string(),
                decode(src, vr.start..vr.end, file, /*markup*/ false),
            )
        })
        .collect();
    let (open_end, close_start) = tag_bounds(src, range, &name);
    let mut children = Vec::new();
    let mut cursor = open_end;
    let elem_children: Vec<roxmltree::Node> = node.children().filter(|c| c.is_element()).collect();
    for child in &elem_children {
        let cr = child.range();
        if cursor < cr.start {
            children.push(MNode::Text(decode(src, cursor..cr.start, file, true)));
        }
        children.push(MNode::Elem(build_elem(src, *child, file)));
        cursor = cr.end;
    }
    if cursor < close_start {
        children.push(MNode::Text(decode(src, cursor..close_start, file, true)));
    }
    Elem {
        name,
        file,
        range,
        attrs,
        children,
    }
}

/// 间隙文本解码：实体解码到原字节段、CDATA 定界剥除、注释与 PI 跳过。
/// 属性值复用同一条路径（无 CDATA/注释，实体解码一致）。
/// markup=true 时识别 CDATA/注释/PI；属性值传 false。
///
/// 已知边界：内部 DTD 子集定义的自定义实体按原文保留（roxmltree 会展开，
/// 但本扫描器只认五个预定义实体与数字引用——自定义实体在 mapper 里罕见，
/// 保留原文是 fail-safe 方向：原样进骨架、原样被扫描）。
fn decode(src: &str, range: std::ops::Range<usize>, file: u32, markup: bool) -> TextBuf {
    let bytes = src.as_bytes();
    let mut chars = Vec::new();
    let mut i = range.start;
    while i < range.end {
        let b = bytes[i];
        if markup && b == b'<' {
            if src[i..].starts_with("<![CDATA[") {
                let body = i + 9;
                let Some(rel) = src[body..range.end].find("]]>") else {
                    // roxmltree 已验证文档合法，不会到这里；防御性跳出。
                    break;
                };
                let close = body + rel;
                push_raw(src, body..close, &mut chars);
                i = close + 3;
                continue;
            }
            if src[i..].starts_with("<!--") {
                match src[i..range.end].find("-->") {
                    Some(rel) => {
                        i = i + rel + 3;
                        continue;
                    }
                    None => break,
                }
            }
            if src[i..].starts_with("<?") {
                match src[i..range.end].find("?>") {
                    Some(rel) => {
                        i = i + rel + 2;
                        continue;
                    }
                    None => break,
                }
            }
            // 元素子节点的 '<' 由间隙扫描的调用方保证不会出现在这里。
        }
        if b == b'&' {
            if let Some(semi) = src[i + 1..range.end].find(';') {
                let ent = &src[i + 1..i + 1 + semi];
                let decoded: Option<char> = match ent {
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "amp" => Some('&'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => {
                        if let Some(hex) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X"))
                        {
                            u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                        } else if let Some(dec) = ent.strip_prefix('#') {
                            dec.parse::<u32>().ok().and_then(char::from_u32)
                        } else {
                            None
                        }
                    }
                };
                if let Some(c) = decoded {
                    chars.push((c, i as u32));
                    i += semi + 2; // '&name;' 全段
                    continue;
                }
                // 未知实体（含自定义 DTD 实体）：保留原文，逐字符带偏移。
            }
        }
        let c = src[i..].chars().next().expect("char boundary");
        chars.push((c, i as u32));
        i += c.len_utf8();
    }
    TextBuf { file, chars }
}

fn push_raw(src: &str, range: std::ops::Range<usize>, out: &mut Vec<(char, u32)>) {
    let mut i = range.start;
    while i < range.end {
        let c = src[i..].chars().next().expect("char boundary");
        out.push((c, i as u32));
        i += c.len_utf8();
    }
}
