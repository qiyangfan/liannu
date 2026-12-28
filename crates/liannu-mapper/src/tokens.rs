//! token 扫描：对一段解码文本做 MyBatis 两阶段语义的静态等价——
//! 第一遍找 `${…}`（运行时替换点），第二遍在残余字符里找 `#{…}`（参数占位符）。
//! 这个顺序镜像运行时：`${}` 在 TextSqlNode 先展开，`#{}` 后由 SqlSourceBuilder
//! 归一化为 `?`——所以 `#{map[${key}]}` 的外壳仍归一化，内部的 `${key}` 归注入点。
//!
//! token 边界镜像 `GenericTokenParser` 的无嵌套语义：从开 token 起**第一个** `}` 收口。

use crate::xml::TextBuf;

/// `${…}` 或 `#{…}` token：原文内容与原文页字节段（含定界符）。
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// `#`（参数）或 `$`（替换点）。
    pub kind: TokenKind,
    pub content: String,
    /// 原文页字节段（含 `${` / `}` 全部字符）。
    pub start: u32,
    pub end: u32,
    /// buf.chars 里的字符索引段（含定界符）——骨架单遍输出按它跳读，
    /// 不按字节偏移排序（替换后的文本偏移不单调，逻辑顺序才是真序）。
    pub start_idx: usize,
    pub end_idx: usize,
    /// 该 `${}` 是否嵌在 `#{}` 内部（参数路径控制）。
    pub nested: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// `#{…}`：归一化为占位符。
    Hash,
    /// `${…}`：运行时拼接点。
    Dollar,
}

/// 扫描结果：分段后的文本段（供骨架拼装）与 token 清单。
#[derive(Debug, Clone, PartialEq)]
pub struct Scanned {
    /// 字面字符段（token 之外的原文页字符，按序）。
    pub literals: Vec<(char, u32)>,
    /// `#{}` token（含其全部字符，外壳归一化为 `?`）。
    pub hashes: Vec<Token>,
    /// 顶层 `${}` token（原文保留进骨架）。
    pub dollars: Vec<Token>,
}

impl Scanned {
    /// 文本是否只含空白字面（token 本身非空白）。
    pub fn is_blank(&self) -> bool {
        self.literals.iter().all(|(c, _)| c.is_whitespace())
            && self.hashes.is_empty()
            && self.dollars.is_empty()
    }
}

