//! MySQL方言包（认证档）。
//!
//! 认证档默认清单逐条对照官方文档核实，复核记录见 docs/dialect-defaults-review.md。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Mysql,
    tier: Tier::Certified,
    lex: LexProfile {
        hash_line_comment: true,
        dash_dash_needs_space: true,
        nested_block_comments: false,
        exec_comments_count_code: true,
        backslash_escapes: true,
        backtick_region: true,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    ident_quote: '`',
    placeholders: &[":name", "$1", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "load_file",
            "sleep",
            "benchmark",
            "get_lock",
            "is_free_lock",
            "is_used_lock",
            "release_lock",
            "release_all_locks",
            "source_pos_wait",
            "master_pos_wait",
            "wait_for_executed_gtid_set",
        ],
        reserved_schemas: &["mysql", "information_schema", "performance_schema", "sys"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: false,
};
