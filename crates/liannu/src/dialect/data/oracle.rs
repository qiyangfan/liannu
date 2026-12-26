//! Oracle方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, FOLD_UPPER_EXACT,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Oracle,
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
        oracle_q_quote: true,
    },
    name_case: NameCase::Exact,
    // 标识符匹配语义（023 D1）：Oracle：未引号折大写、引号精确（官方 Database Object Names，023 research.md）
    identifier_matching: IdentifierMatching {
        table: FOLD_UPPER_EXACT,
        column: FOLD_UPPER_EXACT,
    },
    ident_quote: '"',
    placeholders: &[":name"],
    defaults: Defaults {
        forbidden_functions: &[
            "nextval",
            "currval",
            "setval",
            "utl_http.request",
            "utl_http.begin_request",
            "utl_inaddr.get_host_address",
            "utl_inaddr.get_host_name",
            "dbms_xmlgen.getxml",
            "dbms_java.runjava",
            "dbms_java.grant_permission",
            "dbms_scheduler.create_job",
            "dbms_scheduler.run_job",
            "dbms_sql.parse",
            "dbms_sql.execute",
            "dbms_lock.sleep",
            "utl_file.get_line",
            "dbms_application_info.set_module",
        ],
        reserved_schemas: &["sys", "system"],
        reserved_table_prefixes: &["dba_", "v$", "user_", "all_"],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &["nextval", "currval", "setval"],
    remote_marker: true,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
};
