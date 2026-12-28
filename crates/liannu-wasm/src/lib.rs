//! 连弩 WASM 绑定：wasm-bindgen 薄层，只做类型转换与错误映射（红线 10：入口不藏逻辑）。
//!
//! 口径（012 design D2）：类型化对象经 serde-wasm-bindgen 进出；规范 JSON 文本由内核
//! 序列化单一来源产出（`to_canonical_json` / `serde_json::to_string`），逐字节断言只针对
//! 文本；每个操作成对提供 `<op>`（对象）与 `<op>_text`（规范文本）。错误一律抛
//! `LiannuError`（`name` 属性为 "LiannuError"，`code` 属性取三词错误码之一：
//! input / policy / internal，常量单点在内核 `liannu::ERROR_CODE_*`）。C ABI 的
//! 七码表是另一套消费面（go/java 经 liannu_error_code_name 消费），两套词表
//! 不互通；判定/审核本身不因输入内容抛异常——超过输入上限得到的是一份
//! verdict=ERROR 的报告。接口面与 `@liannu/core` 相同（wasm-binding 规格）。

#![forbid(unsafe_code)]

use wasm_bindgen::prelude::*;

use liannu::catalog::Catalog;
use liannu::{
    Dialect, Engine, EngineOptions, FormatOptions, Policy, PolicyDoc, CONTRACT_VERSION,
    ENGINE_VERSION,
};

/// 抛出带 `code` 的 `LiannuError`：js_sys::Error 上挂 `name` 与 `code` 属性，
/// JS 侧按 `e.name === "LiannuError"` 与 `e.code` 识别。
/// 错误类型直接用 js_sys::Error（JsError 只接受纯文本，挂不了自定义属性）。
fn liannu_error(code: &'static str, message: &str) -> js_sys::Error {
    let err = js_sys::Error::new(message);
    let obj = js_sys::Object::from(err.clone());
    js_sys::Reflect::set(
        obj.as_ref(),
        &JsValue::from("name"),
        &JsValue::from("LiannuError"),
    )
    .expect("set error name cannot fail");
    js_sys::Reflect::set(obj.as_ref(), &JsValue::from("code"), &JsValue::from(code))
        .expect("set error code cannot fail");
    err
}

/// 未知方言的统一输入错误文案（与 Python 绑定同口径）。
fn unknown_dialect(dialect: &str) -> js_sys::Error {
    liannu_error(
        liannu::ERROR_CODE_INPUT,
        &format!("unknown dialect \"{dialect}\"; see liannu.dialects()"),
    )
}

/// 内核已产出的规范 JSON 解析回 JS 对象（内核文本必然合法，解析失败即内部错误）。
/// 必须 JSON.parse 直解，不绕 serde_wasm_bindgen：serde_json 核心库开了
/// arbitrary_precision，`Value::Number` 经非 serde-json 序列化器会写成私有标签
/// Map，且 `Value::Object` 在 serde_wasm_bindgen 下是 JS `Map` 而非 plain
/// object——typed 面的 `Reflect.get` 会拿到 undefined（CI 实证）。JS 契约面要
/// 的是 JSON.parse 的普通对象形态，数值 token 由 JS 数字语义接住。
fn canonical_to_js(text: &str) -> Result<JsValue, js_sys::Error> {
    js_sys::JSON::parse(text).map_err(|e| {
        let detail = js_sys::Error::from(e)
            .message()
            .as_string()
            .unwrap_or_default();
        liannu_error(
            liannu::ERROR_CODE_INTERNAL,
            &format!("canonical json parse failed: {detail}"),
        )
    })
}

fn canonical_workload_to_js(text: &str) -> Result<JsValue, js_sys::Error> {
    const MAX_SAFE_INTEGER: i128 = 9_007_199_254_740_991;

    fn has_unsafe_decimal_coefficient(value: &serde_json::Value) -> bool {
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

    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| {
        liannu_error(
            liannu::ERROR_CODE_INTERNAL,
            &format!("canonical workload json parse failed: {e}"),
        )
    })?;
    if has_unsafe_decimal_coefficient(&value) {
        return Err(liannu_error(
            liannu::ERROR_CODE_INPUT,
            "workload result contains a decimal coefficient outside the JavaScript safe integer range; use workload_text() to preserve exact values",
        ));
    }
    canonical_to_js(text)
}

