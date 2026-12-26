//! MySQL方言包（认证档）。
//!
//! 认证档默认清单逐条对照官方文档核实，复核记录见 docs/dialect-defaults-review.md。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_LOWER_FOLD,
};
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
    // 标识符匹配语义（023 D1）：MySQL：列/索引/例程等永不区分（官方 Identifier Case Sensitivity）；表类随 lower_case_table_names 部署事实（Linux 默认 =0 表名区分，Windows/macOS 常见 =1/2 不区分）——登记取折叠口径（对应 =1/2），=0 部署由目录 case_sensitive 策略覆盖（023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_LOWER_FOLD,
        column: FOLD_LOWER_FOLD,
    },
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
    client_delimiter_directive: true,
    dml_limit_supported: true,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
