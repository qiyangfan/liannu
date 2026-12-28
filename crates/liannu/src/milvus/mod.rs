//! Milvus 向量检索请求静态分析（035）：RESTful API v2 JSON（camelCase 字段面）
//! 按端点分派 → 结构风险报告。
//!
//! 输入面冻结 Milvus 3.0；官方两处口径分裂内建为注记（`searchParams` 内
//! metric 键按官方 REST 指南收 `metric_type`、同时接受 `metricType` 并注明
//! 「camelCase 在该位置可能被忽略」；partitionName 读面复数/写面单数）。
//! 模板占位约定定位为结构完整性/转义风险（官方不用「注入」措辞）。召回、
//! 延迟、索引存在性、加载状态、过滤后基数一律不声称（020 证据边界）。

use crate::envelope::{build, EnvelopeBuild, EvidenceCategory, ModelEnvelope, ModelKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 负载契约版本。
pub const CONTRACT_VERSION: &str = "milvus-analysis/1";

/// 输入上限默认值。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 64 * 1024;

/// 官方硬上限：单次 ANN 检索 limit+offset 之和。
pub const LIMIT_OFFSET_HARD_LIMIT: i64 = 16_384;

/// 官方每 RPC 64 MiB 上限（静态 JSON 文本阈值的参照，不是线缆大小测量）。
pub const RPC_BYTES_LIMIT: i64 = 64 * 1024 * 1024;

/// 官方 ef 推荐区间上界（[K, 10K]）。
const EF_RECOMMENDED_MAX: i64 = 10_000;

/// 官方 nprobe 范围上界（[1, nlist]，nlist 上限 65536）。
const NPROBE_RANGE_MAX: i64 = 65_536;

/// 输入选项。
#[derive(Debug, Clone, Copy)]
pub struct MilvusOptions {
    pub max_input_bytes: usize,
}

impl Default for MilvusOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

/// 来源声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MilvusDeclaration {
    pub product: String,
    pub declared_version: String,
}

/// 稳定输入错误码。
/// 端点身份（封闭枚举；数据访问面 + 集合管理面分族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MilvusEndpoint {
    Search,
    Query,
    HybridSearch,
    Get,
    Insert,
    Upsert,
    Delete,
    /// 集合管理面（create/drop/load/release/flush/compact/index），归独立事实族。
    CollectionOp(CollectionOpKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollectionOpKind {
    Create,
    Drop,
    Load,
    Release,
    Flush,
    Compact,
    CreateIndex,
    DropIndex,
}

fn parse_endpoint(raw: &str) -> Result<MilvusEndpoint, String> {
    match raw {
        "search" => Ok(MilvusEndpoint::Search),
        "query" => Ok(MilvusEndpoint::Query),
        "hybrid_search" => Ok(MilvusEndpoint::HybridSearch),
        "get" => Ok(MilvusEndpoint::Get),
        "insert" => Ok(MilvusEndpoint::Insert),
        "upsert" => Ok(MilvusEndpoint::Upsert),
        "delete" => Ok(MilvusEndpoint::Delete),
        "collections/create" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Create)),
        "collections/drop" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Drop)),
        "collections/load" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Load)),
        "collections/release" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Release)),
        "collections/flush" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Flush)),
        "collections/compact" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::Compact)),
        "index/create" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::CreateIndex)),
        "index/drop" => Ok(MilvusEndpoint::CollectionOp(CollectionOpKind::DropIndex)),
        other => Err(other.to_string()),
    }
}

/// 拦截码（封闭码表）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MilvusCode {
    // 错误级。
    InputMalformed,
    InputTooLarge,
    UnknownEndpoint,
    UnknownField,
    // 拦截级（数据访问族）。
    NoFilter,
    UnboundedLimit,
    VectorFieldEgress,
    FullCollectionScope,
    EmbeddedLiteral,
    ExtremeAnnParams,
    RangeInversion,
    WideDelete,
    InsertBulkFact,
    // 集合管理族（独立事实族，不与数据访问族混码）。
    CollectionManagement,
}

/// 一条发现。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MilvusFinding {
    pub code: MilvusCode,
    pub message: String,
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    crate::envelope::fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// 模型负载。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MilvusPayload {
    #[schemars(schema_with = "contract_version_schema")]
    pub contract_version: &'static str,
    /// 端点身份（snake_case）。
    pub endpoint: String,
    pub collection: Option<String>,
    /// 目标库（dbName 缺省落 default，官方多库文档口径；仅作用域事实）。
    pub target_db: String,
    /// 不影响结论的兼容性与静态边界注记。
    pub notes: Vec<String>,
    pub findings: Vec<MilvusFinding>,
}

/// 解析后的请求形态（失败捕获为变体）。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum MilvusRequest {
    Body {
        endpoint: MilvusEndpoint,
        body: Value,
    },
    Invalid {
        code: MilvusInvalidCode,
        message: String,
    },
}

/// Invalid 通道的稳定码（封闭枚举）：analyze 边界的映射由编译器穷尽——
/// 曾经 `&'static str` 通道靠手写映射臂回接 code:: 串，通配兜底会把未来
/// 新码静默标成 INPUT_MALFORMED（方向安全但码错，评审 2026-12-27 A-3）。
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
pub enum MilvusInvalidCode {
    Malformed,
    TooLarge,
    UnknownEndpoint,
    UnknownField,
}

/// 分析输入。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct MilvusInput {
    pub product: String,
    pub declared_version: String,
    pub request: MilvusRequest,
}

// ---------------------------------------------------------------------------
// 各端点封闭字段面（camelCase，官方 v3.0.x 参考）
// ---------------------------------------------------------------------------

