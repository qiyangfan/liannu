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

/// C ABI 版本（018 任务 3.4）：语义解释/计划分析的破坏性迁移升到 2。
#[unsafe(no_mangle)]
pub extern "C" fn liannu_abi_version() -> i32 {
    2
}

/// 语义解释内核（私有）：一次 analyze + interpret，输出 `interpretation/1`
/// 规范 JSON；默认策略跟随引擎方言（与 liannu_check 同口径）。
fn interpret_inner(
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
        Ok(text) => text,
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
    let analysis = handle.inner.analyze(sql, &policy, None);
    let report = liannu::interpret::interpret(&analysis);
    let text = serde_json::to_string(&report).expect("interpretation serialization");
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

/// 语义解释（018 迁移；旧 `liannu_explain` 语义用途已删除）：`sql` 为 C 字符串；
/// 输出 `interpretation/1` 规范 JSON 的 C 字符串（liannu_string_free 释放）。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_interpret(
    engine: *const LiannuEngine,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // 句柄与输入的有效性由调用方保证（不变量见模块注释）
        interpret_inner(engine, sql, out_report)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the interpretation",
        );
        LiannuErrorCode::EngineError as i32
    })
}

/// 计划分析内核（私有）：`plan_input_json` 反序列化为 PlanInput 信封，
/// 输出 `query-plan-analysis/1` 规范 JSON。
fn explain_inner(plan_input_json: *const c_char, out_report: *mut *mut c_char) -> i32 {
    if plan_input_json.is_null() || out_report.is_null() {
        write_out(
            out_report,
            "invalid argument: plan_input_json or out_report pointer is null",
        );
        return LiannuErrorCode::InvalidArgument as i32;
    }
    // SAFETY: 调用方保证输入指针有效且以 NUL 结尾
    let text = match unsafe { CStr::from_ptr(plan_input_json) }.to_str() {
        Ok(text) => text,
        Err(_) => {
            write_out(
                out_report,
                "invalid argument: plan_input_json is not valid UTF-8",
            );
            return LiannuErrorCode::InvalidArgument as i32;
        }
    };
    // 信封不合法是调用方的输入错误（ERROR 报告只覆盖载荷与格式问题）；
    // 信封 JSON 解析不了给 InvalidArgument，不猜。
    let input: liannu::explain::PlanInput = match serde_json::from_str(text) {
        Ok(input) => input,
        Err(e) => {
            write_out(
                out_report,
                &format!("invalid argument: plan_input_json is not a valid plan input: {e}"),
            );
            return LiannuErrorCode::InvalidArgument as i32;
        }
    };
    let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
    let json = report.to_canonical_json();
    match CString::new(json) {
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

/// 工作负载分析（019）：`input_json` 为规范化工作负载输入的 JSON 文本
/// （observations + policy）；输出 `workload-analysis/1` 规范 JSON 的
/// C 字符串（liannu_string_free 释放）。信封不合法返回输入错误码与英文说明。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_workload(
    input_json: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(text) = (unsafe { read_cstr(input_json) }) else {
            write_out(out_report, "invalid argument: input_json pointer is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let options = liannu::workload::WorkloadOptions::default();
        let input = match liannu::workload::parse_input(text, &options) {
            Ok(i) => i,
            Err(e) => {
                write_out(
                    out_report,
                    &format!("invalid argument: {}: {}", e.code, e.message),
                );
                return LiannuErrorCode::InvalidArgument as i32;
            }
        };
        // SQL 指纹闭包：按输入方言建临时引擎（与 CLI/HTTP/绑定同一内核口径）。
        let engine = match Engine::new(input.dialect, EngineOptions::default()) {
            Ok(e) => e,
            Err(err) => {
                write_out(out_report, &format!("engine error: {}", err.message));
                return LiannuErrorCode::EngineError as i32;
            }
        };
        let report =
            liannu::workload::analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql));
        emit_ok(out_report, report.to_canonical_json())
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the workload analysis",
        );
        LiannuErrorCode::EngineError as i32
    })
}

