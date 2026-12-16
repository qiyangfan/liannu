//! 位置换算：内核 `Position{line,column,offset}`（列按字符 1 起）↔ LSP
//! `Position{line,character}`（0 起、UTF-16 码元）。内核 Span 的 offset 是内部
//! 真值；行索引每文档建一次。

use gen_lsp_types::{Position as LspPosition, Range as LspRange};

/// 每文档的行首字节偏移表 + 全文（列换算需要文本）。
#[derive(Debug, Clone)]
pub struct LineIndex {
    line_starts: Vec<usize>,
}

/// 字节偏移向前钳制到最近字符边界（fail-soft：词法与内核给的偏移本应都在
/// 边界上，这里是对畸形输入的兜底——切片在非边界上会 panic）。
pub(crate) fn floor_boundary(text: &str, mut offset: usize) -> usize {
    offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

impl LineIndex {
    pub fn new(text: &str) -> Self {
        let mut line_starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        Self { line_starts }
    }

    /// 内核 (line 1 起, offset 字节) → LSP (line 0 起, character UTF-16 0 起)。
    pub fn to_lsp(&self, text: &str, line: usize, offset: usize) -> LspPosition {
        let zero_line = line.saturating_sub(1);
        let line_start = self
            .line_starts
            .get(zero_line)
            .copied()
            .unwrap_or_else(|| self.line_starts.last().copied().unwrap_or(0));
        let character = text[line_start..floor_boundary(text, offset)]
            .chars()
            .map(char::len_utf16)
            .sum::<usize>() as u32;
        LspPosition {
            line: zero_line as u32,
            character,
        }
    }

    /// LSP (line, character) → 内核 offset（字节）。
    pub fn to_offset(&self, text: &str, pos: LspPosition) -> usize {
        super::doc::line_col_to_byte(text, pos.line, pos.character).unwrap_or(text.len())
    }

    /// 内核 Span（start/end 的 line+offset）→ LSP Range。
    pub fn to_range(&self, text: &str, start: (usize, usize), end: (usize, usize)) -> LspRange {
        LspRange {
            start: self.to_lsp(text, start.0, start.1),
            end: self.to_lsp(text, end.0, end.1),
        }
    }
}

/// 最小 percent-decode（%XX 十六进制；非法序列原样保留）。LSP uri 按 RFC 3986
/// 编码，非 ASCII 工作区路径不解码就匹配不到配置路径规则与方言规则。
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1..i + 3].iter().all(|b| b.is_ascii_hexdigit())
        {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_ascii() {
        let text = "SELECT 1\nFROM t";
        let idx = LineIndex::new(text);
        // 第 2 行从字节 9 起；offset 11 = 'O'（第 2 行第 2 列）。
        let p = idx.to_lsp(text, 2, 11);
        assert_eq!((p.line, p.character), (1, 2));
        let back = idx.to_offset(text, p);
        assert_eq!(back, 11);
    }

    #[test]
    fn utf16_column_for_cjk() {
        let text = "SELECT '中文' FROM t";
        let idx = LineIndex::new(text);
        // "SELECT '" = 8 字节 = 8 码元；'中' 起于字节 8；'文' 起于字节 11（第 9 码元）。
        assert_eq!(idx.to_lsp(text, 1, 8).character, 8);
        assert_eq!(idx.to_lsp(text, 1, 11).character, 9);
    }

    #[test]
    fn percent_decode_handles_cjk_and_invalid_sequences() {
        assert_eq!(
            super::percent_decode("file:///w/%E4%B8%AD%E6%96%87/a.sql"),
            "file:///w/中文/a.sql"
        );
        assert_eq!(
            super::percent_decode("file:///plain/a.sql"),
            "file:///plain/a.sql"
        );
        // 非法序列原样保留（%zz 不是十六进制，%4 截尾不完整）
        assert_eq!(super::percent_decode("a%zz%4"), "a%zz%4");
    }
}