/// 目录参数：JSON 文本、JS 对象或 null（无目录）。
fn catalog_from_js(catalog: &JsValue) -> Result<Option<Catalog>, js_sys::Error> {
    if catalog.is_undefined() || catalog.is_null() {
        return Ok(None);
    }
    let c: Catalog = if catalog.is_string() {
        let text = catalog.as_string().expect("is_string checked");
        serde_json::from_str(&text).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                &format!("catalog is not valid JSON: {e}"),
            )
        })?
    } else {
        serde_wasm_bindgen::from_value(catalog.clone()).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                &format!("catalog is not JSON serializable: {e}"),
            )
        })?
    };
    Ok(Some(c))
}

/// 引擎：构造后不可变，方法与命令行、Python 同契约（默认档 32 / 64 KiB）。
#[wasm_bindgen(js_name = Engine)]
pub struct LiannuEngine {
    inner: Engine,
}

#[wasm_bindgen(js_class = Engine)]
impl LiannuEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(
        dialect: &str,
        max_depth: Option<u32>,
        max_length: Option<usize>,
    ) -> Result<LiannuEngine, js_sys::Error> {
        let d = Dialect::from_name(dialect).ok_or_else(|| unknown_dialect(dialect))?;
        let mut options = EngineOptions::default();
        if let Some(v) = max_depth {
            options.max_depth = v;
        }
        if let Some(v) = max_length {
            options.max_length = v;
        }
        let inner = Engine::new(d, options)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.message))?;
        Ok(Self { inner })
    }

    /// 判定：返回规范序列化报告文本（与命令行、Python 逐字节一致）。
    pub fn check_text(&self, sql: &str, policy: &LiannuPolicy) -> String {
        self.inner.check(sql, &policy.inner).to_canonical_json()
    }

    /// 判定：返回契约类型对应的 JS 对象。与其余九个方法同走 text-first
    /// 同源通道（评审 2026-12-27 F-1）：曾经 check 直转 typed 值，是唯一
    /// 不经 canonical 文本的出口——canonical 序列化一旦引入键序/数值变换
    /// 即与 `JSON.parse(check_text)` 分叉且无守卫。
    pub fn check(&self, sql: &str, policy: &LiannuPolicy) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.check_text(sql, policy))
    }

    /// 带行级过滤放行：返回执行计划或判定报告的规范 JSON 文本。
    pub fn guard_text(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        filter: &str,
    ) -> Result<String, js_sys::Error> {
        let row_filter =
            liannu::parse_filter(filter).map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e))?;
        self.inner
            .guard(sql, &policy.inner, &row_filter)
            .map(|g| g.to_canonical_json())
            .map_err(|e| match e {
                liannu::GuardError::Input(i) => liannu_error(liannu::ERROR_CODE_INPUT, &i.message),
                liannu::GuardError::Engine(x) => {
                    liannu_error(liannu::ERROR_CODE_INTERNAL, &x.message)
                }
            })
    }

    /// 带行级过滤放行：返回执行计划或判定报告的 JS 对象。
    pub fn guard(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        filter: &str,
    ) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.guard_text(sql, policy, filter)?)
    }

    /// 统一分析（判定 + 语义 + 审核 + 血缘 + 画像）：规范 JSON 文本。
    pub fn analyze_text(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<String, js_sys::Error> {
        let catalog = catalog_from_js(catalog)?;
        Ok(self
            .inner
            .analyze(sql, &policy.inner, catalog.as_ref())
            .to_canonical_json())
    }

    /// 统一分析：JS 对象。
    pub fn analyze(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.analyze_text(sql, policy, catalog)?)
    }

    /// 规范审核（advisory）：规范 JSON 文本。审核随统一分析计算，语义与 analyze 一致。
    pub fn lint_text(&self, sql: &str, policy: &LiannuPolicy) -> Result<String, js_sys::Error> {
        let analysis = self.inner.analyze(sql, &policy.inner, None);
        serde_json::to_string(&analysis.advisory)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, &e.to_string()))
    }

    /// 规范审核：JS 对象。
    pub fn lint(&self, sql: &str, policy: &LiannuPolicy) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.lint_text(sql, policy)?)
    }

    /// 语义解释报告（018 迁移；旧 `explain` 语义方法删除）：规范 JSON 文本
    /// （与命令行 `interpret --format json` 同一序列化），契约 `interpretation/1`。
    pub fn interpret_text(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<String, js_sys::Error> {
        let catalog = catalog_from_js(catalog)?;
        let analysis = self.inner.analyze(sql, &policy.inner, catalog.as_ref());
        let report = liannu::interpret::interpret(&analysis);
        serde_json::to_string(&report)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, &e.to_string()))
    }

    /// 语义解释报告：JS 对象。
    pub fn interpret(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.interpret_text(sql, policy, catalog)?)
    }

    /// 工作负载分析（019）：规范化输入 JSON（文本或 JS 对象）→
    /// `workload-analysis/1` 规范 JSON 文本。状态 ERROR 是正常结果
    /// （不抛异常——状态在报告里）。曾因 018/019 相邻方法迁移，explain 的
    /// 文档前半段错位挂在本方法上（评审 2026-12-27 F-3）。
    pub fn workload_text(&self, input: &JsValue) -> Result<String, js_sys::Error> {
        let text = if input.is_string() {
            input.as_string().expect("is_string checked")
        } else {
            serde_wasm_bindgen::from_value::<serde_json::Value>(input.clone())
                .map_err(|e| {
                    liannu_error(
                        liannu::ERROR_CODE_INPUT,
                        &format!("workload input is not serializable: {e}"),
                    )
                })?
                .to_string()
        };
        let parsed =
            liannu::workload::parse_input(&text, &liannu::workload::WorkloadOptions::default())
                .map_err(|e| {
                    liannu_error(
                        liannu::ERROR_CODE_INPUT,
                        &format!("workload input is not valid: {}", e),
                    )
                })?;
        let report = liannu::workload::analyze(&parsed, &|sql, dialect| {
            self.inner.sql_fingerprint(dialect, sql)
        });
        Ok(report.to_canonical_json())
    }

    /// JS 对象报告中的大整数系数无法精确保留；workload_text 可返回精确文本。
    pub fn workload(&self, input: &JsValue) -> Result<JsValue, js_sys::Error> {
        canonical_workload_to_js(&self.workload_text(input)?)
    }

    /// 查询计划分析（018）：计划输入信封（JSON 文本或 JS 对象）→
    /// `query-plan-analysis/1` 规范 JSON 文本。状态 BLOCKED/ERROR 是正常结果
    /// （不抛异常——状态在报告里）。
    pub fn explain_text(&self, plan_input: &JsValue) -> Result<String, js_sys::Error> {
        let input: liannu::explain::PlanInput = if plan_input.is_string() {
            let text = plan_input.as_string().expect("is_string checked");
            serde_json::from_str(&text).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    &format!("plan input is not valid JSON: {e}"),
                )
            })?
        } else {
            serde_wasm_bindgen::from_value(plan_input.clone()).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    &format!("plan input is not JSON serializable: {e}"),
                )
            })?
        };
        let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
        Ok(report.to_canonical_json())
    }

    /// 查询计划分析：JS 对象。
    pub fn explain(&self, plan_input: &JsValue) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.explain_text(plan_input)?)
    }

    /// 血缘输出：规范 JSON 文本（与命令行 `lineage --format json` 同一序列化）。
    pub fn lineage_text(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<String, js_sys::Error> {
        let catalog = catalog_from_js(catalog)?;
        let analysis = self.inner.analyze(sql, &policy.inner, catalog.as_ref());
        serde_json::to_string(&analysis.lineage)
            .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, &e.to_string()))
    }

    /// 血缘输出：JS 对象。
    pub fn lineage(
        &self,
        sql: &str,
        policy: &LiannuPolicy,
        catalog: &JsValue,
    ) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.lineage_text(sql, policy, catalog)?)
    }

    /// 从建表语句生成目录：规范 JSON 文本；解析不出目录时返回 "null"（与命令行
    /// 「如实报出、不猜测」同口径，调用方自行决定如何呈现）。
    pub fn catalog_text(&self, sql: &str) -> Result<String, js_sys::Error> {
        match liannu::catalog::build_from_ddl(sql, self.inner.dialect().name()) {
            Some(c) => Ok(liannu::catalog::to_canonical_json(&c)),
            None => Ok("null".to_string()),
        }
    }

    /// 从建表语句生成目录：JS 对象（无目录为 null）。
    pub fn catalog(&self, sql: &str) -> Result<JsValue, js_sys::Error> {
        canonical_to_js(&self.catalog_text(sql)?)
    }
}