/// 查询计划分析（018）：`plan_input_json` 为 PlanInput 信封的 JSON 文本
/// （dialect/format_id/product_version/source_kind/payload）；
/// 输出 `query-plan-analysis/1` 规范 JSON 的 C 字符串（liannu_string_free 释放）。
/// 载荷畸形/超限/格式不识别时返回 Ok 码与 `status=ERROR` 的报告 JSON。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过 liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_explain(
    plan_input_json: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // 输入的有效性由调用方保证（不变量见模块注释）
        explain_inner(plan_input_json, out_report)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the plan analysis",
        );
        LiannuErrorCode::EngineError as i32
    })
}

// ── 019 加式扩展（任务 1.1–1.3）：策略/目录/选项句柄与七个操作的带句柄变体 ──
// 只加不减：既有函数签名不动，liannu_abi_version 保持 2（c-abi 规格对账口径）。

use liannu::catalog::Catalog;
use liannu::parse_filter;
use liannu::FormatOptions;
use liannu::GuardError;

/// 策略句柄（构造即校验；不可变，跨调用复用）。
pub struct LiannuPolicy {
    inner: Policy,
}

/// 目录句柄（不可变，跨调用复用）。
pub struct LiannuCatalog {
    inner: Catalog,
}

/// 读 NUL 结尾 UTF-8 C 字符串；空指针或非法 UTF-8 返回 None。
///
/// # Safety
///
/// 调用方保证指针以 NUL 结尾且在调用期间有效（模块不变量）。
unsafe fn read_cstr(ptr: *const c_char) -> Option<&'static str> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: 调用方保证指针有效且以 NUL 结尾
    unsafe { CStr::from_ptr(ptr) }.to_str().ok()
}

/// 把文本写入输出参数并返回成功码；输出参数为空指针时跳过。
fn emit_ok(out_report: *mut *mut c_char, text: String) -> i32 {
    if out_report.is_null() {
        return LiannuErrorCode::Ok as i32;
    }
    match CString::new(text) {
        Ok(c) => {
            // SAFETY: 调用方保证输出参数指向可写位置（不变量见模块注释）
            unsafe {
                *out_report = c.into_raw();
            }
            LiannuErrorCode::Ok as i32
        }
        Err(_) => LiannuErrorCode::EngineError as i32,
    }
}

/// 创建策略句柄。策略文本不合策略模式时返回空句柄（不崩）。
///
/// # Safety
///
/// 不变量：两个指针以 NUL 结尾且在调用期间有效。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_policy_new(
    dialect: *const c_char,
    policy_json: *const c_char,
) -> *mut LiannuPolicy {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(name) = (unsafe { read_cstr(dialect) }).and_then(Dialect::from_name) else {
            return std::ptr::null_mut();
        };
        let Some(text) = (unsafe { read_cstr(policy_json) }) else {
            return std::ptr::null_mut();
        };
        let doc: PolicyDoc = match PolicyDoc::from_json(text) {
            Ok(doc) => doc,
            Err(_) => return std::ptr::null_mut(),
        };
        match Policy::new(doc, name) {
            Ok(p) => Box::into_raw(Box::new(LiannuPolicy { inner: p })),
            Err(_) => std::ptr::null_mut(),
        }
    }));
    result.unwrap_or(std::ptr::null_mut())
}

/// 释放策略句柄；释放后不得再使用。
///
/// # Safety
///
/// 句柄必须由 liannu_policy_new 创建且只释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_policy_free(policy: *mut LiannuPolicy) {
    // SAFETY: 句柄由 liannu_policy_new 创建，调用方保证只释放一次
    if !policy.is_null() {
        drop(Box::from_raw(policy));
    }
}

