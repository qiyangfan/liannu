//! Elasticsearch Query DSL 静态分析（033）：`_search` 请求体 → 结构风险报告。
//!
//! 输入面冻结 Elasticsearch 9.6：body 顶层字段、查询类型、聚合类型三张封闭表，
//! 未知键一律 fail-closed 拒绝（版本 bump 扩表走 ADR 与语料补样例）。索引目标
//! 在 URL 不在 body：`targets` 是调用方从 URL 填入的纯 inventory，引擎只承载
//! 不判越权。规则证据与措辞见 change 033 research.md：cost 类发现全部 can/may
//! 级 hedging，不冒称实测；部分结果语义只报「请求方声明了早停/限时」。

use crate::envelope::{build, EnvelopeBuild, EvidenceCategory, ModelEnvelope, ModelKind};
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 负载契约版本。
pub const CONTRACT_VERSION: &str = "elasticsearch-analysis/1";

/// 输入上限默认值。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 64 * 1024;

/// 官方文档化默认分页窗口（`index.max_result_window` 默认值；按索引可配——
/// 发现说明用「超过文档化默认值」口径）。
pub const DEFAULT_RESULT_WINDOW: i64 = 10_000;

/// 官方默认 fuzzy max_expansions。
const DEFAULT_MAX_EXPANSIONS: i64 = 50;
/// cardinality 聚合的官方 precision_threshold 上限。
const CARDINALITY_PRECISION_THRESHOLD: i64 = 40_000;

/// 官方默认 terms 聚合 size。
const DEFAULT_TERMS_SIZE: i64 = 10;

/// 输入选项。
#[derive(Debug, Clone, Copy)]
pub struct EsOptions {
    pub max_input_bytes: usize,
}

impl Default for EsOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

/// 来源声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EsDeclaration {
    pub product: String,
    pub declared_version: String,
}

/// 稳定输入错误码。
pub mod code {
    pub const INPUT_MALFORMED: &str = "ES_INPUT_MALFORMED";
    pub const INPUT_TOO_LARGE: &str = "ES_INPUT_TOO_LARGE";
    pub const UNKNOWN_FIELD: &str = "ES_UNKNOWN_FIELD";
    pub const UNKNOWN_QUERY_TYPE: &str = "ES_UNKNOWN_QUERY_TYPE";
    pub const UNKNOWN_AGG_TYPE: &str = "ES_UNKNOWN_AGG_TYPE";
}

/// 拦截码（封闭码表）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EsCode {
    // 错误级。
    InputMalformed,
    InputTooLarge,
    UnknownField,
    UnknownQueryType,
    UnknownAggType,
    // 拦截级。
    FullScanShape,
    LeadingWildcard,
    ScriptExecution,
    DeepPaginationWindow,
    UnboundedAggregation,
    PartialResults,
    FieldExposure,
    ExpensiveTermShape,
    AllFieldsQuery,
}

/// 一条发现。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct EsFinding {
    pub code: EsCode,
    pub message: String,
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    crate::envelope::fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// 模型负载。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct EsPayload {
    #[schemars(schema_with = "contract_version_schema")]
    pub contract_version: &'static str,
    /// 索引目标清单（调用方从 URL 填入的 inventory；引擎不判越权）。
    pub targets: Vec<String>,
    pub findings: Vec<EsFinding>,
}

/// 解析后的请求形态（失败捕获为变体）。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum EsRequest {
    Body(Value),
    Invalid { code: &'static str, message: String },
}

/// 分析输入。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct EsInput {
    pub product: String,
    pub declared_version: String,
    pub targets: Vec<String>,
    pub request: EsRequest,
}

// ---------------------------------------------------------------------------
// 冻结字段面（9.6）
// ---------------------------------------------------------------------------

/// `_search` body 顶层字段（含官方 `aggs` 简写）。
const TOP_LEVEL_FIELDS: &[&str] = &[
    "query",
    "aggregations",
    "aggs",
    "from",
    "size",
    "sort",
    "_source",
    "fields",
    "docvalue_fields",
    "stored_fields",
    "script_fields",
    "track_total_hits",
    "terminate_after",
    "timeout",
    "search_after",
    "pit",
    "min_score",
    "post_filter",
    "indices_boost",
    "knn",
    "runtime_mappings",
    "highlight",
    "suggest",
    "rescore",
    "collapse",
    "explain",
    "profile",
    "version",
    "track_scores",
    "stats",
    "seq_no_primary_term",
    "ext",
    "retriever",
    "rank",
    "slice",
];

/// 查询类型（query 容器位置的键）。
const QUERY_TYPES: &[&str] = &[
    "match_all",
    "match_none",
    "bool",
    "boosting",
    "constant_score",
    "dis_max",
    "distance_feature",
    "function_score",
    "script",
    "script_score",
    "knn",
    "semantic",
    "nested",
    "has_child",
    "has_parent",
    "ids",
    "exists",
    "percolate",
    "prefix",
    "wildcard",
    "regexp",
    "fuzzy",
    "range",
    "term",
    "terms",
    "match",
    "match_bool_prefix",
    "match_phrase",
    "match_phrase_prefix",
    "multi_match",
    "combined_fields",
    "query_string",
    "simple_query_string",
    "intervals",
    "more_like_this",
    "geo_shape",
    "geo_bounding_box",
    "geo_distance",
    "rank_feature",
    "wrapper",
    "pinned",
    "span_containing",
    "span_field_masking",
    "span_first",
    "span_multi",
    "span_near",
    "span_not",
    "span_or",
    "span_term",
    "span_within",
];

/// 聚合类型（聚合对象位置的类型键）。
const AGG_TYPES: &[&str] = &[
    "terms",
    "significant_terms",
    "significant_text",
    "rare_terms",
    "multi_terms",
    "range",
    "date_range",
    "ip_range",
    "filter",
    "filters",
    "missing",
    "nested",
    "reverse_nested",
    "global",
    "sampler",
    "diversified_sampler",
    "composite",
    "adjacency_matrix",
    "children",
    "parent",
    "date_histogram",
    "auto_date_histogram",
    "histogram",
    "geo_distance",
    "geohash_grid",
    "geotile_grid",
    "variable_width_histogram",
    "avg",
    "max",
    "min",
    "sum",
    "value_count",
    "stats",
    "extended_stats",
    "percentiles",
    "percentile_ranks",
    "cardinality",
    "top_hits",
    "weighted_avg",
    "median_absolute_deviation",
    "boxplot",
    "string_stats",
    "matrix_stats",
    "geo_bounds",
    "geo_centroid",
    "scripted_metric",
    "top_metrics",
    "avg_bucket",
    "max_bucket",
    "min_bucket",
    "sum_bucket",
    "stats_bucket",
    "extended_stats_bucket",
    "percentiles_bucket",
    "derivative",
    "cumulative_sum",
    "bucket_script",
    "bucket_selector",
    "bucket_sort",
    "serial_diff",
    "moving_avg",
    "moving_fn",
    "moving_percentiles",
    "normalize",
];

// ---------------------------------------------------------------------------
// 解析入口
// ---------------------------------------------------------------------------

