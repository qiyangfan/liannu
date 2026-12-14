//! SQL Server 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "dateadd",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "datediff",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "datepart",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "datename",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "convert",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "cast",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "left",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "right",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "len",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "charindex",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "patindex",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "stuff",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "ceiling",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "square",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "log10",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "pi",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "isnull",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "iif",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "choose",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "ntile",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "newid",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "newsequentialid",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "host_name",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "app_name",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "current_user",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "schema_name",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "object_name",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "object_id",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "db_name",
            category: FunctionCategory::Nondeterministic,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "quotename",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "format",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "string_agg",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "string_split",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "translate",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "openrowset",
            category: FunctionCategory::SideEffecting,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "openquery",
            category: FunctionCategory::SideEffecting,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "opendatasource",
            category: FunctionCategory::SideEffecting,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "openxml",
            category: FunctionCategory::SideEffecting,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
        FunctionEntry {
            name: "xp_cmdshell",
            category: FunctionCategory::SideEffecting,
            source: "docs:learn.microsoft.com/sql/t-sql/functions",
        },
    ],
};