/// 创建目录句柄。目录 JSON 不合法时返回空句柄。
///
/// # Safety
///
/// 不变量：两个指针以 NUL 结尾且在调用期间有效。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_catalog_new(
    dialect: *const c_char,
    catalog_json: *const c_char,
) -> *mut LiannuCatalog {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // 方言参数用于对称校验（目录契约本身与方言无关）。
        if (unsafe { read_cstr(dialect) })
            .and_then(Dialect::from_name)
            .is_none()
        {
            return std::ptr::null_mut();
        }
        let Some(text) = (unsafe { read_cstr(catalog_json) }) else {
            return std::ptr::null_mut();
        };
        match Catalog::from_json(text) {
            Ok(c) => Box::into_raw(Box::new(LiannuCatalog { inner: c })),
            Err(_) => std::ptr::null_mut(),
        }
    }));
    result.unwrap_or(std::ptr::null_mut())
}

/// 释放目录句柄；释放后不得再使用。
///
/// # Safety
///
/// 句柄必须由 liannu_catalog_new 创建且只释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_catalog_free(catalog: *mut LiannuCatalog) {
    // SAFETY: 句柄由 liannu_catalog_new 创建，调用方保证只释放一次
    if !catalog.is_null() {
        drop(Box::from_raw(catalog));
    }
}

/// 创建带限额的引擎句柄。options 为 `{"max_depth": 整数或 null, "max_length":
/// 整数或 null}` 的 JSON 文本；缺省字段取引擎默认。方言未登记或 JSON 不合法
/// 时返回空句柄。
///
/// # Safety
///
/// 不变量：两个指针以 NUL 结尾且在调用期间有效。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_engine_new_options(
    dialect: *const c_char,
    options_json: *const c_char,
) -> *mut LiannuEngine {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(name) = (unsafe { read_cstr(dialect) }).and_then(Dialect::from_name) else {
            return std::ptr::null_mut();
        };
        let Some(text) = (unsafe { read_cstr(options_json) }) else {
            return std::ptr::null_mut();
        };
        let value: serde_json::Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(_) => return std::ptr::null_mut(),
        };
        let mut options = EngineOptions::default();
        if let Some(d) = value.get("max_depth") {
            if !d.is_null() {
                match d.as_u64() {
                    Some(v) if v <= u32::MAX as u64 => options.max_depth = v as u32,
                    _ => return std::ptr::null_mut(),
                }
            }
        }
        if let Some(l) = value.get("max_length") {
            if !l.is_null() {
                match l.as_u64() {
                    Some(v) => options.max_length = v as usize,
                    _ => return std::ptr::null_mut(),
                }
            }
        }
        match Engine::new(name, options) {
            Ok(engine) => Box::into_raw(Box::new(LiannuEngine { inner: engine })),
            Err(_) => std::ptr::null_mut(),
        }
    }));
    result.unwrap_or(std::ptr::null_mut())
}

