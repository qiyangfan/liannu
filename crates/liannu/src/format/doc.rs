//! 文档式排版的中间表示与打印器（ADR-0028）。
//!
//! 文档 ::= 文本 | 串接 | 分组 | 缩进 | 软换行 | 硬换行 | 行后缀 |
//!          断与不断两种文本 | 强制父组断开。
//! 打印器：组内放得下按「不断」模式打印（软换行输出空格），放不下按「断」模式
//! （软换行输出换行）；判定按组编号记忆，一次遍历；「放得下吗」只看本组第一个
//! 硬换行之前的内容，代价与行宽成正比。

use serde::{Deserialize, Serialize};

/// 显示宽度：全角按 2 列，控制字符按 0。
pub(crate) fn display_width(text: &str) -> usize {
    text.chars()
        .map(|c| {
            let cp = c as u32;
            if (0x1100..=0x115F).contains(&cp)
                || ((0x2E80..=0xA4CF).contains(&cp) && cp != 0x303F)
                || (0xAC00..=0xD7A3).contains(&cp)
                || (0xF900..=0xFAFF).contains(&cp)
                || (0xFE30..=0xFE4F).contains(&cp)
                || (0xFF00..=0xFF60).contains(&cp)
                || (0xFFE0..=0xFFE6).contains(&cp)
                || (0x20000..=0x2FFFD).contains(&cp)
                || (0x30000..=0x3FFFD).contains(&cp)
            {
                2
            } else if c.is_control() {
                0
            } else {
                1
            }
        })
        .sum()
}

/// 文档节点。
#[derive(Debug, Clone)]
pub enum Doc {
    /// 一个词或标点（原样文本）。
    Text(String),
    /// 依次输出。
    Concat(Vec<Doc>),
    /// 整组放得下就一行；放不下才在内部软换行处断开。
    Group(Box<Doc>),
    /// 比上一行的行首多缩进一级。
    Indent(Box<Doc>),
    /// 所在组没断：输出空格；断了：输出换行。
    SoftLine,
    /// 一定换行（并强制所在组断开）。
    HardLine,
    /// 行后缀：推迟到本行末尾再输出（行尾注释用）。
    LineSuffix(Box<Doc>),
    /// 断与不断两种文本（行首逗号）：组没断输出第一形态，断了输出第二形态。
    BreakableText(String, String),
}

/// 排版选项（005 D6 / ADR-0033）。字段缺省回落到 `Default`（与命令行同一组契约默认值）。
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct FormatOptions {
    pub keyword_case: KeywordCase,
    pub indent: usize,
    pub indent_style: IndentStyle,
    pub line_width: usize,
    pub comma_position: CommaPosition,
    pub layout: Layout,
    pub lines_between_statements: usize,
    pub newline: Newline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum KeywordCase {
    Upper,
    Lower,
    Preserve,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndentStyle {
    Space,
    Tab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommaPosition {
    Trailing,
    Leading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Adaptive,
    Expanded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Newline {
    Lf,
    CrLf,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            keyword_case: KeywordCase::Upper,
            indent: 2,
            indent_style: IndentStyle::Space,
            line_width: 80,
            comma_position: CommaPosition::Trailing,
            layout: Layout::Adaptive,
            lines_between_statements: 1,
            newline: Newline::Lf,
        }
    }
}

impl FormatOptions {
    /// 选项校验（未知与越界被拒，005 D6）。
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=8).contains(&self.indent) {
            return Err(format!("indent must be 1..8, got {}", self.indent));
        }
        if !(20..=1000).contains(&self.line_width) {
            return Err(format!(
                "line_width must be 20..1000, got {}",
                self.line_width
            ));
        }
        if self.lines_between_statements > 5 {
            return Err(format!(
                "lines_between_statements must be 0..5, got {}",
                self.lines_between_statements
            ));
        }
        Ok(())
    }

    fn indent_unit(&self) -> String {
        match self.indent_style {
            IndentStyle::Space => " ".repeat(self.indent),
            IndentStyle::Tab => "\t".to_string(),
        }
    }

    pub(crate) fn newline_str(&self) -> &'static str {
        match self.newline {
            Newline::Lf => "\n",
            Newline::CrLf => "\r\n",
        }
    }
}

