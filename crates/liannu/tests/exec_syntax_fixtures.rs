#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

//! 执行语法表的现场实例化夹具（027 任务 2.1/2.4；002 任务 4.2、006 任务
//! 4.1/4.2 的现场过裁判环节）。
//!
//! 对 14 种方言把执行语法表逐项实例化成可执行 SQL（行数限制 / 只读事务 /
//! 语句超时），落 `corpus/judges/inputs/exec-syntax.jsonl` 交官方裁判复核；
//! 同时为每个方言造一条**故意不合法**的对照写法（negative probe），裁判必须
//! 判它 invalid——「不合法写法使复核断言失败」的口径用例。
//!
//! postgres 的官方裁判在 Rust 侧（pg_query 18.1.0，随本测试直接复核）；sqlite
//! 的裁判是 `tests/referee_sqlite.rs`（rusqlite bundled）；其余七种走
//! `corpus/tools/exec_syntax_check.py` 的进程级适配器。没有官方裁判的方言
//! （oracle / snowflake / redshift / databricks / teradata）如实登记 no-judge。

use liannu::dialect::exec_syntax::{self, RowLimitForm};
use liannu::dialect::Dialect;
use serde_json::json;

/// 按行数限制形态实例化（原型：006 的计划装配落产品代码前，测试即原型）。
fn instantiate_row_limit(dialect: Dialect) -> Option<&'static str> {
    match exec_syntax::of(dialect).row_limit {
        RowLimitForm::Limit => Some("SELECT a FROM t LIMIT 10"),
        RowLimitForm::Top => Some("SELECT TOP 10 a FROM t"),
        RowLimitForm::FetchFirst => Some("SELECT a FROM t FETCH FIRST 10 ROWS ONLY"),
        RowLimitForm::Rownum | RowLimitForm::Unsupported => None,
    }
}

/// 每个方言一条故意不合法的对照写法（逐方言语法破坏点不同，避免误判）。
fn negative_probe(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Postgres | Dialect::Redshift => "SELECT FROM WHERE",
        Dialect::Mysql => "SELECT a FORM t",
        Dialect::Sqlite => "SELECT a FROM t GROUP",
        Dialect::Mssql => "SELECT TOP a FROM t BY",
        Dialect::Oracle => "SELECT a FROM t BY",
        Dialect::Clickhouse => "SELECT a FROM t WHERE",
        Dialect::Duckdb => "SELECT a FROM t WHERE WHERE",
        Dialect::Snowflake => "SELECT a FROM t WHERE WHERE",
        Dialect::Bigquery => "SELECT a FROM t WHERE WHERE",
        Dialect::Hive => "SELECT a FROM t WHERE WHERE",
        // Spark 的 WHERE 是非保留字（`WHERE WHERE` 能过解析）——换悬空投影
        Dialect::Spark => "SELECT a FROM t WHERE (",
        Dialect::Databricks => "SELECT a FROM t WHERE WHERE",
        Dialect::Teradata => "SELCT a FROM t",
    }
}

#[test]
fn exec_syntax_instantiation_fixtures() {
    let mut lines: Vec<String> = Vec::new();
    for dialect in Dialect::all() {
        let name = dialect.name();
        // 行数限制
        if let Some(sql) = instantiate_row_limit(*dialect) {
            lines.push(json_line(&format!("exec-{name}-row-limit"), name, sql));
        }
        // 只读事务
        if let Some(stmt) = exec_syntax::of(*dialect).readonly_txn {
            lines.push(json_line(&format!("exec-{name}-readonly"), name, stmt));
        }
        // 语句超时（模板填数：unit ms 填 5000，unit s 填 5）
        if let Some(timeout) = exec_syntax::of(*dialect).statement_timeout {
            let value = if timeout.unit == "s" { "5" } else { "5000" };
            let sql = timeout.statement.replace("{}", value);
            lines.push(json_line(&format!("exec-{name}-timeout"), name, &sql));
        }
        // 负向对照：裁判必须判 invalid
        lines.push(json_line(
            &format!("exec-{name}-negative"),
            name,
            negative_probe(*dialect),
        ));
    }
    // postgres 的官方裁判（pg_query）随本测试直接复核：正向全合法、负向必非法
    postgres_official_review(&lines);
    // sqlite 的官方裁判（rusqlite bundled，prepare 只预编译）同口径复核
    sqlite_official_review(&lines);
    // 写夹具（env 门控；重生成后人工甄别再入库）
    let rendered = lines.join("\n") + "\n";
    let frozen = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/judges/inputs/exec-syntax.jsonl");
    if std::env::var("LIANNU_GEN_EXEC_SYNTAX").is_ok() {
        std::fs::write(&frozen, rendered).expect("write fixtures");
        println!("wrote {}", frozen.display());
        return;
    }
    if let Ok(existing) = std::fs::read_to_string(&frozen) {
        assert_eq!(existing, rendered, "exec syntax fixtures drifted");
    }
}