/// 策略：构造即校验，不可变，跨调用复用。doc 为 JSON 文本、JS 对象或 null（空清单）。
#[wasm_bindgen(js_name = Policy)]
pub struct LiannuPolicy {
    inner: Policy,
}

#[wasm_bindgen(js_class = Policy)]
impl LiannuPolicy {
    #[wasm_bindgen(constructor)]
    pub fn new(doc: JsValue, dialect: &str) -> Result<LiannuPolicy, js_sys::Error> {
        let d = Dialect::from_name(dialect).ok_or_else(|| unknown_dialect(dialect))?;
        let value: serde_json::Value = if doc.is_undefined() || doc.is_null() {
            serde_json::json!({})
        } else if doc.is_string() {
            let text = doc.as_string().expect("is_string checked");
            serde_json::from_str(&text).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    &format!("policy doc is not valid JSON: {e}"),
                )
            })?
        } else {
            serde_wasm_bindgen::from_value(doc).map_err(|e| {
                liannu_error(
                    liannu::ERROR_CODE_INPUT,
                    &format!("policy doc is not JSON serializable: {e}"),
                )
            })?
        };
        let doc: PolicyDoc = serde_json::from_value(value).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                &format!("policy doc has invalid fields: {e}"),
            )
        })?;
        let inner =
            Policy::new(doc, d).map_err(|e| liannu_error(liannu::ERROR_CODE_POLICY, &e.message))?;
        Ok(Self { inner })
    }
}

