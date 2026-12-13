//! Oracle方言包（实验档）。
//!
//! 默认清单为初版（取自立项实测「只认只读拦不住」的调用），002 逐条对照官方文档核实补全。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Oracle,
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
        oracle_q_quote: true,
    },
    name_case: NameCase::Exact,
    ident_quote: '"',
    placeholders: &[":name"],
    defaults: Defaults {
        forbidden_functions: &[
            "dbms_lock.sleep",
            "utl_file.get_line",
            "dbms_application_info.set_module",
            "utl_http.request",
            "utl_inaddr.get_host_address",
            "utl_inaddr.get_host_name",
            "dbms_xmlgen.getxml",
        ],
        reserved_schemas: &["sys", "system"],
        reserved_table_prefixes: &["dba_", "v$"],
        reserved_table_names: &[],
    },
};