/// 解析请求体（入口边界调用）。
///
/// 来源声明为空是调用方用法错误层（Err）；body 内容问题（大小 / JSON / 未知
/// 字段 / 未知查询或聚合类型）捕获为 `Invalid`，产出 ERROR 报告。
pub fn parse_input(
    raw: &str,
    declaration: EsDeclaration,
    targets: Vec<String>,
    options: &EsOptions,
) -> Result<EsInput, crate::envelope::EnvelopeError> {
    let EsDeclaration {
        product,
        declared_version,
    } = declaration;
    if product.trim().is_empty() {
        return Err(crate::envelope::EnvelopeError {
            code: crate::envelope::code::EMPTY_DECLARATION,
            message: "product declaration must not be empty".to_string(),
        });
    }
    if declared_version.trim().is_empty() {
        return Err(crate::envelope::EnvelopeError {
            code: crate::envelope::code::EMPTY_DECLARATION,
            message: "declared_version must not be empty".to_string(),
        });
    }
    let invalid = |code: &'static str, message: String| {
        Ok(EsInput {
            product: product.clone(),
            declared_version: declared_version.clone(),
            targets: targets.clone(),
            request: EsRequest::Invalid { code, message },
        })
    };
    if raw.len() > options.max_input_bytes {
        return invalid(
            code::INPUT_TOO_LARGE,
            format!(
                "input is {} bytes; limit is {} bytes",
                raw.len(),
                options.max_input_bytes
            ),
        );
    }
    let body: Value = match crate::envelope::parse_json_value(raw) {
        Ok(v) => v,
        Err(e) => {
            return invalid(
                code::INPUT_MALFORMED,
                format!("invalid search body json: {e}"),
            )
        }
    };
    let Some(obj) = body.as_object() else {
        return invalid(
            code::INPUT_MALFORMED,
            "search body must be a json object".to_string(),
        );
    };
    for key in obj.keys() {
        if !TOP_LEVEL_FIELDS.contains(&key.as_str()) {
            return invalid(
                code::UNKNOWN_FIELD,
                format!("unknown search body field {key:?} (field surface frozen at 9.6)"),
            );
        }
    }
    for query_field in ["query", "post_filter"] {
        if let Some(query) = obj.get(query_field) {
            if !query.is_object() {
                return invalid(
                    code::INPUT_MALFORMED,
                    format!("{query_field} must be a JSON query object"),
                );
            }
            if let Err((key, ctx)) = validate_query(query) {
                return invalid(
                    code::UNKNOWN_QUERY_TYPE,
                    format!(
                        "unknown query type {key:?} in {query_field}/{ctx} (query surface frozen at 9.6)"
                    ),
                );
            }
        }
    }
    if let Some(retriever) = obj.get("retriever") {
        let mut queries = Vec::new();
        collect_retriever_queries(retriever, &mut queries);
        for query in queries {
            if !query.is_object() {
                return invalid(
                    code::INPUT_MALFORMED,
                    "retriever standard query must be a JSON query object".to_string(),
                );
            }
            if let Err((key, ctx)) = validate_query(query) {
                return invalid(
                    code::UNKNOWN_QUERY_TYPE,
                    format!(
                        "unknown query type {key:?} in retriever/standard/query/{ctx} (query surface frozen at 9.6)"
                    ),
                );
            }
        }
    }
    if let Some(rescore) = obj.get("rescore") {
        let entries = match rescore {
            Value::Array(entries) => entries.as_slice(),
            Value::Object(_) => std::slice::from_ref(rescore),
            _ => {
                return invalid(
                    code::INPUT_MALFORMED,
                    "rescore must be an object or array of objects".to_string(),
                );
            }
        };
        for entry in entries {
            if let Some(rescore_query) = entry
                .get("query")
                .and_then(|query| query.get("rescore_query"))
            {
                if !rescore_query.is_object() {
                    return invalid(
                        code::INPUT_MALFORMED,
                        "rescore_query must be a JSON query object".to_string(),
                    );
                }
                if let Err((key, ctx)) = validate_query(rescore_query) {
                    return invalid(
                        code::UNKNOWN_QUERY_TYPE,
                        format!(
                            "unknown query type {key:?} in rescore/query/rescore_query/{ctx} (query surface frozen at 9.6)"
                        ),
                    );
                }
            }
        }
    }
    if let Some(knn) = obj.get("knn") {
        let clauses = knn
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(std::slice::from_ref(knn));
        for clause in clauses {
            if let Some(filter) = clause.get("filter") {
                if let Err((key, ctx)) = validate_query(filter) {
                    return invalid(
                        code::UNKNOWN_QUERY_TYPE,
                        format!(
                            "unknown query type {key:?} in knn/filter/{ctx} (query surface frozen at 9.6)"
                        ),
                    );
                }
            }
        }
    }
    for agg_key in ["aggregations", "aggs"] {
        if let Some(a) = obj.get(agg_key) {
            if let Err((key, ctx)) = validate_aggs(a) {
                return invalid(
                    code::UNKNOWN_AGG_TYPE,
                    format!("unknown aggregation type {key:?} in {ctx} (aggregation surface frozen at 9.6)"),
                );
            }
            if let Err((key, ctx)) = validate_agg_filter_queries(a) {
                return invalid(
                    code::UNKNOWN_QUERY_TYPE,
                    format!("unknown query type {key:?} in {ctx} (query surface frozen at 9.6)"),
                );
            }
        }
    }
    Ok(EsInput {
        product,
        declared_version,
        targets,
        request: EsRequest::Body(body),
    })
}

/// 收集 standard 与 compound retriever 中的标准查询。
fn collect_retriever_queries<'a>(retriever: &'a Value, queries: &mut Vec<&'a Value>) {
    if let Some(query) = retriever
        .get("standard")
        .and_then(|standard| standard.get("query"))
    {
        queries.push(query);
    }
    for compound in ["rrf", "linear"] {
        if let Some(children) = retriever
            .get(compound)
            .and_then(|value| value.get("retrievers"))
            .and_then(Value::as_array)
        {
            for child in children {
                collect_retriever_queries(child, queries);
            }
        }
    }
}

/// wrapper 查询的 query 字段是 Base64 编码的查询类型对象。
fn decode_wrapper_query(inner: &Value) -> Result<Value, String> {
    let encoded = inner
        .get("query")
        .and_then(Value::as_str)
        .ok_or_else(|| "wrapper query must be a base64 string".to_string())?;
    let decoded = BASE64_STANDARD
        .decode(encoded)
        .map_err(|_| "wrapper query is not valid base64".to_string())?;
    let query: Value = serde_json::from_slice(&decoded)
        .map_err(|_| "wrapper query does not contain valid JSON".to_string())?;
    if !query.is_object() {
        return Err("wrapper query must decode to an object".to_string());
    }
    Ok(query)
}

