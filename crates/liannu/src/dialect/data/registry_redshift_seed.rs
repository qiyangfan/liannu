//! Redshift 内置函数登记表（种子版，B 级方言；来源 docs:）（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "date_trunc",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "date_part",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "to_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "ifnull",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "nvl",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "nvl2",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "zeroifnull",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "iff",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "equal_null",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "array_size",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "array_contains",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "object_keys",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "json_extract_path_text",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "regexp_substr",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "sha1",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "sha2",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "listagg",
            category: FunctionCategory::Pure,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "sysdate",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$cancel_all_queries",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$abort_session",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$abort_transaction",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$cancel_query",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$pipe_force_resume",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "system$wait",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "result_scan",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "get",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "put",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "list",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "remove",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.aws.amazon.com/redshift/latest/dg/c_SQL_functions.html",
        },
    ],
};
