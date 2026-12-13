//! BigQuery 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "date",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "datetime",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "timestamp",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "date_add",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "date_sub",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "date_diff",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "timestamp_add",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "timestamp_diff",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "format_date",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "parse_date",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "split",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "json_value",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "json_query",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "array_length",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "array_to_string",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "string_agg",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "sha1",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "sha256",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "safe_cast",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "safe_divide",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "regexp_extract",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "sleep",
            category: FunctionCategory::SideEffecting,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
        FunctionEntry {
            name: "external_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:cloud.google.com/bigquery/docs/reference/standard-sql/functions",
        },
    ],
};
