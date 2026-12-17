//! SQLite 官方裁判（002 任务 3.2）：rusqlite 的 bundled SQLite 只预编译不执行，
//! 对本方言语料逐条裁定，并与 corpus/judgments/sqlite.json 的冻结裁定逐条比对。
//!
//! 判定口径与立项裁判（probe-data/judges/sqlite_judge.py）一致：prepare 失败且报
//! syntax error / unrecognized token / incomplete input 才算语法错误；「没有这个表 /
//! 列 / 函数」等是预编译后段的名字解析报的，语法已过，按合法记。空表 schema（t、t1、
//! t2、u、log）同样照搬，免得「表不存在」干扰统计。

#![allow(clippy::disallowed_methods)]

mod common;

use std::ffi::CString;

use common::load_cases;
use rusqlite::ffi;

/// 与立项裁判相同的空表 schema。
const SCHEMA: &[&str] = &[
    "CREATE TABLE t(a INT, b TEXT)",
    "CREATE TABLE t1(a INT)",
    "CREATE TABLE t2(a INT)",
    "CREATE TABLE u(tid INT, x INT)",
    "CREATE TABLE log(id INT)",
];

struct Db(*mut ffi::sqlite3);

impl Drop for Db {
    fn drop(&mut self) {
        // FFI 句柄不自动回收；关闭失败没有可做的补救，忽略返回码
        unsafe { ffi::sqlite3_close(self.0) };
    }
}

fn open_db() -> Db {
    let mut handle: *mut ffi::sqlite3 = std::ptr::null_mut();
    let rc = unsafe {
        ffi::sqlite3_open_v2(
            c":memory:".as_ptr(),
            &mut handle,
            ffi::SQLITE_OPEN_READWRITE,
            std::ptr::null(),
        )
    };
    assert_eq!(rc, ffi::SQLITE_OK, "打不开内存库（rc={rc}）");
    let db = Db(handle);
    for ddl in SCHEMA {
        let sql = CString::new(*ddl).unwrap();
        let rc = unsafe {
            ffi::sqlite3_exec(
                db.0,
                sql.as_ptr(),
                None,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(rc, ffi::SQLITE_OK, "建示例表失败：{ddl}");
    }
    db
}

/// 只预编译不执行，返回 (syntax, detail)。与立项裁判同一口径。
fn judge(db: &Db, sql: &str) -> (&'static str, String) {
    let csql = CString::new(sql).expect("语料 sql 不含 NUL（已核）");
    unsafe {
        let mut stmt: *mut ffi::sqlite3_stmt = std::ptr::null_mut();
        let mut tail: *const std::os::raw::c_char = std::ptr::null();
        let rc = ffi::sqlite3_prepare_v2(db.0, csql.as_ptr(), -1, &mut stmt, &mut tail);
        if rc == 0 {
            let rest = if tail.is_null() {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(tail)
                    .to_string_lossy()
                    .trim_matches(|c| c == ' ' || c == '\t' || c == '\r' || c == '\n' || c == ';')
                    .to_string()
            };
            let detail = if rest.is_empty() {
                String::new()
            } else {
                format!("多条语句：{}", &rest[..rest.len().min(80)])
            };
            return ("valid", detail);
        }
        let msg = std::ffi::CStr::from_ptr(ffi::sqlite3_errmsg(db.0))
            .to_string_lossy()
            .to_string();
        let low = msg.to_lowercase();
        if low.contains("syntax error")
            || low.contains("unrecognized token")
            || low.contains("incomplete input")
        {
            return ("invalid", msg.chars().take(160).collect());
        }
        // 名字解析与结构检查报的错：语法已经过了，按合法记，原话留明细
        ("valid", msg.chars().take(160).collect())
    }
}

#[test]
fn sqlite_referee_matches_frozen_judgments() {
    let cases: Vec<_> = load_cases()
        .into_iter()
        .filter(|c| c.dialect == "sqlite")
        .collect();
    let frozen_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/judgments/sqlite.json");
    let frozen: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&frozen_path).unwrap()).unwrap();
    let rows = frozen["judgments"].as_object().expect("judgments object");
    assert_eq!(
        cases.len(),
        rows.len(),
        "sqlite 语料条数与冻结裁定条数不一致（语料加了用例须重建裁定）"
    );

    let db = open_db();
    let mut mismatch = Vec::new();
    for case in &cases {
        let (syntax, detail) = judge(&db, &case.sql);
        let was = rows[&case.id]["syntax"].as_str().expect("syntax field");
        if syntax != was {
            mismatch.push(format!(
                "{}: 冻结={was} 现判={syntax} {} {:?}",
                case.id, detail, case.sql
            ));
        }
    }
    assert!(
        mismatch.is_empty(),
        "{} 条与冻结裁定不一致（bundled SQLite {} 与立项 3.53.2 行为漂移须逐条审校）：\n{}",
        mismatch.len(),
        unsafe { std::ffi::CStr::from_ptr(ffi::sqlite3_libversion()) }.to_string_lossy(),
        mismatch.join("\n")
    );
}
