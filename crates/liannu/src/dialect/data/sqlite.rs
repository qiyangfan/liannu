//! SQLite方言包（实验档）。
//!
//! 默认清单为初版（取自立项实测「只认只读拦不住」的调用），002 逐条对照官方文档核实补全。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Sqlite,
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
};
