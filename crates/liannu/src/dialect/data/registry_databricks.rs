//! Databricks 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "date_format",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "datediff",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "year",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "month",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "day",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "cast",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "size",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "split",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "sha2",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "collect_list",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "get_json_object",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "explode",
            category: FunctionCategory::Pure,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "uuid",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "reflect",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
        FunctionEntry {
            name: "java_method",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.databricks.com/sql/language-manual/functions",
        },
    ],
};