/// 判定内核（私有）：句柄/输入有效性检查 + 调用 + 规范 JSON 输出。
fn op_common(
    _engine: &LiannuEngine,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> Option<&str> {
    if sql.is_null() || out_report.is_null() {
        write_out(
            out_report,
            "invalid argument: sql or out_report pointer is null",
        );
        return None;
    }
    // SAFETY: 调用方保证输入以 NUL 结尾且在调用期间有效
    match unsafe { CStr::from_ptr(sql) }.to_str() {
        Ok(s) => Some(s),
        Err(_) => {
            write_out(out_report, "invalid argument: sql is not valid UTF-8");
            None
        }
    }
}

/// 判定（019）：`sql` 为 C 字符串；输出 `report` 规范 JSON（liannu_string_free 释放）。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_check_policy(
    engine: *const LiannuEngine,
    policy: *const LiannuPolicy,
    catalog: *const LiannuCatalog,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(policy_ref) = (unsafe { policy.as_ref() }) else {
            write_out(out_report, "invalid argument: policy handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let catalog_ref = unsafe { catalog.as_ref() };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let outcome = {
            let engine = &engine_ref.inner;
            let policy = &policy_ref.inner;
            let _catalog = catalog_ref.map(|c| &c.inner);
            let sql = sql_text;
            engine.check(sql, policy).to_canonical_json()
        };
        emit_ok(out_report, outcome)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the operation",
        );
        LiannuErrorCode::EngineError as i32
    })
}
/// 统一分析（019）：输出 `Analysis` 规范 JSON（判定+语义+审核+血缘+画像）。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_analyze_policy(
    engine: *const LiannuEngine,
    policy: *const LiannuPolicy,
    catalog: *const LiannuCatalog,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(policy_ref) = (unsafe { policy.as_ref() }) else {
            write_out(out_report, "invalid argument: policy handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let catalog_ref = unsafe { catalog.as_ref() };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let outcome = {
            let engine = &engine_ref.inner;
            let policy = &policy_ref.inner;
            let catalog = catalog_ref.map(|c| &c.inner);
            let sql = sql_text;
            engine.analyze(sql, policy, catalog).to_canonical_json()
        };
        emit_ok(out_report, outcome)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the operation",
        );
        LiannuErrorCode::EngineError as i32
    })
}
/// 语义解释（019）：输出 `interpretation/1` 规范 JSON。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_interpret_policy(
    engine: *const LiannuEngine,
    policy: *const LiannuPolicy,
    catalog: *const LiannuCatalog,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(policy_ref) = (unsafe { policy.as_ref() }) else {
            write_out(out_report, "invalid argument: policy handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let catalog_ref = unsafe { catalog.as_ref() };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let outcome = {
            let engine = &engine_ref.inner;
            let policy = &policy_ref.inner;
            let catalog = catalog_ref.map(|c| &c.inner);
            let sql = sql_text;
            serde_json::to_string(&liannu::interpret::interpret(
                &engine.analyze(sql, policy, catalog),
            ))
            .unwrap_or_else(|_| String::new())
        };
        emit_ok(out_report, outcome)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the operation",
        );
        LiannuErrorCode::EngineError as i32
    })
}
/// 血缘（019）：输出 `lineage/1` JSON（含 Mermaid 文本）。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_lineage_policy(
    engine: *const LiannuEngine,
    policy: *const LiannuPolicy,
    catalog: *const LiannuCatalog,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(policy_ref) = (unsafe { policy.as_ref() }) else {
            write_out(out_report, "invalid argument: policy handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let catalog_ref = unsafe { catalog.as_ref() };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let outcome = {
            let engine = &engine_ref.inner;
            let policy = &policy_ref.inner;
            let catalog = catalog_ref.map(|c| &c.inner);
            let sql = sql_text;
            serde_json::to_string(&engine.analyze(sql, policy, catalog).lineage)
                .unwrap_or_else(|_| String::new())
        };
        emit_ok(out_report, outcome)
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the operation",
        );
        LiannuErrorCode::EngineError as i32
    })
}

/// 带行级过滤放行（019）：`filter` 为 `列名:eq` 或 `列名:in:个数` 的过滤
/// 文本（与命令行/Python 同一语法，内核 `parse_filter` 解析）。
/// 可执行返回 `{"status":"execute",...}`；拒绝输出 BLOCKED 报告 JSON。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_guard_policy(
    engine: *const LiannuEngine,
    policy: *const LiannuPolicy,
    filter: *const c_char,
    sql: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(policy_ref) = (unsafe { policy.as_ref() }) else {
            write_out(out_report, "invalid argument: policy handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(filter_text) = (unsafe { read_cstr(filter) }) else {
            write_out(out_report, "invalid argument: filter pointer is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let row_filter = match parse_filter(filter_text) {
            Ok(f) => f,
            Err(e) => {
                write_out(out_report, &format!("invalid argument: {e}"));
                return LiannuErrorCode::InvalidArgument as i32;
            }
        };
        match engine_ref
            .inner
            .guard(sql_text, &policy_ref.inner, &row_filter)
        {
            Ok(guarded) => emit_ok(out_report, guarded.to_canonical_json()),
            Err(e @ GuardError::Input(_)) => {
                write_out(out_report, &format!("invalid argument: {e}"));
                LiannuErrorCode::InvalidArgument as i32
            }
            Err(e) => {
                write_out(out_report, &format!("engine error: {e}"));
                LiannuErrorCode::EngineError as i32
            }
        }
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the guard",
        );
        LiannuErrorCode::EngineError as i32
    })
}

