//! MySQL 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "curdate",
            category: FunctionCategory::Nondeterministic,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "date",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "datediff",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "dayname",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "dayofweek",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "dayofyear",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "hour",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "minute",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "monthname",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "second",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "week",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "weekday",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "char_length",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "locate",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/string-functions.html",
        },
        FunctionEntry {
            name: "instr",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/string-functions.html",
        },
        FunctionEntry {
            name: "substring_index",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/string-functions.html",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ceiling",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "log2",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "log10",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "pi",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "greatest",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "least",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ifnull",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "cast",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_extract",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_unquote",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_contains",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_array",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_object",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_length",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "json_type",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sha1",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sha2",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "to_days",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "from_days",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "unix_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "from_unixtime",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "str_to_date",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "date_format",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "time_format",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "timestampadd",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "timestampdiff",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "inet_aton",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "inet_ntoa",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "isnull",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "bit_length",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ord",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "ascii",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "bin",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "hex",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "unhex",
            category: FunctionCategory::Pure,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "load_file",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "sleep",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "benchmark",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "get_lock",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "is_free_lock",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "is_used_lock",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "release_lock",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "release_all_locks",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "source_pos_wait",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "master_pos_wait",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
        FunctionEntry {
            name: "wait_for_executed_gtid_set",
            category: FunctionCategory::SideEffecting,
            source: "docs:dev.mysql.com/doc/refman/8.0/en/builtins.html",
        },
    ],
};
