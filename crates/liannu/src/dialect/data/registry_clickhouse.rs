//! ClickHouse 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "any",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "anylast",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "uniq",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "uniqexact",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "uniqcombined",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "median",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "quantile",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "today",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "yesterday",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "todate",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "todatetime",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "toyear",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tomonth",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "todayofmonth",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tohour",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tominute",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tosecond",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "formatdatetime",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "parsedatetimebesteffort",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "toint",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tofloat",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "tostring",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "touuid",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "substring",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "lengthutf8",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "reverse",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "trimleft",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "trimright",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "replaceone",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "replaceall",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "multiif",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "arrayjoin",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "arraylength",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "arrayelement",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "has",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "indexof",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "jsonextractstring",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "splitbychar",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "splitbystring",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "md5",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "sha256",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "siphash64",
            category: FunctionCategory::Pure,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "version",
            category: FunctionCategory::Nondeterministic,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "uptime",
            category: FunctionCategory::Nondeterministic,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "hostname",
            category: FunctionCategory::Nondeterministic,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "currentuser",
            category: FunctionCategory::Nondeterministic,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "file",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "url",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "s3",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "hdfs",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "mysql",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "postgresql",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "remote",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "remotesecure",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "cluster",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "clusterallreplicas",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "jdbc",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "odbc",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "mongodb",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "redis",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "kafka",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "rabbitmq",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "executable",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "sleep",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "sleepeachrow",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
        FunctionEntry {
            name: "s3cluster",
            category: FunctionCategory::SideEffecting,
            source: "docs:clickhouse.com/docs/en/sql-reference/functions",
        },
    ],
};
