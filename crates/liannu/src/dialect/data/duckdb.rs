//! DuckDB方言包（实验档）。
//!
//! 默认清单为初版（取自立项实测「只认只读拦不住」的调用），002 逐条对照官方文档核实补全。

use crate::dialect::pack::{Defaults, DialectPack, LexProfile, NameCase};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Duckdb,
    tier: Tier::Experimental,
    lex: LexProfile {
        hash_line_comment: true,
        dash_dash_needs_space: false,
        nested_block_comments: false,
        exec_comments_count_code: false,
        backslash_escapes: false,
        backtick_region: true,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    ident_quote: '"',
    placeholders: &[":name", "$1", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "iceberg_scan",
            "read_xlsx",
            "azure_scan",
            "http_scan",
            "read_csv",
            "read_csv_auto",
            "read_parquet",
            "read_json",
            "read_json_auto",
            "read_json_objects",
            "read_ndjson",
            "read_ndjson_auto",
            "read_text",
            "read_blob",
            "glob",
            "getenv",
            "nextval",
            "query",
            "query_table",
            "postgres_scan",
            "postgres_query",
            "sqlite_scan",
            "sqlite_query",
            "mysql_scan",
            "mysql_query",
            "parquet_scan",
            "parquet_metadata",
            "sniff_csv",
            "duckdb_secrets",
            "duckdb_settings",
        ],
        reserved_schemas: &["information_schema", "pg_catalog"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
};
