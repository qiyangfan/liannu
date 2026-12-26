//! SQLite方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_LOWER_FOLD,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Sqlite,
    tier: Tier::Certified,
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
    // 标识符匹配语义（023 D1）：SQLite：关键词与标识符 ASCII 不区分大小写、引号不影响（官方 Keywords + 探针实测，023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_LOWER_FOLD,
        column: FOLD_LOWER_FOLD,
    },
    ident_quote: '"',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &["load_extension", "writefile", "readfile"],
        reserved_schemas: &[],
        reserved_table_prefixes: &[],
        reserved_table_names: &[
            "sqlite_master",
            "sqlite_schema",
            "sqlite_temp_master",
            "sqlite_temp_schema",
        ],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
