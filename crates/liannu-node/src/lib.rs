//! 连弩 Node 绑定：napi-rs 薄层，只做类型转换与错误映射（红线 10：入口不藏逻辑）。
//!
//! 口径（012 design D2）：类型化对象经 serde_json::Value 进出（napi serde-json 特性），
//! 规范 JSON 文本由内核单一来源产出，逐字节断言只针对文本；每个操作成对提供
//! `<op>`（对象）与 `<op>_async`（Promise，libuv 线程池 Task）。错误是带 `code`
//! 属性的 Error（napi `Error<S>` 机制，status 实现 AsRef<str>）；异步路径的
//! Task::compute 固定吃 `Status`，自定义码并入 message 前缀 `[code] ...`
//!（napi 3.17 Task 签名所限，登记于 012 须知项）。接口面与 `@liannu/wasm` 相同。

use napi::bindgen_prelude::*;
use napi::{Env, Error, Status, Task};
use napi_derive::napi;

use liannu::catalog::Catalog;
use liannu::{Dialect, EngineOptions, FormatOptions, PolicyDoc, CONTRACT_VERSION, ENGINE_VERSION};
use liannu::{Engine as KernelEngine, Policy as KernelPolicy};

/// JS 绑定错误码（三词词表，常量单点在内核 liannu::ERROR_CODE_*——评审
/// 2026-12-27 B-4）：AsRef<str> 让 napi 写进 error.code。C ABI 的七码表是
/// 另一套消费面，两套词表不互通。
#[derive(Clone, Copy)]
pub struct ErrorCode(&'static str);

impl AsRef<str> for ErrorCode {
    fn as_ref(&self) -> &str {
        self.0
    }
}

fn liannu_error(code: &'static str, message: impl ToString) -> Error<ErrorCode> {
    Error::new(ErrorCode(code), message)
}

/// 异步 Task 内的错误：Task::compute 固定吃 `Status`，code 以 `[code]` 前缀进 message。
fn task_error(code: impl AsRef<str>, message: impl ToString) -> Error {
    Error::new(
        Status::GenericFailure,
        format!("[{}] {}", code.as_ref(), message.to_string()),
    )
}

/// 未知方言的统一输入错误文案（与 Python/WASM 绑定同口径）。
fn unknown_dialect(dialect: &str) -> Error<ErrorCode> {
    liannu_error(
        liannu::ERROR_CODE_INPUT,
        format!("unknown dialect \"{dialect}\"; see liannu.dialects()"),
    )
}

/// 目录参数：JSON 文本、JS 对象或 null（无目录）。
fn catalog_from_value(catalog: serde_json::Value) -> Result<Option<Catalog>, ErrorCode> {
    if catalog.is_null() {
        return Ok(None);
    }
    // JSON 文本形态：与 wasm 绑定同构（JS 侧传字符串是常见形态）。
    let value = if let serde_json::Value::String(text) = &catalog {
        serde_json::from_str(text).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                format!("catalog is not valid JSON: {e}"),
            )
        })?
    } else {
        catalog
    };
    serde_json::from_value(value).map(Some).map_err(|e| {
        liannu_error(
            liannu::ERROR_CODE_INPUT,
            format!("catalog is not valid: {e}"),
        )
    })
}

/// 内核已产出的规范 JSON 解回 serde_json::Value（内核文本必然合法）。
fn canonical_to_value(text: &str) -> Result<serde_json::Value, ErrorCode> {
    serde_json::from_str(text).map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

fn has_unsafe_decimal_coefficient(value: &serde_json::Value) -> bool {
    const MAX_SAFE_INTEGER: i128 = 9_007_199_254_740_991;

    match value {
        serde_json::Value::Object(fields) => fields.iter().any(|(key, child)| {
            let coefficient_is_unsafe = key == "coefficient"
                && child
                    .as_number()
                    .and_then(serde_json::Number::as_i128)
                    .is_some_and(|coefficient| {
                        !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&coefficient)
                    });
            coefficient_is_unsafe || has_unsafe_decimal_coefficient(child)
        }),
        serde_json::Value::Array(items) => items.iter().any(has_unsafe_decimal_coefficient),
        _ => false,
    }
}

