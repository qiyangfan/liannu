//! ClickHouse方言包（实验档）。
//!
//! 默认清单为初版（取自立项实测「只认只读拦不住」的调用），002 逐条对照官方文档核实补全。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Clickhouse,
    tier: Tier::Experimental,
    lex: LexProfile {
        hash_line_comment: true,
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
    ident_quote: '`',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "clusterallreplicas",
            "remotesecure",
            "s3cluster",
            "sleepeachrow",
            "file",
            "url",
            "s3",
            "hdfs",
            "mysql",
            "postgresql",
            "remote",
            "cluster",
            "jdbc",
            "odbc",
            "mongodb",
            "redis",
            "kafka",
            "rabbitmq",
            "executable",
            "sleep",
        ],
        reserved_schemas: &["system", "information_schema"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
};