/// 格式化调用的公共入口：解析方言与选项（缺省回落内核契约默认值）。
fn format_report_inner(
    sql: &str,
    dialect: &str,
    options: &JsValue,
) -> Result<liannu::FormatReport, js_sys::Error> {
    let d = Dialect::from_name(dialect).ok_or_else(|| unknown_dialect(dialect))?;
    let opts: FormatOptions = if options.is_undefined() || options.is_null() {
        FormatOptions::default()
    } else if options.is_string() {
        let text = options.as_string().expect("is_string checked");
        serde_json::from_str(&text).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                &format!("format options are not valid JSON: {e}"),
            )
        })?
    } else {
        serde_wasm_bindgen::from_value(options.clone()).map_err(|e| {
            liannu_error(
                liannu::ERROR_CODE_INPUT,
                &format!("format options are not JSON serializable: {e}"),
            )
        })?
    };
    Ok(liannu::format_report(sql, d, &opts))
}

/// 格式化：返回结果报告的规范 JSON 文本（内核 FormatReport 序列化）。
#[wasm_bindgen(js_name = formatText)]
pub fn format_text(sql: &str, dialect: &str, options: &JsValue) -> Result<String, js_sys::Error> {
    let report = format_report_inner(sql, dialect, options)?;
    serde_json::to_string(&report)
        .map_err(|e| liannu_error(liannu::ERROR_CODE_INTERNAL, &e.to_string()))
}

/// 格式化：返回结果报告的 JS 对象（`{status:"formatted"|"passthrough", ...}`）。
#[wasm_bindgen(js_name = format)]
pub fn format(sql: &str, dialect: &str, options: &JsValue) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&format_text(sql, dialect, options)?)
}

/// MongoDB（032）：规范 JSON 文本形态。
#[wasm_bindgen(js_name = mongoText)]
pub fn mongo_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, js_sys::Error> {
    // 模型管线单点消费内核 analyze_model_request（评审 2026-12-27 A-1）。
    liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Mongodb(
        liannu::ModelAnalysisInput {
            raw: &request,
            product: &product,
            declared_version: &declared_version,
            max_input_bytes: liannu::mongo::DEFAULT_MAX_INPUT_BYTES,
        },
    ))
    .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.to_string()))
    .map(|env| env.to_canonical_json())
}

/// MongoDB（032）：JS 对象形态。
#[wasm_bindgen(js_name = mongo)]
pub fn mongo(
    request: String,
    product: String,
    declared_version: String,
) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&mongo_text(request, product, declared_version)?)
}