/// 格式化（019）：`options` 为 FormatOptions 的 JSON 文本（缺省字段回落
/// 引擎默认组）；输出 `FormatReport` 的 JSON 文本。策略不参与排版。
///
/// # Safety
///
/// 不变量：输入以 NUL 结尾且在调用期间有效；输出由调用方通过
/// liannu_string_free 释放。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liannu_format_engine(
    engine: *const LiannuEngine,
    sql: *const c_char,
    options_json: *const c_char,
    out_report: *mut *mut c_char,
) -> i32 {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(engine_ref) = (unsafe { engine.as_ref() }) else {
            write_out(out_report, "invalid argument: engine handle is null");
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let Some(sql_text) = op_common(engine_ref, sql, out_report) else {
            return LiannuErrorCode::InvalidArgument as i32;
        };
        let options_text = if options_json.is_null() {
            "{}"
        } else {
            // SAFETY: 调用方保证指针以 NUL 结尾
            match unsafe { CStr::from_ptr(options_json) }.to_str() {
                Ok(s) => s,
                Err(_) => {
                    write_out(out_report, "invalid argument: options is not valid UTF-8");
                    return LiannuErrorCode::InvalidArgument as i32;
                }
            }
        };
        let options: FormatOptions = match serde_json::from_str(options_text) {
            Ok(o) => o,
            Err(e) => {
                write_out(out_report, &format!("invalid argument: {e}"));
                return LiannuErrorCode::InvalidArgument as i32;
            }
        };
        let report = liannu::format::format_report(sql_text, engine_ref.inner.dialect(), &options);
        emit_ok(
            out_report,
            serde_json::to_string(&report).unwrap_or_else(|_| String::new()),
        )
    }));
    result.unwrap_or_else(|_| {
        write_out(
            out_report,
            "internal error: the kernel panicked during the format",
        );
        LiannuErrorCode::EngineError as i32
    })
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
    fn interpret_returns_interpretation_contract() {
        // liannu_interpret 返回 interpretation/1 规范 JSON（018 迁移场景）。
        let dialect = CString::new("postgres").expect("dialect");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        let sql = CString::new("SELECT pg_sleep(1)").expect("sql");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_interpret(engine, sql.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        // SAFETY: 成功时 out 由本接口分配且以 NUL 结尾
        let text = unsafe { CStr::from_ptr(out) }
            .to_string_lossy()
            .into_owned();
        unsafe { liannu_string_free(out) };
        assert!(text.contains("\"interpretation/1\""), "{text}");
        assert!(text.contains("FORBIDDEN_FUNC"), "{text}");
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn explain_returns_plan_contract_and_reports_input_errors() {
        // liannu_explain：合法计划 → query-plan-analysis/1；畸形载荷 → ERROR 报告
        // 仍是 Ok 码（状态在报告里）；信封不合法 → InvalidArgument。
        let good = r#"{"dialect":"postgres","format_id":"postgres-json","product_version":"16.4","source_kind":"estimated","payload":"[{\"Plan\":{\"Node Type\":\"Index Only Scan\",\"Plan Rows\":3,\"Total Cost\":0.3}}]"}"#;
        let input = CString::new(good).expect("input");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_explain(input.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        // SAFETY: 成功时 out 由本接口分配且以 NUL 结尾
        let text = unsafe { CStr::from_ptr(out) }
            .to_string_lossy()
            .into_owned();
        unsafe { liannu_string_free(out) };
        assert!(text.contains("\"query-plan-analysis/1\""), "{text}");
        assert!(text.contains("\"status\":\"PASS\""), "{text}");

        let malformed = r#"{"dialect":"postgres","format_id":"postgres-json","product_version":"16.4","source_kind":"estimated","payload":"{oops"}"#;
        let input = CString::new(malformed).expect("input");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_explain(input.as_ptr(), &mut out) };
        assert_eq!(
            code,
            LiannuErrorCode::Ok as i32,
            "载荷畸形是报告内容不是调用错误"
        );
        // SAFETY: 成功时 out 由本接口分配且以 NUL 结尾
        let text = unsafe { CStr::from_ptr(out) }
            .to_string_lossy()
            .into_owned();
        unsafe { liannu_string_free(out) };
        assert!(text.contains("\"status\":\"ERROR\""), "{text}");
        assert!(text.contains("PLAN_INPUT_MALFORMED"), "{text}");

        let envelope = CString::new("not json at all").expect("envelope");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_explain(envelope.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::InvalidArgument as i32);
        unsafe { liannu_string_free(out) };
    }

    #[test]
    fn abi_version_is_two() {
        assert_eq!(liannu_abi_version(), 2, "018 破坏性迁移升 ABI 2");
    }

    #[test]
    fn policy_handle_roundtrip_and_invalid_text() {
        let dialect = CString::new("postgres").expect("dialect");
        let good = CString::new("{}").expect("policy");
        let policy = unsafe { liannu_policy_new(dialect.as_ptr(), good.as_ptr()) };
        assert!(!policy.is_null());
        unsafe { liannu_policy_free(policy) };
        let bad = CString::new("not json").expect("policy");
        let policy = unsafe { liannu_policy_new(dialect.as_ptr(), bad.as_ptr()) };
        assert!(policy.is_null(), "不合法策略文本必须返回空句柄");
        let bad_dialect = CString::new("db2").expect("dialect");
        let policy = unsafe { liannu_policy_new(bad_dialect.as_ptr(), good.as_ptr()) };
        assert!(policy.is_null(), "未登记方言必须返回空句柄");
    }

    #[test]
    fn check_policy_matches_kernel_bytes() {
        let dialect = CString::new("postgres").expect("dialect");
        let policy_json = CString::new("{}").expect("policy");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        let policy = unsafe { liannu_policy_new(dialect.as_ptr(), policy_json.as_ptr()) };
        assert!(!policy.is_null());
        let sql = CString::new("SELECT COUNT(1) FROM t").expect("sql");
        let mut out: *mut c_char = std::ptr::null_mut();
        // 判定面：check 不含审核段（判定与审核分离，ADR-0021 口径）。
        let code = unsafe {
            liannu_check_policy(engine, policy, std::ptr::null(), sql.as_ptr(), &mut out)
        };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        assert!(text.contains("\"verdict\""), "{text}");
        assert!(!text.contains("advisory"), "{text}");
        unsafe { liannu_string_free(out) };
        // 审核面：analyze 携带 STY.013 与修法（021），字节偏移落在字面量上。
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe {
            liannu_analyze_policy(engine, policy, std::ptr::null(), sql.as_ptr(), &mut out)
        };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        assert!(text.contains("STY.013"), "{text}");
        assert!(text.contains("fix"), "{text}");
        unsafe { liannu_string_free(out) };
        unsafe { liannu_policy_free(policy) };
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn engine_new_options_limits_take_effect() {
        let dialect = CString::new("postgres").expect("dialect");
        let options = CString::new(r#"{"max_depth":null,"max_length":16}"#).expect("options");
        let engine = unsafe { liannu_engine_new_options(dialect.as_ptr(), options.as_ptr()) };
        assert!(!engine.is_null());
        let sql = CString::new("SELECT 1 FROM t WHERE a = b").expect("sql");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_check(engine, sql.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        assert!(
            text.contains("SQL_TOO_LARGE"),
            "16 字节上限应触发超长报告: {text}"
        );
        unsafe { liannu_string_free(out) };
        unsafe { liannu_engine_free(engine) };
        let bad = CString::new("not json").expect("options");
        let engine = unsafe { liannu_engine_new_options(dialect.as_ptr(), bad.as_ptr()) };
        assert!(engine.is_null(), "不合法选项 JSON 必须返回空句柄");
    }

    #[test]
    fn guard_policy_execute_and_reject_paths() {
        let dialect = CString::new("postgres").expect("dialect");
        let policy_json = CString::new("{}").expect("policy");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        let policy = unsafe { liannu_policy_new(dialect.as_ptr(), policy_json.as_ptr()) };
        assert!(!engine.is_null() && !policy.is_null());
        let sql = CString::new("SELECT a FROM t").expect("sql");
        let filter = CString::new("a:eq").expect("filter");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code =
            unsafe { liannu_guard_policy(engine, policy, filter.as_ptr(), sql.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        // plan/1 契约形态（字段=guard.schema.json 的 ExecutePlan）
        assert!(text.contains("\"plan_version\":\"plan/1\""), "{text}");
        unsafe { liannu_string_free(out) };
        let bad_filter = CString::new("a:bogus").expect("filter");
        let code = unsafe {
            liannu_guard_policy(engine, policy, bad_filter.as_ptr(), sql.as_ptr(), &mut out)
        };
        assert_eq!(code, LiannuErrorCode::InvalidArgument as i32);
        unsafe { liannu_policy_free(policy) };
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn format_engine_reports_json() {
        let dialect = CString::new("postgres").expect("dialect");
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        let sql = CString::new("SELECT a FROM t").expect("sql");
        let options = CString::new("{}").expect("options");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code =
            unsafe { liannu_format_engine(engine, sql.as_ptr(), options.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        assert!(text.contains("format"), "{text}");
        unsafe { liannu_string_free(out) };
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn format_engine_honors_newline_options_and_preserves_passthrough_bytes() {
        let dialect = CString::new("postgres").expect("dialect");
        // SAFETY: dialect is a live NUL-terminated string for the constructor call.
        let engine = unsafe { liannu_engine_new(dialect.as_ptr()) };
        assert!(!engine.is_null());
        for (sql_text, options_json) in [
            ("select 1", r#"{"newline":"crlf"}"#),
            (
                "select 1;\nCREATE TABLE t (\r\n  id INT\r\n);\nselect 2",
                r#"{"newline":"auto"}"#,
            ),
        ] {
            let sql = CString::new(sql_text).expect("sql");
            let options = CString::new(options_json).expect("options");
            let mut out: *mut c_char = std::ptr::null_mut();
            // SAFETY: engine is live, both inputs are NUL-terminated, and out is writable.
            let code =
                unsafe { liannu_format_engine(engine, sql.as_ptr(), options.as_ptr(), &mut out) };
            assert_eq!(code, LiannuErrorCode::Ok as i32);
            // SAFETY: successful format call returns an owned NUL-terminated report.
            let actual = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
            let options: FormatOptions =
                serde_json::from_str(options_json).expect("format options");
            let expected = serde_json::to_string(&liannu::format_report(
                sql_text,
                Dialect::Postgres,
                &options,
            ))
            .expect("core report JSON");
            assert_eq!(actual, expected);
            // SAFETY: out was returned by liannu_format_engine and has not been freed.
            unsafe { liannu_string_free(out) };
        }
        // SAFETY: engine was returned by liannu_engine_new and has not been freed.
        unsafe { liannu_engine_free(engine) };
    }

    #[test]
    fn workload_analyze_reports_status() {
        let input = CString::new(
            r#"{"dialect":"postgres","observations":[{"kind":"execution_sample",
            "identity":{"namespace":"pg","scope":{},"native_id":"q1"},
            "metrics":[{"metric_id":"duration.execution","value":{"coefficient":1200,"scale":0},
            "unit":"ms","statistic":"sample","temporality":"single","source_field":"x"}]}],
            "policy":{"thresholds":[{"metric_id":"duration.execution","statistic":"sample",
            "temporality":"single","unit":"ms","op":">","value":{"coefficient":1000,"scale":0}}]}}"#,
        )
        .expect("input");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_workload(input.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::Ok as i32);
        let text = unsafe { CStr::from_ptr(out) }.to_str().expect("utf8");
        assert!(text.contains("workload-analysis/1"), "{text}");
        assert!(text.contains("BLOCKED"), "{text}");
        unsafe { liannu_string_free(out) };
        let bad = CString::new("{oops").expect("bad");
        let mut out: *mut c_char = std::ptr::null_mut();
        let code = unsafe { liannu_workload(bad.as_ptr(), &mut out) };
        assert_eq!(code, LiannuErrorCode::InvalidArgument as i32);
        unsafe { liannu_string_free(out) };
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
