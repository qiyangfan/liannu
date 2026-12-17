//! 方言包的数据结构（code-design 2.2）。
//!
//! 方言包只有数据与纯函数，连语法树都不认识；规则代码里出现方言分支即违规。

use super::{Dialect, Tier};

/// 括号预扫描用的词法轮廓（第一层防护）。
///
/// 预扫描即使有偏差，后果也只是误拦或改由后两层拦截，判定的正确性不依赖它
/// （design.md D5）。区域字段指「该字符起头的区域在计数时整体跳过」。
#[derive(Debug, Clone, Copy)]
pub struct LexProfile {
    /// `#` 起行注释（MySQL、DuckDB、ClickHouse）。
    pub hash_line_comment: bool,
    /// `--` 须后跟空白才算注释（MySQL）。
    pub dash_dash_needs_space: bool,
    /// 块注释可嵌套（PostgreSQL）。
    pub nested_block_comments: bool,
    /// `/*! … */` 可执行注释按代码计数（MySQL）。
    pub exec_comments_count_code: bool,
    /// 单引号字符串内的反斜杠转义。
    pub backslash_escapes: bool,
    /// 反引号区域（MySQL、ClickHouse、BigQuery、Hive、Spark、Databricks、DuckDB）。
    pub backtick_region: bool,
    /// 方括号区域（SQL Server）。
    pub bracket_region: bool,
    /// dollar 引用区域 `$tag$…$tag$`（PostgreSQL）。
    pub dollar_regions: bool,
    /// Oracle 的 `q'[…]'` 引用。
    pub oracle_q_quote: bool,
}

/// 名字比较语义，只用于「允许清单」。拒绝清单一律折叠小写，不走这里（design.md D5）。
#[derive(Debug, Clone, Copy)]
pub enum NameCase {
    /// 未加引号的名字折叠小写（与服务端一致），加引号的按原文——PostgreSQL。
    FoldUnquoted,
    /// 一律按原文——MySQL 与实验档。
    Exact,
}

/// 允许清单用的键。策略清单本身永不折叠，所以大小写不同的策略成员天然只能匹配加引号的名。
/// 折叠是 ASCII 折叠（KP-05）：Unicode 折叠会让 İ(U+0130，展开两字符)、
/// K(U+212A 开尔文符号，折成 k) 等别名撞键；成员侧与查键侧必须同法折叠，
/// 否则清单条目失配成死条目。
pub fn allow_key(name_case: NameCase, text: &str, quoted: bool) -> String {
    match (name_case, quoted) {
        (NameCase::FoldUnquoted, false) => text.to_ascii_lowercase(),
        _ => text.to_string(),
    }
}

/// 方言通用默认清单的三类（红线 6）：有副作用的函数、系统 schema、系统表。
/// 认证档逐条对照官方文档核实；实验档为初版，标明待 002 逐条核实。
#[derive(Debug, Clone, Copy)]
pub struct Defaults {
    pub forbidden_functions: &'static [&'static str],
    pub reserved_schemas: &'static [&'static str],
    /// 保留表前缀（系统表；PostgreSQL 的 `pg_`、Oracle 的 `dba_`、`v$` 等）。
    pub reserved_table_prefixes: &'static [&'static str],
    /// 保留表精确名（SQLite 的 `sqlite_master` 等）。
    pub reserved_table_names: &'static [&'static str],
}

/// 方言包：档位、词法轮廓、名字比较、占位符形态、默认清单与方言事实。
#[derive(Debug)]
pub struct DialectPack {
    pub dialect: Dialect,
    pub tier: Tier,
    pub lex: LexProfile,
    pub name_case: NameCase,
    /// 该方言的标识符引用符（双引号 / 反引号）。
    pub ident_quote: char,
    /// 认得的占位符形态，只用于文档与语料；引擎不做事前替换（design.md D5）。
    pub placeholders: &'static [&'static str],
    pub defaults: Defaults,
    /// 序列伪列名（Oracle / Snowflake：`seq.NEXTVAL` 是伪列不是函数调用——
    /// 适配层把以这些名字结尾的复合标识符归一成同名函数调用，交给禁止函数规则）。
    pub sequence_pseudo_columns: &'static [&'static str],
    /// 远端引用标记（Oracle 的 `FROM t@dblink`：表名含 `@` 表示访问远端库，
    /// 由保留表规则拒绝）。
    pub remote_marker: bool,
    /// 表提示是锁提示（SQL Server 的 `WITH (UPDLOCK)`：命中由行锁规则拒绝）。
    pub lock_hints: bool,
}

impl DialectPack {
    pub fn is_certified(&self) -> bool {
        self.tier == Tier::Certified
    }
}

#[cfg(test)]
mod allow_key_tests {
    use super::*;

    /// KP-05 回归钉（2026-12-17）：折叠必须是 ASCII 折叠——Unicode 折叠会让
    /// 开尔文 K(U+212A) 撞普通 k、İ(U+0130) 展开成两字符（形式化反例见
    /// src/proofs.rs 与 /tmp/liannu-verify 证据对）。
    #[test]
    fn fold_unquoted_is_ascii_only() {
        assert_ne!(
            allow_key(NameCase::FoldUnquoted, "\u{212A}k", false),
            allow_key(NameCase::FoldUnquoted, "kk", false),
            "开尔文 K 不得与 k 撞键"
        );
        assert_ne!(
            allow_key(NameCase::FoldUnquoted, "\u{0130}i", false),
            allow_key(NameCase::FoldUnquoted, "ii", false),
            "İ 不得展开成 i̇ 两字符撞键"
        );
        assert_eq!(allow_key(NameCase::FoldUnquoted, "KaTe", false), "kate");
        assert_eq!(allow_key(NameCase::FoldUnquoted, "KaTe", true), "KaTe");
        assert_eq!(allow_key(NameCase::Exact, "KaTe", false), "KaTe");
    }
}
