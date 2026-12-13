//! DuckDB 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
//!
//! 初版范围：拒绝清单全部函数（side_effecting）+ 常用函数（pure / nondeterministic）。
//! 全量登记表按官方文档补全时扩展本文件；B 级方言来源标 docs_only（文档域）。

use crate::registry::{FunctionCategory, FunctionEntry, Registry};

/// 登记表版本：种子版。
pub static REGISTRY: Registry = Registry {
    version: "1.0.0",
    entries: &[
        FunctionEntry {
            name: "count",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "current_date",
            category: FunctionCategory::Nondeterministic,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "current_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "hour",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "minute",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "second",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "epoch",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "age",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "strftime",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "strptime",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "contains",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "len",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "repeat",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "instr",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "greatest",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "least",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "list_value",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "list_extract",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "list_concat",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "unnest",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "generate_series",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "range",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "map",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "struct_pack",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "json_extract",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "json_extract_string",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "json_array_length",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "json_type",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "regexp_matches",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sha256",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "hash",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "version",
            category: FunctionCategory::Nondeterministic,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "current_setting",
            category: FunctionCategory::Nondeterministic,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "bit_count",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "pi",
            category: FunctionCategory::Pure,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_csv",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_csv_auto",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_parquet",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_json",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_json_auto",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_json_objects",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_ndjson",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_ndjson_auto",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_text",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_blob",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "glob",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "getenv",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "query",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "query_table",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "postgres_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "postgres_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sqlite_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sqlite_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "mysql_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "mysql_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "parquet_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "parquet_metadata",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "sniff_csv",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "duckdb_secrets",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "duckdb_settings",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "iceberg_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "read_xlsx",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "azure_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
        FunctionEntry {
            name: "http_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:duckdb.org/docs/sql/functions/contents",
        },
    ],
};