/// 对一段文本做两遍扫描。
pub fn scan(buf: &TextBuf) -> Scanned {
    let n = buf.chars.len();
    // 第一遍：`${` → 第一个 `}`。记覆盖区间（字符索引）。
    let mut dollar_spans: Vec<(usize, usize)> = Vec::new(); // 字符索引，end 含 `}`
    let mut i = 0;
    while i + 1 < n {
        if buf.chars[i].0 == '$' && buf.chars[i + 1].0 == '{' {
            let mut j = i + 2;
            while j < n && buf.chars[j].0 != '}' {
                j += 1;
            }
            if j < n {
                dollar_spans.push((i, j));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    let mut dollar_covered = vec![false; n];
    let mut dollar_ends = vec![None; n];
    for &(start, end) in &dollar_spans {
        dollar_covered[start..=end].fill(true);
        dollar_ends[start] = Some(end);
    }
    // 第二遍：`#{` → 第一个**未被 `${}` 覆盖**的 `}`；token 内容含被覆盖的字符
    //（`#{map[${key}]}` 的内容是 `map[${key}]`）。
    let mut hashes: Vec<Token> = Vec::new();
    let mut hash_covered = vec![false; n];
    let mut i = 0;
    while i + 1 < n {
        if buf.chars[i].0 == '#' && buf.chars[i + 1].0 == '{' {
            let mut j = i + 2;
            while j < n && (buf.chars[j].0 != '}' || dollar_covered[j]) {
                j += 1;
            }
            if j < n {
                let start_off = buf.chars[i].1;
                let end_off = buf.chars[j].1;
                hashes.push(Token {
                    kind: TokenKind::Hash,
                    content: buf.chars[i + 2..j].iter().map(|(c, _)| c).collect(),
                    start: start_off,
                    end: end_off,
                    start_idx: i,
                    end_idx: j,
                    nested: false,
                });
                hash_covered[i..=j].fill(true);
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    // 顶层 `${}` 与字面段：hash 与 dollar 的字符都不进字面段。
    let mut dollars: Vec<Token> = Vec::new();
    let mut literals = Vec::new();
    let mut i = 0;
    while i < n {
        if let Some(e) = dollar_ends[i] {
            let s = i;
            dollars.push(Token {
                kind: TokenKind::Dollar,
                content: buf.chars[s + 2..e].iter().map(|(c, _)| c).collect(),
                start: buf.chars[s].1,
                end: buf.chars[e].1,
                start_idx: s,
                end_idx: e,
                nested: false,
            });
            i = e + 1;
            continue;
        }
        if dollar_covered[i] || hash_covered[i] {
            i += 1;
            continue;
        }
        literals.push(buf.chars[i]);
        i += 1;
    }
    // 嵌套标记：`${}` 的 span 落在某个 `#{}` span 内 → nested。
    let mut hash_index = 0;
    for d in &mut dollars {
        while hash_index < hashes.len() && hashes[hash_index].end_idx < d.start_idx {
            hash_index += 1;
        }
        d.nested = hashes
            .get(hash_index)
            .is_some_and(|h| h.start_idx <= d.start_idx && d.end_idx <= h.end_idx);
    }
    Scanned {
        literals,
        hashes,
        dollars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(file: u32, s: &str) -> TextBuf {
        TextBuf {
            file,
            chars: s.chars().enumerate().map(|(i, c)| (c, i as u32)).collect(),
        }
    }

    #[test]
    fn hash_and_dollar_split() {
        let sc = scan(&buf(
            0,
            "SELECT ${q} FROM t WHERE a = #{a, jdbcType=VARCHAR}",
        ));
        assert_eq!(sc.dollars.len(), 1);
        assert_eq!(sc.dollars[0].content, "q");
        assert!(!sc.dollars[0].nested);
        assert_eq!(sc.hashes.len(), 1);
        assert_eq!(sc.hashes[0].content, "a, jdbcType=VARCHAR");
        assert!(
            sc.literals.iter().map(|(c, _)| c).collect::<String>() == "SELECT  FROM t WHERE a = "
        );
    }

    #[test]
    fn nested_dollar_inside_hash() {
        // `#{map[${key}]}`：外壳 #{} 收口于最后一个 }；内部 ${key} 标记 nested。
        let sc = scan(&buf(0, "#{map[${key}]}"));
        assert_eq!(sc.hashes.len(), 1);
        assert_eq!(sc.hashes[0].content, "map[${key}]");
        assert_eq!(sc.dollars.len(), 1);
        assert!(sc.dollars[0].nested);
        assert_eq!(sc.dollars[0].content, "key");
    }

    #[test]
    fn first_close_brace_ends_dollar() {
        // GenericTokenParser 语义：第一个 `}` 收口，`a{b}` 的 `{b}` 不是嵌套。
        let sc = scan(&buf(0, "${a{b}c}"));
        assert_eq!(sc.dollars.len(), 1);
        assert_eq!(sc.dollars[0].content, "a{b");
    }

    #[test]
    fn byte_offsets_are_original() {
        let sc = scan(&buf(0, "x ${q} y"));
        assert_eq!(sc.dollars[0].start, 2);
        assert_eq!(sc.dollars[0].end, 5);
    }

    #[test]
    fn dense_nested_tokens_are_scanned() {
        let input = "#{p${v}}".repeat(4096);
        let sc = scan(&buf(0, &input));
        assert_eq!(sc.hashes.len(), 4096);
        assert_eq!(sc.dollars.len(), 4096);
        assert!(sc.dollars.iter().all(|token| token.nested));
        assert!(sc.literals.is_empty());
    }
}
