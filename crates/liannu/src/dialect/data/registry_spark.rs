//! Spark 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "date_format",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "datediff",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "date_add",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "hour",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "minute",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "second",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "cast",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "size",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "array_contains",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "split",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "sha1",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "sha2",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "collect_list",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "collect_set",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "get_json_object",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "json_tuple",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "explode",
            category: FunctionCategory::Pure,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "monotonically_increasing_id",
            category: FunctionCategory::Nondeterministic,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "version",
            category: FunctionCategory::Nondeterministic,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "reflect",
            category: FunctionCategory::SideEffecting,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
        FunctionEntry {
            name: "java_method",
            category: FunctionCategory::SideEffecting,
            source: "docs:spark.apache.org/docs/latest/sql-ref-functions.html",
        },
    ],
};
