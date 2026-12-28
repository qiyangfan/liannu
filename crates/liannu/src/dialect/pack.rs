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
    /// 一律按原文；当前除 PostgreSQL 外的已登记方言均采用此口径。
    Exact,
}

/// 未引号标识符的匹配方向（023 D1）。方向是官方证据的一部分（Oracle/Snowflake
/// 折**大写**，其余折叠方言折小写）；两类折叠在「相等性判定」上等价，方向为
/// 证据保真与将来按方向归一名留位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnquotedMode {
    /// 折小写比较（PostgreSQL、SQLite 族、MySQL 列类）。
    FoldLower,
    /// 折大写比较（Oracle、Snowflake）。
    FoldUpper,
    /// 精确比较（ClickHouse、BigQuery 表类）。
    Exact,
}

/// 带引号标识符的匹配（023 D1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuotedMode {
    /// 引号也折叠（SQLite 族；BigQuery/MySQL 列类）。
    Fold,
    /// 引号精确（PostgreSQL/Oracle/Snowflake；ClickHouse；BigQuery 表类）。
    Exact,
}

/// 一类对象的匹配模式：未引号轴与引号轴独立声明（023 D1）。非法状态不可
/// 表示——两轴各自是封闭枚举，不存在需要拒绝的组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchMode {
    pub unquoted: UnquotedMode,
    pub quoted: QuotedMode,
}

/// 按对象类声明的标识符匹配语义（023 D1）：表类含表/CTE/别名，列类单独——
/// 官方证据里类内分裂明摆着（BigQuery 表精确而列折叠；MySQL 列永远折叠、
/// 表随部署）。逐方言登记与官方依据见各 data 文件与 023 变更 research.md。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentifierMatching {
    pub table: MatchMode,
    pub column: MatchMode,
}

impl IdentifierMatching {
    /// 目录策略覆盖（023 D2）：调用方声明 `case_sensitive` 时两轴取精确（更严格者）。
    /// 引擎拿不到部署真相（MySQL lctn、SQL Server 排序规则、Snowflake 会话开关），
    /// 向精确收是保守方向——宁可判「找不到」，不误判存在；策略关闭时方言事实原样生效。
    pub fn with_policy_stricter(self, case_sensitive: bool) -> IdentifierMatching {
        if case_sensitive {
            IdentifierMatching {
                table: EXACT_EXACT,
                column: EXACT_EXACT,
            }
        } else {
            self
        }
    }

    /// 表类口径（CTE 与别名跟随表类）。
    pub fn table_mode(self) -> MatchMode {
        self.table
    }

    /// 列类口径。
    pub fn column_mode(self) -> MatchMode {
        self.column
    }
}

/// 按定义与引用各自的词法形式归一，再作精确比较。
pub(crate) fn identifier_matches(
    definition: &str,
    definition_quoted: bool,
    reference: &str,
    reference_quoted: bool,
    mode: MatchMode,
) -> bool {
    identifier_key(definition, definition_quoted, mode)
        == identifier_key(reference, reference_quoted, mode)
}

pub(crate) fn identifier_key(text: &str, quoted: bool, mode: MatchMode) -> String {
    if quoted {
        match mode.quoted {
            QuotedMode::Exact => text.to_string(),
            QuotedMode::Fold => text.to_ascii_lowercase(),
        }
    } else {
        match mode.unquoted {
            UnquotedMode::Exact => text.to_string(),
            UnquotedMode::FoldLower => text.to_ascii_lowercase(),
            UnquotedMode::FoldUpper => text.to_ascii_uppercase(),
        }
    }
}

/// 登记处简写：未引号折小写、引号也折叠（SQLite 族七方言）。
pub(crate) const FOLD_LOWER_FOLD: MatchMode = MatchMode {
    unquoted: UnquotedMode::FoldLower,
    quoted: QuotedMode::Fold,
};
/// 登记处简写：未引号折小写、引号精确（PostgreSQL）。
pub(crate) const FOLD_LOWER_EXACT: MatchMode = MatchMode {
    unquoted: UnquotedMode::FoldLower,
    quoted: QuotedMode::Exact,
};
/// 登记处简写：未引号折大写、引号精确（Oracle、Snowflake）。
pub(crate) const FOLD_UPPER_EXACT: MatchMode = MatchMode {
    unquoted: UnquotedMode::FoldUpper,
    quoted: QuotedMode::Exact,
};
/// 登记处简写：全精确（ClickHouse；BigQuery 表类）。
pub(crate) const EXACT_EXACT: MatchMode = MatchMode {
    unquoted: UnquotedMode::Exact,
    quoted: QuotedMode::Exact,
};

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
    /// 标识符匹配语义（023 D1）：表类/列类两口径，名称解析、目录表匹配、画像
    /// CTE 判定共用此事实；目录的 case_sensitive 策略按更严格者覆盖（D2）。
    pub identifier_matching: IdentifierMatching,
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
    /// 客户端 `DELIMITER` 指令是该方言语法的一部分（MySQL 系）：lint 预处理
    /// 按它切分语句；其余方言遇到该指令只出提示、不改变切分。
    pub client_delimiter_directive: bool,
    /// 该方言支持数据修改语句带 LIMIT（MySQL 形态）：PERF.012 只在此类
    /// 方言上判定，其他方言解析器不会建成该形态。
    pub dml_limit_supported: bool,
}