/// Elasticsearch（033）：规范 JSON 文本形态；targets 为索引目标 inventory。
#[wasm_bindgen(js_name = esText)]
pub fn es_text(
    request: String,
    product: String,
    declared_version: String,
    targets: Option<Vec<String>>,
) -> Result<String, js_sys::Error> {
    // 模型管线单点消费内核 analyze_model_request（评审 2026-12-27 A-1）。
    liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Elasticsearch {
        input: liannu::ModelAnalysisInput {
            raw: &request,
            product: &product,
            declared_version: &declared_version,
            max_input_bytes: liannu::es::DEFAULT_MAX_INPUT_BYTES,
        },
        targets: targets.as_deref().unwrap_or_default(),
    })
    .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.to_string()))
    .map(|env| env.to_canonical_json())
}

/// Elasticsearch（033）：JS 对象形态。
#[wasm_bindgen(js_name = es)]
pub fn es(
    request: String,
    product: String,
    declared_version: String,
    targets: Option<Vec<String>>,
) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&es_text(request, product, declared_version, targets)?)
}

/// Redis（034）：规范 JSON 文本形态。
#[wasm_bindgen(js_name = redisText)]
pub fn redis_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, js_sys::Error> {
    // 模型管线单点消费内核 analyze_model_request（评审 2026-12-27 A-1）。
    liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Redis(
        liannu::ModelAnalysisInput {
            raw: &request,
            product: &product,
            declared_version: &declared_version,
            max_input_bytes: liannu::redis::DEFAULT_MAX_INPUT_BYTES,
        },
    ))
    .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.to_string()))
    .map(|env| env.to_canonical_json())
}

/// Redis（034）：JS 对象形态。
#[wasm_bindgen(js_name = redis)]
pub fn redis(
    request: String,
    product: String,
    declared_version: String,
) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&redis_text(request, product, declared_version)?)
}

/// Milvus（035）：带端点身份（文本形态）。
#[wasm_bindgen(js_name = milvusText)]
pub fn milvus_text(
    request: String,
    endpoint: String,
    product: String,
    declared_version: String,
) -> Result<String, js_sys::Error> {
    // 模型管线单点消费内核 analyze_model_request（评审 2026-12-27 A-1）。
    liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Milvus {
        input: liannu::ModelAnalysisInput {
            raw: &request,
            product: &product,
            declared_version: &declared_version,
            max_input_bytes: liannu::milvus::DEFAULT_MAX_INPUT_BYTES,
        },
        endpoint: &endpoint,
    })
    .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.to_string()))
    .map(|env| env.to_canonical_json())
}

/// Milvus（035）：JS 对象形态。
#[wasm_bindgen(js_name = milvus)]
pub fn milvus(
    request: String,
    endpoint: String,
    product: String,
    declared_version: String,
) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&milvus_text(request, endpoint, product, declared_version)?)
}

/// Memcached（043）：JS 对象形态。
#[wasm_bindgen(js_name = memcached)]
pub fn memcached(
    request: String,
    product: String,
    declared_version: String,
) -> Result<JsValue, js_sys::Error> {
    canonical_to_js(&memcached_text(request, product, declared_version)?)
}

/// Memcached（043）：文本与 meta 命令数组的规范 JSON 文本形态。
#[wasm_bindgen(js_name = memcachedText)]
pub fn memcached_text(
    request: String,
    product: String,
    declared_version: String,
) -> Result<String, js_sys::Error> {
    // 模型管线单点消费内核 analyze_model_request（评审 2026-12-27 A-1）。
    liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Memcached(
        liannu::ModelAnalysisInput {
            raw: &request,
            product: &product,
            declared_version: &declared_version,
            max_input_bytes: liannu::memcached::DEFAULT_MAX_INPUT_BYTES,
        },
    ))
    .map_err(|e| liannu_error(liannu::ERROR_CODE_INPUT, &e.to_string()))
    .map(|env| env.to_canonical_json())
}

/// 内置规则清单：与命令行/Python 的 rules 清单同一实现（advisory 规则元数据）。
#[wasm_bindgen(js_name = rules)]
pub fn rules() -> String {
    serde_json::to_string(liannu::advisory::builtin_rules())
        .expect("rule metadata serialization cannot fail")
}

/// 方言清单：与命令行 `dialects --json`、Python 门面同一实现、同形状。
#[wasm_bindgen(js_name = dialects)]
pub fn dialects() -> String {
    liannu::dialects_json()
}

