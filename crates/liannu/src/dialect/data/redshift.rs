//! Redshift方言包（实验档）。
//!
//! 默认清单为初版（取自立项实测「只认只读拦不住」的调用），002 逐条对照官方文档核实补全。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Redshift,
    tier: Tier::Experimental,
    lex: LexProfile {
        hash_line_comment: false,
        dash_dash_needs_space: false,
        nested_block_comments: true,
        exec_comments_count_code: false,
        backslash_escapes: false,
        backtick_region: false,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    ident_quote: '"',
    placeholders: &[":name", "$1", "?"],
    defaults: Defaults {
        forbidden_functions: &["pg_terminate_backend", "pg_cancel_backend", "pg_sleep"],
        reserved_schemas: &["pg_catalog", "information_schema"],
        reserved_table_prefixes: &["stl_", "svv_"],
        reserved_table_names: &[],
    },
};