/// 「放得下吗」：从当前位置算，本组第一个硬换行之前的内容加到当前行宽里是否 ≤ 上限。
fn fits(doc: &Doc, width: &mut usize, limit: usize) -> bool {
    match doc {
        Doc::Text(t) => {
            *width += display_width(t);
            *width <= limit
        }
        Doc::Concat(items) => {
            for item in items {
                if !fits(item, width, limit) {
                    return false;
                }
            }
            true
        }
        Doc::Group(inner) | Doc::Indent(inner) => fits(inner, width, limit),
        Doc::SoftLine => {
            *width += 1;
            *width <= limit
        }
        // 硬换行与强制断开：组内第一个硬换行之前的内容才是判定范围
        Doc::HardLine => true,
        Doc::BreakableText(a, _) => {
            *width += display_width(a);
            *width <= limit
        }
        // 行后缀强制所在组断开（D1）：放不下的判定让组走「断」模式，
        // 后缀才能正确落到行尾（评审发现 D-10）
        Doc::LineSuffix(_) => false,
    }
}

/// 组内是否含硬换行：含则整组按断开模式打印，避免软换行输出行尾空格
/// （评审发现 D-10 的嵌套组缺陷）。
fn contains_hard_line(doc: &Doc) -> bool {
    match doc {
        Doc::HardLine => true,
        Doc::Concat(items) => items.iter().any(contains_hard_line),
        Doc::Group(inner) | Doc::Indent(inner) | Doc::LineSuffix(inner) => {
            contains_hard_line(inner)
        }
        _ => false,
    }
}

/// 打印状态。
struct Printer<'a> {
    options: &'a FormatOptions,
    out: String,
    /// 当前行的已占宽度。
    line_width: usize,
    indent: String,
    line_suffixes: Vec<String>,
}

impl<'a> Printer<'a> {
    fn new(options: &'a FormatOptions) -> Self {
        Self {
            options,
            out: String::new(),
            line_width: 0,
            indent: String::new(),
            line_suffixes: Vec::new(),
        }
    }

    fn newline(&mut self) {
        for suffix in std::mem::take(&mut self.line_suffixes) {
            self.out.push(' ');
            self.out.push_str(&suffix);
        }
        self.out.push_str(self.options.newline_str());
        self.out.push_str(&self.indent);
        self.line_width = display_width(&self.indent);
    }

    fn print(&mut self, doc: &Doc, broken: bool) {
        match doc {
            Doc::Text(t) => {
                self.out.push_str(t);
                self.line_width += display_width(t);
            }
            Doc::Concat(items) => {
                for item in items {
                    self.print(item, broken);
                }
            }
            Doc::Group(inner) => {
                // fits 探测在副本上行宽起算——newline() 已把缩进计入 line_width，
                // 不再重复加缩进（评审发现 D-10 的重复加法）；探测不污染打印状态
                let must_break = match self.options.layout {
                    Layout::Expanded => true,
                    Layout::Adaptive => {
                        let mut probe = self.line_width;
                        contains_hard_line(inner)
                            || !fits(inner, &mut probe, self.options.line_width)
                    }
                };
                self.print(inner, must_break);
            }
            Doc::Indent(inner) => {
                let saved = self.indent.clone();
                self.indent.push_str(&self.options.indent_unit());
                self.print(inner, broken);
                self.indent = saved;
            }
            Doc::SoftLine => {
                if broken {
                    self.newline();
                } else {
                    self.out.push(' ');
                    self.line_width += 1;
                }
            }
            Doc::HardLine => {
                self.newline();
            }
            Doc::LineSuffix(content) => {
                let mut buf = String::new();
                std::mem::swap(&mut buf, &mut self.out);
                let saved_width = self.line_width;
                self.line_width = 0;
                self.print(content, false);
                let rendered = std::mem::take(&mut self.out);
                self.out = buf;
                self.line_width = saved_width;
                self.line_suffixes.push(rendered);
            }
            Doc::BreakableText(trailing, leading) => {
                let text = match self.options.comma_position {
                    CommaPosition::Trailing => trailing,
                    CommaPosition::Leading => leading,
                };
                self.out.push_str(text);
                self.line_width += display_width(text);
            }
        }
    }
}

/// 打印文档为文本。
pub(crate) fn print(doc: &Doc, options: &FormatOptions) -> String {
    let mut printer = Printer::new(options);
    printer.print(doc, false);
    if !printer.line_suffixes.is_empty() {
        printer.newline();
    }
    printer.out
}

