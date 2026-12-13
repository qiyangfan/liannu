//! Snowflake 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "to_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "ifnull",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "nvl",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "nvl2",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "zeroifnull",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "iff",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "equal_null",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "array_size",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "array_contains",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "object_keys",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "json_extract_path_text",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "sha1",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "sha2",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "listagg",
            category: FunctionCategory::Pure,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "sysdate",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$cancel_all_queries",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$abort_session",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$abort_transaction",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$cancel_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$pipe_force_resume",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "system$wait",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "result_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "get",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "put",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "list",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "remove",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.snowflake.com/sql-reference/functions",
        },
    ],
};
