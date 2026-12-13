//! 括号深度预扫描与语法树深度（第一层与第四层防护；第 1 代 depth.rs 原样移植，
//! 词法轮廓按方言包扩展）。
//!
//! 预扫描是轻量词法状态机：按方言包的词法轮廓跳过字符串、引用名与注释，只对
//! 结构括号计数。偏差的后果只是误拦或改由后两层拦截，判定正确性不依赖它。

use crate::dialect::LexProfile;

/// 扫描一次得到的两样结果：最大括号深度、是否有内部空段。
#[derive(Debug, Clone, Copy, Default)]
pub struct ScanResult {
    pub max_paren_depth: usize,
    pub has_internal_empty_segment: bool,
}

struct Scanner<'a> {
    chars: &'a [char],
    lex: LexProfile,
    i: usize,
}

impl<'a> Scanner<'a> {
    fn peek(&self, off: usize) -> Option<char> {
        self.chars.get(self.i + off).copied()
    }

    fn current(&self) -> Option<char> {
        self.peek(0)
    }

    /// 跳过引号字符串/标识符，返回结束引号下标；未闭合返回末尾。
    /// `allow_backslash` 只用于单引号与双引号字符串（反引号标识符一律按加倍转义）。
    fn skip_quoted(&self, quote: char, allow_backslash: bool) -> usize {
        let n = self.chars.len();
        let mut j = self.i + 1;
        while j < n {
            if self.chars[j] == quote {
                if j + 1 < n && self.chars[j + 1] == quote {
                    // '' / "" / `` 加倍转义
                    j += 2;
                    continue;
                }
                if allow_backslash {
                    // 反斜杠转义：数引号前连续反斜杠的个数，奇数个则该引号被转义
                    let mut backslashes = 0usize;
                    let mut k = j;
                    while k > self.i && self.chars[k - 1] == '\\' {
                        backslashes += 1;
                        k -= 1;
                    }
                    if backslashes % 2 == 1 {
                        j += 1;
                        continue;
                    }
                }
                return j;
            }
            j += 1;
        }
        n
    }

    /// 跳过 dollar 引用，返回结束 tag 末字符下标；无有效 tag 返回 None（按普通字符单步）。
    fn skip_dollar_quote(&self) -> Option<usize> {
        let n = self.chars.len();
        let mut j = self.i + 1;
        while j < n && (self.chars[j].is_alphanumeric() || self.chars[j] == '_') {
            j += 1;
        }
        // tag 首字符禁数字：$1 是函数参数占位符，不是 dollar quote。
        // 无有效 tag 返回 Some(自身)：按普通字符单步；有效 tag 未闭合返回 None：终止扫描。
        let valid_tag = j < n
            && self.chars[j] == '$'
            && (j == self.i + 1 || !self.chars[self.i + 1].is_numeric());
        if !valid_tag {
            return Some(self.i);
        }
        let tag: &[char] = &self.chars[self.i..=j];
        let hay = &self.chars[(j + 1).min(n)..];
        hay.windows(tag.len())
            .position(|w| w == tag)
            .map(|p| j + 1 + p + tag.len() - 1)
    }

    /// 跳过 `/* … */`，返回闭合后的最后一个字符下标；未闭合返回末尾。
    fn skip_block_comment(&self) -> usize {
        let n = self.chars.len();
        let mut nest = 1usize;
        let mut j = self.i + 2;
        while j < n && nest > 0 {
            let two: [char; 2] = [
                self.chars[j],
                self.chars.get(j + 1).copied().unwrap_or('\0'),
            ];
            if self.lex.nested_block_comments && two == ['/', '*'] {
                nest += 1;
                j += 2;
            } else if two == ['*', '/'] {
                nest -= 1;
                j += 2;
            } else {
                j += 1;
            }
        }
        j.saturating_sub(1)
    }

    /// MySQL 可执行注释 `/*! … */`：解析器把内容当真 SQL 处理，这里让内容按代码计数。
    /// 返回内容起点下标（闭合 `*/` 之前的 `!` 与可选版本号之后）。
    fn is_exec_comment(&self) -> bool {
        self.lex.exec_comments_count_code
            && self.current() == Some('/')
            && self.peek(1) == Some('*')
            && self.peek(2) == Some('!')
    }

