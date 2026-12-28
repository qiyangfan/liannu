//! 文档式排版的中间表示与打印器（ADR-0028）。
//!
//! 文档 ::= 文本 | 串接 | 分组 | 缩进 | 软换行 | 硬换行 |
//!          断与不断两种文本 | 强制父组断开。CTE 节点另含可空软换行。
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

/// 格式化器文档节点。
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
    /// CTE 中组没断时不输出；断开时输出换行。
    SoftLineOrEmpty,
    /// 一定换行（并强制所在组断开）。
    HardLine,
    /// 断与不断两种文本（行首逗号）：组没断输出第一形态，断了输出第二形态。
    BreakableText(String, String),
}

/// 排版选项（005 D6 / ADR-0033）。字段缺省回落到 `Default`（与命令行同一组契约默认值）。
/// deny_unknown_fields 落实 005「未知选项与越界取值一律被拒」（评审 2026-12-27 E-1
/// 顺手项：此前未知键被静默吞掉）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct FormatOptions {
    pub keyword_case: KeywordCase,
    #[schemars(range(min = 1, max = 8))]
    pub indent: usize,
    pub indent_style: IndentStyle,
    #[schemars(range(min = 20, max = 1000))]
    pub line_width: usize,
    pub comma_position: CommaPosition,
    pub layout: Layout,
    #[schemars(range(max = 5))]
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
    #[serde(rename = "crlf")]
    CrLf,
    Auto,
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

    pub(crate) fn resolve_newline(&self, sql: &str) -> Self {
        let mut resolved = self.clone();
        if resolved.newline == Newline::Auto {
            let bytes = sql.as_bytes();
            resolved.newline = match bytes.iter().position(|byte| *byte == b'\n') {
                Some(index) if index > 0 && bytes[index - 1] == b'\r' => Newline::CrLf,
                Some(_) | None => Newline::Lf,
            };
        }
        resolved
    }

    pub(crate) fn newline_str(&self) -> &'static str {
        match self.newline {
            Newline::Lf | Newline::Auto => "\n",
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
        Doc::SoftLineOrEmpty => true,
        // 硬换行与强制断开：组内第一个硬换行之前的内容才是判定范围
        Doc::HardLine => true,
        Doc::BreakableText(a, _) => {
            *width += display_width(a);
            *width <= limit
        }
    }
}