/// 同步自由函数与异步任务共用的绑定适配器：把语言绑定持有的字符串转换为
/// 借用的模型请求，再调用内核的类型化入口。
macro_rules! model_text {
    ($kind:expr, $max:expr, $err:expr, $request:expr, $product:expr, $declared:expr, $targets:expr, $endpoint:expr) => {{
        let __req: &str = $request.as_ref();
        let __prod: &str = $product.as_ref();
        let __decl: &str = $declared.as_ref();
        let __ep: &str = $endpoint.as_ref();
        let __input = liannu::ModelAnalysisInput {
            raw: __req,
            product: __prod,
            declared_version: __decl,
            max_input_bytes: $max,
        };
        let __model_request = match $kind {
            liannu::ModelKind::Mongodb => liannu::ModelAnalysisRequest::Mongodb(__input),
            liannu::ModelKind::Elasticsearch => liannu::ModelAnalysisRequest::Elasticsearch {
                input: __input,
                targets: $targets,
            },
            liannu::ModelKind::Redis => liannu::ModelAnalysisRequest::Redis(__input),
            liannu::ModelKind::Milvus => liannu::ModelAnalysisRequest::Milvus {
                input: __input,
                endpoint: __ep,
            },
            liannu::ModelKind::Memcached => liannu::ModelAnalysisRequest::Memcached(__input),
        };
        liannu::envelope::analyze_model_request(__model_request)
            .map_err($err)?
            .to_canonical_json()
    }};
}

/// 同步自由函数的错误映射（napi 导出返回 Result<_, ErrorCode>）。
fn model_input_error(e: liannu::envelope::EnvelopeError) -> Error<ErrorCode> {
    liannu_error(liannu::ERROR_CODE_INPUT, e.to_string())
}

/// MongoDB（032）：规范 JSON 文本形态。
#[napi]
pub fn mongo_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, ErrorCode> {
    Ok(model_text!(
        liannu::ModelKind::Mongodb,
        liannu::mongo::DEFAULT_MAX_INPUT_BYTES,
        model_input_error,
        &request,
        product,
        declared_version,
        &[],
        ""
    ))
}