    /// Oracle `q'[…]'` 引用；返回闭合引号下标。
    fn skip_oracle_q_quote(&self) -> Option<usize> {
        // q 或 Q 后跟 ' 与开界符；闭合为「闭界符 '」
        let q = self.current()?;
        if q != 'q' && q != 'Q' {
            return None;
        }
        if self.peek(1) != Some('\'') {
            return None;
        }
        let open = self.peek(2)?;
        let close = match open {
            '[' => ']',
            '(' => ')',
            '{' => '}',
            '<' => '>',
            c if !c.is_alphanumeric() => c,
            _ => return None,
        };
        let n = self.chars.len();
        let mut j = self.i + 3;
        while j < n {
            if self.chars[j] == close && self.peek_at(j + 1) == Some('\'') {
                return Some(j + 1);
            }
            j += 1;
        }
        Some(n.saturating_sub(1))
    }

    fn peek_at(&self, idx: usize) -> Option<char> {
        self.chars.get(idx).copied()
    }
}

/// 单遍扫描：结构括号深度 + 分段内容标记（`;` 切分，引号/注释感知）。
/// MySQL 可执行注释的内容按代码计数（进入括号深度与段落内容）。
pub fn scan(sql: &str, lex: LexProfile) -> ScanResult {
    let chars: Vec<char> = sql.chars().collect();
    let n = chars.len();
    let mut s = Scanner {
        chars: &chars,
        lex,
        i: 0,
    };
    let mut depth: usize = 0;
    let mut max_depth: usize = 0;
    let mut segments: Vec<bool> = Vec::new();
    let mut cur_has_content = false;

    while s.i < n {
        let c = chars[s.i];
        match c {
            '(' => {
                depth += 1;
                max_depth = max_depth.max(depth);
                cur_has_content = true;
                s.i += 1;
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur_has_content = true;
                s.i += 1;
            }
            '\'' | '"' => {
                cur_has_content = true;
                s.i = s.skip_quoted(c, s.lex.backslash_escapes) + 1;
            }
            '`' if s.lex.backtick_region => {
                cur_has_content = true;
                s.i = s.skip_quoted('`', false) + 1;
            }
            '[' if s.lex.bracket_region => {
                cur_has_content = true;
                s.i = s.skip_quoted(']', false) + 1;
            }
            '$' if s.lex.dollar_regions => match s.skip_dollar_quote() {
                Some(end) => {
                    cur_has_content = true;
                    s.i = end + 1;
                }
                // 有效 tag 未闭合：终止扫描（未闭合 token 之后的括号语义不可判定）
                None => break,
            },
            'q' | 'Q' if s.lex.oracle_q_quote => {
                if let Some(end) = s.skip_oracle_q_quote() {
                    cur_has_content = true;
                    s.i = end + 1;
                } else {
                    cur_has_content = true;
                    s.i += 1;
                }
            }
            '-' if s.peek(1) == Some('-') => {
                // MySQL 的 -- 须后跟空白才算注释；否则是两个减号（递减运算）
                let is_comment = if s.lex.dash_dash_needs_space {
                    matches!(
                        s.peek(2),
                        Some(' ') | Some('\t') | Some('\n') | Some('\r') | None
                    )
                } else {
                    true
                };
                if is_comment {
                    match chars[s.i..].iter().position(|&c| c == '\n') {
                        Some(p) => s.i += p,
                        None => s.i = n,
                    }
                } else {
                    cur_has_content = true;
                    s.i += 1;
                }
            }
            '#' if s.lex.hash_line_comment => match chars[s.i..].iter().position(|&c| c == '\n') {
                Some(p) => s.i += p,
                None => s.i = n,
            },
            '/' if s.is_exec_comment() => {
                // 可执行注释：跳过 `/*!` 与可选版本号后，内容按代码继续扫描
                let mut j = s.i + 3;
                while j < n && (chars[j].is_ascii_digit() || chars[j] == '!') {
                    j += 1;
                }
                s.i = j;
                cur_has_content = true;
            }
            '/' if s.peek(1) == Some('*') => {
                s.i = s.skip_block_comment() + 1;
            }
            ';' => {
                segments.push(cur_has_content);
                cur_has_content = false;
                s.i += 1;
            }
            c if !c.is_whitespace() => {
                cur_has_content = true;
                s.i += 1;
            }
            _ => s.i += 1,
        }
    }
    segments.push(cur_has_content);
    // 仅容许一个末尾分号：末尾空段至多弹出一个，再多的空段即内部空段形态
    if segments.len() > 1 && !*segments.last().expect("always has one segment") {
        segments.pop();
    }

    ScanResult {
        max_paren_depth: max_depth,
        has_internal_empty_segment: segments.iter().any(|has| !*has),
    }
}

