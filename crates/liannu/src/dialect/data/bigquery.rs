//! BigQuery方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, EXACT_EXACT, FOLD_LOWER_FOLD,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Bigquery,
    tier: Tier::Certified,
    lex: LexProfile {
        hash_line_comment: false,
        dash_dash_needs_space: false,
        nested_block_comments: false,
        exec_comments_count_code: false,
        backslash_escapes: true,
        backtick_region: true,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    // 标识符匹配语义（023 D1）：BigQuery：数据集/表名精确（is_case_insensitive 由目录策略覆盖）、列名折叠——类内分裂的登记样板（官方 Lexical: Case sensitivity，023 research.md）
    identifier_matching: IdentifierMatching {
        table: EXACT_EXACT,
        column: FOLD_LOWER_FOLD,
    },
    ident_quote: '`',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &["sleep", "external_query"],
        reserved_schemas: &["information_schema"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