/// MongoDB（032）：契约对象形态。
#[napi]
pub fn mongo(
    request: String,
    product: String,
    declared_version: String,
) -> Result<serde_json::Value, ErrorCode> {
    let text = mongo_text(request, product, declared_version)?;
    serde_json::from_str(&text)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

/// Elasticsearch（033）：规范 JSON 文本形态；targets 为索引目标 inventory。
#[napi]
pub fn es_text(
    request: String,
    product: String,
    declared_version: String,
    targets: Option<Vec<String>>,
) -> Result<String, ErrorCode> {
    Ok(model_text!(
        liannu::ModelKind::Elasticsearch,
        liannu::es::DEFAULT_MAX_INPUT_BYTES,
        model_input_error,
        &request,
        product,
        declared_version,
        &targets.unwrap_or_default(),
        ""
    ))
}

/// Elasticsearch（033）：契约对象形态。
#[napi]
pub fn es(
    request: String,
    product: String,
    declared_version: String,
    targets: Option<Vec<String>>,
) -> Result<serde_json::Value, ErrorCode> {
    let text = es_text(request, product, declared_version, targets)?;
    serde_json::from_str(&text)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

/// Redis（034）：规范 JSON 文本形态。
#[napi]
pub fn redis_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, ErrorCode> {
    Ok(model_text!(
        liannu::ModelKind::Redis,
        liannu::redis::DEFAULT_MAX_INPUT_BYTES,
        model_input_error,
        &request,
        product,
        declared_version,
        &[],
        ""
    ))
}

/// Redis（034）：契约对象形态。
#[napi]
pub fn redis(
    request: String,
    product: String,
    declared_version: String,
) -> Result<serde_json::Value, ErrorCode> {
    let text = redis_text(request, product, declared_version)?;
    serde_json::from_str(&text)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

/// Milvus（035）：带端点身份的模型分析（文本形态）。
#[napi]
pub fn milvus_text(
    request: String,
    endpoint: String,
    product: String,
    declared_version: String,
) -> Result<String, ErrorCode> {
    Ok(model_text!(
        liannu::ModelKind::Milvus,
        liannu::milvus::DEFAULT_MAX_INPUT_BYTES,
        model_input_error,
        &request,
        product,
        declared_version,
        &[],
        &endpoint
    ))
}
/// Milvus（035）：契约对象形态。
#[napi]
pub fn milvus(
    request: String,
    endpoint: String,
    product: String,
    declared_version: String,
) -> Result<serde_json::Value, ErrorCode> {
    let text = milvus_text(request, endpoint, product, declared_version)?;
    serde_json::from_str(&text)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

/// Memcached（043）：命令数组的规范 JSON 文本形态。
#[napi]
pub fn memcached_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, ErrorCode> {
    Ok(model_text!(
        liannu::ModelKind::Memcached,
        liannu::memcached::DEFAULT_MAX_INPUT_BYTES,
        model_input_error,
        &request,
        product,
        declared_version,
        &[],
        ""
    ))
}

/// Memcached（043）：契约对象形态。
#[napi]
pub fn memcached(
    request: String,
    product: String,
    declared_version: String,
) -> Result<serde_json::Value, ErrorCode> {
    let text = memcached_text(request, product, declared_version)?;
    serde_json::from_str(&text)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

#[napi]
pub struct Engine {
    inner: KernelEngine,
    dialect: Dialect,
    options: EngineOptions,
}

#[napi]
impl Engine {
    #[napi(constructor)]
    pub fn new(
        dialect: String,
        max_depth: Option<u32>,
        max_length: Option<f64>,
    ) -> Result<Self, ErrorCode> {
        let d = Dialect::from_name(&dialect).ok_or_else(|| unknown_dialect(&dialect))?;
        // JS 的 number 是 f64：非正整数（小数/0/负数）显式拒绝，不静默截断。
        let max_length = match max_length {
            None => None,
            Some(n) if n > 0.0 && n.fract() == 0.0 => Some(n as usize),
            Some(n) => {
                return Err(liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("max_length must be a positive integer, got {n}"),
                ))
            }
        };
        let mut options = EngineOptions::default();
        if let Some(v) = max_depth {
            options.max_depth = v;
        }
        if let Some(v) = max_length {
            options.max_length = v;
        }
        let inner = KernelEngine::new(d, options.clone())
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, e.message))?;
        Ok(Self {
            inner,
            dialect: d,
            options,
        })
    }

    /// 判定：规范序列化报告文本（与命令行、Python、WASM 逐字节一致）。
    #[napi(js_name = "check_text")]
    pub fn check_text(&self, sql: String, policy: &Policy) -> String {
        self.inner.check(&sql, &policy.inner).to_canonical_json()
    }

    /// 判定：契约类型对应的 JS 对象（serde_json::Value 直转）。
    #[napi]
    pub fn check(&self, sql: String, policy: &Policy) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.check_text(sql, policy))
    }

    /// 带行级过滤放行：执行计划或判定报告的规范 JSON 文本。
    #[napi(js_name = "guard_text")]
    pub fn guard_text(
        &self,
        sql: String,
        policy: &Policy,
        filter: String,
    ) -> Result<String, ErrorCode> {
        let row_filter =
            liannu::parse_filter(&filter).map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, e))?;
        self.inner
            .guard(&sql, &policy.inner, &row_filter)
            .map(|g| g.to_canonical_json())
            .map_err(|e| match e {
                liannu::GuardError::Input(i) => liannu_error(liannu::ERROR_CODE_INPUT, i.message),
                liannu::GuardError::Engine(x) => {
                    liannu_error(liannu::ERROR_CODE_INTERNAL, x.message)
                }
            })
    }

    /// 带行级过滤放行：JS 对象。
    #[napi]
    pub fn guard(
        &self,
        sql: String,
        policy: &Policy,
        filter: String,
    ) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.guard_text(sql, policy, filter)?)
    }

    /// 统一分析：规范 JSON 文本（catalog 为 JSON 文本、对象或 null）。
    #[napi(js_name = "analyze_text")]
    pub fn analyze_text(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<String, ErrorCode> {
        let catalog = catalog_from_value(catalog)?;
        Ok(self
            .inner
            .analyze(&sql, &policy.inner, catalog.as_ref())
            .to_canonical_json())
    }

    /// 统一分析：JS 对象。
    #[napi]
    pub fn analyze(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.analyze_text(sql, policy, catalog)?)
    }

    /// 规范审核：规范 JSON 文本。
    #[napi(js_name = "lint_text")]
    pub fn lint_text(&self, sql: String, policy: &Policy) -> Result<String, ErrorCode> {
        let analysis = self.inner.analyze(&sql, &policy.inner, None);
        serde_json::to_string(&analysis.advisory)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
    }

    /// 规范审核：JS 对象。
    #[napi]
    pub fn lint(&self, sql: String, policy: &Policy) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.lint_text(sql, policy)?)
    }

    /// 语义解释报告（018 迁移；旧 `explain` 语义方法删除）：规范 JSON 文本。
    #[napi(js_name = "interpret_text")]
    pub fn interpret_text(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<String, ErrorCode> {
        let catalog = catalog_from_value(catalog)?;
        let analysis = self.inner.analyze(&sql, &policy.inner, catalog.as_ref());
        let report = liannu::interpret::interpret(&analysis);
        serde_json::to_string(&report)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
    }

    /// 语义解释报告：JS 对象。
    #[napi]
    pub fn interpret(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.interpret_text(sql, policy, catalog)?)
    }

    /// 工作负载分析（019）：规范化输入 JSON → `workload-analysis/1` 规范 JSON 文本。
    #[napi(js_name = "workload_text")]
    pub fn workload_text(&self, input: serde_json::Value) -> Result<String, ErrorCode> {
        let text = if input.is_null() {
            return Err(liannu_error(
                liannu::ERROR_CODE_INPUT,
                "workload input is required",
            ));
        } else if let serde_json::Value::String(text) = &input {
            text.clone()
        } else {
            serde_json::to_string(&input).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("workload input is not serializable: {e}"),
                )
            })?
        };
        let parsed =
            liannu::workload::parse_input(&text, &liannu::workload::WorkloadOptions::default())
                .map_err(|e| {
                    liannu_error(
                        liannu::ERROR_CODE_INPUT,
                        format!("workload input is not valid: {e}"),
                    )
                })?;
        let report = liannu::workload::analyze(&parsed, &|sql, dialect| {
            self.inner.sql_fingerprint(dialect, sql)
        });
        Ok(report.to_canonical_json())
    }

    /// 工作负载分析：JS 对象。JS 不安全整数系数改用 workload_text 获取精确文本。
    #[napi]
    pub fn workload(&self, input: serde_json::Value) -> Result<serde_json::Value, ErrorCode> {
        let report = canonical_to_value(&self.workload_text(input)?)?;
        if has_unsafe_decimal_coefficient(&report) {
            return Err(liannu_error(
                liannu::ERROR_CODE_INPUT,
                "workload result contains a decimal coefficient outside the JavaScript safe integer range; use workload_text() to preserve exact values",
            ));
        }
        Ok(report)
    }

    /// 查询计划分析（018）：计划输入信封（JSON 文本或 JS 对象）→
    /// `query-plan-analysis/1` 规范 JSON 文本；BLOCKED/ERROR 是正常结果。
    #[napi(js_name = "explain_text")]
    pub fn explain_text(&self, plan_input: serde_json::Value) -> Result<String, ErrorCode> {
        let input: liannu::explain::PlanInput = if plan_input.is_null() {
            return Err(liannu_error(
                liannu::ERROR_CODE_INPUT,
                "plan input is required",
            ));
        } else if let serde_json::Value::String(text) = &plan_input {
            serde_json::from_str(text).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("plan input is not valid JSON: {e}"),
                )
            })?
        } else {
            serde_json::from_value(plan_input).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("plan input is not valid: {e}"),
                )
            })?
        };
        let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
        Ok(report.to_canonical_json())
    }

    /// 查询计划分析：JS 对象。
    #[napi]
    pub fn explain(&self, plan_input: serde_json::Value) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.explain_text(plan_input)?)
    }

    /// 血缘输出：规范 JSON 文本。
    #[napi(js_name = "lineage_text")]
    pub fn lineage_text(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<String, ErrorCode> {
        let catalog = catalog_from_value(catalog)?;
        let analysis = self.inner.analyze(&sql, &policy.inner, catalog.as_ref());
        serde_json::to_string(&analysis.lineage)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
    }

    /// 血缘输出：JS 对象。
    #[napi]
    pub fn lineage(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.lineage_text(sql, policy, catalog)?)
    }

    /// 从建表语句生成目录：规范 JSON 文本；无目录为 "null"（与命令行同口径）。
    #[napi(js_name = "catalog_text")]
    pub fn catalog_text(&self, sql: String) -> Result<String, ErrorCode> {
        match liannu::catalog::build_from_ddl(&sql, self.inner.dialect().name()) {
            Some(c) => Ok(liannu::catalog::to_canonical_json(&c)),
            None => Ok("null".to_string()),
        }
    }

    /// 从建表语句生成目录：JS 对象（无目录为 null）。
    #[napi]
    pub fn catalog(&self, sql: String) -> Result<serde_json::Value, ErrorCode> {
        canonical_to_value(&self.catalog_text(sql)?)
    }
}