/// 语法树最大嵌套深度（解析期兜底：预扫描放行的括号外深链在此受控拒绝）。
/// 深度沿 Query / Select / TableFactor / Expr 四类节点的先序-后序配对计数。
pub fn ast_max_depth(stmt: &Statement) -> usize {
    use sqlparser::ast::{Query, Select, TableFactor, Visit, Visitor};

    struct DepthTracker {
        cur: usize,
        max: usize,
    }
    impl DepthTracker {
        fn enter(&mut self) {
            self.cur += 1;
            self.max = self.max.max(self.cur);
        }
        fn leave(&mut self) {
            self.cur = self.cur.saturating_sub(1);
        }
    }
    impl Visitor for DepthTracker {
        type Break = ();
        fn pre_visit_query(&mut self, _: &Query) -> std::ops::ControlFlow<()> {
            self.enter();
            std::ops::ControlFlow::Continue(())
        }
        fn post_visit_query(&mut self, _: &Query) -> std::ops::ControlFlow<()> {
            self.leave();
            std::ops::ControlFlow::Continue(())
        }
        fn pre_visit_select(&mut self, _: &Select) -> std::ops::ControlFlow<()> {
            self.enter();
            std::ops::ControlFlow::Continue(())
        }
        fn post_visit_select(&mut self, _: &Select) -> std::ops::ControlFlow<()> {
            self.leave();
            std::ops::ControlFlow::Continue(())
        }
        fn pre_visit_table_factor(&mut self, _: &TableFactor) -> std::ops::ControlFlow<()> {
            self.enter();
            std::ops::ControlFlow::Continue(())
        }
        fn post_visit_table_factor(&mut self, _: &TableFactor) -> std::ops::ControlFlow<()> {
            self.leave();
            std::ops::ControlFlow::Continue(())
        }
        fn pre_visit_expr(&mut self, _: &sqlparser::ast::Expr) -> std::ops::ControlFlow<()> {
            self.enter();
            std::ops::ControlFlow::Continue(())
        }
        fn post_visit_expr(&mut self, _: &sqlparser::ast::Expr) -> std::ops::ControlFlow<()> {
            self.leave();
            std::ops::ControlFlow::Continue(())
        }
    }
    let mut t = DepthTracker { cur: 0, max: 0 };
    let _ = stmt.visit(&mut t);
    t.max
}

