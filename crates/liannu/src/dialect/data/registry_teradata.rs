//! Teradata 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "to_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "add_months",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "last_day",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "next_day",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "months_between",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "oreplace",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "zeroifnull",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "nullifzero",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "nvl",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "case_n",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "sha",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "index",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "position",
            category: FunctionCategory::Pure,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "read_nos",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "read_external",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "exec_sql",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "set_session",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
        FunctionEntry {
            name: "setval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.teradata.com/sql-functions",
        },
    ],
};