/// 策略：构造即校验。doc 为 JSON 文本、JS 对象或 null（空清单）。
#[napi]
pub struct Policy {
    inner: KernelPolicy,
    doc: PolicyDoc,
    dialect: Dialect,
}

#[napi]
impl Policy {
    #[napi(constructor)]
    pub fn new(doc: serde_json::Value, dialect: String) -> Result<Self, ErrorCode> {
        let d = Dialect::from_name(&dialect).ok_or_else(|| unknown_dialect(&dialect))?;
        // JSON 文本形态：与 wasm 绑定同构。
        let value = if doc.is_null() {
            serde_json::json!({})
        } else if let serde_json::Value::String(text) = &doc {
            serde_json::from_str(text).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("policy doc is not valid JSON: {e}"),
                )
            })?
        } else {
            doc
        };
        let doc: PolicyDoc = serde_json::from_value(value).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                format!("policy doc has invalid fields: {e}"),
            )
        })?;
        let inner = KernelPolicy::new(doc.clone(), d)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_POLICY, e.message))?;
        Ok(Self {
            inner,
            doc,
            dialect: d,
        })
    }
}

/// 格式化：解析方言与选项（缺省回落内核契约默认值）。
fn format_report_inner(
    sql: &str,
    dialect: &str,
    options: serde_json::Value,
) -> Result<liannu::FormatReport, ErrorCode> {
    let d = Dialect::from_name(dialect).ok_or_else(|| unknown_dialect(dialect))?;
    let opts: FormatOptions = if options.is_null() {
        FormatOptions::default()
    } else if let serde_json::Value::String(text) = &options {
        // JSON 文本形态：与 wasm 绑定同构。
        serde_json::from_str(text).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                format!("format options are not valid JSON: {e}"),
            )
        })?
    } else {
        serde_json::from_value(options).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                format!("format options are not valid: {e}"),
            )
        })?
    };
    Ok(liannu::format_report(sql, d, &opts))
}

