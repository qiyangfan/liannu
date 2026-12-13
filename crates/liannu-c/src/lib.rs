//! 连弩 C 接口（008 ADR-0045）：句柄、JSON 进出、七种错误码。
//!
//! 不变量（红线 10；每处 unsafe 写明）：
//! - 输入 C 字符串必须以 NUL 结尾且在调用期间有效（调用方保证）；
//! - 输出字符串由 `liannu_string_free` 释放（调用方负责）；
//! - 引擎句柄由 `liannu_engine_free` 释放；释放后不得再使用；
//! - 线程安全：句柄不可变，跨线程使用只读判定。

use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};
use std::ffi::{c_char, CStr, CString};

/// 七种错误码（008 任务 2.1；`c-abi` 规格）。
#[repr(i32)]
pub enum LiannuErrorCode {
    Ok = 0,
    InvalidArgument = 1,
    ParseError = 2,
    DepthExceeded = 3,
    SqlTooLarge = 4,
    PolicyError = 5,
    EngineError = 6,
}

/// 引擎句柄（不可变；跨线程只读判定）。
pub struct LiannuEngine {
    inner: Engine,
}

/// 创建引擎句柄。`dialect_json` 为方言名（UTF-8 C 字符串）。
///
/// # Safety
///
/// 不变量：`dialect_json` 以 NUL 结尾且在调用期间有效（调用方保证）。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_engine_new(dialect_json: *const c_char) -> *mut LiannuEngine {
    // SAFETY: 调用方保证指针有效且以 NUL 结尾（不变量见模块注释）
    let dialect = (|| {
        let text = CStr::from_ptr(dialect_json).to_str().ok()?;
        Dialect::from_name(text)
    })();
    let Some(dialect) = dialect else {
        return std::ptr::null_mut();
    };
    if let Ok(engine) = Engine::new(dialect, EngineOptions::default()) {
        return Box::into_raw(Box::new(LiannuEngine { inner: engine }));
    }
    std::ptr::null_mut()
}

/// 释放引擎句柄；释放后不得再使用。
///
/// # Safety
///
/// 句柄必须由 liannu_engine_new 创建且只释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_engine_free(engine: *mut LiannuEngine) {
    // SAFETY: 句柄由 liannu_engine_new 创建，调用方保证只释放一次
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

/// 判定：`sql` 为 C 字符串；输出为规范序列化报告的 C 字符串（liannu_string_free 释放）。
/// 返回错误码；成功时 `out_report` 指向新分配的字符串。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_check(
    engine: *const LiannuEngine,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let Some(handle) = engine.as_ref() else {
        return LiannuErrorCode::InvalidArgument as i32;
    };
    if sql.is_null() || out_report.is_null() {
        return LiannuErrorCode::InvalidArgument as i32;
    }
    // SAFETY: 调用方保证输入指针有效且以 NUL 结尾
    let sql = match CStr::from_ptr(sql).to_str() {
        Ok(s) => s,
        Err(_) => return LiannuErrorCode::InvalidArgument as i32,
    };
    let policy = match Policy::new(PolicyDoc::default(), Dialect::Postgres) {
        Ok(p) => p,
        Err(e) => {
            let _ = CString::new(format!("policy error: {}", e.message));
            return LiannuErrorCode::PolicyError as i32;
        }
    };
    let report = handle.inner.check(sql, &policy);
    let text = report.to_canonical_json();
    match CString::new(text) {
        Ok(c) => {
            // SAFETY: CString::into_raw 转移所有权给调用方（用 liannu_string_free 释放）
            unsafe {
                *out_report = c.into_raw();
            }
            LiannuErrorCode::Ok as i32
        }
        Err(_) => LiannuErrorCode::EngineError as i32,
    }
}

/// 释放 liannu_check 输出的字符串。
///
/// # Safety
///
/// 指针必须由本接口分配（liannu_check）且只释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_string_free(string: *mut c_char) {
    // SAFETY: 字符串由 liannu_check 的 CString::into_raw 创建，调用方保证只释放一次
    if !string.is_null() {
        drop(CString::from_raw(string));
    }
}

/// 版本查询：返回引擎版本字符串（静态存储，不需要释放）。
#[unsafe(no_mangle)]
pub extern "C" fn liannu_version() -> *const c_char {
    concat!("liannu ", env!("CARGO_PKG_VERSION")).as_ptr() as *const c_char
}

/// panic 兜底：catch_unwind 包装的判定入口变体（008 任务 2.1）。
/// panic 不穿越 C 接口：内部 panic 被捕获并转为错误码。
///
/// # Safety
///
/// 不变量与 liannu_check 相同（输入以 NUL 结尾；输出由调用方释放）。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_check_safe(
    engine: *const LiannuEngine,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: 调用方保证句柄与输入有效（不变量见模块注释）
        unsafe { liannu_check(engine, sql, out_report) }
    }));
    result.unwrap_or(LiannuErrorCode::EngineError as i32)
}
