//! 位置换算：字节偏移 → `Position{line, column, offset}`。
//!
//! 内核 `Position` 口径：行 1 起、列 1 起按字符、offset 0 起按字节。行首索引每文件
//! 建一次（`text_pos_at` 是 O(offset) 扫描，批量路径不能逐点调用）。

use liannu::{Position, Span};

/// 每文件的行首字节偏移表。
#[derive(Debug, Clone)]
pub struct LineIndex {
    /// 第 i 项 = 第 i 行（0 基）的起始字节偏移；首项恒 0。
    line_starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(src: &str) -> Self {
        let mut line_starts = vec![0usize];
        for (i, b) in src.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        Self { line_starts }
    }

    /// 字节偏移 → Position。列按字符计（与内核口径一致）；非字符边界的偏移
    /// 向前钳制到最近边界（解码器只产出边界偏移，这里是对畸形输入的 fail-soft）。
    pub fn position(&self, src: &str, offset: u32) -> Position {
        let mut offset = offset as usize;
        while offset > 0 && !src.is_char_boundary(offset) {
            offset -= 1;
        }
        let line = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.line_starts[line];
        let column = src[line_start..offset].chars().count() + 1;
        Position {
            line: line + 1,
            column,
            offset,
        }
    }

    pub fn span(&self, src: &str, start: u32, end: u32) -> Span {
        Span {
            start: self.position(src, start),
            end: self.position(src, end),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_column_offset() {
        let src = "ab\ncd\n";
        let idx = LineIndex::new(src);
        let p = idx.position(src, 3);
        assert_eq!((p.line, p.column, p.offset), (2, 1, 3));
        let p = idx.position(src, 4);
        assert_eq!((p.line, p.column, p.offset), (2, 2, 4));
    }

    #[test]
    fn column_counts_chars_not_bytes() {
        // "中文\ne"：中=0..3、文=3..6、\n=6、e=7。
        let src = "中文\ne";
        let idx = LineIndex::new(src);
        let p = idx.position(src, 7);
        assert_eq!((p.line, p.column, p.offset), (2, 1, 7));
        // 列按字符计：offset 5（「文」的末字节）落在第 1 行第 2 列。
        let p = idx.position(src, 5);
        assert_eq!(p.column, 2);
    }
}