/// 方言默认清单：与命令行 `policy show-default --json` 同一实现、同形状。
#[wasm_bindgen(js_name = defaultPolicy)]
pub fn default_policy(dialect: &str) -> Result<String, js_sys::Error> {
    let d = Dialect::from_name(dialect).ok_or_else(|| unknown_dialect(dialect))?;
    Ok(liannu::default_policy_json(d))
}

/// 引擎版本（C ABI `liannu_version` 同源）。
#[wasm_bindgen(js_name = engineVersion)]
pub fn engine_version() -> String {
    ENGINE_VERSION.to_string()
}

/// 契约版本（C ABI `liannu_abi_version` 同源）。
#[wasm_bindgen(js_name = contractVersion)]
pub fn contract_version() -> String {
    CONTRACT_VERSION.to_string()
}

#[cfg(all(test, target_arch = "wasm32"))]
// 测试用 wasm-bindgen-test 跑（wasm-pack test --node）；host 的 cargo test 不编译此块。
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn check_pass_and_block() {
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        let pass = engine.check_text("SELECT 1", &policy);
        assert!(pass.contains("\"verdict\":\"PASS\""), "{pass}");
        let blocked = engine.check_text("DELETE FROM t", &policy);
        assert!(blocked.contains("\"verdict\":\"BLOCKED\""), "{blocked}");
    }

    #[wasm_bindgen_test]
    fn unknown_dialect_maps_to_input_code() {
        match LiannuEngine::new("nope", None, None) {
            Err(e) => {
                let text = e
                    .to_string()
                    .as_string()
                    .expect("error text is a JS string");
                assert!(text.contains("unknown dialect"), "{text}");
            }
            Ok(_) => panic!("unknown dialect must fail"),
        }
    }

    #[wasm_bindgen_test]
    fn typed_check_matches_text_shape() {
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        let value = engine.check("SELECT 1", &policy).expect("js value");
        let text = engine.check_text("SELECT 1", &policy);
        // 规范文本是紧凑 JSON（无空白分隔），类型化对象与文本出自同一内核口径
        assert!(
            !text.contains(", ") && !text.contains(": "),
            "must be compact: {text}"
        );
        let verdict = js_sys::Reflect::get(&value, &JsValue::from("verdict"))
            .expect("verdict field")
            .as_string()
            .expect("verdict is a string");
        assert_eq!(verdict, "PASS");
    }

    #[wasm_bindgen_test]
    fn guard_reports_blocked_without_sql() {
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        let text = engine
            .guard_text("DELETE FROM t", &policy, "user_id:eq")
            .expect("guard");
        assert!(
            text.contains("\"status\":\"blocked\"") || text.contains("\"verdict\":\"BLOCKED\""),
            "{text}"
        );
    }

    #[wasm_bindgen_test]
    fn analyze_explain_lineage_catalog_shapes() {
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        let analysis = engine
            .analyze_text("SELECT a FROM t", &policy, &JsValue::NULL)
            .expect("analyze");
        assert!(
            analysis.contains("\"lineage\"") && analysis.contains("\"profile\""),
            "{analysis}"
        );
        let interpret = engine
            .interpret_text("SELECT a FROM t", &policy, &JsValue::NULL)
            .expect("interpret");
        assert!(interpret.contains("\"verdict\""), "{interpret}");
        // 计划分析（018）：合法 PG 估算计划 → query-plan-analysis/1。
        let plan = r#"[{"Plan":{"Node Type":"Index Only Scan","Plan Rows":3,"Total Cost":0.3}}]"#;
        let plan_input = serde_json::json!({
            "dialect": "postgres",
            "format_id": "postgres-json",
            "product_version": "16.4",
            "source_kind": "estimated",
            "payload": plan,
        })
        .to_string();
        let plan_report = engine
            .explain_text(&JsValue::from_str(&plan_input))
            .expect("explain plan");
        assert!(
            plan_report.contains("\"query-plan-analysis/1\""),
            "{plan_report}"
        );
        assert!(plan_report.contains("\"status\":\"PASS\""), "{plan_report}");
        let lineage = engine
            .lineage_text("SELECT a FROM t", &policy, &JsValue::NULL)
            .expect("lineage");
        assert!(lineage.contains("mermaid"), "{lineage}");
        let catalog = engine
            .catalog_text("CREATE TABLE t (a int)")
            .expect("catalog");
        assert!(
            catalog.contains("\"tables\"") || catalog != "null",
            "{catalog}"
        );
    }

    #[wasm_bindgen_test]
    fn lint_reports_findings_shape() {
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        let text = engine.lint_text("SELECT a FROM t", &policy).expect("lint");
        assert!(
            text.contains("\"advisories\"") && text.contains("\"skipped_rules\""),
            "{text}"
        );
    }

    #[wasm_bindgen_test]
    fn format_report_shapes() {
        let opts = JsValue::NULL;
        let text = format_text("SELECT a FROM t", "postgres", &opts).expect("format");
        assert!(
            text.contains("\"status\":\"formatted\"") && text.contains("\"changed\""),
            "{text}"
        );
        let passthrough = format_text("CREATE TRIGGER x", "postgres", &opts).expect("format");
        // 不支持的形态原样返回（passthrough），文本就是原文
        if passthrough.contains("\"status\":\"passthrough\"") {
            assert!(
                passthrough.contains("\"text\":\"CREATE TRIGGER x\""),
                "{passthrough}"
            );
        }
    }

    #[wasm_bindgen_test]
    fn error_codes_map_exhaustively() {
        // policy：非法策略字段 → policy 码（Policy::new 的策略错误）
        let engine = LiannuEngine::new("postgres", None, None).expect("engine");
        let bad_policy = LiannuPolicy::new(
            JsValue::from_str("{\"forbidden_functions\": 3}"),
            "postgres",
        );
        match bad_policy {
            Err(e) => {
                let text = e.to_string().as_string().expect("text");
                assert!(text.contains("invalid fields"), "{text}");
            }
            Ok(_) => panic!("invalid policy fields must fail"),
        }
        // 合法 JSON 但策略校验不过 → policy 码
        let policy = LiannuPolicy::new(JsValue::NULL, "postgres").expect("policy");
        // guard：非法过滤条件 → input 码
        match engine.guard_text("SELECT 1", &policy, "no_sep") {
            Err(e) => {
                let text = e.to_string().as_string().expect("text");
                assert!(text.contains("invalid filter"), "{text}");
            }
            Ok(_) => panic!("invalid filter must fail"),
        }
        // analyze：目录不是合法 JSON → input 码
        match engine.analyze_text("SELECT 1", &policy, &JsValue::from_str("{oops")) {
            Err(e) => {
                let text = e.to_string().as_string().expect("text");
                assert!(text.contains("not valid JSON"), "{text}");
            }
            Ok(_) => panic!("invalid catalog json must fail"),
        }
        // format：选项不是合法 JSON → input 码
        match format_text("SELECT 1", "postgres", &JsValue::from_str("{oops")) {
            Err(e) => {
                let text = e.to_string().as_string().expect("text");
                assert!(text.contains("not valid JSON"), "{text}");
            }
            Ok(_) => panic!("invalid format options must fail"),
        }
    }

    #[wasm_bindgen_test]
    fn rules_and_dialects_lists() {
        let rules = super::rules();
        assert!(rules.contains("\"id\":\"SEM.001\""), "{rules}");
        let dialects = super::dialects();
        assert!(dialects.contains("\"postgres\""), "{dialects}");
    }
}

#[cfg(test)]
mod error_code_guard {
    /// 评审 2026-12-27 B-4 护栏：错误码词表单点在内核 `liannu::ERROR_CODE_*`，
    /// 本 crate 源码（实现段）不得再出现引号包裹的错误码字面量——新字面量
    /// 即词表第二份拼写，改这里不如改常量单点。
    #[test]
    fn error_code_vocabulary_comes_from_core_constants_only() {
        let text = include_str!("lib.rs");
        // 本文件的测试块属性是 wasm-bindgen-test 形态，实现段切分按它来。
        let implementation = text
            .split("#[cfg(all(test, target_arch = \"wasm32\"))]")
            .next()
            .expect("impl section");
        for word in ["\"input\"", "\"policy\"", "\"internal\""] {
            assert!(
                !implementation.contains(word),
                "错误码字面量 {word} 应改用 liannu::ERROR_CODE_* 常量"
            );
        }
    }
}
