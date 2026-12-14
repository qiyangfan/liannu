//! Hive 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "unix_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "from_unixtime",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "hour",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "minute",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "second",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "datediff",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "date_add",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "date_sub",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "cast",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "size",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "array_contains",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "map_keys",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "map_values",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "split",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "sha",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "crc32",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "collect_list",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "collect_set",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "json_tuple",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "get_json_object",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "str_to_map",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "printf",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "isnull",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "isnotnull",
            category: FunctionCategory::Pure,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "reflect",
            category: FunctionCategory::SideEffecting,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "java_method",
            category: FunctionCategory::SideEffecting,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
        FunctionEntry {
            name: "java_udf",
            category: FunctionCategory::SideEffecting,
            source: "docs:cwiki.apache.org/confluence/display/Hive/LanguageManual+UDF",
        },
    ],
};