/// 查询容器校验：容器对象的键 = 查询类型；复合查询递归其子查询。
fn validate_query(container: &Value) -> Result<(), (String, String)> {
    fn walk(container: &Value, ctx: &str, err: &mut Option<(String, String)>) {
        if err.is_some() {
            return;
        }
        if let Some(items) = container.as_array() {
            for item in items {
                walk(item, ctx, err);
            }
            return;
        }
        let Some(obj) = container.as_object() else {
            return;
        };
        if obj.is_empty() {
            // `query: {}` 官方语义 = match_all（count API 文档），不是未知类型。
            return;
        }
        if obj.len() > 1 {
            // 容器含多个查询类型键：非法形态（fail-closed）。
            let keys: Vec<String> = obj.keys().cloned().collect();
            *err = Some((keys.join(","), format!("{ctx} (multiple query types)")));
            return;
        }
        let ty = obj.keys().next().cloned().unwrap_or_default();
        if !QUERY_TYPES.contains(&ty.as_str()) {
            *err = Some((ty.clone(), ctx.to_string()));
            return;
        }
        let inner = obj.values().next().cloned().unwrap_or(Value::Null);
        let sub_ctx = format!("{ctx}/{ty}");
        match ty.as_str() {
            "bool" => {
                for clause in ["must", "should", "filter", "must_not"] {
                    if let Some(v) = inner.get(clause) {
                        walk(v, &sub_ctx, err);
                    }
                }
            }
            "constant_score" => walk(inner.get("filter").unwrap_or(&Value::Null), &sub_ctx, err),
            "function_score" => {
                walk(inner.get("query").unwrap_or(&Value::Null), &sub_ctx, err);
                if let Some(functions) = inner.get("functions").and_then(Value::as_array) {
                    for function in functions {
                        walk(
                            function.get("filter").unwrap_or(&Value::Null),
                            &sub_ctx,
                            err,
                        );
                    }
                }
            }
            "boosting" => {
                walk(inner.get("positive").unwrap_or(&Value::Null), &sub_ctx, err);
                walk(inner.get("negative").unwrap_or(&Value::Null), &sub_ctx, err);
            }
            "nested" | "has_child" | "has_parent" | "script_score" => {
                walk(inner.get("query").unwrap_or(&Value::Null), &sub_ctx, err);
            }
            "knn" => walk(inner.get("filter").unwrap_or(&Value::Null), &sub_ctx, err),
            "pinned" => walk(inner.get("organic").unwrap_or(&Value::Null), &sub_ctx, err),
            "dis_max" => walk(inner.get("queries").unwrap_or(&Value::Null), &sub_ctx, err),
            "span_containing" | "span_within" => {
                walk(inner.get("big").unwrap_or(&Value::Null), &sub_ctx, err);
                walk(inner.get("little").unwrap_or(&Value::Null), &sub_ctx, err);
            }
            "span_first" | "span_multi" | "span_field_masking" => {
                walk(
                    inner
                        .get("match")
                        .or_else(|| inner.get("query"))
                        .unwrap_or(&Value::Null),
                    &sub_ctx,
                    err,
                );
            }
            "span_near" | "span_or" => {
                walk(inner.get("clauses").unwrap_or(&Value::Null), &sub_ctx, err);
            }
            "span_not" => {
                walk(inner.get("include").unwrap_or(&Value::Null), &sub_ctx, err);
                walk(inner.get("exclude").unwrap_or(&Value::Null), &sub_ctx, err);
            }
            "wrapper" => match decode_wrapper_query(&inner) {
                Ok(query) => walk(&query, &sub_ctx, err),
                Err(reason) => {
                    *err = Some(("wrapper".to_string(), format!("{sub_ctx} ({reason})")))
                }
            },
            _ => {}
        }
    }
    let mut err = None;
    walk(container, "query", &mut err);
    match err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// 聚合校验：聚合对象 = 类型键 + 可选 aggs 子聚合；递归。
fn validate_aggs(container: &Value) -> Result<(), (String, String)> {
    fn walk(container: &Value, ctx: &str, err: &mut Option<(String, String)>) {
        if err.is_some() {
            return;
        }
        let Some(obj) = container.as_object() else {
            return;
        };
        for (name, spec) in obj {
            let Some(spec_obj) = spec.as_object() else {
                *err = Some((
                    String::new(),
                    format!("{ctx}/{name} (aggregation must be an object)"),
                ));
                return;
            };
            let sub_ctx = format!("{ctx}/{name}");
            let type_keys: Vec<&String> = spec_obj
                .keys()
                .filter(|k| {
                    k.as_str() != "aggs" && k.as_str() != "aggregations" && k.as_str() != "meta"
                })
                .collect();
            if type_keys.len() != 1 {
                let keys: Vec<String> = type_keys.iter().map(|s| (**s).clone()).collect();
                *err = Some((
                    keys.join(","),
                    format!("{sub_ctx} (expected exactly one aggregation type)"),
                ));
                return;
            }
            let ty = type_keys[0].as_str();
            if !AGG_TYPES.contains(&ty) {
                *err = Some((ty.to_string(), sub_ctx.clone()));
                return;
            }
            for sub in ["aggs", "aggregations"] {
                if let Some(v) = spec_obj.get(sub) {
                    walk(v, &sub_ctx, err);
                }
            }
        }
    }
    let mut err = None;
    walk(container, "aggs", &mut err);
    match err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// filter 聚合中的 query 同样属于冻结查询面，递归校验其查询类型。
fn validate_agg_filter_queries(container: &Value) -> Result<(), (String, String)> {
    fn walk(container: &Value, ctx: &str, err: &mut Option<(String, String)>) {
        if err.is_some() {
            return;
        }
        let Some(obj) = container.as_object() else {
            return;
        };
        for (name, spec) in obj {
            let Some(spec_obj) = spec.as_object() else {
                continue;
            };
            if spec_obj.contains_key("filter") {
                let filter_ctx = format!("{ctx}/{name}/filter");
                if let Err((key, query_ctx)) = validate_query(&spec_obj["filter"]) {
                    *err = Some((key, format!("{filter_ctx}/{query_ctx}")));
                    return;
                }
            }
            for sub in ["aggs", "aggregations"] {
                if let Some(value) = spec_obj.get(sub) {
                    walk(value, &format!("{ctx}/{name}"), err);
                }
            }
        }
    }
    let mut err = None;
    walk(container, "aggs", &mut err);
    match err {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------------------
// 分析入口
// ---------------------------------------------------------------------------

/// EsCode 的对外词（与 serde SCREAMING_SNAKE_CASE 序列化一致）。
pub fn code_name(code: EsCode) -> String {
    serde_json::to_value(code)
        .expect("code serialization cannot fail")
        .as_str()
        .expect("code is a string")
        .to_string()
}

/// 分析入口。不变量：`input` 经 [`parse_input`] 构造（声明非空由其保证）。
pub fn analyze(input: &EsInput) -> ModelEnvelope {
    let (verdict, payload) = match &input.request {
        EsRequest::Invalid { code, message } => {
            let es_code = match *code {
                code::INPUT_TOO_LARGE => EsCode::InputTooLarge,
                code::UNKNOWN_FIELD => EsCode::UnknownField,
                code::UNKNOWN_QUERY_TYPE => EsCode::UnknownQueryType,
                code::UNKNOWN_AGG_TYPE => EsCode::UnknownAggType,
                _ => EsCode::InputMalformed,
            };
            (
                crate::report::Verdict::Error,
                EsPayload {
                    contract_version: CONTRACT_VERSION,
                    targets: input.targets.clone(),
                    findings: vec![EsFinding {
                        code: es_code,
                        message: message.clone(),
                    }],
                },
            )
        }
        EsRequest::Body(body) => {
            let findings = run_rules(body);
            let verdict = if findings.is_empty() {
                crate::report::Verdict::Pass
            } else {
                crate::report::Verdict::Blocked
            };
            (
                verdict,
                EsPayload {
                    contract_version: CONTRACT_VERSION,
                    targets: input.targets.clone(),
                    findings,
                },
            )
        }
    };
    build(EnvelopeBuild {
        model: ModelKind::Elasticsearch,
        product: input.product.clone(),
        declared_version: input.declared_version.clone(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: crate::envelope::SamplingCompleteness::Complete,
        time_window: None,
        verdict,
        payload: serde_json::to_value(&payload).expect("es payload serialization cannot fail"),
    })
    .expect("es envelope declaration is non-empty by construction")
}

/// 是否为语法上无过滤条件的查询形状。
fn is_full_scan_query(query: &Value) -> bool {
    if let Some(wrapper) = query.get("wrapper") {
        return decode_wrapper_query(wrapper).is_ok_and(|decoded| is_full_scan_query(&decoded));
    }
    match query {
        Value::Object(o) if o.is_empty() => true,
        q => match q.as_object().map(|o| (o.len(), o.keys().next().cloned())) {
            Some((1, Some(t))) if t == "match_all" => true,
            Some((1, Some(t))) if t == "bool" => q
                .get("bool")
                .and_then(Value::as_object)
                .map(|o| {
                    o.is_empty()
                        || ["must", "should", "filter", "must_not"]
                            .iter()
                            .all(|clause| match o.get(*clause) {
                                None => true,
                                Some(Value::Array(items)) => items.is_empty(),
                                Some(_) => false,
                            })
                })
                .unwrap_or(false),
            _ => false,
        },
    }
}

/// 顶层 kNN 只有提供必要检索字段时才替代缺省 query 的 match_all。
fn has_top_level_knn(body: &Value) -> bool {
    fn valid_clause(value: &Value) -> bool {
        let Some(clause) = value.as_object() else {
            return false;
        };
        let field = clause.get("field").and_then(Value::as_str);
        let vector_present = clause.get("query_vector").is_some_and(Value::is_array)
            || clause
                .get("query_vector_builder")
                .is_some_and(Value::is_object);
        field.is_some_and(|field| !field.is_empty())
            && vector_present
            && clause
                .get("k")
                .and_then(Value::as_u64)
                .is_some_and(|k| k > 0)
    }

    match body.get("knn") {
        Some(Value::Array(clauses)) => !clauses.is_empty() && clauses.iter().all(valid_clause),
        Some(clause) => valid_clause(clause),
        None => false,
    }
}

/// 规则集：除 PARTIAL_RESULTS 按官方语义可各一条外，每码至多一条发现。
fn run_rules(body: &Value) -> Vec<EsFinding> {
    let mut findings = Vec::new();
    let query = body.get("query");
    let aggs = body.get("aggregations").or_else(|| body.get("aggs"));

    let mut retriever_queries = Vec::new();
    if let Some(retriever) = body.get("retriever") {
        collect_retriever_queries(retriever, &mut retriever_queries);
    }

    // FULL_SCAN_SHAPE：无 query / match_all / 空 query / 空 bool。
    let full_scan = match query {
        Some(query) => is_full_scan_query(query),
        None if has_top_level_knn(body) => false,
        None if retriever_queries.is_empty() => body.get("retriever").is_none(),
        None => retriever_queries
            .iter()
            .any(|query| is_full_scan_query(query)),
    };
    if full_scan {
        findings.push(EsFinding {
            code: EsCode::FullScanShape,
            message: "query structurally matches all documents of the target indices \
                      (match_all / empty query / empty bool); official count API treats a \
                      missing query as match_all"
                .to_string(),
        });
    }

    // LEADING_WILDCARD / EXPENSIVE_TERM_SHAPE / ALL_FIELDS_QUERY / SCRIPT_EXECUTION：
    // 递归查询树的形状收集。
    let mut leading_wildcard: Vec<String> = Vec::new();
    let mut expensive: Vec<String> = Vec::new();
    let mut all_fields: Vec<String> = Vec::new();
    if let Some(q) = query {
        collect_query_shapes(q, &mut leading_wildcard, &mut expensive, &mut all_fields);
    }
    if let Some(post_filter) = body.get("post_filter") {
        collect_query_shapes(
            post_filter,
            &mut leading_wildcard,
            &mut expensive,
            &mut all_fields,
        );
    }
    if let Some(rescore) = body.get("rescore") {
        let entries = rescore
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(std::slice::from_ref(rescore));
        for entry in entries {
            if let Some(rescore_query) = entry
                .get("query")
                .and_then(|query| query.get("rescore_query"))
            {
                collect_query_shapes(
                    rescore_query,
                    &mut leading_wildcard,
                    &mut expensive,
                    &mut all_fields,
                );
            }
        }
    }
    for query in &retriever_queries {
        collect_query_shapes(
            query,
            &mut leading_wildcard,
            &mut expensive,
            &mut all_fields,
        );
    }
    if let Some(knn) = body.get("knn") {
        let clauses = knn
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(std::slice::from_ref(knn));
        for clause in clauses {
            if let Some(filter) = clause.get("filter") {
                collect_query_shapes(
                    filter,
                    &mut leading_wildcard,
                    &mut expensive,
                    &mut all_fields,
                );
            }
        }
    }
    if let Some(a) = aggs {
        collect_agg_filter_shapes(a, &mut leading_wildcard, &mut expensive, &mut all_fields);
    }
    if !leading_wildcard.is_empty() {
        findings.push(EsFinding {
            code: EsCode::LeadingWildcard,
            message: format!(
                "leading wildcard shape(s): {} (official: a leading wildcard requires \
                 examining all terms in the index and can use an enormous amount of memory \
                 and perform very badly)",
                leading_wildcard.join("; ")
            ),
        });
    }
    if !expensive.is_empty() {
        findings.push(EsFinding {
            code: EsCode::ExpensiveTermShape,
            message: format!(
                "expensive term shape(s): {} (official: prefix queries and high \
                 max_expansions fuzzy are on the search.allow_expensive_queries management list; \
                 whether this request is actually expensive depends on the target index)",
                expensive.join("; ")
            ),
        });
    }
    if !all_fields.is_empty() {
        findings.push(EsFinding {
            code: EsCode::AllFieldsQuery,
            message: format!(
                "query_string/simple_query_string without fields: {} (default_field \
                 defaults to index.query.default_field, i.e. all eligible fields)",
                all_fields.join("; ")
            ),
        });
    }
    // SCRIPT_EXECUTION：body 任一位置的 script 键（六个入口统一承载）。
    let mut script_langs: Vec<String> = Vec::new();
    walk_key(body, "script", &mut |v| {
        if let Some(obj) = v.as_object() {
            if let Some(lang) = obj.get("lang").and_then(Value::as_str) {
                script_langs.push(lang.to_string());
            } else {
                script_langs.push("painless?".to_string());
            }
        }
    });
    // sort 的 _script 与 runtime_mappings 的 script 同属执行面。
    walk_key(body, "_script", &mut |v| {
        script_langs.push("_script sort".to_string());
        let _ = v;
    });
    if !script_langs.is_empty() {
        findings.push(EsFinding {
            code: EsCode::ScriptExecution,
            message: format!(
                "request contains script execution surface(s) (lang: {}); scripts run in \
                 the Painless sandbox (official: controlled sandbox, no filesystem/network \
                 access; scripts can result in slower search speeds)",
                script_langs.join(", ")
            ),
        });
    }

    // DEEP_PAGINATION_WINDOW。
    let from = body.get("from").and_then(as_int).unwrap_or(0);
    let size = body.get("size").and_then(as_int).unwrap_or(10);
    let window = from.saturating_add(size);
    if window > DEFAULT_RESULT_WINDOW {
        findings.push(EsFinding {
            code: EsCode::DeepPaginationWindow,
            message: format!(
                "from+size = {window} exceeds the documented default result window ({}) — the \
                 server may reject the request depending on index.max_result_window; use \
                 search_after (optionally with PIT) for deep access",
                DEFAULT_RESULT_WINDOW
            ),
        });
    }

    // UNBOUNDED_AGGREGATION。
    let mut agg_notes: Vec<String> = Vec::new();
    if let Some(a) = aggs {
        collect_agg_shapes(a, &mut agg_notes);
    }
    if !agg_notes.is_empty() {
        findings.push(EsFinding {
            code: EsCode::UnboundedAggregation,
            message: format!(
                "unbounded aggregation shape(s): {} (official: significant_terms loads \
                 every unique word into RAM; composite is expensive; large terms size \
                 pushes the aggregation close to the search.max_buckets limit)",
                agg_notes.join("; ")
            ),
        });
    }

    // PARTIAL_RESULTS：三项各自成发现（官方语义「各产出」）。
    if let Some(ta) = body.get("terminate_after").and_then(as_int) {
        if ta > 0 {
            findings.push(EsFinding {
                code: EsCode::PartialResults,
                message: format!(
                    "terminate_after = {ta}: the caller declared early termination per \
                     shard; the response may carry terminated_early and results may be \
                     partial"
                ),
            });
        }
    }
    if let Some(t) = body.get("timeout") {
        findings.push(EsFinding {
            code: EsCode::PartialResults,
            message: format!(
                "timeout = {}: the caller declared a shard-level time limit; per official \
                 response semantics timed_out means returned results may be partial or empty",
                t
            ),
        });
    }
    if let Some(tth) = body.get("track_total_hits") {
        if as_int(tth).is_some() {
            findings.push(EsFinding {
                code: EsCode::PartialResults,
                message: format!(
                    "track_total_hits = {tth}: the caller declared a hit-count upper bound; \
                     hits.total.relation may be gte (lower bound)"
                ),
            });
        }
    }

    // FIELD_EXPOSURE。
    let source = body.get("_source");
    let exposed = match source {
        None => body.get("stored_fields").is_none(),
        Some(Value::Bool(true)) => true,
        Some(Value::Bool(false)) => false,
        Some(Value::Object(o)) => {
            let has_selector = |key: &str| {
                o.get(key).is_some_and(|value| match value {
                    Value::String(pattern) => !pattern.is_empty(),
                    Value::Array(patterns) => !patterns.is_empty(),
                    _ => false,
                })
            };
            let includes_everything = o.get("includes").is_some_and(|value| match value {
                Value::String(pattern) => pattern == "*",
                Value::Array(patterns) => patterns.iter().any(|p| p.as_str() == Some("*")),
                _ => false,
            });
            !(has_selector("excludes") || (has_selector("includes") && !includes_everything))
        }
        Some(_) => false,
    };
    if exposed {
        findings.push(EsFinding {
            code: EsCode::FieldExposure,
            message: "_source is absent or true: the full document source is returned \
                      (official retrieve-selected-fields semantics); whitelist via \
                      _source.includes/excludes"
                .to_string(),
        });
    }
    findings
}

/// 递归查询树收集形状发现（wildcard/regexp/query_string/simple_query_string/
/// fuzzy/prefix）。容器位置单键 = 类型键。
fn collect_query_shapes(
    container: &Value,
    leading: &mut Vec<String>,
    expensive: &mut Vec<String>,
    all_fields: &mut Vec<String>,
) {
    fn walk(
        container: &Value,
        leading: &mut Vec<String>,
        expensive: &mut Vec<String>,
        all_fields: &mut Vec<String>,
    ) {
        if let Some(items) = container.as_array() {
            for item in items {
                walk(item, leading, expensive, all_fields);
            }
            return;
        }
        let Some(obj) = container.as_object() else {
            return;
        };
        if obj.len() != 1 {
            return;
        }
        let Some(ty) = obj.keys().next() else { return };
        let inner = obj.values().next().cloned().unwrap_or(Value::Null);
        match ty.as_str() {
            "bool" => {
                for clause in ["must", "should", "filter", "must_not"] {
                    match inner.get(clause) {
                        Some(Value::Array(items)) => {
                            for item in items {
                                walk(item, leading, expensive, all_fields);
                            }
                        }
                        Some(other) => walk(other, leading, expensive, all_fields),
                        None => {}
                    }
                }
            }
            "constant_score" => walk(
                inner.get("filter").unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "function_score" => {
                walk(
                    inner.get("query").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
                if let Some(functions) = inner.get("functions").and_then(Value::as_array) {
                    for function in functions {
                        walk(
                            function.get("filter").unwrap_or(&Value::Null),
                            leading,
                            expensive,
                            all_fields,
                        );
                    }
                }
            }
            "boosting" => {
                walk(
                    inner.get("positive").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
                walk(
                    inner.get("negative").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
            }
            "nested" | "has_child" | "has_parent" | "script_score" => walk(
                inner.get("query").unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "knn" => walk(
                inner.get("filter").unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "pinned" => walk(
                inner.get("organic").unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "span_containing" | "span_within" => {
                walk(
                    inner.get("big").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
                walk(
                    inner.get("little").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
            }
            "span_first" | "span_multi" | "span_field_masking" => walk(
                inner
                    .get("match")
                    .or_else(|| inner.get("query"))
                    .unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "span_near" | "span_or" => walk(
                inner.get("clauses").unwrap_or(&Value::Null),
                leading,
                expensive,
                all_fields,
            ),
            "span_not" => {
                walk(
                    inner.get("include").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
                walk(
                    inner.get("exclude").unwrap_or(&Value::Null),
                    leading,
                    expensive,
                    all_fields,
                );
            }
            "dis_max" => {
                if let Some(Value::Array(items)) = inner.get("queries") {
                    for item in items {
                        walk(item, leading, expensive, all_fields);
                    }
                }
            }
            "wildcard" | "regexp" => {
                // {"<field>": {"value": pat}} 或 {"<field>": pat}。
                if let Some(params) = inner.as_object() {
                    for (field, pv) in params {
                        let pattern = match pv {
                            Value::String(s) => Some(s.clone()),
                            Value::Object(po) => po
                                .get("value")
                                .or_else(|| po.get("wildcard"))
                                .and_then(Value::as_str)
                                .map(String::from),
                            _ => None,
                        };
                        if let Some(p) = pattern {
                            let leading_star = p.starts_with('*') || p.starts_with('?');
                            let leading_dotstar = ty == "regexp" && p.starts_with(".*");
                            if leading_star || leading_dotstar {
                                leading.push(format!("{ty} on {field:?} with pattern {p:?}"));
                            }
                        }
                    }
                }
            }
            "query_string" | "simple_query_string" => {
                if let Some(opts) = inner.as_object() {
                    let has_fields = opts
                        .get("fields")
                        .map(|f| f.as_array().map(|a| !a.is_empty()).unwrap_or(false))
                        .unwrap_or(false);
                    if !has_fields {
                        all_fields.push(ty.clone());
                    }
                    let allow = opts
                        .get("allow_leading_wildcard")
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                    if allow {
                        if let Some(q) = opts.get("query").and_then(Value::as_str) {
                            // 官方口径的「word」是字段前缀之后的词项：`user.id:*ing`
                            // 的词项是 `*ing`，算前导通配。
                            let token_leading = q.split_whitespace().any(|t| {
                                let word = t.split_once(':').map(|(_, w)| w).unwrap_or(t);
                                word.starts_with('*') || word.starts_with('?')
                            });
                            if token_leading {
                                leading.push(format!("{ty} with leading wildcard token in {q:?}"));
                            }
                        }
                    }
                }
            }
            "fuzzy" => {
                if let Some(params) = inner.as_object() {
                    for (field, pv) in params {
                        if let Some(me) = pv
                            .as_object()
                            .and_then(|po| po.get("max_expansions"))
                            .and_then(as_int)
                        {
                            if me > DEFAULT_MAX_EXPANSIONS {
                                expensive.push(format!(
                                    "fuzzy on {field:?} with max_expansions = {me} \
                                     (official default {})",
                                    DEFAULT_MAX_EXPANSIONS
                                ));
                            }
                        }
                    }
                }
            }
            "prefix" => {
                expensive.push(
                    "prefix query (official: not executed when \
                     search.allow_expensive_queries is false)"
                        .to_string(),
                );
            }
            "wrapper" => {
                if let Ok(query) = decode_wrapper_query(&inner) {
                    walk(&query, leading, expensive, all_fields);
                }
            }
            _ => {}
        }
    }
    walk(container, leading, expensive, all_fields);
}

/// filter 聚合的 query 与顶层 query 共享同一组结构分析规则。
fn collect_agg_filter_shapes(
    container: &Value,
    leading: &mut Vec<String>,
    expensive: &mut Vec<String>,
    all_fields: &mut Vec<String>,
) {
    let Some(obj) = container.as_object() else {
        return;
    };
    for (name, spec) in obj {
        let Some(spec_obj) = spec.as_object() else {
            continue;
        };
        if let Some(filter) = spec_obj.get("filter") {
            let mut local_leading = Vec::new();
            let mut local_expensive = Vec::new();
            let mut local_all_fields = Vec::new();
            collect_query_shapes(
                filter,
                &mut local_leading,
                &mut local_expensive,
                &mut local_all_fields,
            );
            leading.extend(
                local_leading
                    .into_iter()
                    .map(|note| format!("{name}: {note}")),
            );
            expensive.extend(
                local_expensive
                    .into_iter()
                    .map(|note| format!("{name}: {note}")),
            );
            all_fields.extend(
                local_all_fields
                    .into_iter()
                    .map(|note| format!("{name}: {note}")),
            );
        }
        for sub in ["aggs", "aggregations"] {
            if let Some(value) = spec_obj.get(sub) {
                collect_agg_filter_shapes(value, leading, expensive, all_fields);
            }
        }
    }
}

/// 聚合形状收集（significant_terms / composite / terms size）。
fn collect_agg_shapes(container: &Value, notes: &mut Vec<String>) {
    let Some(obj) = container.as_object() else {
        return;
    };
    for (name, spec) in obj {
        let Some(spec_obj) = spec.as_object() else {
            continue;
        };
        let ty = spec_obj
            .keys()
            .find(|k| k.as_str() != "aggs" && k.as_str() != "aggregations" && k.as_str() != "meta");
        if let Some(ty) = ty {
            let body = spec_obj.get(ty).cloned().unwrap_or(Value::Null);
            match ty.as_str() {
                "significant_terms" => {
                    notes.push(format!("{ty} at {name:?}"));
                }
                "terms" => {
                    let size = body.get("size").and_then(as_int);
                    if let Some(sz) = size {
                        if sz > DEFAULT_TERMS_SIZE {
                            notes.push(format!(
                                "terms at {name:?} with size = {sz} (official default {})",
                                DEFAULT_TERMS_SIZE
                            ));
                        }
                    }
                }
                "cardinality" => {
                    if let Some(threshold) = body
                        .get("precision_threshold")
                        .and_then(as_int)
                        .filter(|value| *value >= CARDINALITY_PRECISION_THRESHOLD)
                    {
                        notes.push(format!(
                            "cardinality at {name:?} with precision_threshold = {threshold} (official cap {})",
                            CARDINALITY_PRECISION_THRESHOLD
                        ));
                    }
                }
                _ => {}
            }
            for sub in ["aggs", "aggregations"] {
                if let Some(v) = spec_obj.get(sub) {
                    collect_agg_shapes(v, notes);
                }
            }
        }
    }
}

/// 递归寻找指定键（任意深度），对每个命中值调用 f。
fn walk_key(value: &Value, key: &str, f: &mut dyn FnMut(&Value)) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if k == key {
                    f(v);
                }
                if k == "wrapper" {
                    if let Ok(query) = decode_wrapper_query(v) {
                        walk_key(&query, key, f);
                    }
                }
                walk_key(v, key, f);
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_key(item, key, f);
            }
        }
        _ => {}
    }
}

/// 数值提取（整数；canonical $-tag 不适用于 ES，直接 Number）。
fn as_int(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().map(|u| i64::try_from(u).unwrap_or(i64::MAX))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Verdict;

    fn decl() -> EsDeclaration {
        EsDeclaration {
            product: "Elasticsearch".to_string(),
            declared_version: "9.6.0".to_string(),
        }
    }

    fn analyze_body(body: &str) -> ModelEnvelope {
        let input =
            parse_input(body, decl(), Vec::new(), &EsOptions::default()).expect("declaration");
        analyze(&input)
    }

    fn finding_codes(env: &ModelEnvelope) -> Vec<EsCode> {
        env.payload["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .map(|f| serde_json::from_value::<EsCode>(f["code"].clone()).expect("code"))
            .collect()
    }

    // —— 输入面 ——

    #[test]
    fn supported_body_accepted() {
        let env = analyze_body(
            r#"{"query":{"bool":{"filter":[{"term":{"user.id":"kimchy"}}]}},"size":10,"_source":false}"#,
        );
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", finding_codes(&env));
    }

    #[test]
    fn unknown_body_field_rejected() {
        let env = analyze_body(r#"{"frobnicate":true}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::UnknownField));
    }

    #[test]
    fn unknown_query_type_rejected() {
        let env = analyze_body(r#"{"query":{"frobnicate":{"x":1}}}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::UnknownQueryType));
    }

    #[test]
    fn unknown_nested_query_types_rejected() {
        for body in [
            r#"{"query":{"has_child":{"type":"child","query":{"frobnicate":{}}}}}"#,
            r#"{"query":{"knn":{"field":"vector","query_vector":[0.1],"k":10,"filter":{"frobnicate":{}}}}}"#,
            r#"{"post_filter":{"frobnicate":{}}}"#,
        ] {
            let env = analyze_body(body);
            assert_eq!(env.verdict, Verdict::Error, "{body}");
            assert!(
                finding_codes(&env).contains(&EsCode::UnknownQueryType),
                "{body}"
            );
        }
    }

    #[test]
    fn exists_query_type_is_accepted() {
        let env =
            analyze_body(r#"{"query":{"exists":{"field":"user.id"}},"size":10,"_source":false}"#);
        assert!(!finding_codes(&env).contains(&EsCode::UnknownQueryType));
    }

    #[test]
    fn span_within_and_field_masking_query_types_are_accepted() {
        for body in [
            r#"{"query":{"span_within":{"little":{"span_term":{"user.id":"kimchy"}},"big":{"span_near":{"clauses":[{"span_term":{"user.id":"kimchy"}}],"slop":0}}}},"_source":false}"#,
            r#"{"query":{"span_field_masking":{"query":{"span_term":{"user.id":"kimchy"}},"field":"masked.id"}},"_source":false}"#,
        ] {
            let env = analyze_body(body);
            assert!(
                !finding_codes(&env).contains(&EsCode::UnknownQueryType),
                "{body}: {:?}",
                finding_codes(&env)
            );
        }
    }

    #[test]
    fn unknown_agg_type_rejected() {
        let env = analyze_body(r#"{"aggs":{"a":{"frobnicate":{}}}}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::UnknownAggType));
    }

    #[test]
    fn filter_aggregation_validates_and_analyzes_its_query() {
        let unknown =
            analyze_body(r#"{"aggs":{"a":{"filter":{"frobnicate":{}}}},"_source":false}"#);
        assert_eq!(unknown.verdict, Verdict::Error);
        assert!(finding_codes(&unknown).contains(&EsCode::UnknownQueryType));

        let wildcard = analyze_body(
            r#"{"aggs":{"a":{"filter":{"query_string":{"query":"*ing"}}}},"_source":false}"#,
        );
        assert_eq!(wildcard.verdict, Verdict::Blocked);
        assert!(finding_codes(&wildcard).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn malformed_json_error() {
        let env = analyze_body("not json");
        assert_eq!(env.verdict, Verdict::Error);
    }

    #[test]
    fn duplicate_json_object_keys_are_rejected() {
        let env = analyze_body(r#"{"query":{"term":{"user.id":"a"}},"query":{"match_all":{}}}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::InputMalformed));
    }

    #[test]
    fn empty_declaration_is_usage_error() {
        let e = parse_input(
            "{}",
            EsDeclaration {
                product: String::new(),
                declared_version: "9.6".to_string(),
            },
            Vec::new(),
            &EsOptions::default(),
        )
        .expect_err("empty product");
        assert_eq!(e.code, crate::envelope::code::EMPTY_DECLARATION);
    }

    // —— FULL_SCAN_SHAPE ——

    #[test]
    fn wrapper_query_is_decoded_for_recursive_checks() {
        let scripted = analyze_body(
            r#"{"query":{"wrapper":{"query":"eyJzY3JpcHQiOnsic291cmNlIjoiMSJ9fQ=="}},"size":1,"_source":false}"#,
        );
        assert_eq!(scripted.verdict, Verdict::Blocked);
        assert!(finding_codes(&scripted).contains(&EsCode::ScriptExecution));

        let match_all = analyze_body(
            r#"{"query":{"wrapper":{"query":"eyJtYXRjaF9hbGwiOnt9fQ=="}},"size":1,"_source":false}"#,
        );
        assert!(finding_codes(&match_all).contains(&EsCode::FullScanShape));

        let malformed = analyze_body(r#"{"query":{"wrapper":{"query":"not base64"}}}"#);
        assert_eq!(malformed.verdict, Verdict::Error);
        assert!(finding_codes(&malformed).contains(&EsCode::UnknownQueryType));
    }

    #[test]
    fn top_level_knn_is_not_an_implicit_full_scan() {
        let env = analyze_body(
            r#"{"knn":{"field":"vector","query_vector":[0.1],"k":10},"size":1,"_source":false}"#,
        );
        assert!(
            !finding_codes(&env).contains(&EsCode::FullScanShape),
            "top-level kNN is a bounded retrieval surface"
        );
    }

    #[test]
    fn match_all_fires() {
        let env = analyze_body(r#"{"query":{"match_all":{}}}"#);
        assert!(finding_codes(&env).contains(&EsCode::FullScanShape));
    }

    #[test]
    fn empty_bool_fires() {
        let env = analyze_body(r#"{"query":{"bool":{}}}"#);
        assert!(finding_codes(&env).contains(&EsCode::FullScanShape));
    }

    #[test]
    fn bool_with_only_empty_clauses_fires() {
        for body in [
            r#"{"query":{"bool":{"must":[]}}}"#,
            r#"{"query":{"bool":{"filter":[],"must_not":[]}}}"#,
        ] {
            let env = analyze_body(body);
            assert!(
                finding_codes(&env).contains(&EsCode::FullScanShape),
                "{body}"
            );
        }
    }

    #[test]
    fn filtered_bool_passes() {
        let env = analyze_body(
            r#"{"query":{"bool":{"filter":[{"term":{"user.id":"kimchy"}},{"range":{"@timestamp":{"gte":"now-1d/d"}}}]}},"size":10}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::FullScanShape));
    }

    // —— LEADING_WILDCARD ——

    #[test]
    fn leading_wildcard_query_string_fires() {
        let env = analyze_body(r#"{"query":{"query_string":{"query":"user.id:*ing"}}}"#);
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn suffix_wildcard_passes() {
        let env = analyze_body(
            r#"{"query":{"query_string":{"query":"user.id:ki*","allow_leading_wildcard":false}},"size":10,"_source":{"includes":["user.id"]}}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn wildcard_leading_pattern_fires() {
        let env = analyze_body(
            r#"{"query":{"wildcard":{"user.id":{"value":"*kim"}}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn wildcard_parameter_alias_leading_pattern_fires() {
        let env = analyze_body(
            r#"{"query":{"wildcard":{"user.id":{"wildcard":"*kim"}}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn nested_child_wildcard_is_checked() {
        let env = analyze_body(
            r#"{"query":{"has_child":{"type":"child","query":{"wildcard":{"user.id":{"value":"*kim"}}}}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    // —— SCRIPT_EXECUTION ——

    #[test]
    fn script_score_fires() {
        let env = analyze_body(
            r#"{"query":{"script_score":{"query":{"match_all":{}},"script":{"source":"doc['likes'].value * 2","lang":"painless"}}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::ScriptExecution));
    }

    #[test]
    fn script_fields_fires() {
        let env = analyze_body(
            r#"{"_source":false,"script_fields":{"double_price":{"script":{"source":"doc['price'].value * 2"}}},"size":10}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::ScriptExecution));
        // _source:false：无 FIELD_EXPOSURE。
        assert!(!finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn no_script_passes() {
        let env =
            analyze_body(r#"{"query":{"term":{"user.id":"kimchy"}},"size":10,"_source":false}"#);
        assert!(!finding_codes(&env).contains(&EsCode::ScriptExecution));
    }

    // —— DEEP_PAGINATION_WINDOW ——

    #[test]
    fn deep_pagination_fires() {
        let env = analyze_body(r#"{"from":45000,"size":100}"#);
        assert!(finding_codes(&env).contains(&EsCode::DeepPaginationWindow));
    }

    #[test]
    fn pagination_sum_overflow_does_not_panic() {
        let env = analyze_body(
            r#"{"from":9223372036854775807,"size":9223372036854775807,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::DeepPaginationWindow));
    }

    #[test]
    fn search_after_passes() {
        let env = analyze_body(
            r#"{"size":100,"sort":[{"@timestamp":"asc"},{"_id":"asc"}],"search_after":[1734988800000,"8"]}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::DeepPaginationWindow));
    }

    // —— UNBOUNDED_AGGREGATION ——

    #[test]
    fn large_terms_size_fires() {
        let env = analyze_body(
            r#"{"aggs":{"genres":{"terms":{"field":"genre","size":50000}}},"size":0,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    #[test]
    fn default_terms_size_passes() {
        let env = analyze_body(
            r#"{"aggs":{"genres":{"terms":{"field":"genre"}}},"size":10,"_source":false}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    #[test]
    fn significant_terms_fires() {
        let env = analyze_body(
            r#"{"aggs":{"s":{"significant_terms":{"field":"message"}}},"size":0,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    #[test]
    fn cardinality_at_precision_cap_fires() {
        let env = analyze_body(
            r#"{"aggs":{"users":{"cardinality":{"field":"user.id","precision_threshold":40000}}},"size":0,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    #[test]
    fn cardinality_below_precision_cap_passes() {
        let env = analyze_body(
            r#"{"aggs":{"users":{"cardinality":{"field":"user.id","precision_threshold":39999}}},"size":0,"_source":false}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    #[test]
    fn composite_aggregation_is_bounded_by_default_page() {
        let env = analyze_body(
            r#"{"aggs":{"users":{"composite":{"sources":[{"user":{"terms":{"field":"user.id"}}}]}}},"size":0,"_source":false}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::UnboundedAggregation));
    }

    // —— PARTIAL_RESULTS ——

    #[test]
    fn terminate_after_fires() {
        let env = analyze_body(r#"{"query":{"match_all":{}},"terminate_after":100}"#);
        let n = finding_codes(&env)
            .iter()
            .filter(|c| **c == EsCode::PartialResults)
            .count();
        assert_eq!(n, 1);
    }

    #[test]
    fn numeric_track_total_hits_fires() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"x"}},"track_total_hits":100,"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::PartialResults));
    }

    #[test]
    fn exact_track_total_hits_passes() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"track_total_hits":true,"size":10,"_source":false}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::PartialResults));
    }

    // —— FIELD_EXPOSURE ——

    #[test]
    fn missing_source_fires() {
        let env = analyze_body(r#"{"query":{"term":{"user.id":"kimchy"}},"size":10}"#);
        assert!(finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn missing_source_with_stored_fields_uses_default_off() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"stored_fields":["user.id"],"size":10}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn explicit_true_source_overrides_stored_fields_default() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"stored_fields":["user.id"],"_source":true,"size":10}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn non_object_query_is_rejected() {
        let env = analyze_body(r#"{"query":42,"_source":false}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::InputMalformed));
    }

    #[test]
    fn rescore_query_shapes_are_analyzed() {
        let env = analyze_body(
            r#"{"query":{"match_all":{}},"rescore":[{"window_size":50,"query":{"rescore_query":{"query_string":{"query":"*ing"}}}}],"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
    }

    #[test]
    fn standard_retriever_query_shapes_are_analyzed() {
        let env = analyze_body(
            r#"{"retriever":{"standard":{"query":{"query_string":{"query":"*ing"}}}},"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::LeadingWildcard));
        assert!(!finding_codes(&env).contains(&EsCode::FullScanShape));
    }

    #[test]
    fn standard_retriever_match_all_is_full_scan_shape() {
        let env = analyze_body(
            r#"{"retriever":{"standard":{"query":{"match_all":{}}}},"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::FullScanShape));
    }

    #[test]
    fn source_include_star_keeps_full_source_exposure() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"_source":{"includes":["*"]},"size":10}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn fields_does_not_suppress_source_exposure() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"fields":["user.id"],"size":10}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn empty_source_excludes_do_not_hide_full_source() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"_source":{"excludes":[]},"size":10}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    #[test]
    fn source_includes_passes() {
        let env = analyze_body(
            r#"{"query":{"term":{"user.id":"kimchy"}},"_source":{"includes":["user.id","message"]},"size":10}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::FieldExposure));
    }

    // —— EXPENSIVE_TERM_SHAPE / ALL_FIELDS_QUERY ——

    #[test]
    fn prefix_query_fires() {
        let env =
            analyze_body(r#"{"query":{"prefix":{"user.id":"ki"}},"size":10,"_source":false}"#);
        assert!(finding_codes(&env).contains(&EsCode::ExpensiveTermShape));
    }

    #[test]
    fn fuzzy_high_expansions_fires() {
        let env = analyze_body(
            r#"{"query":{"fuzzy":{"user.id":{"value":"kimchy","max_expansions":1000}}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::ExpensiveTermShape));
    }

    #[test]
    fn query_string_without_fields_fires() {
        let env = analyze_body(
            r#"{"query":{"query_string":{"query":"kimchy"}},"size":10,"_source":false}"#,
        );
        assert!(finding_codes(&env).contains(&EsCode::AllFieldsQuery));
    }

    #[test]
    fn query_string_with_fields_passes() {
        let env = analyze_body(
            r#"{"query":{"query_string":{"query":"user.id:kimchy","fields":["user.id"]}},"size":10,"_source":false}"#,
        );
        assert!(!finding_codes(&env).contains(&EsCode::AllFieldsQuery));
    }

    // —— 边界声明 ——

    #[test]
    fn hedging_no_absolute_claims() {
        let env = analyze_body(
            r#"{"query":{"wildcard":{"user.id":{"value":"*kim"}}},"size":10,"_source":false}"#,
        );
        for code in finding_codes(&env) {
            let msg = env.payload["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .find(|f| f["code"].as_str() == Some(code_name(code).as_str()))
                .map(|f| f["message"].as_str().expect("msg").to_lowercase())
                .unwrap_or_default();
            assert!(!msg.contains("is slow"), "no absolute claims: {msg}");
            assert!(
                !msg.contains("will be expensive"),
                "no absolute claims: {msg}"
            );
            assert!(!msg.contains("definitely"), "no absolute claims: {msg}");
        }
    }

    // —— 外壳承载 ——

    #[test]
    fn envelope_fields_correct() {
        let env = analyze_body(r#"{"query":{"match_all":{}}}"#);
        assert_eq!(env.model, ModelKind::Elasticsearch);
        assert_eq!(env.evidence, EvidenceCategory::StaticRequest);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert_eq!(
            env.payload["contract_version"].as_str(),
            Some(CONTRACT_VERSION)
        );
        assert_eq!(env.payload["targets"].as_array().map(Vec::len), Some(0));
    }

    #[test]
    fn targets_inventory_carried() {
        let input = parse_input(
            r#"{"size":10,"_source":false}"#,
            decl(),
            vec!["my-index-*".to_string()],
            &EsOptions::default(),
        )
        .expect("declaration");
        let env = analyze(&input);
        assert_eq!(
            env.payload["targets"]
                .as_array()
                .expect("targets")
                .iter()
                .filter(|t| t.as_str() == Some("my-index-*"))
                .count(),
            1
        );
    }

    #[test]
    fn oversized_body_is_an_error_report() {
        // 与 redis/mongo/memcached 同口径：超限是稳定 ERROR 报告，不是绑定层异常。
        let raw = format!(r#"{{"boost_string":"{}"}}"#, "x".repeat(70 * 1024));
        let input =
            parse_input(&raw, decl(), Vec::new(), &EsOptions::default()).expect("declaration");
        assert!(matches!(
            input.request,
            EsRequest::Invalid { code, .. } if code == code::INPUT_TOO_LARGE
        ));
        let env = analyze(&input);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(finding_codes(&env).contains(&EsCode::InputTooLarge));
    }
}