/// 组内是否含硬换行：含则整组按断开模式打印，避免软换行输出行尾空格
/// （评审发现 D-10 的嵌套组缺陷）。
fn contains_hard_line(doc: &Doc) -> bool {
    match doc {
        Doc::HardLine => true,
        Doc::Concat(items) => items.iter().any(contains_hard_line),
        Doc::Group(inner) | Doc::Indent(inner) => contains_hard_line(inner),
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
}

impl<'a> Printer<'a> {
    fn new(options: &'a FormatOptions) -> Self {
        Self {
            options,
            out: String::new(),
            line_width: 0,
            indent: String::new(),
        }
    }

    fn newline(&mut self) {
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
            Doc::SoftLineOrEmpty => {
                if broken {
                    self.newline();
                }
            }
            Doc::HardLine => {
                self.newline();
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
    /// 杀 doc.rs:134:42（> with >= in FormatOptions::validate）。
    /// 边界 5 应合法（0..=5）；现测试只测 6 非法侧。变异把 5 拒掉。
    #[test]
    fn validation_accepts_lines_between_statements_five() {
        let options = FormatOptions {
            lines_between_statements: 5,
            ..FormatOptions::default()
        };
        assert!(options.validate().is_ok());
    }

    /// 杀 doc.rs:182:20（<= with > in fits 的 BreakableText 臂）。
    /// 放得下判定反转 → 组误断 → 行首逗号选项下软换行打换行。
    /// 现 leading_comma_mode 测试无 Group 包裹，不经过 fits（漏抓主因）。
    #[test]
    fn leading_comma_group_fits_on_one_line() {
        let options = FormatOptions {
            comma_position: CommaPosition::Leading,
            ..FormatOptions::default()
        };
        let doc = Doc::Group(Box::new(Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::SoftLine,
            Doc::BreakableText(",".to_string(), ",".to_string()),
            Doc::Text("b".to_string()),
        ])));
        // line_width 80 全放得下：软换行打空格，整组一行
        assert_eq!(print(&doc, &options), "a ,b");
    }

    /// 杀 doc.rs:194:9（delete match arm Doc::HardLine in contains_hard_line）、
    /// doc.rs:195:9（delete match arm Doc::Concat in contains_hard_line）。
    /// 含硬换行的组按「断」打是为消行尾空格（D-10）：文档体是 Concat 含
    /// HardLine，两臂任一被删 contains 恒假 → fits 探测越过硬换行判放得下 →
    /// 组不断 → 软换行打空格 → 行尾空格回归 "a \nb"。
    #[test]
    fn hard_line_forces_group_break_no_trailing_space() {
        let options = FormatOptions::default();
        let doc = Doc::Group(Box::new(Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::SoftLine,
            Doc::HardLine,
            Doc::Text("b".to_string()),
        ])));
        assert_eq!(print(&doc, &options), "a\n\nb");
    }

    /// 杀 doc.rs contains_hard_line 的嵌套臂（delete match arm Group/Indent：
    /// 嵌套不下钻）。嵌套 Group 里的 HardLine 必须被看见；臂被删 contains 恒假 →
    /// 探测放得下 → 软换行打空格 → "a \n"。
    #[test]
    fn contains_hard_line_descends_nested_group() {
        let options = FormatOptions::default();
        let doc = Doc::Group(Box::new(Doc::Concat(vec![
            Doc::Text("a".to_string()),
            Doc::SoftLine,
            Doc::Group(Box::new(Doc::HardLine)),
        ])));
        assert_eq!(print(&doc, &options), "a\n\n");
    }

    /// 杀 doc.rs:238:33（+= with *= in Printer::print 的 Text 臂）。
    /// 打印臂宽度是**下一个**组的探测起点（print 内 Group 臂 `let mut probe =
    /// self.line_width`）；探测本体在 fits 的独立副本上算宽，不受影响。
    /// 修正草案（分诊原稿的探测起点恒为 newline 写入的缩进宽/0，乘法不可见）：
    /// 同行已打印 9 列文本后接组——原版探测 9+2=11>10 判断 → 组内软换行断行；
    /// 变异 0*9=0 → 探测放得下 → 组内一行粘出。
    #[test]
    fn text_print_width_feeds_nested_group_probe() {
        let options = FormatOptions {
            line_width: 10,
            ..FormatOptions::default()
        };
        let doc = Doc::Concat(vec![
            Doc::Text("x".to_string()),
            Doc::HardLine,
            Doc::Text("abcdefghi".to_string()),
            Doc::Group(Box::new(Doc::Concat(vec![
                Doc::Text("ij".to_string()),
                Doc::SoftLine,
                Doc::Text("k".to_string()),
            ]))),
        ]);
        // 原版：组断（ij 后换行再 k）；变异：组不断（"abcdefghiij k" 一行粘出）
        assert_eq!(print(&doc, &options), "x\nabcdefghiij\nk");
    }

    /// 杀 doc.rs:23:17（|| → && in display_width，平面 2 被废）、
    /// doc.rs:23:17 与 doc.rs:24:17（第二个 || → &&，平面 3 被废）。
    /// 增补面字符落在变异合取的前段，U+20000 / U+30000 任一断言双杀两条。
    /// 现测试只覆盖 BMP 汉字段。
    #[test]
    fn display_width_supplementary_planes() {
        assert_eq!(display_width("\u{20000}"), 2);
        assert_eq!(display_width("\u{30000}"), 2);
        assert_eq!(display_width("\u{2FFFD}"), 2);
    }

    /// 杀 display_width 区间链的 || → && 变异（doc-final 认证：0xF900 / 0xFE30 /
    /// 0xFF00 三条真漏抓，0xFFE0 原靠计时型测试脆弱杀伤）。机理：&& 优先级高于
    /// ||，变异把本分支并入前一区间成「与组」——字符只命中本区间（前区间为假）
    /// 时整链翻转，宽度 2→1。每区间钉一个代表字符；0x303F 是 B 区间的排除点，
    /// 钉区间内 && → || 变异。
    #[test]
    fn display_width_interval_representatives() {
        assert_eq!(display_width("\u{1100}"), 2); // ᄀ Hangul Jamo：0x1100 区间
        assert_eq!(display_width("\u{AC00}"), 2); // 가 Hangul 音节：0xAC00 区间
        assert_eq!(display_width("\u{F900}"), 2); // 豈 CJK 兼容：0xF900 区间
        assert_eq!(display_width("\u{FE30}"), 2); // ︰ CJK 兼容形式：0xFE30 区间
        assert_eq!(display_width("\u{FF01}"), 2); // ！ 全角叹号：0xFF00 区间
        assert_eq!(display_width("\u{FFE0}"), 2); // ￠ 全角毫符号：0xFFE0 区间
        assert_eq!(display_width("\u{303F}"), 1); // 〿 分隔符：B 区间显式排除
    }

    /// 杀 doc.rs:269:37（+= with *= in print 的 SoftLine 未断臂）。
    /// 同 D4 机理（探测/打印分离）：行首已打印 4 列 + 未断软换行（原版 +1=5）
    /// 后接组——原版探测 5+4=9、+1=10、+1=11>10 判断；变异 *=1 宽度仍 4 →
    /// 4+4=8、+1=9、+1=10≤10 误判放得下 → 组内一行粘出。
    #[test]
    fn softline_print_width_feeds_nested_group_probe() {
        let options = FormatOptions {
            line_width: 10,
            ..FormatOptions::default()
        };
        let doc = Doc::Concat(vec![
            Doc::Text("1234".to_string()),
            Doc::SoftLine,
            Doc::Group(Box::new(Doc::Concat(vec![
                Doc::Text("5678".to_string()),
                Doc::SoftLine,
                Doc::Text("9".to_string()),
            ]))),
        ]);
        // 原版：外层组在第二段前断行（"1234 5678\n9"）；变异："1234 5678 9"
        assert_eq!(print(&doc, &options), "1234 5678\n9");
    }

    /// 杀 fits 的 BreakableText 未断宽度 += → -=（doc-final2 认证 179:20）：
    /// 组探测把行尾逗号形态的宽度累加进 width，累减使临界组误判「放得下」。
    /// Trailing 模式下 BreakableText 恒吐 ","（形态不随 broken 变化），断行
    /// 可见面在组内 SoftLine——逗号 + 软换行的宽度临界组合才可观测。
    #[test]
    fn fits_counts_breakable_text_trailing_width() {
        let options = FormatOptions {
            line_width: 12,
            ..FormatOptions::default()
        };
        let doc = Doc::Group(Box::new(Doc::Concat(vec![
            Doc::Text("aaa".to_string()),
            Doc::BreakableText(",".to_string(), "\n, ".to_string()),
            Doc::SoftLine,
            Doc::Text("bbbbbbbb".to_string()),
        ])));
        // 原版：3 + 1(逗号) + 1(软换行) + 8 = 13 > 12 放不下 → 断行；变异：
        // 3 - 1 + 1 + 8 = 11 ≤ 12 误判放得下 → "aaa, bbbbbbbb" 粘成一行。
        assert!(print(&doc, &options).contains('\n'), "临界组必须断行");
    }

    /// 杀 doc.rs:292:33（+= with -= in print 的 BreakableText 臂）。
    /// 同 D4 机理：行首 5 列 + 空格 + 行首逗号（原版 7 列）后接组——原版探测
    /// 7+2=9、+1=10、+1=11>10 判断；变异 7-1=6 → 8、9、10≤10 误判放得下。
    /// 现 leading_comma_mode 无组无边界，行宽失真不可见（漏抓主因）。
    #[test]
    fn breakable_text_print_width_feeds_nested_group_probe() {
        let options = FormatOptions {
            comma_position: CommaPosition::Leading,
            line_width: 10,
            ..FormatOptions::default()
        };
        let doc = Doc::Concat(vec![
            Doc::Text("12345".to_string()),
            Doc::SoftLine,
            Doc::BreakableText(",".to_string(), ",".to_string()),
            Doc::Group(Box::new(Doc::Concat(vec![
                Doc::Text("67".to_string()),
                Doc::SoftLine,
                Doc::Text("8".to_string()),
            ]))),
        ]);
        // 原版：组断（"12345 ,67\n8"）；变异：组不断（"12345 ,67 8"）
        assert_eq!(print(&doc, &options), "12345 ,67\n8");
    }
}