/// 格式化：结果报告的规范 JSON 文本。
#[napi(js_name = "format_text")]
pub fn format_text(
    sql: String,
    dialect: String,
    options: serde_json::Value,
) -> Result<String, ErrorCode> {
    let report = format_report_inner(&sql, &dialect, options)?;
    serde_json::to_string(&report)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
}

/// 格式化：结果报告的 JS 对象。
#[napi]
pub fn format(
    sql: String,
    dialect: String,
    options: serde_json::Value,
) -> Result<serde_json::Value, ErrorCode> {
    canonical_to_value(&format_text(sql, dialect, options)?)
}

/// 内置规则清单：与命令行/Python/WASM 同一实现。
#[napi]
pub fn rules() -> String {
    serde_json::to_string(liannu::advisory::builtin_rules())
        .expect("rule metadata serialization cannot fail")
}

/// 方言清单：与命令行 `dialects --json`、Python 门面同一实现、同形状。
#[napi]
pub fn dialects() -> String {
    liannu::dialects_json()
}

/// 方言默认清单：与命令行 `policy show-default --json` 同一实现、同形状。
#[napi(js_name = "default_policy")]
pub fn default_policy(dialect: String) -> Result<String, ErrorCode> {
    let d = Dialect::from_name(&dialect).ok_or_else(|| unknown_dialect(&dialect))?;
    Ok(liannu::default_policy_json(d))
}

/// 引擎版本（C ABI `liannu_version` 同源）。
#[napi(js_name = "engine_version")]
pub fn engine_version() -> String {
    ENGINE_VERSION.to_string()
}

/// 契约版本（C ABI `liannu_abi_version` 同源）。
#[napi(js_name = "contract_version")]
pub fn contract_version() -> String {
    CONTRACT_VERSION.to_string()
}

// ---------- 异步：libuv 线程池 Task（零异步运行时，design D2） ----------
//
// Task::compute 固定吃 napi::Result 的默认 Status，自定义错误码进不去——
// 码以 `[code]` 前缀并进 message（napi 3.17 Task 签名所限，须知项）。
// 每个任务重建引擎与策略：Engine 不可 Clone，但构造廉价（方言/档位 Copy）。
// 异步任务的输入全部 Owned：方言与档位 Copy，策略文档 Clone，catalog 是 Value。

/// 异步任务的公共输入；policy 为 None 表示该任务不消费策略（catalog 任务），
/// 计算时不会构造内核策略对象。
struct TaskInput {
    dialect: Dialect,
    options: EngineOptions,
    policy: Option<(PolicyDoc, Dialect)>,
    sql: String,
    catalog: serde_json::Value,
    filter: String,
}

impl TaskInput {
    fn engine(&self) -> napi::Result<KernelEngine> {
        KernelEngine::new(self.dialect, self.options.clone())
            .map_err(|e| task_error(liannu::ERROR_CODE_INPUT, e.message))
    }
    fn policy(&self) -> napi::Result<KernelPolicy> {
        let Some((doc, dialect)) = &self.policy else {
            // 只有不消费策略的任务才会是 None；带策略的任务缺策略属绑定层内部错误。
            return Err(task_error(
                liannu::ERROR_CODE_INTERNAL,
                "policy is required for this task",
            ));
        };
        KernelPolicy::new(doc.clone(), *dialect)
            .map_err(|e| task_error(liannu::ERROR_CODE_POLICY, e.message))
    }
    fn catalog(&self) -> napi::Result<Option<Catalog>> {
        if self.catalog.is_null() {
            return Ok(None);
        }
        serde_json::from_value(self.catalog.clone())
            .map(Some)
            .map_err(|e| {
                task_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("catalog is not valid: {e}"),
                )
            })
    }
}