/// postgres 现场复核（pg_query = PostgreSQL 18 官方解析器，只解析不执行）。
/// 同时复核模板本身的合法性：`SET LOCAL statement_timeout = 5000ms` 这类
/// 模板若产出非法 SQL，当场红——修的是方言数据，不是放宽断言。
fn postgres_official_review(lines: &[String]) {
    for line in lines {
        let rec: serde_json::Value = serde_json::from_str(line).expect("jsonl");
        if rec["dialect"] != "postgres" {
            continue;
        }
        let sql = rec["sql"].as_str().expect("sql");
        let valid = pg_query::parse(sql, pg_query::ParserOptions::default()).is_ok();
        let negative = rec["id"].as_str().expect("id").ends_with("negative");
        if negative {
            assert!(!valid, "postgres negative probe must be invalid: {sql}");
        } else {
            assert!(valid, "postgres instantiation must be valid: {sql}");
        }
    }
}

/// sqlite 现场复核（rusqlite bundled 的 ffi 层 sqlite3_prepare_v2，与
/// referee_sqlite.rs 同口径：prepare 失败即语法面非法）。
fn sqlite_official_review(lines: &[String]) {
    use rusqlite::ffi;
    use std::ffi::{CStr, CString};
    unsafe {
        let mut db: *mut ffi::sqlite3 = std::ptr::null_mut();
        let rc = ffi::sqlite3_open(c":memory:".as_ptr(), &mut db);
        assert_eq!(rc, ffi::SQLITE_OK, "open memory db");
        let ddl = c"CREATE TABLE t(a INT)";
        let mut errmsg: *mut std::os::raw::c_char = std::ptr::null_mut();
        let rc = ffi::sqlite3_exec(db, ddl.as_ptr(), None, std::ptr::null_mut(), &mut errmsg);
        assert_eq!(rc, ffi::SQLITE_OK, "schema: {}", {
            let msg = CStr::from_ptr(errmsg).to_string_lossy();
            let copy = msg.to_string();
            ffi::sqlite3_free(errmsg as *mut _);
            copy
        });
        for line in lines {
            let rec: serde_json::Value = serde_json::from_str(line).expect("jsonl");
            if rec["dialect"] != "sqlite" {
                continue;
            }
            let sql = rec["sql"].as_str().expect("sql");
            let csql = CString::new(sql).expect("no NUL in fixture sql");
            let mut stmt: *mut ffi::sqlite3_stmt = std::ptr::null_mut();
            let mut tail: *const std::os::raw::c_char = std::ptr::null();
            let rc = ffi::sqlite3_prepare_v2(db, csql.as_ptr(), -1, &mut stmt, &mut tail);
            if !stmt.is_null() {
                ffi::sqlite3_finalize(stmt);
            }
            let valid = rc == ffi::SQLITE_OK;
            let negative = rec["id"].as_str().expect("id").ends_with("negative");
            if negative {
                assert!(!valid, "sqlite negative probe must be invalid: {sql}");
            } else {
                assert!(valid, "sqlite instantiation must be valid: {sql}");
            }
        }
        ffi::sqlite3_close(db);
    }
}

fn json_line(id: &str, dialect: &str, sql: &str) -> String {
    serde_json::to_string(&json!({"id": id, "dialect": dialect, "sql": sql})).expect("serialize")
}
