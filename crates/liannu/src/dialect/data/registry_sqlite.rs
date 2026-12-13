//! SQLite 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
    ],
};