macro_rules! define_task {
    ($name:ident, |$input:ident, $engine:ident, $policy:ident, $catalog:ident| $compute:block) => {
        pub struct $name(TaskInput);

        impl Task for $name {
            type Output = String;
            type JsValue = String;

            fn compute(&mut self) -> napi::Result<String> {
                let $input = &self.0;
                let $engine = $input.engine()?;
                #[allow(unused_variables)]
                let $policy = $input.policy()?;
                #[allow(unused_variables)]
                let $catalog = $input.catalog()?;
                $compute
            }

            fn resolve(&mut self, _env: Env, output: String) -> napi::Result<String> {
                Ok(output)
            }
        }
    };

    // catalog 任务不消费策略：无 $policy 绑定，任务输入不带策略构造。
    ($name:ident, no_policy, |$input:ident, $engine:ident, $catalog:ident| $compute:block) => {
        pub struct $name(TaskInput);

        impl Task for $name {
            type Output = String;
            type JsValue = String;

            fn compute(&mut self) -> napi::Result<String> {
                let $input = &self.0;
                let $engine = $input.engine()?;
                #[allow(unused_variables)]
                let $catalog = $input.catalog()?;
                $compute
            }

            fn resolve(&mut self, _env: Env, output: String) -> napi::Result<String> {
                Ok(output)
            }
        }
    };
}

