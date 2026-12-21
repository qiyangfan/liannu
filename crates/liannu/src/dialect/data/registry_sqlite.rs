//! SQLite 内置函数登记表（部分目录；版本基线：3.51.0；官方文档核对：2026-12-19）。
//!
//! 正按核心、日期、聚合、数学、JSON、窗口目录整理；数学与百分位函数受编译选项约束。
//! 旧种子条目的目录级来源仍需逐条复核，不能据本表条数认定官方目录全覆盖。

use crate::registry::{FunctionCategory, FunctionEntry, Registry};

/// 登记表版本：种子版。
pub static REGISTRY: Registry = Registry {
    version: "1.0.0",
    entries: &[
        FunctionEntry {
            name: "count",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "total",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "instr",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "printf",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "hex",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "quote",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "char",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unicode",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "ifnull",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "iif",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "date",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "time",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "datetime",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "julianday",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unixepoch",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "strftime",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "current_date",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "current_time",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "current_timestamp",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "typeof",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "last_insert_rowid",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "random",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "log10",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "pi",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sin",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "cos",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "tan",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_extract",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_quote",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_array",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_object",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_type",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_valid",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_patch",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_group_array",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "json_group_object",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "load_extension",
            category: FunctionCategory::SideEffecting,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "writefile",
            category: FunctionCategory::SideEffecting,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "readfile",
            category: FunctionCategory::SideEffecting,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "changes",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "concat_ws",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "format",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "glob",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "if",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "like",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "likelihood",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "likely",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "octet_length",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "randomblob",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "soundex",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqlite_compileoption_get",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqlite_compileoption_used",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqlite_offset",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqlite_source_id",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "sqlite_version",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "total_changes",
            category: FunctionCategory::Nondeterministic,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unhex",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unistr",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unistr_quote",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "unlikely",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "zeroblob",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_corefunc.html",
        },
        FunctionEntry {
            name: "group_concat",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "median",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "percentile",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "percentile_cont",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "percentile_disc",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "string_agg",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_aggfunc.html",
        },
        FunctionEntry {
            name: "cume_dist",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "first_value",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "last_value",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "lead",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "lag",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "ntile",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "nth_value",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "percent_rank",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/windowfunctions.html",
        },
        FunctionEntry {
            name: "acos",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "acosh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "asin",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "asinh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "atan",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "atan2",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "atanh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "ceiling",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "cosh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "degrees",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "log2",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "pow",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "radians",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "sinh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "tanh",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_mathfunc.html",
        },
        FunctionEntry {
            name: "timediff",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/lang_datefunc.html",
        },
        FunctionEntry {
            name: "jsonb",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_array",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_array_insert",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_array_insert",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_error_position",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_extract",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_insert",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_object",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_patch",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_pretty",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_remove",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_remove",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_replace",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_replace",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_set",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_set",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_group_array",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_group_object",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_each",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "json_tree",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_each",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
        FunctionEntry {
            name: "jsonb_tree",
            category: FunctionCategory::Pure,
            source: "docs:sqlite.org/json1.html",
        },
    ],
};
