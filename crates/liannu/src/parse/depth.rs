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
    /// 判定顺序与解析器词法一致：先反斜杠转义、再加倍——顺序反了会让 `'\''`
    /// 把真闭合引号当加倍吞掉，括号深度漏报（评审发现 A-P2-4）。
    fn skip_quoted(&self, quote: char, allow_backslash: bool) -> usize {
        let n = self.chars.len();
        let mut j = self.i + 1;
        while j < n {
            if self.chars[j] == quote {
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
                if j + 1 < n && self.chars[j + 1] == quote {
                    // '' / "" / `` 加倍转义
                    j += 2;
                    continue;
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

    fn scan_oracle(sql: &str) -> ScanResult {
        scan(sql, Dialect::Oracle.pack().lex)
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
    fn mysql_backslash_quote_does_not_swallow_closer() {
        // 回归（评审发现 A-P2-4）：判定顺序与解析器词法一致——'\'' 的真闭合
        // 引号不再被加倍分支吞掉，其后的括号深度照常计入
        let sql = "SELECT '\\'', ((((1))))";
        assert_eq!(scan_mysql(sql).max_paren_depth, 4);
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
            .map(|stmt| {
                crate::adapt::build_model(stmt, crate::dialect::Dialect::Postgres.pack()).depth
            })
            .max()
            .expect("at least one statement");
        // query(root) > select(root) > table_factor(derived b) > query(sub) > select(sub)
        // > table_factor(derived a) > query(sub2) > select(sub2) > table_factor(a) = 9
        assert_eq!(d, 9);
    }

    // ── 变异测试补漏（夜批 2026-12-20）───────────────────────────────
    // B 类等价（76:29 析取同值、84:44 预扫描低估被第二层深度门兜底）与 C 类
    // 登记（84:28 结束位平移一格）见 docs/mutation-baseline.md，不写测试。

    #[test]
    fn mysql_backslash_run_parity_distinguishes_escape_from_close() {
        // 杀 46:27：skip_quoted 的 `k -= 1` → `k += 1`（后向游走数整段连续
        // 反斜杠变前向单步只数到 1——引号前只要有反斜杠，变异恒得奇数 1）。
        // raw 串实际字符序列：'a\\' = 引号 a 反斜杠 反斜杠 引号——引号前连续
        // 2 个反斜杠 = 偶数 = 真闭合。原版：字符串在下标 11 闭合，其后 `(1)`
        // 照常计入 → max=1；变异：视为转义吞掉闭引号与其后全部 → max=0。
        // 与既有 A-P2-4 回归（单反斜杠=奇数分支）互补：本条钉住偶数分支
        // 「数完整段再判奇偶」的语义。区分形态必须让结构括号出现在字符串
        // 之后（`SELECT ('a\\')` 不可区分：`(` 先入计，变异后深度仍为 1）。
        let sql = r"SELECT 'a\\' + (1)";
        assert_eq!(scan_mysql(sql).max_paren_depth, 1);
    }

    #[test]
    fn skip_quoted_backslash_run_counts_backwards_to_closing_quote() {
        // 杀 46:27（同上，直调 Scanner 钉闭合下标双保险）。raw 串实际字符
        // 序列：( ' a \ \ ' ) —— 开引号下标 8，闭引号下标 12；引号前连续 2 个
        // 反斜杠为偶数 → 真闭合，返回 12。变异（k += 1 前向）只数到 1 个 →
        // 奇数 → 视为转义一路吞到末尾，返回 n=14。原版 12 / 变异 14。
        let sql = r"SELECT ('a\\')";
        let chars: Vec<char> = sql.chars().collect();
        let s = Scanner {
            chars: &chars,
            lex: Dialect::Mysql.pack().lex,
            i: 8,
        };
        assert_eq!(s.skip_quoted('\'', true), 12);
    }

    #[test]
    fn postgres_dollar_tag_cannot_match_across_its_own_tail() {
        // 杀 81:34：hay 起点 `(j+1).min(n)` → `j.min(n)`（变异的 hay 多含开
        // tag 的尾 `$`，tag 可与开 tag 自身重叠匹配而提前闭合）。SQL =
        // SELECT $a$a$ + 33 层 `(` + $a$（开 tag 之后正文恰以 `a$` 起头，拼出
        // 变异 hay 的首窗 `$a$`）：原版正文首查只在尾部命中 → 整体吞掉 →
        // max=0；变异提前闭合 → 33 层括号按代码计数 → max=33（33>32 也意味着
        // 判定层 DEPTH_EXCEEDED vs 原版 PASS）。本条在扫描层钉死 0。
        let sql = format!("SELECT $a$a${}{}", "(".repeat(33), "$a$");
        assert_eq!(scan_postgres(&sql).max_paren_depth, 0);
    }

    // ── 变异测试补漏（夜批 2026-12-20 续）：q-quote / 反引号边界簇 ──────
    // （q 一律带 "SELECT " 前缀使 i=7）

    #[test]
    fn oracle_q_quote_lowercase_gate_still_opens_q_quote() {
        // 杀 123:14（首个 `!=` → `==`：变异后门只放走大写 Q，小写 q'[…]' 退化为
        // 普通单引号串）。原版：q-quote 吞 `can't` 全段 → `(1)` 计数 → depth 1；
        // 变异：`'[can` 成串、t] 成代码、`'` 再开未闭合串吞掉 `]' + (1)` → depth 0。
        // （Oracle lex backslash_escapes=false，裸 `'` 即闭合。）
        assert_eq!(scan_oracle("SELECT q'[can't]' + (1)").max_paren_depth, 1);
    }

    #[test]
    fn oracle_q_quote_brace_delimiter_closes_with_brace() {
        // 杀 133:13（删 `'{'` 臂 → 落 `c if !c.is_alphanumeric()` → close='{'，
        // 找 `{'` 找不到 `}'` 吞到尾）。原版 `}'` 闭合于 11，`(1)` 计数 → depth 1；
        // 变异吞全串 → 0。
        assert_eq!(scan_oracle("SELECT q'{a}' + (1)").max_paren_depth, 1);
    }

    #[test]
    fn oracle_q_quote_close_tag_found_by_offset_addition() {
        // 杀 139:28（`j = self.i + 3` → `self.i * 3`）：i=7 时 j=21 越过闭合 tag
        // （`]'` 闭于 11）与 n=18 → 跳过搜索直接返回 n-1 吞全串。原版 `(1)` 计数
        // → depth 1；变异 depth 0。
        assert_eq!(scan_oracle("SELECT q'[]' + (1)").max_paren_depth, 1);
    }

    #[test]
    fn mysql_backtick_scan_resumes_after_closing_quote() {
        // 杀 189:49（反引号臂 `skip_quoted + 1` → `* 1`）：s.i 停在闭合反引号
        // （下标 9）上，重进引号臂把「闭合反引号 → 串尾」整段当标识符吞掉。
        // 现有用例 `SELECT `(` FROM t` 之后无括号故幸存。原版 `+ (1)` 计数
        // → depth 1；变异吞掉 → 0。终止性：skip_quoted 最坏返回 n，s.i 单调前进。
        assert_eq!(scan_mysql("SELECT `a` + (1)").max_paren_depth, 1);
    }
}