define_task!(CheckTask, |input, engine, policy, catalog| {
    Ok(engine.check(&input.sql, &policy).to_canonical_json())
});
define_task!(GuardTask, |input, engine, policy, catalog| {
    let row_filter =
        liannu::parse_filter(&input.filter).map_err(|e| task_error(liannu::ERROR_CODE_INPUT, e))?;
    engine
        .guard(&input.sql, &policy, &row_filter)
        .map(|g| g.to_canonical_json())
        .map_err(|e| match e {
            liannu::GuardError::Input(i) => task_error(liannu::ERROR_CODE_INPUT, i.message),
            liannu::GuardError::Engine(x) => task_error(liannu::ERROR_CODE_INTERNAL, x.message),
        })
});
define_task!(AnalyzeTask, |input, engine, policy, catalog| {
    Ok(engine
        .analyze(&input.sql, &policy, catalog.as_ref())
        .to_canonical_json())
});
define_task!(LintTask, |input, engine, policy, catalog| {
    serde_json::to_string(&engine.analyze(&input.sql, &policy, None).advisory)
        .map_err(|e| task_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
});
define_task!(InterpretTask, |input, engine, policy, catalog| {
    let analysis = engine.analyze(&input.sql, &policy, catalog.as_ref());
    serde_json::to_string(&liannu::interpret::interpret(&analysis))
        .map_err(|e| task_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
});
define_task!(LineageTask, |input, engine, policy, catalog| {
    let analysis = engine.analyze(&input.sql, &policy, catalog.as_ref());
    serde_json::to_string(&analysis.lineage)
        .map_err(|e| task_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
});
define_task!(CatalogTask, no_policy, |input, engine, catalog| {
    match liannu::catalog::build_from_ddl(&input.sql, engine.dialect().name()) {
        Some(c) => Ok(liannu::catalog::to_canonical_json(&c)),
        None => Ok("null".to_string()),
    }
});

/// 计划分析异步任务：输入是已校验的 PlanInput 信封（构造时校验，compute 纯计算）。
pub struct PlanExplainTask(liannu::explain::PlanInput);

impl Task for PlanExplainTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> napi::Result<String> {
        Ok(
            liannu::explain::explain(&self.0, &liannu::explain::PlanOptions::default())
                .to_canonical_json(),
        )
    }

    fn resolve(&mut self, _env: Env, output: String) -> napi::Result<String> {
        Ok(output)
    }
}

fn task_input(
    dialect: Dialect,
    options: EngineOptions,
    policy: &Policy,
    sql: String,
    catalog: serde_json::Value,
    filter: String,
) -> TaskInput {
    TaskInput {
        dialect,
        options,
        policy: Some((policy.doc.clone(), policy.dialect)),
        sql,
        catalog,
        filter,
    }
}

#[napi]
impl Engine {
    /// 判定（异步）：Promise<规范 JSON 文本>；与同步方法结果逐字节一致。
    #[napi(js_name = "check_async")]
    pub fn check_async(&self, sql: String, policy: &Policy) -> AsyncTask<CheckTask> {
        AsyncTask::new(CheckTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            serde_json::Value::Null,
            String::new(),
        )))
    }

    /// 带行级过滤放行（异步）。
    #[napi(js_name = "guard_async")]
    pub fn guard_async(
        &self,
        sql: String,
        policy: &Policy,
        filter: String,
    ) -> AsyncTask<GuardTask> {
        AsyncTask::new(GuardTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            serde_json::Value::Null,
            filter,
        )))
    }

    /// 统一分析（异步）。
    #[napi(js_name = "analyze_async")]
    pub fn analyze_async(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> AsyncTask<AnalyzeTask> {
        AsyncTask::new(AnalyzeTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            catalog,
            String::new(),
        )))
    }

    /// 规范审核（异步）。
    #[napi(js_name = "lint_async")]
    pub fn lint_async(&self, sql: String, policy: &Policy) -> AsyncTask<LintTask> {
        AsyncTask::new(LintTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            serde_json::Value::Null,
            String::new(),
        )))
    }

    /// 语义解释报告（异步）。
    #[napi(js_name = "interpret_async")]
    pub fn interpret_async(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> AsyncTask<InterpretTask> {
        AsyncTask::new(InterpretTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            catalog,
            String::new(),
        )))
    }

    /// 查询计划分析（异步）：计划输入信封 → `query-plan-analysis/1` 文本。
    #[napi(js_name = "explain_async")]
    pub fn explain_async(
        &self,
        plan_input: serde_json::Value,
    ) -> Result<AsyncTask<PlanExplainTask>, ErrorCode> {
        let input: liannu::explain::PlanInput = if plan_input.is_null() {
            return Err(liannu_error(
                liannu::ERROR_CODE_INPUT,
                "plan input is required",
            ));
        } else if let serde_json::Value::String(text) = &plan_input {
            serde_json::from_str(text).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("plan input is not valid JSON: {e}"),
                )
            })?
        } else {
            serde_json::from_value(plan_input).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    format!("plan input is not valid: {e}"),
                )
            })?
        };
        Ok(AsyncTask::new(PlanExplainTask(input)))
    }

    /// 血缘输出（异步）。
    #[napi(js_name = "lineage_async")]
    pub fn lineage_async(
        &self,
        sql: String,
        policy: &Policy,
        catalog: serde_json::Value,
    ) -> AsyncTask<LineageTask> {
        AsyncTask::new(LineageTask(task_input(
            self.dialect,
            self.options.clone(),
            policy,
            sql,
            catalog,
            String::new(),
        )))
    }

    /// 从建表语句生成目录（异步）。
    #[napi(js_name = "catalog_async")]
    pub fn catalog_async(&self, sql: String) -> AsyncTask<CatalogTask> {
        AsyncTask::new(CatalogTask(TaskInput {
            dialect: self.dialect,
            options: self.options.clone(),
            policy: None,
            sql,
            catalog: serde_json::Value::Null,
            filter: String::new(),
        }))
    }
}

/// 格式化（异步）：Promise<规范 JSON 文本>。
pub struct FormatTask {
    sql: String,
    dialect: Dialect,
    options: serde_json::Value,
}

impl Task for FormatTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> napi::Result<String> {
        let report = format_report_inner(&self.sql, self.dialect.name(), self.options.clone())
            .map_err(|e| task_error(e.status.as_ref(), e.reason))?;
        serde_json::to_string(&report)
            .map_err(|e| task_error(liannu::ERROR_CODE_INTERNAL, e.to_string()))
    }

    fn resolve(&mut self, _env: Env, output: String) -> napi::Result<String> {
        Ok(output)
    }
}

#[napi]
pub fn format_async(
    sql: String,
    dialect: String,
    options: serde_json::Value,
) -> Result<AsyncTask<FormatTask>, ErrorCode> {
    // 方言在入队前校验：未知方言抛 input 错误，不静默回落（同步路径同契约）。
    let d = Dialect::from_name(&dialect).ok_or_else(|| unknown_dialect(&dialect))?;
    Ok(AsyncTask::new(FormatTask {
        sql,
        dialect: d,
        options,
    }))
}

/// 非 SQL 模型异步任务；所有输入在入队前取得所有权，在线程池中只跑内核。
/// 任务输入枚举与 compute 的分派由 `define_model_task!` 与 `model_text!` 共用
/// 一份内核调用表达（同步自由函数同源），枚举变体带 declared_version 标注。
#[derive(Debug)]
enum ModelTaskInput {
    Mongo {
        request: String,
        product: String,
        declared_version: String,
    },
    Es {
        request: String,
        product: String,
        declared_version: String,
        targets: Vec<String>,
    },
    Redis {
        request: String,
        product: String,
        declared_version: String,
    },
    Milvus {
        request: String,
        endpoint: String,
        product: String,
        declared_version: String,
    },
    Memcached {
        request: String,
        product: String,
        declared_version: String,
    },
}

