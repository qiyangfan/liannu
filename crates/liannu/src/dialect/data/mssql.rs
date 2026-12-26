//! SQL Server方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_LOWER_FOLD,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Mssql,
    tier: Tier::Certified,
    lex: LexProfile {
        hash_line_comment: false,
        dash_dash_needs_space: false,
        nested_block_comments: false,
        exec_comments_count_code: false,
        backslash_escapes: false,
        backtick_region: false,
        bracket_region: true,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    // 标识符匹配语义（023 D1）：SQL Server：排序规则决定大小写；默认 CI 登记折叠，CS 排序规则部署由目录 case_sensitive 策略覆盖（官方 Database Identifiers，023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_LOWER_FOLD,
        column: FOLD_LOWER_FOLD,
    },
    ident_quote: '"',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "openrowset",
            "openquery",
            "opendatasource",
            "openxml",
            "xp_cmdshell",
        ],
        reserved_schemas: &["sys", "information_schema"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: true,
    client_delimiter_directive: false,
    dml_limit_supported: false,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