impl DialectPack {
    pub fn is_certified(&self) -> bool {
        self.tier == Tier::Certified
    }
}

#[cfg(test)]
mod identifier_matching_tests {
    use super::*;

    #[test]
    fn postgres_normalizes_each_identifier_form_independently() {
        assert!(identifier_matches(
            "foo",
            false,
            "FOO",
            false,
            FOLD_LOWER_EXACT
        ));
        assert!(identifier_matches(
            "foo",
            false,
            "foo",
            true,
            FOLD_LOWER_EXACT
        ));
        assert!(!identifier_matches(
            "foo",
            false,
            "FOO",
            true,
            FOLD_LOWER_EXACT
        ));
        assert!(!identifier_matches(
            "FOO",
            true,
            "FOO",
            false,
            FOLD_LOWER_EXACT
        ));
        assert!(identifier_matches(
            "FOO",
            false,
            "foo",
            true,
            FOLD_LOWER_EXACT
        ));
    }

    /// 023 D2：策略覆盖单向收紧——声明 case_sensitive 时两轴变精确，
    /// 未声明时方言事实原样生效（四类登记简写全量断言）。
    #[test]
    fn policy_composition_is_strictening_only() {
        let facts = [
            FOLD_LOWER_FOLD,
            FOLD_LOWER_EXACT,
            FOLD_UPPER_EXACT,
            EXACT_EXACT,
        ];
        for fact in facts {
            let im = IdentifierMatching {
                table: fact,
                column: fact,
            };
            assert_eq!(im.with_policy_stricter(false), im, "策略关闭不动事实");
            let strict = im.with_policy_stricter(true);
            assert_eq!(
                strict,
                IdentifierMatching {
                    table: EXACT_EXACT,
                    column: EXACT_EXACT,
                },
                "策略 CS 两轴取精确"
            );
        }
    }

    /// 023 D1：方向是证据保真——两类折叠在相等性判定上等价（ASCII），
    /// exact 与折叠在大小写不同的输入上分离。
    #[test]
    fn fold_directions_agree_on_equality() {
        let same = ("emp", "EMP");
        let lower_fold = matches!(FOLD_LOWER_FOLD.unquoted, UnquotedMode::FoldLower);
        let upper_fold = matches!(FOLD_UPPER_EXACT.unquoted, UnquotedMode::FoldUpper);
        assert!(lower_fold && upper_fold);
        // 折小写：eq_ignore_ascii_case；折大写：双方折大写——同一对输入同判
        assert!(same.0.eq_ignore_ascii_case(same.1));
        assert_eq!(same.0.to_ascii_uppercase(), same.1.to_ascii_uppercase());
        // exact 不折：非全等不命中
        assert_ne!(EXACT_EXACT.unquoted, UnquotedMode::FoldLower);
        assert!(same.0 != same.1);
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

#[cfg(test)]
mod is_certified_tests {
    use super::*;

    #[test]
    fn every_registered_pack_is_certified() {
        // 杀 dialect/pack.rs:205:9（is_certified → false）与 205:19（`==` → `!=`）：
        // 002 起登记表 14 方言全 certified ⟹ `!=` 变异 ≡ false，两条变异体一条
        // 测试。钉住「一律 certified」的登记事实。
        for d in Dialect::all() {
            assert!(d.pack().is_certified(), "{} 应为 certified", d.name());
        }
    }

    #[test]
    fn experimental_pack_is_not_certified() {
        // 杀 dialect/pack.rs:205:9（is_certified → true）：需要非 certified 包才能
        // 与上一条区分。DialectPack 无 Clone/Default，11 字段手工构造（字段值对
        // 本谓词无关，只 tier 参与）。团队若认定 Experimental 按 011 弃用政策
        // 永不落包，可整体删除本条（夜批登记）。
        let pack = DialectPack {
            dialect: Dialect::Mysql,
            tier: Tier::Experimental,
            lex: LexProfile {
                hash_line_comment: false,
                dash_dash_needs_space: false,
                nested_block_comments: false,
                exec_comments_count_code: false,
                backslash_escapes: false,
                backtick_region: false,
                bracket_region: false,
                dollar_regions: false,
                oracle_q_quote: false,
            },
            name_case: NameCase::Exact,
            identifier_matching: IdentifierMatching {
                table: MatchMode {
                    unquoted: UnquotedMode::Exact,
                    quoted: QuotedMode::Exact,
                },
                column: MatchMode {
                    unquoted: UnquotedMode::Exact,
                    quoted: QuotedMode::Exact,
                },
            },
            ident_quote: '"',
            placeholders: &[],
            defaults: Defaults {
                forbidden_functions: &[],
                reserved_schemas: &[],
                reserved_table_prefixes: &[],
                reserved_table_names: &[],
            },
            sequence_pseudo_columns: &[],
            remote_marker: false,
            lock_hints: false,
            client_delimiter_directive: false,
            dml_limit_supported: false,
        };
        assert!(!pack.is_certified());
    }
}
