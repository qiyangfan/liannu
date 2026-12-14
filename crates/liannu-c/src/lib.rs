//! 连弩 C 接口（008 ADR-0045）：句柄、JSON 进出、七种错误码。
//!
//! 不变量（红线 10；每处 unsafe 写明）：
//! - 输入 C 字符串必须以 NUL 结尾且在调用期间有效（调用方保证）；
//! - 输出字符串由 `liannu_string_free` 释放（调用方负责）；
//! - 引擎句柄由 `liannu_engine_free` 释放；释放后不得再使用；
//! - 线程安全：句柄不可变，跨线程使用只读判定；
//! - panic 不穿越 C 接口：两个判定入口都经 catch_unwind 转内部错误（ADR-0045）；
//!   panic 触发时宿主进程的 panic hook 仍可能向 stderr 打印消息（hook 由宿主设置）。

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

/// 非成功返回时向输出参数写英文说明（`c-abi` 规格）；输出参数为空指针时跳过。
fn write_out(out_report: *mut *mut c_char, text: &str) {
    if out_report.is_null() {
        return;
    }
    // 说明文本为英文消息，不含裸 NUL；CString::new 失败则保持输出为空（不改写）
    if let Ok(c) = CString::new(text) {
        // SAFETY: 调用方保证输出参数指向可写位置（不变量见模块注释与函数 Safety 节）
        unsafe {
            *out_report = c.into_raw();
        }
    }
}

/// 创建引擎句柄。`dialect_json` 为方言名（UTF-8 C 字符串）。
///
/// # Safety
///
/// 不变量：`dialect_json` 以 NUL 结尾且在调用期间有效（调用方保证）；空指针安全（返回空句柄）。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_engine_new(dialect_json: *const c_char) -> *mut LiannuEngine {
    if dialect_json.is_null() {
        return std::ptr::null_mut();
    }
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

/// 判定内核（私有；`liannu_check` 与 `liannu_check_safe` 都经 catch_unwind 调用）。
/// 默认策略跟随引擎方言（c-abi 规格：两个方言互不影响）。
fn check_inner(
    engine: *const LiannuEngine,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    // SAFETY: 指针由 FFI 入口的调用方保证有效（不变量见模块注释）
    let handle = unsafe { engine.as_ref() };
    let Some(handle) = handle else {
        write_out(out_report, "engine handle is null");
        return LiannuErrorCode::InvalidArgument as i32;
    };
    if sql.is_null() || out_report.is_null() {
        write_out(
            out_report,
            "invalid argument: sql or out_report pointer is null",
        );
        return LiannuErrorCode::InvalidArgument as i32;
    }
    // SAFETY: 调用方保证输入指针有效且以 NUL 结尾
    let sql = match unsafe { CStr::from_ptr(sql) }.to_str() {
        Ok(s) => s,
        Err(_) => {
            write_out(out_report, "invalid argument: sql is not valid UTF-8");
            return LiannuErrorCode::InvalidArgument as i32;
        }
    };
    let policy = match Policy::new(PolicyDoc::default(), handle.inner.dialect()) {
        Ok(p) => p,
        Err(e) => {
            write_out(out_report, &format!("policy error: {}", e.message));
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

/// 判定：`sql` 为 C 字符串；输出为规范序列化报告的 C 字符串（liannu_string_free 释放）。
/// 返回错误码；成功时 `out_report` 指向新分配的字符串，非成功时写入英文说明。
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
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // 句柄与输入的有效性由调用方保证（不变量见模块注释）
        check_inner(engine, sql, out_report)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the check",
        );
        LiannuErrorCode::EngineError as i32
    })
}

/// panic 兜底入口（008 任务 2.1）：与 `liannu_check` 同语义（两者均 catch_unwind）。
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
    // SAFETY: 调用方保证句柄与输入有效（不变量见模块注释）
    unsafe { liannu_check(engine, sql, out_report) }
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

/// 版本查询：返回引擎版本字符串（静态存储，NUL 结尾，不需要释放）。
#[unsafe(no_mangle)]
pub extern "C" fn liannu_version() -> *const c_char {
    concat!("liannu ", env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_follows_engine_dialect() {
        // 回归（ADR-0072 批次评审）：默认策略必须跟随引擎方言——
        // mysql 默认清单含 load_file，postgres 不含；此前硬编码 postgres 会漏拦。
        let dialect = CString::new("mysql").expect("dialect");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        let sql = CString::new("SELECT LOAD_FILE('/etc/passwd')").expect("sql");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_check(engine, sql.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        assert!(!out.is_null());
        // SAFETY: liannu_check 成功时 out 由本接口分配且以 NUL 结尾
        let text = unsafe { CStr::from_ptr(out) }
            .to_string_lossy()
            .into_owned();
        unsafe { liannu_string_free(out) };
        assert!(
            text.contains("\"BLOCKED\"") && text.contains("FORBIDDEN_FUNC"),
            "mysql 默认策略应拦截 LOAD_FILE：{text}"
        );
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn engine_new_rejects_null_and_unknown_dialect() {
        // 空指针必须返回空句柄而不是崩溃（c-abi 规格）。
        assert!(unsafe { liannu_engine_new(std::ptr::null()) }.is_null());
        let bad = CString::new("nosuchdialect").expect("dialect");
        assert!(unsafe { liannu_engine_new(bad.as_ptr()) }.is_null());
    }

    #[test]
    fn version_is_nul_terminated() {
        // SAFETY: 版本指针是静态 NUL 结尾字面量
        let text = unsafe { CStr::from_ptr(liannu_version()) };
        assert!(text.to_bytes().starts_with(b"liannu "));
    }

    #[test]
    fn check_rejects_null_arguments() {
        let dialect = CString::new("postgres").expect("dialect");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        let sql = CString::new("SELECT 1").expect("sql");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_check(std::ptr::null(), sql.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::InvalidArgument as i32);
        let code = unsafe { liannu_check(engine, std::ptr::null(), &mut out) };
        assert_eq!(code, LiannuErrorCode::InvalidArgument as i32);
        unsafe { liannu_engine_free(engine) };
    }
}