const FIELDS_SEARCH: &[&str] = &[
    "dbName",
    "collectionName",
    "data",
    "ids",
    "annsField",
    "filter",
    "limit",
    "offset",
    "outputFields",
    "partitionNames",
    "searchParams",
    "groupingField",
    "groupSize",
    "strictGroupSize",
    "consistencyLevel",
    "exprParams",
    "functionScore",
    "functionChains",
    "params",
    "orderByFields",
    "searchAggregation",
];
const FIELDS_QUERY: &[&str] = &[
    "dbName",
    "collectionName",
    "filter",
    "outputFields",
    "partitionNames",
    "limit",
    "offset",
    "exprParams",
    "consistencyLevel",
    "orderByFields",
    "groupByFields",
];
const FIELDS_HYBRID: &[&str] = &[
    "dbName",
    "collectionName",
    "search",
    "rerank",
    "limit",
    "offset",
    "outputFields",
    "partitionNames",
    "groupingField",
    "groupSize",
    "strictGroupSize",
    "consistencyLevel",
    "functionScore",
    "functionChains",
];
const FIELDS_SEARCH_ITEM: &[&str] = &[
    "data",
    "annsField",
    "filter",
    "params",
    "metricType",
    "limit",
    "offset",
    "groupingField",
    "exprParams",
    "functionChains",
    "outputFields",
];
const FIELDS_GET: &[&str] = &[
    "dbName",
    "collectionName",
    "id",
    "outputFields",
    "partitionNames",
    "consistencyLevel",
];
const FIELDS_WRITE: &[&str] = &[
    "dbName",
    "collectionName",
    "data",
    "partitionName",
    "partialUpdate",
    "fieldOps",
    "writeCondition",
];
const FIELDS_DELETE: &[&str] = &[
    "dbName",
    "collectionName",
    "filter",
    "partitionName",
    "exprParams",
    "id",
];
const FIELDS_COLLECTION_CREATE: &[&str] = &[
    "dbName",
    "collectionName",
    "dimension",
    "metricType",
    "idType",
    "autoID",
    "primaryFieldName",
    "vectorFieldName",
    "description",
    "params",
    "consistencyLevel",
    "properties",
    "schema",
    "indexParams",
    "externalSource",
    "externalSpec",
];
const FIELDS_COLLECTION_DROP: &[&str] = &["dbName", "collectionName"];
const FIELDS_COLLECTION_LOAD_RELEASE: &[&str] = &["dbName", "collectionName", "partitionNames"];
const FIELDS_COLLECTION_FLUSH: &[&str] = &["dbName", "collectionName"];
const FIELDS_COLLECTION_COMPACT: &[&str] = &["dbName", "collectionName", "isClustering"];
const FIELDS_INDEX_CREATE: &[&str] = &["dbName", "collectionName", "indexParams"];
const FIELDS_INDEX_DROP: &[&str] = &["dbName", "collectionName", "indexName", "timestamp"];

/// searchParams 内键（官方 REST 指南 snake_case；`metricType` 双收并注记）。
const FIELDS_SEARCH_PARAMS: &[&str] = &["metric_type", "metricType", "params"];
const FIELDS_PARAMS: &[&str] = &[
    "radius",
    "range_filter",
    "nprobe",
    "ef",
    "search_list",
    "hints",
    "reranker",
    "k",
    "weights",
    "norm_score",
];

/// 各端点允许字段面。
fn allowed_fields(endpoint: &MilvusEndpoint) -> Option<&'static [&'static str]> {
    match endpoint {
        MilvusEndpoint::Search => Some(FIELDS_SEARCH),
        MilvusEndpoint::Query => Some(FIELDS_QUERY),
        MilvusEndpoint::HybridSearch => Some(FIELDS_HYBRID),
        MilvusEndpoint::Get => Some(FIELDS_GET),
        MilvusEndpoint::Insert | MilvusEndpoint::Upsert => Some(FIELDS_WRITE),
        MilvusEndpoint::Delete => Some(FIELDS_DELETE),
        MilvusEndpoint::CollectionOp(CollectionOpKind::Create) => Some(FIELDS_COLLECTION_CREATE),
        MilvusEndpoint::CollectionOp(CollectionOpKind::Drop) => Some(FIELDS_COLLECTION_DROP),
        MilvusEndpoint::CollectionOp(CollectionOpKind::Load | CollectionOpKind::Release) => {
            Some(FIELDS_COLLECTION_LOAD_RELEASE)
        }
        MilvusEndpoint::CollectionOp(CollectionOpKind::Flush) => Some(FIELDS_COLLECTION_FLUSH),
        MilvusEndpoint::CollectionOp(CollectionOpKind::Compact) => Some(FIELDS_COLLECTION_COMPACT),
        MilvusEndpoint::CollectionOp(CollectionOpKind::CreateIndex) => Some(FIELDS_INDEX_CREATE),
        MilvusEndpoint::CollectionOp(CollectionOpKind::DropIndex) => Some(FIELDS_INDEX_DROP),
    }
}

// ---------------------------------------------------------------------------
// 解析入口
// ---------------------------------------------------------------------------

