//! Snowflake方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_UPPER_EXACT,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Snowflake,
    tier: Tier::Certified,
    lex: LexProfile {
        hash_line_comment: false,
        dash_dash_needs_space: false,
        nested_block_comments: false,
        exec_comments_count_code: false,
        backslash_escapes: true,
        backtick_region: false,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    // 标识符匹配语义（023 D1）：Snowflake：未引号按大写解析、带引号保留原文（默认 QUOTED_IDENTIFIERS_IGNORE_CASE=FALSE；会话开关由目录策略覆盖，023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_UPPER_EXACT,
        column: FOLD_UPPER_EXACT,
    },
    ident_quote: '"',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "nextval",
            "get",
            "put",
            "list",
            "remove",
            "system$*",
            "result_scan",
        ],
        reserved_schemas: &["account_usage", "information_schema"],
        reserved_table_prefixes: &["@"],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &["nextval", "currval"],
    remote_marker: false,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