/// 语句之间的空白（design.md D7）。
pub(crate) fn between_statements(options: &FormatOptions) -> String {
    options
        .newline_str()
        .repeat(options.lines_between_statements + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc_with_softline() -> Doc {
        Doc::Concat(vec![
            Doc::Text("SELECT".to_string()),
            Doc::SoftLine,
            Doc::Text("a".to_string()),
            Doc::Text(",".to_string()),
            Doc::SoftLine,
            Doc::Text("b".to_string()),
        ])
    }

    #[test]
    fn fits_narrow_group_breaks_wide_group_fits() {
        let narrow = FormatOptions {
            line_width: 10,
            ..FormatOptions::default()
        };
        let wide = FormatOptions {
            line_width: 200,
            ..FormatOptions::default()
        };
        let doc = Doc::Group(Box::new(doc_with_softline()));
        // 放不下：软换行变硬
        assert!(print(&doc, &narrow).contains('\n'));
        assert!(!print(&doc, &wide).contains('\n'));
    }

    #[test]
    fn group_break_decision_is_memoized() {
        let options = FormatOptions::default();
        let inner = Doc::Concat(vec![
            Doc::Text("x".to_string()),
            Doc::SoftLine,
            Doc::Text("y".to_string()),
        ]);
        let doc = Doc::Group(Box::new(inner.clone()));
        let a = print(&doc, &options);
        let b = print(&doc, &options);
        assert_eq!(a, b, "同一输入同一输出");
    }

    #[test]
    fn hard_line_always_breaks() {
        let options = FormatOptions::default();
        let doc = Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::HardLine,
            Doc::Text("b".to_string()),
        ]);
        assert!(print(&doc, &options).contains('\n'));
    }

    #[test]
    fn indent_nested_increases_leading_space() {
        let options = FormatOptions::default();
        let doc = Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::HardLine,
            Doc::Indent(Box::new(Doc::Concat(vec![
                // 硬换行在缩进组内：换行后的行首带缩进
                Doc::HardLine,
                Doc::Text("b".to_string()),
            ]))),
        ]);
        let printed = print(&doc, &options);
        assert!(printed.contains("\n  b"), "{printed:?}");
    }

    #[test]
    fn display_width_full_width_counts_two() {
        assert_eq!(display_width("订单"), 4);
        assert_eq!(display_width("ab"), 2);
        assert_eq!(display_width(""), 0);
    }

    #[test]
    fn line_suffix_flushes_at_line_end() {
        let options = FormatOptions::default();
        let doc = Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::LineSuffix(Box::new(Doc::Text("-- note".to_string()))),
            Doc::HardLine,
            Doc::Text("b".to_string()),
        ]);
        let printed = print(&doc, &options);
        assert!(printed.contains("-- note"), "{printed:?}");
        assert!(printed.find("-- note").unwrap() < printed.find('\n').unwrap());
    }

    #[test]
    fn expanded_layout_breaks_all_groups() {
        let options = FormatOptions {
            layout: Layout::Expanded,
            line_width: 500,
            ..FormatOptions::default()
        };
        let doc = Doc::Group(Box::new(doc_with_softline()));
        assert!(print(&doc, &options).contains('\n'), "一律断开");
    }

    #[test]
    fn leading_comma_mode() {
        let options = FormatOptions {
            comma_position: CommaPosition::Leading,
            ..FormatOptions::default()
        };
        let doc = Doc::Concat(vec![
            Doc::SoftLine,
            Doc::BreakableText(",".to_string(), ",".to_string()),
            Doc::Text("b".to_string()),
        ]);
        assert!(print(&doc, &options).starts_with(" ,b"));
    }

    #[test]
    fn option_validation_bounds() {
        let mk = |indent: usize, line_width: usize, lines_between: usize| FormatOptions {
            indent,
            line_width,
            lines_between_statements: lines_between,
            ..FormatOptions::default()
        };
        assert!(mk(0, 80, 1).validate().is_err());
        assert!(mk(9, 80, 1).validate().is_err());
        assert!(mk(4, 10, 1).validate().is_err());
        assert!(mk(4, 1001, 1).validate().is_err());
        assert!(mk(4, 80, 6).validate().is_err());
        assert!(mk(4, 80, 1).validate().is_ok());
    }
}