/// 解析请求（入口边界调用）。
///
/// 来源声明为空是调用方用法错误层（Err）；端点未知与 body 内容问题捕获为
/// `Invalid`，产出 ERROR 报告。
pub fn parse_input(
    endpoint_raw: &str,
    raw: &str,
    declaration: MilvusDeclaration,
    options: &MilvusOptions,
) -> Result<MilvusInput, crate::envelope::EnvelopeError> {
    let MilvusDeclaration {
        product,
        declared_version,
    } = declaration;
    crate::envelope::validate_declaration(&product, &declared_version)?;
    let invalid = |code: MilvusInvalidCode, message: String| {
        Ok(MilvusInput {
            product: product.clone(),
            declared_version: declared_version.clone(),
            request: MilvusRequest::Invalid { code, message },
        })
    };
    // 三步闸门走共享单点：中段钩子承载端点解析（端点身份插在大小与 JSON
    // 之间是本模型的规格优先序 TooLarge > UnknownEndpoint > Malformed）——
    // 曾经手排三步旁路 gate_input，闸门再加第三步时本模型会静默缺失
    // （评审 2026-12-27 A-2）。失败到稳定码的映射在 Err 臂保持本模型口径。
    let mut endpoint: Option<MilvusEndpoint> = None;
    let body: Value = match crate::envelope::gate_input(
        raw,
        options.max_input_bytes,
        "invalid request body json",
        |_| match parse_endpoint(endpoint_raw) {
            Ok(e) => {
                endpoint = Some(e);
                Ok(())
            }
            Err(name) => Err(format!(
                "unknown endpoint {name:?}; supported: search, query, hybrid_search, \
                 get, insert, upsert, delete, collections/*, index/*"
            )),
        },
    ) {
        Ok(v) => v,
        Err(crate::envelope::InputGateError::TooLarge(message)) => {
            return invalid(MilvusInvalidCode::TooLarge, message)
        }
        Err(crate::envelope::InputGateError::Model(message)) => {
            return invalid(MilvusInvalidCode::UnknownEndpoint, message)
        }
        Err(crate::envelope::InputGateError::Malformed(message)) => {
            return invalid(MilvusInvalidCode::Malformed, message)
        }
    };
    let endpoint = endpoint.expect("gate_input runs the middle hook exactly once before Ok");
    let obj = match body.as_object() {
        Some(o) => o,
        None => {
            return invalid(
                MilvusInvalidCode::Malformed,
                "request body must be a json object".to_string(),
            )
        }
    };
    if obj
        .get("collectionName")
        .and_then(Value::as_str)
        .map(str::is_empty)
        .unwrap_or(true)
    {
        return invalid(
            MilvusInvalidCode::Malformed,
            "collectionName is required and must be a non-empty string".to_string(),
        );
    }
    if let Some(allowed) = allowed_fields(&endpoint) {
        for key in obj.keys() {
            if !allowed.contains(&key.as_str()) {
                return invalid(
                    MilvusInvalidCode::UnknownField,
                    format!(
                        "unknown field {key:?} for endpoint {endpoint_raw:?} (field surface \
                         frozen at Milvus 3.0)"
                    ),
                );
            }
        }
        // searchParams 内键面（metric 双收注记）。
        if let Some(sp) = obj.get("searchParams").and_then(Value::as_object) {
            for key in sp.keys() {
                if !FIELDS_SEARCH_PARAMS.contains(&key.as_str()) {
                    return invalid(
                        MilvusInvalidCode::UnknownField,
                        format!("unknown searchParams key {key:?}"),
                    );
                }
            }
            if let Some(p) = sp.get("params").and_then(Value::as_object) {
                for key in p.keys() {
                    if !FIELDS_PARAMS.contains(&key.as_str()) {
                        return invalid(
                            MilvusInvalidCode::UnknownField,
                            format!("unknown searchParams.params key {key:?}"),
                        );
                    }
                }
            }
        }
        if matches!(endpoint, MilvusEndpoint::Insert | MilvusEndpoint::Upsert)
            && !obj
                .get("data")
                .is_some_and(|data| data.is_object() || data.is_array())
        {
            return invalid(
                MilvusInvalidCode::Malformed,
                "insert and upsert require data as a JSON object or array".to_string(),
            );
        }
        if endpoint == MilvusEndpoint::HybridSearch {
            let Some(items) = obj.get("search").and_then(Value::as_array) else {
                return invalid(
                    MilvusInvalidCode::Malformed,
                    "hybrid_search requires search to be an array".to_string(),
                );
            };
            if items.is_empty() {
                return invalid(
                    MilvusInvalidCode::Malformed,
                    "hybrid_search search array must not be empty".to_string(),
                );
            }
            for (i, item) in items.iter().enumerate() {
                let Some(io) = item.as_object() else {
                    return invalid(
                        MilvusInvalidCode::Malformed,
                        format!("search[{i}] must be an object"),
                    );
                };
                for key in io.keys() {
                    if !FIELDS_SEARCH_ITEM.contains(&key.as_str()) {
                        return invalid(
                            MilvusInvalidCode::UnknownField,
                            format!("unknown field {key:?} in search[{i}]"),
                        );
                    }
                }
                if let Some(p) = io.get("params").and_then(Value::as_object) {
                    for key in p.keys() {
                        if !FIELDS_PARAMS.contains(&key.as_str()) {
                            return invalid(
                                MilvusInvalidCode::UnknownField,
                                format!("unknown params key {key:?} in search[{i}]"),
                            );
                        }
                    }
                }
            }
        }
    }
    for (position, filter_value, expr_params) in filter_positions(endpoint, &body) {
        let Some(filter) = filter_value.as_str() else {
            return invalid(
                MilvusInvalidCode::Malformed,
                format!("filter at {position} must be a string"),
            );
        };
        if let Some(parameter) = missing_template_parameter(filter, expr_params) {
            return invalid(
                MilvusInvalidCode::Malformed,
                format!(
                    "filter at {position} references template parameter {parameter:?} missing from exprParams"
                ),
            );
        }
    }
    Ok(MilvusInput {
        product,
        declared_version,
        request: MilvusRequest::Body { endpoint, body },
    })
}

// ---------------------------------------------------------------------------
// 分析入口
// ---------------------------------------------------------------------------