pub struct ModelTask(ModelTaskInput);

impl Task for ModelTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> napi::Result<String> {
        // 与同步自由函数共用 model_text! 的同一段内核调用表达；错误统一 input 口径
        // （[code] 前缀形态与 task_error 一致）。
        let err = |e: liannu::envelope::EnvelopeError| {
            task_error(liannu::ERROR_CODE_INPUT, e.to_string())
        };
        Ok(match &self.0 {
            ModelTaskInput::Mongo {
                request,
                product,
                declared_version,
            } => model_text!(
                liannu::ModelKind::Mongodb,
                liannu::mongo::DEFAULT_MAX_INPUT_BYTES,
                err,
                request,
                product,
                declared_version,
                &[],
                ""
            ),
            ModelTaskInput::Es {
                request,
                product,
                declared_version,
                targets,
            } => model_text!(
                liannu::ModelKind::Elasticsearch,
                liannu::es::DEFAULT_MAX_INPUT_BYTES,
                err,
                request,
                product,
                declared_version,
                &targets,
                ""
            ),
            ModelTaskInput::Redis {
                request,
                product,
                declared_version,
            } => model_text!(
                liannu::ModelKind::Redis,
                liannu::redis::DEFAULT_MAX_INPUT_BYTES,
                err,
                request,
                product,
                declared_version,
                &[],
                ""
            ),
            ModelTaskInput::Milvus {
                request,
                endpoint,
                product,
                declared_version,
            } => model_text!(
                liannu::ModelKind::Milvus,
                liannu::milvus::DEFAULT_MAX_INPUT_BYTES,
                err,
                request,
                product,
                declared_version,
                &[],
                endpoint
            ),
            ModelTaskInput::Memcached {
                request,
                product,
                declared_version,
            } => model_text!(
                liannu::ModelKind::Memcached,
                liannu::memcached::DEFAULT_MAX_INPUT_BYTES,
                err,
                request,
                product,
                declared_version,
                &[],
                ""
            ),
        })
    }

    fn resolve(&mut self, _env: Env, output: String) -> napi::Result<String> {
        Ok(output)
    }
}

#[napi]
pub fn mongo_async(
    request: String,
    product: String,
    declared_version: String,
) -> AsyncTask<ModelTask> {
    AsyncTask::new(ModelTask(ModelTaskInput::Mongo {
        request,
        product,
        declared_version,
    }))
}

#[napi]
pub fn es_async(
    request: String,
    product: String,
    declared_version: String,
    targets: Option<Vec<String>>,
) -> AsyncTask<ModelTask> {
    AsyncTask::new(ModelTask(ModelTaskInput::Es {
        request,
        product,
        declared_version,
        targets: targets.unwrap_or_default(),
    }))
}

#[napi]
pub fn redis_async(
    request: String,
    product: String,
    declared_version: String,
) -> AsyncTask<ModelTask> {
    AsyncTask::new(ModelTask(ModelTaskInput::Redis {
        request,
        product,
        declared_version,
    }))
}

#[napi]
pub fn milvus_async(
    request: String,
    endpoint: String,
    product: String,
    declared_version: String,
) -> AsyncTask<ModelTask> {
    AsyncTask::new(ModelTask(ModelTaskInput::Milvus {
        request,
        endpoint,
        product,
        declared_version,
    }))
}

#[napi]
pub fn memcached_async(
    request: String,
    product: String,
    declared_version: String,
) -> AsyncTask<ModelTask> {
    AsyncTask::new(ModelTask(ModelTaskInput::Memcached {
        request,
        product,
        declared_version,
    }))
}

#[cfg(test)]
mod error_code_guard {
    /// 评审 2026-12-27 B-4 护栏：错误码词表单点在内核 `liannu::ERROR_CODE_*`，
    /// 本 crate 源码（实现段）不得再出现引号包裹的错误码字面量。
    #[test]
    fn error_code_vocabulary_comes_from_core_constants_only() {
        let text = include_str!("lib.rs");
        let implementation = text.split("#[cfg(test)]").next().expect("impl section");
        for word in ["\"input\"", "\"policy\"", "\"internal\""] {
            assert!(
                !implementation.contains(word),
                "错误码字面量 {word} 应改用 liannu::ERROR_CODE_* 常量"
            );
        }
    }
}