use sqlparser::ast::Statement;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;

    fn scan_postgres(sql: &str) -> ScanResult {
        scan(sql, Dialect::Postgres.pack().lex)
    }

    fn scan_mysql(sql: &str) -> ScanResult {
        scan(sql, Dialect::Mysql.pack().lex)
    }

    #[test]
    fn basic_counts_structural_parens() {
        assert_eq!(scan_postgres("SELECT 1").max_paren_depth, 0);
        assert_eq!(scan_postgres("SELECT abs(1)").max_paren_depth, 1);
        assert_eq!(
            scan_postgres("SELECT * FROM (SELECT abs(1) FROM (SELECT 1) t) s").max_paren_depth,
            2
        );
    }

    #[test]
    fn skips_strings_comments_and_dollar_quotes() {
        // 引号内的括号不是结构括号
        assert_eq!(scan_postgres("SELECT '(' FROM t").max_paren_depth, 0);
        assert_eq!(scan_postgres("SELECT ')(' FROM t").max_paren_depth, 0);
        assert_eq!(scan_postgres("SELECT \"(\" FROM t").max_paren_depth, 0);
        assert_eq!(
            scan_postgres("SELECT 'it''s (nested' FROM t").max_paren_depth,
            0
        );
        // 注释内的括号不算
        assert_eq!(
            scan_postgres("SELECT 1 -- ( ( (\n, /* (( */ FROM t").max_paren_depth,
            0
        );
        // 嵌套块注释正确配对后才恢复计数
        assert_eq!(
            scan_postgres("SELECT 1 /* /* ( */ ( */ + (2)").max_paren_depth,
            1
        );
        // dollar 引用内的括号不算
        assert_eq!(
            scan_postgres("SELECT $fn$ ( ( ( $fn$ FROM t").max_paren_depth,
            0
        );
        // $1(非 dollar quote)不吞后续括号
        assert_eq!(scan_postgres("SELECT f($1, (2)) FROM t").max_paren_depth, 2);
        // $1$ 的 tag 以 digit 开头,PG 词法非 dollar quote
        assert_eq!(
            scan_postgres("SELECT f($1$, (3)) FROM t").max_paren_depth,
            2
        );
    }

    #[test]
    fn unclosed_tokens_stop_scan_with_current_max() {
        assert_eq!(scan_postgres("SELECT '(' FROM (t").max_paren_depth, 1);
        assert_eq!(scan_postgres("SELECT 1 /* ( ( (").max_paren_depth, 0);
        assert_eq!(scan_postgres("SELECT $fn$ ( ( (").max_paren_depth, 0);
    }

    #[test]
    fn paren_after_comment_is_counted() {
        assert_eq!(scan_postgres("SELECT 1 /*c*/) + (2").max_paren_depth, 1);
    }

    #[test]
    fn mysql_hash_comment_and_double_dash() {
        // 井号注释
        assert_eq!(scan_mysql("SELECT 1 # (( (\n + (2)").max_paren_depth, 1);
        // `--1` 不是注释（无空白），后续照常计数；`-- 1` 是注释
        assert_eq!(scan_mysql("SELECT 1 --1 + (2)").max_paren_depth, 1);
        assert_eq!(scan_mysql("SELECT 1 -- (( (\n + (2)").max_paren_depth, 1);
        // 反引号区域
        assert_eq!(scan_mysql("SELECT `(` FROM t").max_paren_depth, 0);
    }

    #[test]
    fn mysql_exec_comment_counts_as_code() {
        // 可执行注释里的内容按代码处理：分号切出两段，两段都有内容
        let r = scan_mysql("SELECT 1 /*! ; DROP TABLE t */");
        assert!(!r.has_internal_empty_segment);
        // 可执行注释里的字符串括号不计数
        assert_eq!(scan_mysql("SELECT /*! '(' */ 1").max_paren_depth, 0);
        // 普通注释里的括号不计数
        assert_eq!(scan_mysql("SELECT /* ( */ 1").max_paren_depth, 0);
    }

    #[test]
    fn internal_empty_segment_detection() {
        assert!(!scan_postgres("SELECT 1;").has_internal_empty_segment);
        assert!(scan_postgres("SELECT 1;;").has_internal_empty_segment);
        assert!(scan_postgres("").has_internal_empty_segment);
        assert!(scan_postgres("   /* comment only */ ").has_internal_empty_segment);
        assert!(!scan_postgres("SELECT 1; SELECT 2").has_internal_empty_segment);
        // 末尾分号在字符串里不算分段
        assert!(!scan_postgres("SELECT ';' FROM t").has_internal_empty_segment);
    }

    #[test]
    fn deep_nesting_reports_exceeding_depth() {
        let sql = format!(
            "{}{}",
            "FROM (".repeat(40),
            "t".to_string() + &")".repeat(40)
        );
        assert_eq!(scan_postgres(&sql).max_paren_depth, 40);
    }

    #[test]
    fn ast_depth_counts_query_select_factor_expr() {
        let parsed = sqlparser::parser::Parser::parse_sql(
            &sqlparser::dialect::PostgreSqlDialect {},
            "SELECT * FROM (SELECT * FROM (SELECT 1) a) b",
        )
        .expect("parses");
        let d = parsed
            .iter()
            .map(ast_max_depth)
            .max()
            .expect("at least one statement");
        // query(root) > select(root) > table_factor(derived b) > query(sub) > select(sub)
        // > table_factor(derived a) > query(sub2) > select(sub2) > table_factor(a) = 9
        assert_eq!(d, 9);
    }
}