/// 分析入口。不变量：`input` 经 [`parse_input`] 构造（声明非空由其保证）。
pub fn analyze(input: &MilvusInput) -> ModelEnvelope {
    let (verdict, payload) = match &input.request {
        MilvusRequest::Invalid { code, message } => {
            let milvus_code = match *code {
                MilvusInvalidCode::TooLarge => MilvusCode::InputTooLarge,
                MilvusInvalidCode::UnknownEndpoint => MilvusCode::UnknownEndpoint,
                MilvusInvalidCode::UnknownField => MilvusCode::UnknownField,
                MilvusInvalidCode::Malformed => MilvusCode::InputMalformed,
            };
            (
                crate::report::Verdict::Error,
                MilvusPayload {
                    contract_version: CONTRACT_VERSION,
                    endpoint: String::new(),
                    collection: None,
                    target_db: String::new(),
                    notes: Vec::new(),
                    findings: vec![MilvusFinding {
                        code: milvus_code,
                        message: message.clone(),
                    }],
                },
            )
        }
        MilvusRequest::Body { endpoint, body } => {
            let findings = run_rules(*endpoint, body);
            let verdict = crate::envelope::verdict_for(false, !findings.is_empty());
            (
                verdict,
                MilvusPayload {
                    contract_version: CONTRACT_VERSION,
                    endpoint: endpoint_name(*endpoint),
                    collection: body
                        .get("collectionName")
                        .and_then(Value::as_str)
                        .map(String::from),
                    target_db: body
                        .get("dbName")
                        .and_then(Value::as_str)
                        .unwrap_or("default")
                        .to_string(),
                    notes: metric_alias_notes(*endpoint, body),
                    findings,
                },
            )
        }
    };
    build(EnvelopeBuild {
        model: ModelKind::Milvus,
        product: input.product.clone(),
        declared_version: input.declared_version.clone(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: crate::envelope::SamplingCompleteness::Complete,
        time_window: None,
        verdict,
        payload: serde_json::to_value(&payload).expect("milvus payload serialization cannot fail"),
    })
    .expect("milvus envelope declaration is non-empty by construction")
}

fn metric_alias_notes(endpoint: MilvusEndpoint, body: &Value) -> Vec<String> {
    if endpoint == MilvusEndpoint::Search
        && body
            .get("searchParams")
            .and_then(Value::as_object)
            .is_some_and(|params| params.contains_key("metricType"))
    {
        vec![
            "searchParams.metricType is accepted for compatibility but may be ignored by Milvus; use searchParams.metric_type per the official REST guide".to_string(),
        ]
    } else {
        Vec::new()
    }
}

fn endpoint_name(endpoint: MilvusEndpoint) -> String {
    match endpoint {
        MilvusEndpoint::Search => "search".to_string(),
        MilvusEndpoint::Query => "query".to_string(),
        MilvusEndpoint::HybridSearch => "hybrid_search".to_string(),
        MilvusEndpoint::Get => "get".to_string(),
        MilvusEndpoint::Insert => "insert".to_string(),
        MilvusEndpoint::Upsert => "upsert".to_string(),
        MilvusEndpoint::Delete => "delete".to_string(),
        MilvusEndpoint::CollectionOp(k) => match k {
            CollectionOpKind::Create => "collections/create",
            CollectionOpKind::Drop => "collections/drop",
            CollectionOpKind::Load => "collections/load",
            CollectionOpKind::Release => "collections/release",
            CollectionOpKind::Flush => "collections/flush",
            CollectionOpKind::Compact => "collections/compact",
            CollectionOpKind::CreateIndex => "index/create",
            CollectionOpKind::DropIndex => "index/drop",
        }
        .to_string(),
    }
}

fn exposes_vector_fields(output_fields: Option<&Value>, anns_field: Option<&Value>) -> bool {
    let anns = anns_field.and_then(Value::as_str);
    output_fields
        .and_then(Value::as_array)
        .map(|fields| {
            fields.iter().any(|field| {
                field
                    .as_str()
                    .is_some_and(|name| name == "*" || Some(name) == anns)
            })
        })
        .unwrap_or(false)
}

/// 规则集：固定顺序，每码至多一条发现（PARTIAL 类细项并入各自码）。
fn run_rules(endpoint: MilvusEndpoint, body: &Value) -> Vec<MilvusFinding> {
    let mut findings = Vec::new();

    // 集合管理族：独立事实族，不与数据访问族混码。
    if let MilvusEndpoint::CollectionOp(kind) = endpoint {
        findings.push(MilvusFinding {
            code: MilvusCode::CollectionManagement,
            message: format!(
                "collection management operation ({}) belongs to the control plane, not \
                 data access (separate fact family per ADR-0087 model independence)",
                endpoint_name(endpoint)
            ),
        });
        let _ = kind;
        return findings;
    }

    // NO_FILTER：官方 filtered-search 口径——过滤把检索范围从整个集合收窄。
    let no_filter_positions: Vec<String> = match endpoint {
        MilvusEndpoint::Search | MilvusEndpoint::Query => {
            if filter_missing(body) {
                vec![endpoint_name(endpoint)]
            } else {
                Vec::new()
            }
        }
        MilvusEndpoint::HybridSearch => body
            .get("search")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, it)| filter_missing(it))
                    .map(|(i, _)| format!("search[{i}]"))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    if !no_filter_positions.is_empty() {
        findings.push(MilvusFinding {
            code: MilvusCode::NoFilter,
            message: format!(
                "no filter at {} (official filtered-search semantics: filtering reduces \
                 the search scope from the whole collection to matching entities only); \
                 whether this request is actually expensive depends on loaded data, which \
                 is statically unknown",
                no_filter_positions.join(", ")
            ),
        });
    }

    // UNBOUNDED_LIMIT：limit 缺失；limit+offset ≥ 官方硬上限 16384（可判违规）。
    let limit = body.get("limit").and_then(as_int);
    let offset = body.get("offset").and_then(as_int).unwrap_or(0);
    match endpoint {
        MilvusEndpoint::Search | MilvusEndpoint::Query | MilvusEndpoint::HybridSearch => {
            if limit.is_none() {
                findings.push(MilvusFinding {
                    code: MilvusCode::UnboundedLimit,
                    message: "no limit given (topK unset); official hard limit is \
                              limit+offset < 16384 per ANN search"
                        .to_string(),
                });
            } else if let Some(l) = limit {
                let requested = l.saturating_add(offset);
                if requested >= LIMIT_OFFSET_HARD_LIMIT {
                    findings.push(MilvusFinding {
                        code: MilvusCode::UnboundedLimit,
                        message: format!(
                            "limit+offset = {requested} violates the official hard limit (< {})",
                            LIMIT_OFFSET_HARD_LIMIT
                        ),
                    });
                }
            }
        }
        _ => {}
    }

    // VECTOR_FIELD_EGRESS：outputFields 含 "*"（无 schema 时的弱事实）或与
    // annsField 同名（向量列外带面）。
    if matches!(
        endpoint,
        MilvusEndpoint::Search
            | MilvusEndpoint::Query
            | MilvusEndpoint::HybridSearch
            | MilvusEndpoint::Get
    ) {
        let mut vector_egress =
            exposes_vector_fields(body.get("outputFields"), body.get("annsField"));
        if endpoint == MilvusEndpoint::HybridSearch {
            vector_egress |= body
                .get("search")
                .and_then(Value::as_array)
                .map(|items| {
                    items.iter().any(|item| {
                        exposes_vector_fields(item.get("outputFields"), item.get("annsField"))
                    })
                })
                .unwrap_or(false);
        }
        if vector_egress {
            findings.push(MilvusFinding {
                code: MilvusCode::VectorFieldEgress,
                message: "outputFields may carry raw vector data (official: output fields \
                          can include vector fields; a collection schema is required to \
                          name vector fields precisely, so without one this is a weak \
                          fact from \"*\"/annsField match)"
                    .to_string(),
            });
        }
    }

    // FULL_COLLECTION_SCOPE：读面缺 partitionNames / 写面缺 partitionName
    // （官方单复数分裂；缺省落 _default 并覆盖全部数据）。
    let scope_missing = match endpoint {
        MilvusEndpoint::Search | MilvusEndpoint::Query | MilvusEndpoint::HybridSearch => !body
            .get("partitionNames")
            .and_then(Value::as_array)
            .is_some_and(|names| {
                !names.is_empty()
                    && names
                        .iter()
                        .all(|name| name.as_str().is_some_and(|name| !name.trim().is_empty()))
            }),
        MilvusEndpoint::Insert | MilvusEndpoint::Upsert | MilvusEndpoint::Delete => !body
            .get("partitionName")
            .and_then(Value::as_str)
            .is_some_and(|name| !name.trim().is_empty()),
        _ => false,
    };
    if scope_missing {
        findings.push(MilvusFinding {
            code: MilvusCode::FullCollectionScope,
            message: "no partition scope given (official: partitionNames for search/query/\
                      hybrid_search, partitionName for writes; without one the request \
                      covers the default partition and all others)"
                .to_string(),
        });
    }

    // EMBEDDED_LITERAL：filter 内嵌引号/非 ASCII 字面量且无模板占位
    // （官方结构完整性口径，不使用注入措辞）。
    for (pos, filter_value, _) in filter_positions(endpoint, body) {
        if let Some(filter) = filter_value.as_str() {
            if let Some(note) = literal_check(filter) {
                findings.push(MilvusFinding {
                    code: MilvusCode::EmbeddedLiteral,
                    message: format!(
                        "filter at {pos} embeds {note} without template placeholders \
                         (exprParams); official templating reduces parsing overhead and avoids \
                         accidentally changing the filter structure when the pattern contains \
                         quotes or operators"
                    ),
                });
            }
        }
    }

    // EXTREME_ANN_PARAMS：官方推荐区间外（ef > 10K、nprobe > 65536、
    // search_list < limit）——只报参数事实，不判召回/延迟。
    if let Some(note) = ann_param_check(endpoint, body) {
        findings.push(MilvusFinding {
            code: MilvusCode::ExtremeAnnParams,
            message: note,
        });
    }

    // RANGE_INVERSION：radius/range_filter 方向（官方有效性表；有 metric_type
    // 才可判方向，未声明时为待定事实）。
    if let Some(note) = range_inversion(endpoint, body) {
        findings.push(MilvusFinding {
            code: MilvusCode::RangeInversion,
            message: note,
        });
    }

    // WIDE_DELETE：delete filter 非单等值形态（无 schema 时以单一 == 比较近似
    // 主键等值，说明写明近似口径）。
    if endpoint == MilvusEndpoint::Delete {
        let filter = body.get("filter").and_then(Value::as_str).unwrap_or("");
        if !single_equality(filter) {
            findings.push(MilvusFinding {
                code: MilvusCode::WideDelete,
                message: format!(
                    "delete filter {filter:?} is not a single equality comparison; without \
                     a collection schema, primary-key equality is approximated as one \
                     `field == literal` term — this delete matches every entity passing \
                     the filter"
                ),
            });
        }
    }

    // INSERT_BULK_FACT：JSON 文本长度跨过静态分析阈值；不等同 protobuf RPC 线缆大小。
    // data 行间出现重复 id（官方：同主键插入会再建同键实体，不检查冲突）。
    if matches!(endpoint, MilvusEndpoint::Insert | MilvusEndpoint::Upsert) {
        if let Some(data) = body.get("data") {
            let bytes = serde_json::to_string(data)
                .map(|s| s.len() as i64)
                .unwrap_or(0);
            let threshold = RPC_BYTES_LIMIT / 2;
            if bytes >= threshold {
                findings.push(MilvusFinding {
                    code: MilvusCode::InsertBulkFact,
                    message: format!(
                        "data JSON text length is {bytes} bytes, reaching the static-analysis \
                         threshold of {threshold} bytes (half the documented 64 MiB RPC limit); \
                         JSON text is not the protobuf wire size and does not establish a \
                         server-side limit violation"
                    ),
                });
            }
            let ids: Vec<String> = data
                .as_array()
                .map(|rows| {
                    rows.iter()
                        .filter_map(|row| {
                            row.get("id")
                                .filter(|id| id.is_string() || id.is_number())
                                .map(Value::to_string)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut seen = std::collections::BTreeSet::new();
            let mut dup = false;
            for id in ids {
                if !seen.insert(id) {
                    dup = true;
                }
            }
            if dup {
                findings.push(MilvusFinding {
                    code: MilvusCode::InsertBulkFact,
                    message: "data rows contain duplicate id values (official: inserting \
                              with an existing primary key creates a new entity with the \
                              same key — no conflict check)"
                        .to_string(),
                });
            }
        }
    }

    findings
}

fn filter_missing(obj: &Value) -> bool {
    match obj.get("filter") {
        None => true,
        Some(Value::String(s)) => s.is_empty(),
        Some(_) => false,
    }
}

/// filter 出现位置（query/search 顶层；hybrid 逐路），并保留对应模板参数表。
fn filter_positions(
    endpoint: MilvusEndpoint,
    body: &Value,
) -> Vec<(String, &Value, Option<&Value>)> {
    match endpoint {
        MilvusEndpoint::Search | MilvusEndpoint::Query | MilvusEndpoint::Delete => body
            .get("filter")
            .map(|filter| (endpoint_name(endpoint), filter, body.get("exprParams")))
            .into_iter()
            .collect(),
        MilvusEndpoint::HybridSearch => body
            .get("search")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, item)| {
                        item.get("filter")
                            .map(|filter| (format!("search[{i}]"), filter, item.get("exprParams")))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn template_parameter_names(filter: &str) -> std::collections::BTreeSet<String> {
    let bytes = filter.as_bytes();
    let mut names = std::collections::BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'}' {
                names.insert(filter[i + 1..j].to_string());
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    names
}

fn missing_template_parameter(filter: &str, expr_params: Option<&Value>) -> Option<String> {
    let parameters = expr_params.and_then(Value::as_object);
    template_parameter_names(filter)
        .into_iter()
        .find(|name| parameters.is_none_or(|map| !map.contains_key(name)))
}

/// 词法检查：含引号或非 ASCII 字面量且无模板占位 {name}。
fn literal_check(filter: &str) -> Option<String> {
    let mut has_placeholder = false;
    let bytes = filter.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            // {ident} 形态 = 模板占位。
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'}' {
                has_placeholder = true;
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    if has_placeholder {
        return None;
    }
    let has_quote = filter.contains('"') || filter.contains('\'');
    let has_non_ascii = !filter.is_ascii();
    if has_quote || has_non_ascii {
        Some(format!(
            "quoted or non-ASCII literals (filter head: {:?})",
            filter.chars().take(24).collect::<String>()
        ))
    } else {
        None
    }
}

/// ANN 参数事实（只报参数，不判召回/延迟）。
fn ann_param_check(endpoint: MilvusEndpoint, body: &Value) -> Option<String> {
    fn collect(
        position: &str,
        params: Option<&Value>,
        limit: Option<&Value>,
        notes: &mut Vec<String>,
    ) {
        let Some(params) = params.and_then(Value::as_object) else {
            return;
        };
        let limit = limit.and_then(as_int);
        if let Some(ef) = params.get("ef").and_then(as_int) {
            if ef > EF_RECOMMENDED_MAX {
                notes.push(format!(
                    "{position}: ef = {ef} exceeds the official recommended range [K, 10000]"
                ));
            }
        }
        if let Some(nprobe) = params.get("nprobe").and_then(as_int) {
            if nprobe > NPROBE_RANGE_MAX {
                notes.push(format!(
                    "{position}: nprobe = {nprobe} exceeds the official range upper bound (nlist max 65536)"
                ));
            }
        }
        if let Some(sl) = params.get("search_list").and_then(as_int) {
            if let Some(limit) = limit {
                if sl < limit {
                    notes.push(format!(
                        "{position}: search_list = {sl} is below limit = {limit} (official: equal to or slightly larger than limit)"
                    ));
                }
            }
        }
    }

    let mut notes = Vec::new();
    match endpoint {
        MilvusEndpoint::Search => collect(
            "search",
            body.get("searchParams").and_then(|sp| sp.get("params")),
            body.get("limit"),
            &mut notes,
        ),
        MilvusEndpoint::HybridSearch => {
            if let Some(items) = body.get("search").and_then(Value::as_array) {
                for (i, item) in items.iter().enumerate() {
                    collect(
                        &format!("search[{i}]"),
                        item.get("params"),
                        item.get("limit").or_else(|| body.get("limit")),
                        &mut notes,
                    );
                }
            }
        }
        _ => return None,
    }
    if notes.is_empty() {
        None
    } else {
        Some(notes.join("; "))
    }
}

/// radius/range_filter 方向（官方有效性表：L2 须 radius 大、IP/COSINE 须
/// range_filter 大；metric_type 未声明时为待定事实）。
fn range_inversion(endpoint: MilvusEndpoint, body: &Value) -> Option<String> {
    fn check(
        position: &str,
        params: Option<&Value>,
        metric: Option<&Value>,
        notes: &mut Vec<String>,
    ) {
        let Some(params) = params.and_then(Value::as_object) else {
            return;
        };
        let Some(radius) = params.get("radius").and_then(as_number) else {
            return;
        };
        let Some(range_filter) = params.get("range_filter").and_then(as_number) else {
            return;
        };
        let metric = metric
            .and_then(Value::as_str)
            .map(|s| s.to_ascii_uppercase());
        match metric.as_deref() {
            Some("L2") if radius <= range_filter => notes.push(format!(
                "{position}: L2 requires radius > range_filter (official: range_filter <= distance < radius), got radius = {radius}, range_filter = {range_filter}"
            )),
            Some("IP" | "COSINE") if range_filter <= radius => notes.push(format!(
                "{position}: {} requires range_filter > radius (official: radius < distance <= range_filter), got radius = {radius}, range_filter = {range_filter}",
                metric.as_deref().unwrap_or_default()
            )),
            Some("L2" | "IP" | "COSINE") => {}
            Some(_) => {}
            None => notes.push(format!(
                "{position}: radius = {radius} with range_filter = {range_filter}: direction depends on the collection metric_type, which is statically unknown (pending fact, not a violation)"
            )),
        }
    }

    let mut notes = Vec::new();
    match endpoint {
        MilvusEndpoint::Search => {
            let search_params = body.get("searchParams");
            check(
                "search",
                search_params.and_then(|sp| sp.get("params")),
                search_params.and_then(|sp| sp.get("metric_type")),
                &mut notes,
            );
        }
        MilvusEndpoint::HybridSearch => {
            if let Some(items) = body.get("search").and_then(Value::as_array) {
                for (i, item) in items.iter().enumerate() {
                    check(
                        &format!("search[{i}]"),
                        item.get("params"),
                        item.get("metricType"),
                        &mut notes,
                    );
                }
            }
        }
        _ => return None,
    }
    if notes.is_empty() {
        None
    } else {
        Some(notes.join("; "))
    }
}

/// 单一标量等值比较（无 schema 时主键等值的近似形态）。
fn single_equality(filter: &str) -> bool {
    let Some((field, literal)) = filter.split_once("==") else {
        return false;
    };
    if literal.contains("==") {
        return false;
    }
    let field = field.trim();
    let literal = literal.trim();
    let valid_field = !field.is_empty()
        && field.split('.').all(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
                && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
        });
    if !valid_field {
        return false;
    }
    if literal.starts_with('{') && literal.ends_with('}') {
        let parameter = &literal[1..literal.len() - 1];
        return !parameter.is_empty()
            && parameter.split('.').all(|part| {
                let mut chars = part.chars();
                chars
                    .next()
                    .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
                    && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
            });
    }
    matches!(
        serde_json::from_str::<Value>(literal),
        Ok(Value::String(_) | Value::Number(_) | Value::Bool(_) | Value::Null)
    )
}

use crate::envelope::json_as_int as as_int;

fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64().filter(|value| value.is_finite()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Verdict;

    fn decl() -> MilvusDeclaration {
        MilvusDeclaration {
            product: "Milvus".to_string(),
            declared_version: "3.0".to_string(),
        }
    }

    fn analyze_ep(endpoint: &str, body: &str) -> ModelEnvelope {
        let input =
            parse_input(endpoint, body, decl(), &MilvusOptions::default()).expect("declaration");
        analyze(&input)
    }

    fn codes(env: &ModelEnvelope) -> Vec<MilvusCode> {
        env.payload["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .map(|f| serde_json::from_value::<MilvusCode>(f["code"].clone()).expect("code"))
            .collect()
    }

    // —— 输入面 ——

    #[test]
    fn valid_search_accepted() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","limit":10,"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}"#,
        );
        assert_eq!(env.payload["endpoint"].as_str(), Some("search"));
        assert_eq!(env.payload["target_db"].as_str(), Some("default"));
    }

    #[test]
    fn unknown_endpoint_error() {
        let env = analyze_ep("frobnicate", r#"{"collectionName":"docs"}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::UnknownEndpoint));
    }

    #[test]
    fn endpoint_priority_beats_malformed_body() {
        // 评审 2026-12-27 A-2：端点身份插在大小与 JSON 解析之间是规格优先序
        // （TooLarge > UnknownEndpoint > Malformed）。闸门收编进共享单点后，
        // 用「未知端点 + 坏 JSON」钉住中段钩子的位置：两处都非法时报
        // UNKNOWN_ENDPOINT 而不是 INPUT_MALFORMED。
        let env = analyze_ep("frobnicate", "not json at all");
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::UnknownEndpoint));
        assert!(!codes(&env).contains(&MilvusCode::InputMalformed));
    }

    #[test]
    fn unknown_field_error() {
        let env = analyze_ep("search", r#"{"collectionName":"docs","frobnicate":1}"#);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::UnknownField));
    }

    #[test]
    fn unknown_control_plane_field_error() {
        let env = analyze_ep(
            "collections/drop",
            r#"{"collectionName":"docs","frobnicate":1}"#,
        );
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::UnknownField));
    }

    #[test]
    fn non_string_filter_is_rejected() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":42,"partitionNames":["hot"],"limit":10,"outputFields":["title"]}"#,
        );
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::InputMalformed));
    }

    #[test]
    fn duplicate_json_object_keys_are_rejected() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"","filter":"id == 1","limit":1,"outputFields":["title"]}"#,
        );
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::InputMalformed));
    }

    #[test]
    fn collection_name_required() {
        let env = analyze_ep("search", r#"{"limit":10}"#);
        assert_eq!(env.verdict, Verdict::Error);
    }

    #[test]
    fn metric_type_double_accepted_with_note_semantics() {
        // camelCase 双收（官方口径分裂注记），不拒绝。
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > {likes}","exprParams":{"likes":50},"partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metricType":"COSINE","params":{"ef":100}}}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::UnknownField));
    }

    #[test]
    fn insert_and_upsert_require_object_or_array_data() {
        for (endpoint, body) in [
            (
                "insert",
                r#"{"collectionName":"docs","partitionName":"hot"}"#,
            ),
            (
                "upsert",
                r#"{"collectionName":"docs","partitionName":"hot","data":null}"#,
            ),
            (
                "insert",
                r#"{"collectionName":"docs","partitionName":"hot","data":7}"#,
            ),
        ] {
            let env = analyze_ep(endpoint, body);
            assert_eq!(env.verdict, Verdict::Error, "{endpoint}: {body}");
            assert!(codes(&env).contains(&MilvusCode::InputMalformed), "{body}");
        }
        let object_data = analyze_ep(
            "insert",
            r#"{"collectionName":"docs","partitionName":"hot","data":{"id":1,"vector":[0.1]}}"#,
        );
        assert_ne!(object_data.verdict, Verdict::Error);
    }

    #[test]
    fn metric_type_alias_emits_non_blocking_ignored_note() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"id > 1","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metricType":"COSINE","params":{"ef":100}}}"#,
        );
        assert_eq!(env.verdict, Verdict::Pass);
        let notes = env.payload["notes"].as_array().expect("notes");
        assert!(notes.iter().any(|note| {
            note.as_str()
                .is_some_and(|note| note.contains("metricType") && note.contains("may be ignored"))
        }));
    }

    #[test]
    fn empty_declaration_is_usage_error() {
        let e = parse_input(
            "search",
            r#"{"collectionName":"docs"}"#,
            MilvusDeclaration {
                product: String::new(),
                declared_version: "3.0".to_string(),
            },
            &MilvusOptions::default(),
        )
        .expect_err("empty product");
        assert_eq!(e.code, crate::envelope::code::EMPTY_DECLARATION);
    }

    // —— NO_FILTER ——

    #[test]
    fn query_empty_filter_fires() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"","limit":10,"outputFields":["title"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::NoFilter));
    }

    #[test]
    fn filtered_query_passes() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"id == 4321034832910","limit":1,"outputFields":["title"]}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::NoFilter));
    }

    // —— UNBOUNDED_LIMIT ——

    #[test]
    fn missing_limit_fires() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"id > 0","outputFields":["title"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::UnboundedLimit));
    }

    #[test]
    fn hard_limit_violation_fires() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"color like \"red_%\"","limit":16384,"offset":1,"outputFields":["title"]}"#,
        );
        let n = codes(&env)
            .iter()
            .filter(|c| **c == MilvusCode::UnboundedLimit)
            .count();
        assert_eq!(n, 1); // limit 有值：只产出硬限违规一条
    }

    #[test]
    fn small_limit_passes() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"color like \"red_%\"","limit":10,"offset":0,"outputFields":["title"]}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::UnboundedLimit));
    }

    #[test]
    fn limit_offset_sum_overflow_does_not_panic() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"id > 0","limit":9223372036854775807,"offset":1,"partitionNames":["hot"],"outputFields":["title"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::UnboundedLimit));
    }

    // —— VECTOR_FIELD_EGRESS ——

    #[test]
    fn star_output_fires() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"id > 0","limit":10,"outputFields":["*"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::VectorFieldEgress));
    }

    #[test]
    fn scalar_output_passes() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title","likes"]}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::VectorFieldEgress));
    }

    #[test]
    fn hybrid_leg_vector_output_fires() {
        let env = analyze_ep(
            "hybrid_search",
            r#"{"collectionName":"docs","search":[{"data":[[0.1]],"annsField":"embedding","filter":"id > 0","limit":10,"outputFields":["embedding"]}],"partitionNames":["hot"],"limit":5}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::VectorFieldEgress));
    }

    #[test]
    fn get_wildcard_output_fields_fires() {
        let env = analyze_ep(
            "get",
            r#"{"collectionName":"docs","id":1,"outputFields":["*"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::VectorFieldEgress));
    }

    // —— FULL_COLLECTION_SCOPE ——

    #[test]
    fn missing_partition_fires() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","filter":"likes > {likes}","exprParams":{"likes":50},"limit":10,"outputFields":["title"]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::FullCollectionScope));
    }

    #[test]
    fn with_partition_passes() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","filter":"likes > {likes}","exprParams":{"likes":50},"partitionNames":["hot"],"limit":10,"outputFields":["title"]}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::FullCollectionScope));
    }

    #[test]
    fn empty_or_malformed_partition_values_do_not_establish_scope() {
        for body in [
            r#"{"collectionName":"docs","partitionNames":[],"limit":10,"outputFields":["title"]}"#,
            r#"{"collectionName":"docs","partitionNames":["  "],"limit":10,"outputFields":["title"]}"#,
            r#"{"collectionName":"docs","partitionNames":"hot","limit":10,"outputFields":["title"]}"#,
        ] {
            let env = analyze_ep("query", body);
            assert!(
                codes(&env).contains(&MilvusCode::FullCollectionScope),
                "accepted scope from {body}: {:?}",
                codes(&env)
            );
        }

        for body in [
            r#"{"collectionName":"docs","partitionName":"","data":[{"id":1,"vector":[0.1]}]}"#,
            r#"{"collectionName":"docs","partitionName":7,"data":[{"id":1,"vector":[0.1]}]}"#,
        ] {
            let env = analyze_ep("insert", body);
            assert!(
                codes(&env).contains(&MilvusCode::FullCollectionScope),
                "accepted scope from {body}: {:?}",
                codes(&env)
            );
        }
    }

    #[test]
    fn empty_notes_remain_present_in_milvus_payload() {
        let payload = MilvusPayload {
            contract_version: CONTRACT_VERSION,
            endpoint: "query".to_string(),
            collection: Some("docs".to_string()),
            target_db: "default".to_string(),
            notes: Vec::new(),
            findings: Vec::new(),
        };
        let value = serde_json::to_value(payload).expect("serialize payload");
        assert_eq!(value["notes"], serde_json::json!([]));
    }

    // —— EMBEDDED_LITERAL ——

    #[test]
    fn embedded_cjk_literal_fires() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"status == \"active\" and city == \"北京\"","partitionNames":["hot"],"limit":10,"outputFields":["title"]}"#,
        );
        let msg_hit = codes(&env).contains(&MilvusCode::EmbeddedLiteral);
        assert!(msg_hit);
        // 官方不用注入措辞。
        let text = env.payload.to_string().to_lowercase();
        assert!(
            !text.contains("injection"),
            "官方口径不含 injection: {text}"
        );
    }

    #[test]
    fn template_placeholder_passes() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"color like \"red_%\" and likes > {likes}","exprParams":{"likes":50},"partitionNames":["hot"],"limit":10,"outputFields":["title"]}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::EmbeddedLiteral));
    }

    #[test]
    fn missing_template_parameter_is_rejected() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"name == \"alice\" and age > {age}","partitionNames":["hot"],"limit":10,"outputFields":["title"]}"#,
        );
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::InputMalformed));
    }

    // —— EXTREME_ANN_PARAMS ——

    #[test]
    fn ef_over_recommended_fires() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100000}}}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::ExtremeAnnParams));
    }

    #[test]
    fn ef_in_range_passes() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::ExtremeAnnParams));
    }

    #[test]
    fn hybrid_leg_extreme_ann_params_fire() {
        let env = analyze_ep(
            "hybrid_search",
            r#"{"collectionName":"docs","search":[{"data":[[0.1]],"annsField":"embedding","filter":"id > {id}","exprParams":{"id":1},"params":{"ef":100000},"limit":10}],"partitionNames":["hot"],"limit":5}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::ExtremeAnnParams));
    }

    #[test]
    fn hybrid_search_requires_non_empty_search_array() {
        for body in [
            r#"{"collectionName":"docs","partitionNames":["hot"],"limit":5}"#,
            r#"{"collectionName":"docs","search":{},"partitionNames":["hot"],"limit":5}"#,
            r#"{"collectionName":"docs","search":[],"partitionNames":["hot"],"limit":5}"#,
        ] {
            let env = analyze_ep("hybrid_search", body);
            assert_eq!(env.verdict, Verdict::Error, "accepted body: {body}");
            assert!(
                codes(&env).contains(&MilvusCode::InputMalformed),
                "body: {body}"
            );
        }
    }

    // —— RANGE_INVERSION ——

    #[test]
    fn cosine_inversion_fires() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"radius":6,"range_filter":4}}}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::RangeInversion));
    }

    #[test]
    fn cosine_decimal_inversion_fires_and_legal_order_passes() {
        let inverted = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"searchParams":{"metric_type":"COSINE","params":{"radius":0.6,"range_filter":0.4}}}"#,
        );
        assert!(codes(&inverted).contains(&MilvusCode::RangeInversion));

        let legal = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"searchParams":{"metric_type":"COSINE","params":{"radius":0.4,"range_filter":0.6}}}"#,
        );
        assert!(!codes(&legal).contains(&MilvusCode::RangeInversion));
    }

    #[test]
    fn cosine_legal_passes() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"radius":4,"range_filter":6}}}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::RangeInversion));
    }

    #[test]
    fn hybrid_leg_range_inversion_fires() {
        let env = analyze_ep(
            "hybrid_search",
            r#"{"collectionName":"docs","search":[{"data":[[0.1]],"annsField":"embedding","filter":"id > {id}","exprParams":{"id":1},"metricType":"COSINE","params":{"radius":6,"range_filter":4},"limit":10}],"partitionNames":["hot"],"limit":5}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::RangeInversion));
    }

    #[test]
    fn unsupported_metric_does_not_use_cosine_range_direction() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"id > {id}","exprParams":{"id":1},"partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"HAMMING","params":{"radius":6,"range_filter":4}}}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::RangeInversion));
    }

    #[test]
    fn no_metric_pending_fact() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"params":{"radius":4,"range_filter":6}}}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::RangeInversion));
        let text = env.payload.to_string().to_lowercase();
        assert!(text.contains("pending"), "待定事实措辞");
    }

    #[test]
    fn possibly_ignored_metric_type_alias_stays_pending() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metricType":"COSINE","params":{"radius":6,"range_filter":4}}}"#,
        );
        let finding = env.payload["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|finding| finding["code"] == "RANGE_INVERSION")
            .expect("pending metric fact");
        assert!(finding["message"]
            .as_str()
            .unwrap()
            .contains("pending fact, not a violation"));
    }

    // —— WIDE_DELETE ——

    #[test]
    fn wide_delete_fires() {
        let env = analyze_ep(
            "delete",
            r#"{"collectionName":"medium_articles","filter":"reading_time > 15"}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::WideDelete));
    }

    #[test]
    fn pk_equality_delete_passes() {
        let env = analyze_ep(
            "delete",
            r#"{"collectionName":"medium_articles","filter":"id == 4321034832910"}"#,
        );
        assert!(!codes(&env).contains(&MilvusCode::WideDelete));
    }

    #[test]
    fn function_comparison_delete_is_wide() {
        let env = analyze_ep(
            "delete",
            r#"{"collectionName":"medium_articles","filter":"array_length(tags) == 0"}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::WideDelete));
    }

    // —— INSERT_BULK_FACT / COLLECTION_MANAGEMENT ——

    #[test]
    fn large_json_text_reports_heuristic_without_wire_size_claim() {
        let payload = "x".repeat((RPC_BYTES_LIMIT / 2) as usize);
        let body =
            format!(r#"{{"collectionName":"docs","data":[{{"id":1,"payload":"{payload}"}}]}}"#);
        let options = MilvusOptions {
            max_input_bytes: body.len(),
        };
        let input = parse_input("insert", &body, decl(), &options).expect("declaration");
        let env = analyze(&input);
        let finding = env.payload["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|finding| finding["code"] == "INSERT_BULK_FACT")
            .expect("size heuristic finding");
        let message = finding["message"].as_str().unwrap();
        assert!(message.contains("data JSON text length"));
        assert!(message.contains("static-analysis threshold"));
        assert!(message.contains("not the protobuf wire size"));
        assert!(message.contains("does not establish a server-side limit violation"));
    }

    #[test]
    fn duplicate_id_fires_bulk_fact() {
        let env = analyze_ep(
            "insert",
            r#"{"collectionName":"quick_setup","data":[{"id":"a","vector":[0.1]},{"id":"a","vector":[0.2]}]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::InsertBulkFact));
    }

    #[test]
    fn duplicate_integer_id_fires_bulk_fact() {
        let env = analyze_ep(
            "insert",
            r#"{"collectionName":"quick_setup","data":[{"id":1,"vector":[0.1]},{"id":1,"vector":[0.2]}]}"#,
        );
        assert!(codes(&env).contains(&MilvusCode::InsertBulkFact));
    }

    #[test]
    fn collection_drop_is_management_family() {
        let env = analyze_ep("collections/drop", r#"{"collectionName":"docs"}"#);
        assert!(codes(&env).contains(&MilvusCode::CollectionManagement));
        assert!(!codes(&env).contains(&MilvusCode::NoFilter));
    }

    // —— 外壳承载 ——

    #[test]
    fn envelope_fields_correct() {
        let env = analyze_ep(
            "query",
            r#"{"collectionName":"docs","filter":"","limit":10,"outputFields":["title"]}"#,
        );
        assert_eq!(env.model, ModelKind::Milvus);
        assert_eq!(env.evidence, EvidenceCategory::StaticRequest);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert_eq!(
            env.payload["contract_version"].as_str(),
            Some(CONTRACT_VERSION)
        );
    }

    #[test]
    fn no_quality_claims() {
        let env = analyze_ep(
            "search",
            r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100000,"nprobe":70000}}}"#,
        );
        let text = env.payload.to_string().to_lowercase();
        assert!(!text.contains("recall"));
        assert!(!text.contains("latency"));
        assert!(!text.contains("no index"));
        assert!(!text.contains("loaded"));
    }

    #[test]
    fn oversized_body_is_an_error_report() {
        // 与 redis/mongo/memcached 同口径：超限是稳定 ERROR 报告，不是绑定层异常。
        let raw = format!(r#"{{"collectionName":"{}"}}"#, "x".repeat(70 * 1024));
        let input =
            parse_input("search", &raw, decl(), &MilvusOptions::default()).expect("declaration");
        assert!(matches!(
            input.request,
            MilvusRequest::Invalid { ref code, .. } if matches!(code, MilvusInvalidCode::TooLarge)
        ));
        let env = analyze(&input);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&MilvusCode::InputTooLarge));
    }
}
