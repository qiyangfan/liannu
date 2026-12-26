//! Redshift方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_LOWER_FOLD,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Redshift,
    tier: Tier::Certified,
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
    // 标识符匹配语义（023 D1）：Redshift：标准与带引号标识符一律折小写（enable_case_sensitive_identifier 由目录策略覆盖，023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_LOWER_FOLD,
        column: FOLD_LOWER_FOLD,
    },
    ident_quote: '"',
    placeholders: &[":name", "$1", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "pg_read_file",
            "pg_read_binary_file",
            "pg_ls_dir",
            "pg_terminate_backend",
            "pg_cancel_backend",
            "pg_reload_conf",
            "pg_sleep",
            "set_config",
            "nextval",
            "setval",
        ],
        reserved_schemas: &["pg_catalog", "pg_internal", "information_schema"],
        reserved_table_prefixes: &["stl_", "stv_", "svv_", "svl_"],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
};
