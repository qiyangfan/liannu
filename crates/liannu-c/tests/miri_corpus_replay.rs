//! Miri 回放（fuzzing 规格「Miri 回放回归语料」场景）：c_abi_safety 模糊目标的
//! 种子语料与历次发现逐条重放同一调用序列——普通 cargo test 下是普通回归，
//! `cargo +nightly-2026-08-21 miri test -p liannu-c` 下由 Miri 解释执行检查未定义
//! 行为。语料用 include_bytes! 编译期内嵌：Miri 默认隔离主机文件系统，回放全程
//! 不碰 fs，隔离保证原样保留；新种子要同时落 fuzz/seeds/ 目录与本清单。

use std::ffi::{CStr, CString};

/// 语料清单（源 = fuzz/seeds/c_abi_safety/，fuzzing 规格「语料入库」）。
const CORPUS: &[(&str, &[u8])] = &[
    (
        "s1_mysql_select.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s1_mysql_select.bin"),
    ),
    (
        "s2_pg_multibyte.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s2_pg_multibyte.bin"),
    ),
    (
        "s3_unknown_dialect.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s3_unknown_dialect.bin"),
    ),
    (
        "s4_oracle_newline.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s4_oracle_newline.bin"),
    ),
    (
        "s5_empty_sql.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s5_empty_sql.bin"),
    ),
    (
        "s6_mssql_typo.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s6_mssql_typo.bin"),
    ),
    (
        "s7_multibyte_dialect.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s7_multibyte_dialect.bin"),
    ),
    (
        "s8_sqlite_ddl.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s8_sqlite_ddl.bin"),
    ),
    (
        "s9_name_len0.bin",
        include_bytes!("../../../fuzz/seeds/c_abi_safety/s9_name_len0.bin"),
    ),
];

/// 与 fuzz/fuzz_targets/c_abi_safety.rs 同一调用序列：句柄可空、out 只释放一次、
/// 句柄用完即释放。SAFETY：指针均为本函数内构造或接口返回，未在释放后使用。
fn replay(data: &[u8]) {
    if data.is_empty() {
        return;
    }
    let name_len = (data[0] as usize % 16).min(data.len().saturating_sub(1));
    let dialect_name = String::from_utf8_lossy(&data[1..=name_len]).to_string();
    let sql_raw = &data[name_len + 1..];
    let sql_raw = &sql_raw[..sql_raw.len().min(4096)];
    let Ok(dialect_c) = CString::new(dialect_name.clone()) else {
        return; // 内嵌 NUL：C 字符串造不出来，与模糊目标同口径跳过
    };
    let Ok(sql_c) = CString::new(String::from_utf8_lossy(sql_raw).to_string()) else {
        return;
    };

    // SAFETY: 指针均为本次调用内构造的合法 C 字符串；句柄为接口返回值
    unsafe {
        let engine = liannu_c::liannu_engine_new(dialect_c.as_ptr());
        let mut out: *mut std::os::raw::c_char = std::ptr::null_mut();
        let rc = liannu_c::liannu_check(engine, sql_c.as_ptr(), &mut out);
        if !out.is_null() {
            let _ = CStr::from_ptr(out).to_str();
            liannu_c::liannu_string_free(out);
        }
        let _ = rc;
        if !engine.is_null() {
            liannu_c::liannu_engine_free(engine);
        }
    }
}

#[test]
fn miri_replays_c_abi_corpus() {
    assert!(!CORPUS.is_empty(), "种子语料不能为空");
    for (name, data) in CORPUS {
        let _ = name; // 名字只用于日志与清单自检；回放本身按字节重放
        replay(data);
    }
}

/// 清单与磁盘目录的一致性自检：改名/漏登记在这里拦下。只在非 Miri 构建跑
/// （要读目录，Miri 隔离主机文件系统）。
#[cfg(not(miri))]
#[test]
fn corpus_manifest_matches_disk() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/seeds/c_abi_safety");
    let disk: Vec<_> = std::fs::read_dir(&dir)
        .expect("种子语料目录（fuzz/seeds/c_abi_safety）")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".bin"))
        .collect();
    assert!(!disk.is_empty(), "磁盘种子不能为空");
    for name in &disk {
        assert!(
            CORPUS.iter().any(|(m, _)| m == name),
            "磁盘种子 {name} 没登记进清单"
        );
    }
    for (m, _) in CORPUS {
        assert!(disk.iter().any(|n| n == m), "清单里的 {m} 不在磁盘上");
    }
}
