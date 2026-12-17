//! fuzzing 规格「内容扫描与 C 接口的模糊目标」之 c_abi_safety：地址 sanitizer 下
//! 打 C 接口，任意方言名与 SQL 不得产生内存错误。句柄可能为空（非法方言名），
//! 空句柄下 liannu_check 应当返回错误码而不是解引用空指针（C-ABI 契约）。
//! Miri 回放回归语料不属于本目标（规格：Miri 只回放、不模糊）。

#![no_main]

use libfuzzer_sys::fuzz_target;
use std::ffi::{CStr, CString};
use liannu_fuzz::DIALECT_NAMES;

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    // 方言名取字节前缀；SQL 取其余部分截断（控制单条输入规模）
    let name_len = (data[0] as usize % 16).min(data.len().saturating_sub(1));
    let dialect_name = String::from_utf8_lossy(&data[1..=name_len]).to_string();
    let sql_raw = &data[name_len + 1..];
    let sql_raw = &sql_raw[..sql_raw.len().min(4096)];
    let Ok(dialect_c) = CString::new(dialect_name.clone()) else {
        return; // 内嵌 NUL：C 字符串造不出来，跳过
    };
    let Ok(sql_c) = CString::new(String::from_utf8_lossy(sql_raw).to_string()) else {
        return;
    };

    // SAFETY: 指针均为本次调用内构造的合法 C 字符串；句柄为接口返回值
    unsafe {
        let engine = liannu_c::liannu_engine_new(dialect_c.as_ptr());
        let mut out: *mut std::os::raw::c_char = std::ptr::null_mut();
        let rc = liannu_c::liannu_check(engine, sql_c.as_ptr(), &mut out);
        // 两种成功/失败路径都不该解引用空句柄；out 只释放一次
        if !out.is_null() {
            let _ = CStr::from_ptr(out).to_str();
            liannu_c::liannu_string_free(out);
        }
        let _ = rc;
        if !engine.is_null() {
            liannu_c::liannu_engine_free(engine);
        }
    }
    // 版本常量入口顺手过一遍（无状态）
    let v = liannu_c::liannu_version();
    // SAFETY: 返回静态字符串
    let _ = unsafe { CStr::from_ptr(v) }.to_str();
});
