//! Oracle 内置函数登记表（种子版，002 任务 2.4/2.5；来源均标 docs:）。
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
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "sum",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "avg",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "min",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "max",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "sysdate",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "systimestamp",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "to_char",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "to_date",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "to_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "to_timestamp",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "add_months",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "last_day",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "months_between",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "extract",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "concat",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "substr",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "lower",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "upper",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "length",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "trim",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "ltrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "rtrim",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "regexp_replace",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "round",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "ceil",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "floor",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "abs",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "sqrt",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "exp",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "ln",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "log",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "power",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "coalesce",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "nullif",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "nvl",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "nvl2",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "decode",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "row_number",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dense_rank",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "listagg",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "over",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "user",
            category: FunctionCategory::Nondeterministic,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "instr",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "lpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "rpad",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "translate",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dump",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "empty_blob",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "empty_clob",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "mod",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "remainder",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "sign",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "trunc",
            category: FunctionCategory::Pure,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "nextval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "currval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "setval",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "utl_http.request",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "utl_http.begin_request",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "utl_inaddr.get_host_address",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "utl_inaddr.get_host_name",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_xmlgen.getxml",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_java.runjava",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_java.grant_permission",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_scheduler.create_job",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_scheduler.run_job",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_sql.parse",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_sql.execute",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_lock.sleep",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "utl_file.get_line",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
        FunctionEntry {
            name: "dbms_application_info.set_module",
            category: FunctionCategory::SideEffecting,
            source: "docs:docs.oracle.com/en/database/oracle/oracle-database",
        },
    ],
};
