//! 文档状态机（协议核）：uri → (version, text)。
//!
//! 客户端视图是唯一真相：didOpen 全量基线、didChange 逐条应用增量、didClose 清除。
//! 应用失败（range 越界等）时保留旧文本并让宿主请求重新 didOpen——状态永远等于
//! 客户端视图是「过期诊断禁绝」的前提。

use std::collections::BTreeMap;

/// 一次内容变更：LSP 行列（UTF-16）四元组的全量/增量形态 + 文本。
pub type Change = (Option<(u32, u32, u32, u32)>, String);

/// 单个文档：版本号与全文。行索引惰性重建（诊断与位置换算时用）。
#[derive(Debug, Clone)]
pub struct Document {
    pub version: i32,
    pub text: String,
}

/// 文档存储：uri 按字典序（BTreeMap）保证遍历确定性。
#[derive(Debug, Default)]
pub struct DocumentStore {
    docs: BTreeMap<String, Document>,
}

/// 增量应用的失败形态。
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyError {
    pub detail: String,
}

impl DocumentStore {
    pub fn open(&mut self, uri: &str, version: i32, text: String) {
        self.docs
            .insert(uri.to_string(), Document { version, text });
    }

    /// 应用一次 didChange（range + text 列表逐条；range 是 LSP 行列，u32）。
    /// 批量是原子的：任一条失败整批回滚——客户端视图是唯一真相，半应用状态
    /// （第一条已改、version 未动）会让文本永远偏离客户端。
    pub fn change(
        &mut self,
        uri: &str,
        version: i32,
        changes: &[Change],
    ) -> Result<(), ApplyError> {
        let doc = self.docs.get_mut(uri).ok_or_else(|| ApplyError {
            detail: format!("document {uri} was never opened"),
        })?;
        let original = std::mem::take(&mut doc.text);
        let mut text = original.clone();
        let result = (|| -> Result<(), ApplyError> {
            for (range, change_text) in changes {
                match range {
                    // 全量替换（None range）
                    None => text = change_text.clone(),
                    Some((sl, sc, el, ec)) => {
                        let start =
                            line_col_to_byte(&text, *sl, *sc).ok_or_else(|| ApplyError {
                                detail: format!("change start {sl}:{sc} out of range"),
                            })?;
                        let end = line_col_to_byte(&text, *el, *ec).ok_or_else(|| ApplyError {
                            detail: format!("change end {el}:{ec} out of range"),
                        })?;
                        if start > end {
                            return Err(ApplyError {
                                detail: format!("change start {sl}:{sc} after end {el}:{ec}"),
                            });
                        }
                        text.replace_range(start..end, change_text);
                    }
                }
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                doc.text = text;
                doc.version = version;
                Ok(())
            }
            Err(e) => {
                // 回滚：保持客户端上次成功同步的文本与版本。
                doc.text = original;
                Err(e)
            }
        }
    }

    pub fn close(&mut self, uri: &str) {
        self.docs.remove(uri);
    }

    pub fn get(&self, uri: &str) -> Option<(i32, &str)> {
        self.docs.get(uri).map(|d| (d.version, d.text.as_str()))
    }

    /// 打开中的文档清单（按 uri 字典序，flush 的遍历序）。
    pub fn uris(&self) -> Vec<String> {
        self.docs.keys().cloned().collect()
    }

    pub fn is_open(&self, uri: &str) -> bool {
        self.docs.contains_key(uri)
    }
}

/// LSP 的 (line, character)（UTF-16 列）→ 字节偏移；越界返回 None。
pub fn line_col_to_byte(text: &str, line: u32, character: u32) -> Option<usize> {
    let mut cur_line = 0u32;
    let mut line_start = 0usize;
    for (i, b) in text.bytes().enumerate() {
        if cur_line == line {
            line_start = i;
            break;
        }
        if b == b'\n' {
            cur_line += 1;
        }
    }
    if cur_line < line {
        // 超过末行：只在 (last_line + 1, 0) 处允许（文档末尾追加）。
        if character == 0 && cur_line + 1 == line {
            return Some(text.len());
        }
        return None;
    }
    let line_end = text[line_start..]
        .find('\n')
        .map(|i| line_start + i)
        .unwrap_or(text.len());
    // 在行内按 UTF-16 码元推进。
    let mut units = 0u32;
    let mut byte = line_start;
    for c in text[line_start..line_end].chars() {
        if units >= character {
            break;
        }
        units += c.len_utf16() as u32;
        byte += c.len_utf8();
        if units > character {
            // character 落在代理对中间：钳到该字符起点。
            byte -= c.len_utf8();
            units -= c.len_utf16() as u32;
            break;
        }
    }
    if units < character && character != 0 {
        return None; // 列超出行宽
    }
    Some(byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_change_close_lifecycle() {
        let mut store = DocumentStore::default();
        store.open("file:///a.sql", 1, "SELECT 1".into());
        assert_eq!(store.get("file:///a.sql"), Some((1, "SELECT 1")));
        store
            .change("file:///a.sql", 2, &[(Some((0, 7, 0, 8)), "2".into())])
            .expect("apply");
        assert_eq!(store.get("file:///a.sql"), Some((2, "SELECT 2")));
        store.close("file:///a.sql");
        assert_eq!(store.get("file:///a.sql"), None);
    }

    #[test]
    fn full_replacement_change() {
        let mut store = DocumentStore::default();
        store.open("file:///a.sql", 1, "SELECT 1".into());
        store
            .change("file:///a.sql", 2, &[(None, "DELETE FROM t".into())])
            .expect("apply");
        assert_eq!(store.get("file:///a.sql"), Some((2, "DELETE FROM t")));
    }

    #[test]
    fn out_of_range_change_is_rejected() {
        let mut store = DocumentStore::default();
        store.open("file:///a.sql", 1, "SELECT 1".into());
        let err = store
            .change("file:///a.sql", 2, &[(Some((9, 0, 9, 1)), "x".into())])
            .expect_err("out of range");
        assert!(err.detail.contains("out of range"));
        // 状态保持原样（等于客户端视图的前提是不丢字）。
        assert_eq!(store.get("file:///a.sql"), Some((1, "SELECT 1")));
    }

    #[test]
    fn multi_change_batch_is_atomic() {
        let mut store = DocumentStore::default();
        store.open("file:///a.sql", 1, "SELECT 1".into());
        // 第二条越界：整批回滚——不得留下第一条已改、版本未动的半应用状态。
        let err = store
            .change(
                "file:///a.sql",
                2,
                &[
                    (Some((0, 7, 0, 8)), "2".into()),
                    (Some((9, 0, 9, 1)), "x".into()),
                ],
            )
            .expect_err("second change out of range");
        assert!(err.detail.contains("out of range"));
        assert_eq!(store.get("file:///a.sql"), Some((1, "SELECT 1")));
    }

    #[test]
    fn utf16_columns() {
        let text = "SELECT '中' FROM t";
        // '中' 是 1 个 UTF-16 码元；起于字节 8（' 在 7，中 8..11）。
        assert_eq!(line_col_to_byte(text, 0, 7), Some(7));
        assert_eq!(line_col_to_byte(text, 0, 8), Some(8)); // '中' 起点
        assert_eq!(line_col_to_byte(text, 0, 9), Some(11)); // 越过 '中'
        assert_eq!(line_col_to_byte(text, 0, 999), None);
    }
}
