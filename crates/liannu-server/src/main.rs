//! 连弩 HTTP 边车（007 ADR-0041）：判定与分析的 HTTP 面。
//!
//! 只检查、不执行：路由表里没有任何执行接口。无状态（无会话、无 Cookie、无缓存）；
//! 日志不含请求体；错误体英文；默认只绑定本机。响应体是核心库的规范序列化
//!（不经 `serde_json::Value` 中转——中转会按键字母序重排，违反与 CLI 的
//! 「逐字节一致」契约；评审发现 E-P1-7）。

use axum::body::Body;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;

use liannu::advisory::AdvisoryOptions;
use liannu::catalog::Catalog;
use liannu::{Dialect, Engine, Policy, PolicyDoc};

/// 请求体上限（http-sidecar 规格：默认 1 MiB，超出 413）。
const MAX_BODY_BYTES: usize = 1024 * 1024;

fn guard_error_response(error: liannu::GuardError) -> (StatusCode, Value) {
    match error {
        liannu::GuardError::Input(error) => (
            StatusCode::BAD_REQUEST,
            serde_json::json!({"error": error.message}),
        ),
        liannu::GuardError::Engine(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"error": "internal server error"}),
        ),
    }
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct GuardRequest {
    dialect: String,
    sql: String,
    #[serde(default)]
    policy: Option<Value>,
    #[serde(default)]
    catalog: Option<Value>,
    #[serde(default)]
    principal: Option<Value>,
    #[serde(default)]
    filter: Option<String>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct LintRequest {
    dialect: String,
    sql: String,
    #[serde(default)]
    profile: Option<String>,
    #[serde(default)]
    catalog: Option<Value>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct FormatRequest {
    dialect: String,
    sql: String,
    #[serde(default)]
    range_start: Option<usize>,
    #[serde(default)]
    range_end: Option<usize>,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct LineageRequest {
    dialect: String,
    sql: String,
    #[serde(default)]
    catalog: Option<Value>,
}

/// check/analyze/interpret 共享请求体（与 guard 家族同口径：拒未知字段）。
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SqlFieldsRequest {
    dialect: String,
    sql: String,
}

/// 模型路由共享请求体（036/044）：`request` 是模型契约 JSON 的文本形态；
/// `endpoint` 仅 /v1/milvus 必填（端点身份），`targets` 仅 /v1/es 消费。
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ModelHttpRequest {
    request: String,
    product: String,
    declared_version: String,
    #[serde(default)]
    endpoint: Option<String>,
    #[serde(default)]
    targets: Option<Vec<String>>,
}

/// 并发限速默认（http-sidecar 规格「超过限速 429」；与 MCP 面同一默认与语义：
/// 超限立即拒绝不排队）。
const MAX_CONCURRENCY: usize = 32;

/// 共享服务层（007 任务 1.1）：MCP 与 CLI 共用同一组库函数。
struct Service {
    engines: std::collections::BTreeMap<String, Engine>,
    permits: std::sync::Arc<tokio::sync::Semaphore>,
}

impl Service {
    fn new() -> Self {
        Self {
            engines: liannu::engine_table(),
            permits: std::sync::Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENCY)),
        }
    }

    /// 默认策略构造（方言已解析后调用）。
    fn policy_for(&self, dialect: Dialect) -> Result<Policy, (StatusCode, Value)> {
        Policy::new(PolicyDoc::default(), dialect).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": e.message}),
            )
        })
    }

    /// 方言解析 + 引擎查找两步合一：入口统一按请求方言名解析，再按规范名取
    /// 引擎；解析失败与引擎缺失同义（未知方言），错误文案只有这一处口径。
    fn resolve(&self, dialect: &str) -> Result<(&Engine, Dialect), (StatusCode, Value)> {
        let d = Dialect::from_name(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        let engine = self.engines.get(d.name()).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        Ok((engine, d))
    }

    fn check(&self, dialect: &str, sql: &str) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(dialect)?;
        let policy = self.policy_for(dialect)?;
        let report = engine.check_with_catalog(sql, &policy, None);
        Ok(report.to_canonical_json())
    }

    fn analyze(
        &self,
        dialect: &str,
        sql: &str,
        catalog: Option<&Catalog>,
    ) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(dialect)?;
        let policy = self.policy_for(dialect)?;
        let analysis =
            engine.analyze_with_options(sql, &policy, catalog, &AdvisoryOptions::default());
        Ok(analysis.to_canonical_json())
    }

    /// 语义解释（018 迁移）：`interpretation/1` 规范 JSON（与 CLI 同一实现）。
    fn interpret(&self, dialect: &str, sql: &str) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(dialect)?;
        let policy = self.policy_for(dialect)?;
        let analysis = engine.analyze_with_options(sql, &policy, None, &AdvisoryOptions::default());
        Ok(
            serde_json::to_string(&liannu::interpret::interpret(&analysis))
                .expect("interpretation serialization"),
        )
    }

    /// 工作负载分析（019）：规范化输入 → `workload-analysis/1` 规范 JSON。
    /// 不连接数据库；SQL 指纹闭包由引擎提供（与 CLI/绑定同一内核口径）。
    fn workload(&self, body: &Value) -> Result<String, (StatusCode, Value)> {
        let text = serde_json::to_string(body).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("invalid body: {e}")}),
            )
        })?;
        let input =
            liannu::workload::parse_input(&text, &liannu::workload::WorkloadOptions::default())
                .map_err(|e| {
                    (
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({"error": e.to_string()}),
                    )
                })?;
        let engine =
            liannu::Engine::new(input.dialect, liannu::EngineOptions::default()).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": e.message}),
                )
            })?;
        Ok(
            liannu::workload::analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql))
                .to_canonical_json(),
        )
    }

    /// 查询计划分析（018）：计划输入信封 → `query-plan-analysis/1` 规范 JSON。
    /// 载荷畸形/超限/格式不识别 = 200 与 status=ERROR 的报告；信封字段不合法 = 400。
    fn guard(&self, request: GuardRequest) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(&request.dialect)?;
        let policy_doc = match request.policy {
            Some(value) => serde_json::from_value::<PolicyDoc>(value).map_err(|error| {
                (
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": format!("invalid policy: {error}")}),
                )
            })?,
            None => PolicyDoc::default(),
        };
        let policy = Policy::new(policy_doc, dialect).map_err(|error| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": error.message}),
            )
        })?;
        let catalog = parse_inline_catalog(request.catalog.as_ref())?;
        let principal_text = request
            .principal
            .as_ref()
            .map(serde_json::Value::to_string)
            .unwrap_or_else(|| "{}".to_string());
        let bindings = liannu::SubjectBindings::from_json(&principal_text).map_err(|error| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": error.to_string()}),
            )
        })?;
        let filter = request
            .filter
            .as_deref()
            .map(liannu::parse_filter)
            .transpose()
            .map_err(|error| (StatusCode::BAD_REQUEST, serde_json::json!({"error": error})))?;
        let guarded = engine
            .guard_dispatch(
                &request.sql,
                &policy,
                &bindings,
                filter.as_ref(),
                catalog.as_ref(),
            )
            .map_err(guard_error_response)?;
        Ok(guarded.to_canonical_json())
    }

    fn lint(&self, request: LintRequest) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(&request.dialect)?;
        let migration_profile = match request.profile.as_deref() {
            None => false,
            Some("migration") => true,
            Some(_) => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": "unknown lint profile"}),
                ))
            }
        };
        let policy = self.policy_for(dialect)?;
        let catalog = parse_inline_catalog(request.catalog.as_ref())?;
        let options = AdvisoryOptions {
            migration_profile,
            ..Default::default()
        };
        let analysis =
            engine.analyze_lint_with_options(&request.sql, &policy, catalog.as_ref(), &options);
        Ok(analysis.to_canonical_json())
    }

    fn format(&self, request: FormatRequest) -> Result<String, (StatusCode, Value)> {
        if request.range_start.is_some() != request.range_end.is_some() {
            return Err((
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": "both range_start and range_end are required"}),
            ));
        }
        let (_, dialect) = self.resolve(&request.dialect)?;
        let range = request.range_start.zip(request.range_end);
        liannu::format::format_cli_json(
            &request.sql,
            dialect,
            &liannu::FormatOptions::default(),
            range,
        )
        .map_err(|error| (StatusCode::BAD_REQUEST, serde_json::json!({"error": error})))
    }

    fn lineage(&self, request: LineageRequest) -> Result<String, (StatusCode, Value)> {
        let (engine, dialect) = self.resolve(&request.dialect)?;
        let policy = self.policy_for(dialect)?;
        let catalog = parse_inline_catalog(request.catalog.as_ref())?;
        let analysis = engine.analyze(&request.sql, &policy, catalog.as_ref());
        Ok(serde_json::to_string(&analysis.lineage).expect("lineage serialization"))
    }

    fn explain(&self, body: &Value) -> Result<String, (StatusCode, Value)> {
        let input: liannu::explain::PlanInput =
            serde_json::from_value(body.clone()).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": format!("invalid plan input: {e}")}),
                )
            })?;
        Ok(
            liannu::explain::explain(&input, &liannu::explain::PlanOptions::default())
                .to_canonical_json(),
        )
    }
}

/// Parses an inline catalog object without interpreting request values as paths.
fn parse_inline_catalog(value: Option<&Value>) -> Result<Option<Catalog>, (StatusCode, Value)> {
    value
        .map(|value| {
            let text = serde_json::to_string(value).map_err(|error| {
                (
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": format!("invalid catalog: {error}")}),
                )
            })?;
            Catalog::from_json(&text).map_err(|error| {
                (
                    StatusCode::BAD_REQUEST,
                    serde_json::json!({"error": error.to_string()}),
                )
            })
        })
        .transpose()
}

fn decode_request<T: serde::de::DeserializeOwned>(body: Value, name: &str) -> Result<T, Response> {
    serde_json::from_value(body).map_err(|error| {
        json_error(
            StatusCode::BAD_REQUEST,
            &format!("invalid {name} request: {error}"),
        )
    })
}

/// JSON 响应体：规范文本直出，content-type application/json。
fn json_body(status: StatusCode, body: String) -> Response {
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

fn json_error(status: StatusCode, message: &str) -> Response {
    coded_error(status, serde_json::json!({"error": message}))
}

fn coded_error(status: StatusCode, mut body: Value) -> Response {
    if let Value::Object(fields) = &mut body {
        fields
            .entry("code")
            .or_insert_with(|| Value::String("INVALID_REQUEST".to_string()));
    }
    json_body(status, body.to_string())
}

fn cli_json_body(status: StatusCode, mut body: String) -> Response {
    if !body.ends_with('\n') {
        body.push('\n');
    }
    json_body(status, body)
}

fn request_body(body: Result<Json<Value>, JsonRejection>) -> Result<Value, Response> {
    match body {
        Ok(Json(body)) => Ok(body),
        Err(rejection) => {
            let response = rejection.into_response();
            let status = if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
                StatusCode::PAYLOAD_TOO_LARGE
            } else {
                StatusCode::BAD_REQUEST
            };
            let message = if status == StatusCode::PAYLOAD_TOO_LARGE {
                "request body exceeds the size limit"
            } else {
                "request body must be valid JSON"
            };
            Err(json_error(status, message))
        }
    }
}

fn invalid_model_request(message: impl Into<String>) -> Value {
    serde_json::json!({"code": "INVALID_REQUEST", "error": message.into()})
}

async fn health() -> &'static str {
    "ok"
}

/// /v1/ready 响应（ready 与方言清单；类型即文档）。
#[derive(serde::Serialize, schemars::JsonSchema)]
struct ReadyResponse {
    ready: bool,
    dialects: Vec<&'static str>,
}

async fn ready(State(_service): State<std::sync::Arc<Service>>) -> Response {
    let response = ReadyResponse {
        ready: true,
        dialects: Dialect::all().iter().map(|d| d.name()).collect(),
    };
    json_body(
        StatusCode::OK,
        serde_json::to_string(&response).expect("ready response serialization"),
    )
}

// 036：模型检查——请求体 {request, product, declared_version[, endpoint]}；
// 跨模型负载按对应模型契约产出 verdict=ERROR 报告（200），声明缺失 400。
fn model_check(
    endpoint: Option<&str>,
    body: &Value,
    run: impl FnOnce(
        &str,
        &str,
        &str,
        &str,
        Vec<String>,
    ) -> Result<String, liannu::envelope::EnvelopeError>,
) -> Result<String, (StatusCode, Value)> {
    let request: ModelHttpRequest = serde_json::from_value(body.clone()).map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            invalid_model_request(error.to_string()),
        )
    })?;
    // Milvus 的端点身份属于固定模型路由中的必填输入。
    let ep = match endpoint {
        Some(endpoint) => endpoint,
        None => request.endpoint.as_deref().ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                invalid_model_request("field \"endpoint\" (string) is required"),
            )
        })?,
    };
    run(
        ep,
        &request.request,
        &request.product,
        &request.declared_version,
        request.targets.unwrap_or_default(),
    )
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            serde_json::json!({"code": e.code, "error": e.message}),
        )
    })
}

async fn guard(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<GuardRequest>(body, "guard") {
        Ok(request) => request,
        Err(response) => return response,
    };
    match service.guard(request) {
        Ok(report) => cli_json_body(StatusCode::OK, report),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn lint(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<LintRequest>(body, "lint") {
        Ok(request) => request,
        Err(response) => return response,
    };
    match service.lint(request) {
        Ok(report) => cli_json_body(StatusCode::OK, report),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn format(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<FormatRequest>(body, "format") {
        Ok(request) => request,
        Err(response) => return response,
    };
    match service.format(request) {
        Ok(report) => cli_json_body(StatusCode::OK, report),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn lineage(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<LineageRequest>(body, "lineage") {
        Ok(request) => request,
        Err(response) => return response,
    };
    match service.lineage(request) {
        Ok(report) => cli_json_body(StatusCode::OK, report),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn check(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<SqlFieldsRequest>(body, "check") {
        Ok(request) => request,
        Err(resp) => return resp,
    };
    match service.check(&request.dialect, &request.sql) {
        Ok(report) => cli_json_body(StatusCode::OK, report),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn analyze(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<SqlFieldsRequest>(body, "analyze") {
        Ok(request) => request,
        Err(resp) => return resp,
    };
    match service.analyze(&request.dialect, &request.sql, None) {
        Ok(result) => cli_json_body(StatusCode::OK, result),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn interpret(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request = match decode_request::<SqlFieldsRequest>(body, "interpret") {
        Ok(request) => request,
        Err(resp) => return resp,
    };
    match service.interpret(&request.dialect, &request.sql) {
        Ok(result) => cli_json_body(StatusCode::OK, result),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn explain(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    match service.explain(&body) {
        Ok(result) => cli_json_body(StatusCode::OK, result),
        Err((status, error)) => coded_error(status, error),
    }
}

async fn workload(
    State(service): State<std::sync::Arc<Service>>,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let body = match request_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    match service.workload(&body) {
        Ok(result) => cli_json_body(StatusCode::OK, result),
        Err((status, error)) => coded_error(status, error),
    }
}

macro_rules! model_handler {
    ($fn_name:ident, $endpoint:expr) => {
        async fn $fn_name(
            State(_service): State<std::sync::Arc<Service>>,
            body: Result<Json<Value>, axum::extract::rejection::JsonRejection>,
        ) -> Response {
            let body = match body {
                Ok(Json(body)) => body,
                Err(rejection) => {
                    let response = rejection.into_response();
                    if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
                        return json_error(
                            StatusCode::PAYLOAD_TOO_LARGE,
                            "request body exceeds the size limit",
                        );
                    }
                    return json_body(
                        StatusCode::BAD_REQUEST,
                        invalid_model_request("request body must be valid JSON").to_string(),
                    );
                }
            };
            match model_check(
                $endpoint,
                &body,
                |endpoint, request, product, version, targets| {
                    // 模型管线单点消费内核 analyze_model（评审 2026-12-27 A-1）：
                    // 曾经这里重抄五份 parse_input → analyze——e90b9c8 收敛
                    // CLI/MCP/Python 时改了本文件却漏掉这处，HTTP 成了唯一
                    // 旧形态残留，加第六模型要同步两处分派。
                    let kind = match $endpoint {
                        Some("mongo") => liannu::ModelKind::Mongodb,
                        Some("es") => liannu::ModelKind::Elasticsearch,
                        Some("redis") => liannu::ModelKind::Redis,
                        Some("memcached") => liannu::ModelKind::Memcached,
                        Some(_) => unreachable!("model route is fixed at registration"),
                        None => liannu::ModelKind::Milvus,
                    };
                    // 限额取各模型的 DEFAULT_MAX_INPUT_BYTES（与 CLI 同口径）。
                    let max_input_bytes = match kind {
                        liannu::ModelKind::Mongodb => liannu::mongo::DEFAULT_MAX_INPUT_BYTES,
                        liannu::ModelKind::Elasticsearch => liannu::es::DEFAULT_MAX_INPUT_BYTES,
                        liannu::ModelKind::Redis => liannu::redis::DEFAULT_MAX_INPUT_BYTES,
                        liannu::ModelKind::Milvus => liannu::milvus::DEFAULT_MAX_INPUT_BYTES,
                        liannu::ModelKind::Memcached => liannu::memcached::DEFAULT_MAX_INPUT_BYTES,
                    };
                    liannu::envelope::analyze_model(
                        kind,
                        request,
                        (product, version),
                        &targets,
                        endpoint,
                        max_input_bytes,
                    )
                    .map(|env| env.to_canonical_json())
                },
            ) {
                Ok(result) => cli_json_body(StatusCode::OK, result),
                Err((status, error)) => coded_error(status, error),
            }
        }
    };
}

model_handler!(mongo, Some("mongo"));
model_handler!(es, Some("es"));
model_handler!(redis, Some("redis"));
model_handler!(milvus, None);
model_handler!(memcached, Some("memcached"));

async fn not_found() -> Response {
    json_error(StatusCode::NOT_FOUND, "not found")
}

type ApiRouter = Router<std::sync::Arc<Service>>;

struct ApiRoute {
    path: &'static str,
    method: &'static str,
    summary: &'static str,
    accepts_json: bool,
    /// (状态码, 文档描述) 逐条登记——描述是契约文本，不再是 "HTTP 400" 占位。
    response_codes: &'static [(u16, &'static str)],
    mount: fn(ApiRouter) -> ApiRouter,
}

const E_400: &str = "Invalid request body";
const E_405: &str = "Method not allowed";
const E_413: &str = "Request body exceeds the size limit";
const E_429: &str = "Rate limit exceeded";

// 路由与 OpenAPI 共用这一份登记，避免端点加入后文档路径漏同步；
// schema 单一来源见 route_schemas（解析用 Rust 类型即文档 schema）。
const API_ROUTES: &[ApiRoute] = &[
    ApiRoute {
        path: "/v1/health",
        method: "get",
        summary: "Health check",
        accepts_json: false,
        response_codes: &[(200, "ok"), (405, E_405)],
        mount: |router| router.route("/v1/health", get(health)),
    },
    ApiRoute {
        path: "/v1/ready",
        method: "get",
        summary: "Service readiness and registered dialects",
        accepts_json: false,
        response_codes: &[(200, "Service readiness document"), (405, E_405)],
        mount: |router| router.route("/v1/ready", get(ready)),
    },
    ApiRoute {
        path: "/v1/check",
        method: "post",
        summary: "Check SQL before execution",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/check", post(check)),
    },
    ApiRoute {
        path: "/v1/guard",
        method: "post",
        summary: "Apply row filters and execution limits",
        accepts_json: true,
        response_codes: &[
            (200, "Execution plan or verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
            (500, "Guard engine internal error"),
        ],
        mount: |router| router.route("/v1/guard", post(guard)),
    },
    ApiRoute {
        path: "/v1/lint",
        method: "post",
        summary: "Review SQL advisories",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/lint", post(lint)),
    },
    ApiRoute {
        path: "/v1/format",
        method: "post",
        summary: "Format SQL",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/format", post(format)),
    },
    ApiRoute {
        path: "/v1/lineage",
        method: "post",
        summary: "Analyze SQL column lineage",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/lineage", post(lineage)),
    },
    ApiRoute {
        path: "/v1/analyze",
        method: "post",
        summary: "Analyze SQL structure and advisories",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/analyze", post(analyze)),
    },
    ApiRoute {
        path: "/v1/interpret",
        method: "post",
        summary: "Interpret SQL structure",
        accepts_json: true,
        response_codes: &[
            (200, "Canonical JSON report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/interpret", post(interpret)),
    },
    ApiRoute {
        path: "/v1/explain",
        method: "post",
        summary: "Analyze an imported query plan",
        accepts_json: true,
        response_codes: &[
            (200, "query-plan-analysis/1 report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/explain", post(explain)),
    },
    ApiRoute {
        path: "/v1/workload",
        method: "post",
        summary: "Analyze imported workload data",
        accepts_json: true,
        response_codes: &[
            (200, "workload-analysis/1 report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/workload", post(workload)),
    },
    ApiRoute {
        path: "/v1/mongo",
        method: "post",
        summary: "Analyze a MongoDB request",
        accepts_json: true,
        response_codes: &[
            (200, "model-envelope/1 verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/mongo", post(mongo)),
    },
    ApiRoute {
        path: "/v1/es",
        method: "post",
        summary: "Analyze an Elasticsearch request",
        accepts_json: true,
        response_codes: &[
            (200, "model-envelope/1 verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/es", post(es)),
    },
    ApiRoute {
        path: "/v1/redis",
        method: "post",
        summary: "Analyze a Redis command",
        accepts_json: true,
        response_codes: &[
            (200, "model-envelope/1 verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/redis", post(redis)),
    },
    ApiRoute {
        path: "/v1/milvus",
        method: "post",
        summary: "Analyze a Milvus request",
        accepts_json: true,
        response_codes: &[
            (200, "model-envelope/1 verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/milvus", post(milvus)),
    },
    ApiRoute {
        path: "/v1/memcached",
        method: "post",
        summary: "Analyze a Memcached command",
        accepts_json: true,
        response_codes: &[
            (200, "model-envelope/1 verdict report"),
            (400, E_400),
            (405, E_405),
            (413, E_413),
            (429, E_429),
        ],
        mount: |router| router.route("/v1/memcached", post(memcached)),
    },
    ApiRoute {
        path: "/v1/openapi.json",
        method: "get",
        summary: "OpenAPI 3.1 service description",
        accepts_json: false,
        response_codes: &[(200, "OpenAPI 3.1 document"), (405, E_405)],
        mount: |router| router.route("/v1/openapi.json", get(openapi)),
    },
];

/// 从 Rust 类型派生 OpenAPI schema（契约单一来源：解析用类型即文档 schema）。
fn json_schema<T: schemars::JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).expect("schema serialization cannot fail")
}

/// guard 的放行/拒绝两态联合（与 guard.schema.json 同一组合方式）。
fn guard_response_schema() -> Value {
    serde_json::json!({
        "oneOf": [
            json_schema::<liannu::ExecutePlan>(),
            json_schema::<liannu::Report>(),
        ]
    })
}

fn workload_request_schema() -> Value {
    let identity = serde_json::json!({
        "type": "object",
        "required": ["namespace", "native_id"],
        "properties": {
            "namespace": { "type": "string" },
            "scope": { "type": "object", "additionalProperties": { "type": "string" } },
            "native_id": { "type": "string" },
        }
    });
    let decimal = serde_json::json!({
        "type": "object",
        "required": ["coefficient", "scale"],
        "properties": {
            "coefficient": { "type": "integer", "format": "int128", "minimum": 0 },
            "scale": { "type": "integer", "minimum": 0, "maximum": 18 },
        }
    });
    let metric = serde_json::json!({
        "type": "object",
        "required": ["metric_id", "value", "unit", "statistic", "temporality"],
        "properties": {
            "metric_id": { "type": "string" },
            "value": decimal,
            "unit": { "type": "string" },
            "statistic": { "type": "string" },
            "temporality": { "type": "string" },
            "source_field": { "type": "string" },
        }
    });
    let common_observation = serde_json::json!({
        "type": "object",
        "required": ["kind", "identity", "metrics"],
        "properties": {
            "identity": identity,
            "metrics": { "type": "array", "items": metric },
        }
    });
    let mut execution_sample = common_observation.clone();
    execution_sample["properties"]["kind"] = serde_json::json!({ "const": "execution_sample" });
    execution_sample["properties"]["sql"] = serde_json::json!({ "type": "string" });
    let mut aggregate = common_observation;
    aggregate["properties"]["kind"] = serde_json::json!({ "const": "aggregate_observation" });
    aggregate["properties"]["window"] = serde_json::json!({
        "type": "object",
        "properties": { "start": { "type": "string" }, "end": { "type": "string" } }
    });
    aggregate["properties"]["source_sample_count"] = serde_json::json!({ "type": "integer" });
    aggregate["properties"]["sampled"] = serde_json::json!({ "type": "boolean" });

    serde_json::json!({
        "type": "object",
        "required": ["dialect", "observations"],
        "properties": {
            "dialect": json_schema::<liannu::Dialect>(),
            "observations": {
                "type": "array",
                "items": { "oneOf": [execution_sample, aggregate] },
            },
            "policy": {
                "type": "object",
                "properties": {
                    "thresholds": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["metric_id", "statistic", "temporality", "unit", "op", "value"],
                            "properties": {
                                "metric_id": { "type": "string" },
                                "statistic": { "type": "string" },
                                "temporality": { "type": "string" },
                                "unit": { "type": "string" },
                                "op": { "const": ">" },
                                "value": decimal,
                            }
                        }
                    },
                    "ranking": {
                        "type": "object",
                        "required": ["metric_id", "statistic", "unit", "temporality"],
                        "properties": {
                            "metric_id": { "type": "string" },
                            "statistic": { "type": "string" },
                            "unit": { "type": "string" },
                            "temporality": { "type": "string" },
                        }
                    }
                }
            },
            "related_evidence": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["target", "reference_kind", "reference_id", "association_kind"],
                    "properties": {
                        "target": identity,
                        "reference_kind": { "enum": ["advisory", "profile", "query-plan-analysis"] },
                        "reference_id": { "type": "string", "minLength": 1 },
                        "association_kind": { "type": "string", "minLength": 1 },
                    }
                }
            }
        }
    })
}

/// 各路由请求体与 200 响应的 schema 来源。None 表示无 JSON 体（GET）；
fn route_schemas(path: &str) -> (Option<Value>, Option<Value>) {
    match path {
        "/v1/check" => (
            Some(json_schema::<SqlFieldsRequest>()),
            Some(json_schema::<liannu::Report>()),
        ),
        "/v1/guard" => (
            Some(json_schema::<GuardRequest>()),
            Some(guard_response_schema()),
        ),
        "/v1/lint" => (
            Some(json_schema::<LintRequest>()),
            Some(json_schema::<liannu::Analysis>()),
        ),
        "/v1/format" => (
            Some(json_schema::<FormatRequest>()),
            Some(json_schema::<liannu::FormatReport>()),
        ),
        "/v1/lineage" => (
            Some(json_schema::<LineageRequest>()),
            Some(json_schema::<liannu::lineage::LineageOutput>()),
        ),
        "/v1/analyze" => (
            Some(json_schema::<SqlFieldsRequest>()),
            Some(json_schema::<liannu::Analysis>()),
        ),
        "/v1/interpret" => (
            Some(json_schema::<SqlFieldsRequest>()),
            Some(json_schema::<liannu::interpret::InterpretationReport>()),
        ),
        "/v1/explain" => (
            Some(json_schema::<liannu::explain::PlanInput>()),
            Some(json_schema::<liannu::explain::PlanReport>()),
        ),
        "/v1/workload" => (
            Some(workload_request_schema()),
            Some(json_schema::<liannu::workload::WorkloadReport>()),
        ),
        "/v1/ready" => (None, Some(json_schema::<ReadyResponse>())),
        "/v1/mongo" | "/v1/es" | "/v1/redis" | "/v1/milvus" | "/v1/memcached" => (
            Some(json_schema::<ModelHttpRequest>()),
            Some(json_schema::<liannu::envelope::ModelEnvelope>()),
        ),
        _ => (None, None),
    }
}

fn openapi_document() -> Value {
    let mut paths = serde_json::Map::new();
    for route in API_ROUTES {
        let (request_schema, response_schema) = route_schemas(route.path);
        let mut responses = serde_json::Map::new();
        for &(status, description) in route.response_codes {
            let mut entry = serde_json::json!({ "description": description });
            if status == 200 {
                if let Some(schema) = &response_schema {
                    entry["content"] =
                        serde_json::json!({ "application/json": { "schema": schema } });
                }
            }
            responses.insert(status.to_string(), entry);
        }
        let mut operation = serde_json::json!({
            "summary": route.summary,
            "responses": responses,
        });
        if route.accepts_json {
            // 唯一占位：/v1/workload 请求体（见 route_schemas 注释）。
            let schema = request_schema.unwrap_or_else(|| serde_json::json!({ "type": "object" }));
            operation["requestBody"] = serde_json::json!({
                "required": true,
                "content": { "application/json": { "schema": schema } },
            });
        }
        let path = paths
            .entry(route.path.to_string())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        path.as_object_mut()
            .expect("OpenAPI path item")
            .insert(route.method.to_string(), operation);
    }
    serde_json::json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Liannu HTTP API",
            "version": liannu::ENGINE_VERSION,
        },
        "paths": paths,
    })
}

async fn openapi() -> Json<Value> {
    Json(openapi_document())
}

fn app(service: std::sync::Arc<Service>) -> Router {
    let mut router = Router::<std::sync::Arc<Service>>::new();
    for route in API_ROUTES {
        router = (route.mount)(router);
    }
    router
        .fallback(not_found)
        .layer(middleware::from_fn(reject_ambiguous_json))
        .layer(middleware::from_fn_with_state(service.clone(), rate_limit))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(service)
}

/// 并发限速：许可耗尽立即 429（规格「超过限速 SHALL 返回 429」），不排队。
/// 放在重复键扫描之外、请求体上限之内——超载时先于一切解析廉价拒绝。
/// `/v1/health` 豁免：liveness 探针不节流，饱和时编排器不能误重启健康实例。
async fn rate_limit(
    State(service): State<std::sync::Arc<Service>>,
    request: axum::extract::Request,
    next: middleware::Next,
) -> Response {
    if request.uri().path() == "/v1/health" {
        return next.run(request).await;
    }
    let permit = match service.permits.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            // 稳定错误码与 coded 形状一致，但码值区分限速与请求形状错误。
            return json_body(
                StatusCode::TOO_MANY_REQUESTS,
                serde_json::json!({"code": "RATE_LIMITED", "error": "rate limit exceeded"})
                    .to_string(),
            );
        }
    };
    let _permit = permit;
    next.run(request).await
}

/// 文档级 JSON 重复键在传输层拒绝：axum 的 Json 提取器会把重复键折叠成
/// last-wins，歧义必须在进入 handler 前拦下（与外壳/模型输入同口径）。
async fn reject_ambiguous_json(
    request: axum::extract::Request,
    next: middleware::Next,
) -> Response {
    let (parts, body) = request.into_parts();
    let bytes = match axum::body::to_bytes(body, MAX_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return json_error(
                StatusCode::PAYLOAD_TOO_LARGE,
                "request body exceeds the size limit",
            );
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    if let Some(key) = liannu::duplicate_json_key(&text) {
        return json_error(
            StatusCode::BAD_REQUEST,
            &format!("duplicate JSON object key {key:?}"),
        );
    }
    let request = axum::extract::Request::from_parts(parts, Body::from(bytes));
    next.run(request).await
}

fn main() {
    let service = std::sync::Arc::new(Service::new());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async move {
        // 默认只绑定本机（007 任务 3.7 的容器形态）
        let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
            .await
            .expect("bind 127.0.0.1:8080");
        eprintln!("liannu-server listening on http://127.0.0.1:8080");
        axum::serve(listener, app(service)).await.expect("serve");
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)]
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn post_json_on(router: &Router, uri: &str, body: &str) -> (StatusCode, String) {
        let response = router
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn post_json(uri: &str, body: &str) -> (StatusCode, String) {
        let router = app(std::sync::Arc::new(Service::new()));
        post_json_on(&router, uri, body).await
    }

    #[tokio::test]
    async fn openapi_document_matches_registered_routes_and_statuses() {
        let router = app(std::sync::Arc::new(Service::new()));
        let response = router
            .oneshot(
                axum::http::Request::builder()
                    .method("GET")
                    .uri("/v1/openapi.json")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let body = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let document: Value = serde_json::from_slice(&body).expect("OpenAPI JSON");
        assert_eq!(document["openapi"], "3.1.0");
        let paths = document["paths"].as_object().expect("OpenAPI paths");
        let expected_paths: std::collections::BTreeSet<_> =
            API_ROUTES.iter().map(|route| route.path).collect();
        let actual_paths: std::collections::BTreeSet<_> =
            paths.keys().map(String::as_str).collect();
        assert_eq!(actual_paths, expected_paths);
        for route in API_ROUTES {
            let operation = &document["paths"][route.path][route.method];
            assert!(
                operation.is_object(),
                "{} {} missing",
                route.method,
                route.path
            );
            for &(status, description) in route.response_codes {
                let response = &operation["responses"][status.to_string()];
                assert!(
                    response.is_object(),
                    "{} {} missing status {status}",
                    route.method,
                    route.path
                );
                assert_eq!(
                    response["description"], description,
                    "{} {} status {status} description",
                    route.method, route.path
                );
            }
        }
        // schema 单一来源钉子：请求/响应 schema 来自解析用 Rust 类型，非占位 object。
        let model_request = &document["paths"]["/v1/memcached"]["post"]["requestBody"]["content"]
            ["application/json"]["schema"];
        assert_eq!(
            model_request["required"],
            serde_json::json!(["request", "product", "declared_version"])
        );
        assert_eq!(model_request["properties"]["request"]["type"], "string");
        let model_response = &document["paths"]["/v1/memcached"]["post"]["responses"]["200"]
            ["content"]["application/json"]["schema"];
        assert!(
            serde_json::to_string(model_response)
                .expect("schema text")
                .contains("model-envelope/1"),
            "200 response schema must be the model envelope"
        );
        let check_request = &document["paths"]["/v1/check"]["post"]["requestBody"]["content"]
            ["application/json"]["schema"];
        assert_eq!(
            check_request["required"],
            serde_json::json!(["dialect", "sql"])
        );
        let workload_request = &document["paths"]["/v1/workload"]["post"]["requestBody"]["content"]
            ["application/json"]["schema"];
        assert_eq!(
            workload_request["required"],
            serde_json::json!(["dialect", "observations"])
        );
        assert_eq!(
            workload_request["properties"]["dialect"]["enum"],
            serde_json::json!([
                "postgres",
                "mysql",
                "oracle",
                "mssql",
                "sqlite",
                "clickhouse",
                "duckdb",
                "snowflake",
                "bigquery",
                "redshift",
                "hive",
                "spark",
                "databricks",
                "teradata"
            ])
        );
        assert_eq!(
            workload_request["properties"]["observations"]["items"]["oneOf"]
                .as_array()
                .map(Vec::len),
            Some(2)
        );
        let workload_response = &document["paths"]["/v1/workload"]["post"]["responses"]["200"]
            ["content"]["application/json"]["schema"];
        assert!(workload_response["properties"]["contract_version"].is_object());
    }

    #[test]
    fn guard_engine_error_is_internal_and_redacted() {
        let (status, body) = guard_error_response(liannu::GuardError::Engine(
            liannu::EngineError::new("private invariant detail"),
        ));
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body, serde_json::json!({"error": "internal server error"}));
        assert!(!body.to_string().contains("private invariant detail"));

        let (status, body) = guard_error_response(liannu::GuardError::Input(
            liannu::InputError::new("invalid filter"),
        ));
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, serde_json::json!({"error": "invalid filter"}));
    }

    #[tokio::test]
    async fn duplicate_json_keys_are_rejected_before_typed_parse() {
        let (status, body) = post_json(
            "/v1/guard",
            r#"{"dialect":"postgres","dialect":"mysql","sql":"SELECT 1"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let value: Value = serde_json::from_str(&body).expect("coded json");
        assert_eq!(value["code"], "INVALID_REQUEST");
        assert!(value["error"]
            .as_str()
            .expect("message")
            .contains("dialect"));
    }

    #[tokio::test]
    async fn every_legacy_route_returns_coded_json_rejection() {
        for path in [
            "/v1/check",
            "/v1/analyze",
            "/v1/interpret",
            "/v1/explain",
            "/v1/workload",
        ] {
            let (status, body) = post_json(path, "not json").await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
            assert_eq!(
                serde_json::from_str::<Value>(&body).unwrap()["code"],
                "INVALID_REQUEST",
                "malformed JSON error code: {path}: {body}"
            );
        }

        let oversized = "x".repeat(MAX_BODY_BYTES + 1);
        let (status, body) = post_json("/v1/workload", &oversized).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap()["code"],
            "INVALID_REQUEST"
        );
    }

    #[tokio::test]
    async fn legacy_sql_routes_accept_typed_json_and_reject_malformed_requests() {
        for (path, body) in [
            ("/v1/guard", r#"{"dialect":"postgres","sql":"SELECT 1"}"#),
            ("/v1/lint", r#"{"dialect":"postgres","sql":"SELECT 1"}"#),
            ("/v1/format", r#"{"dialect":"postgres","sql":"select 1"}"#),
            ("/v1/lineage", r#"{"dialect":"postgres","sql":"SELECT 1"}"#),
        ] {
            let (status, _) = post_json(path, body).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            let (status, _) = post_json(path, r#"{"sql":"SELECT 1"}"#).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "missing dialect: {path}");
            let (status, malformed) = post_json(path, "not json").await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "malformed JSON: {path}");
            assert_eq!(
                serde_json::from_str::<Value>(&malformed).unwrap()["code"],
                "INVALID_REQUEST",
                "malformed JSON error code: {path}: {malformed}"
            );
            let (status, typed) = post_json(path, r#"{"dialect":7,"sql":"SELECT 1"}"#).await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "invalid field type: {path}"
            );
            assert_eq!(
                serde_json::from_str::<Value>(&typed).unwrap()["code"],
                "INVALID_REQUEST",
                "typed request error code: {path}: {typed}"
            );
            let (status, unknown) =
                post_json(path, r#"{"dialect":"unknown","sql":"SELECT 1"}"#).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "unknown dialect: {path}");
            assert_eq!(
                serde_json::from_str::<Value>(&unknown).unwrap()["code"],
                "INVALID_REQUEST",
                "unknown dialect error code: {path}: {unknown}"
            );
        }
        let (status, unsupported_threshold) = post_json(
            "/v1/lint",
            r#"{"dialect":"postgres","sql":"SELECT * FROM t","fail_on":"hint"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            serde_json::from_str::<Value>(&unsupported_threshold).unwrap()["code"],
            "INVALID_REQUEST",
            "HTTP lint must not accept a CLI-only exit threshold"
        );
        for path in ["/v1/guard", "/v1/lint", "/v1/format", "/v1/lineage"] {
            let (status, body) =
                post_json(path, r#"{"dialect":"POSTGRES","sql":"SELECT 1"}"#).await;
            assert_eq!(status, StatusCode::OK, "uppercase dialect: {path}: {body}");
        }
        let (status, _) = post_json(
            "/v1/format",
            r#"{"dialect":"postgres","sql":"SELECT 1","range_start":"zero","range_end":4}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        let oversized = format!(
            "{{\"dialect\":\"postgres\",\"sql\":\"{}\"}}",
            "x".repeat(MAX_BODY_BYTES)
        );
        let (status, _) = post_json("/v1/format", &oversized).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn legacy_routes_match_core_cli_json_bytes_and_repeat_exactly() {
        let service = std::sync::Arc::new(Service::new());
        let router = app(service.clone());
        let dialect = Dialect::Postgres;
        let engine = service.engines.get("postgres").expect("engine");

        let policy_value = serde_json::json!({
            "use_dialect_defaults": false,
            "row_rules": [{
                "table": "goods",
                "predicate": {"kind": "compare", "column": "user_id", "op": "eq",
                    "value": {"kind": "subject", "name": "user"}}
            }]
        });
        let catalog_value = serde_json::json!({
            "version": 1,
            "default_schema": "public",
            "schemas": [{"name": "public", "tables": [{"name": "goods", "columns": [{"name": "user_id"}]}]}]
        });
        let policy: Policy = Policy::new(
            serde_json::from_value(policy_value.clone()).expect("policy doc"),
            dialect,
        )
        .expect("policy");
        let catalog = Catalog::from_json(&catalog_value.to_string()).expect("catalog");
        let bindings = liannu::SubjectBindings::from_json(r#"{"user":7}"#).expect("principal");
        let guarded = engine
            .guard_with_principal(
                "SELECT * FROM goods",
                &policy,
                &bindings,
                None,
                Some(&catalog),
            )
            .expect("guard result");
        let guard_body = serde_json::json!({
            "dialect":"postgres", "sql":"SELECT * FROM goods", "policy":policy_value,
            "catalog":catalog_value, "principal":{"user":7}
        });
        let guard_expected = format!("{}\n", guarded.to_canonical_json());
        for _ in 0..2 {
            let (status, actual) =
                post_json_on(&router, "/v1/guard", &guard_body.to_string()).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(actual, guard_expected);
        }
        let blocked_request = r#"{"dialect":"postgres","sql":"DELETE FROM t"}"#;
        let (status, blocked) = post_json_on(&router, "/v1/guard", blocked_request).await;
        assert_eq!(status, StatusCode::OK);
        assert!(blocked.contains("BLOCKED"), "{blocked}");

        let lint_sql = "DROP TABLE orders";
        let options = AdvisoryOptions {
            migration_profile: true,
            ..Default::default()
        };
        let lint_policy = Policy::new(PolicyDoc::default(), dialect).expect("lint policy");
        let lint_expected = format!(
            "{}\n",
            engine
                .analyze_with_options(lint_sql, &lint_policy, None, &options)
                .to_canonical_json()
        );
        let lint_body = r#"{"dialect":"postgres","sql":"DROP TABLE orders","profile":"migration"}"#;
        for _ in 0..2 {
            let (status, actual) = post_json_on(&router, "/v1/lint", lint_body).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(actual, lint_expected);
        }
        let (status, error_report) = post_json_on(
            &router,
            "/v1/lint",
            r#"{"dialect":"postgres","sql":"SELECT FROM WHERE"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(error_report.contains("ERROR"), "{error_report}");

        let format_sql = "select 1;  select '中文' from t;";
        let start = format_sql.find("select '中文'").expect("second statement");
        let end = start + "select '中文'".len();
        let format_request = serde_json::json!({
            "dialect":"postgres", "sql":format_sql,"range_start":start,"range_end":end
        });
        let format_expected = format!(
            "{}\n",
            liannu::format::format_cli_json(
                format_sql,
                dialect,
                &liannu::FormatOptions::default(),
                Some((start, end)),
            )
            .expect("format JSON")
        );
        for _ in 0..2 {
            let (status, actual) =
                post_json_on(&router, "/v1/format", &format_request.to_string()).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(actual, format_expected);
        }

        let lineage_sql = "SELECT id FROM goods";
        let lineage_policy = Policy::new(PolicyDoc::default(), dialect).expect("lineage policy");
        let lineage_expected = format!(
            "{}\n",
            serde_json::to_string(
                &engine
                    .analyze(lineage_sql, &lineage_policy, Some(&catalog))
                    .lineage,
            )
            .expect("lineage JSON")
        );
        let lineage_request = serde_json::json!({
            "dialect":"postgres", "sql":lineage_sql,"catalog":catalog_value
        });
        for _ in 0..2 {
            let (status, actual) =
                post_json_on(&router, "/v1/lineage", &lineage_request.to_string()).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(actual, lineage_expected);
        }
    }

    #[tokio::test]
    async fn model_endpoints_semantics() {
        // 拦截仍是 200。
        let (status, body) = post_json(
            "/v1/redis",
            r#"{"request":"[\"KEYS\",\"*\"]","product":"Redis","declared_version":"8.12"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"verdict\":\"BLOCKED\""), "{body}");
        // 与核心库直算逐字节一致（CLI 同走此函数；跨入口逐字节由语料回放守护）。
        let core = liannu::redis::parse_input(
            r#"["KEYS","*"]"#,
            liannu::redis::RedisDeclaration {
                product: "Redis".to_string(),
                declared_version: "8.12".to_string(),
            },
            &liannu::redis::RedisOptions::default(),
        )
        .expect("declaration");
        assert_eq!(
            body.trim_end_matches('\n'),
            liannu::redis::analyze(&core).to_canonical_json()
        );

        let request = r#"["flush_all"]"#;
        let (status, body) = post_json(
            "/v1/memcached",
            r#"{"request":"[\"flush_all\"]","product":"Memcached","declared_version":"1.6.47"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"verdict\":\"BLOCKED\""), "{body}");
        let core = liannu::memcached::parse_input(
            request,
            liannu::memcached::MemcachedDeclaration {
                product: "Memcached".to_string(),
                declared_version: "1.6.47".to_string(),
            },
            &liannu::memcached::MemcachedOptions::default(),
        )
        .expect("Memcached declaration");
        assert_eq!(
            body.trim_end_matches('\n'),
            liannu::memcached::analyze(&core).to_canonical_json()
        );

        // 跨模型负载：形合法 → 200 + verdict=ERROR。
        let (status, body) = post_json(
            "/v1/mongo",
            r#"{"request":"[\"KEYS\",\"*\"]","product":"MongoDB","declared_version":"9.0"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"verdict\":\"ERROR\""), "{body}");
        // 非法请求体 → 400（Json 提取器拒绝也是 400；响应体为英文说明）。
        let (status, body) = post_json("/v1/mongo", "not json").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(
            !body.is_empty(),
            "rejection must carry an English message: {body}"
        );
        // es/milvus 端点冒烟。
        let (status, body) = post_json(
            "/v1/es",
            r#"{"request":"{\"query\":{\"match_all\":{}}}","product":"Elasticsearch","declared_version":"9.6.0"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"BLOCKED\""), "{body}");
        let (status, body) = post_json(
            "/v1/milvus",
            r#"{"request":"{\"collectionName\":\"docs\",\"filter\":\"\",\"limit\":10}","endpoint":"query","product":"Milvus","declared_version":"3.0"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"BLOCKED\""), "{body}");
    }

    #[tokio::test]
    async fn lint_route_applies_mysql_routine_preprocessing() {
        let sql =
            "DELIMITER $$\nCREATE PROCEDURE p() BEGIN SELECT * FROM hidden; END$$\nDELIMITER ;";
        let request = serde_json::json!({"dialect": "mysql", "sql": sql});
        let (status, body) = post_json("/v1/lint", &request.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let report: Value = serde_json::from_str(&body).expect("lint JSON");
        let advisories = report["advisory"]["advisories"]
            .as_array()
            .expect("advisories");
        assert!(
            advisories
                .iter()
                .any(|advisory| advisory["rule"] == "LINT.001"),
            "routine body must be marked unaudited: {body}"
        );
        assert!(
            !body.contains("hidden"),
            "routine body must be masked: {body}"
        );
    }

    #[tokio::test]
    async fn model_route_invalid_requests_return_stable_error_code() {
        let cases = [
            ("/v1/mongo", "not json"),
            (
                "/v1/mongo",
                r#"{"product":"MongoDB","declared_version":"9.0"}"#,
            ),
            (
                "/v1/es",
                r#"{"request":"{}","product":"Elasticsearch","declared_version":"9.6.0","targets":"idx"}"#,
            ),
            ("/v1/redis", r#"{"request":"[]","product":"Redis"}"#),
            (
                "/v1/milvus",
                r#"{"request":"{}","product":"Milvus","declared_version":"3.0"}"#,
            ),
            ("/v1/memcached", r#"{"request":"[]","product":"Memcached"}"#),
        ];
        for (path, request) in cases {
            let (status, body) = post_json(path, request).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {body}");
            let error: Value = serde_json::from_str(&body).expect("JSON error response");
            assert_eq!(error["code"], "INVALID_REQUEST", "{path}: {body}");
            assert!(error["error"].as_str().is_some(), "{path}: {body}");
        }
    }

    #[tokio::test]
    async fn oversized_model_request_keeps_stable_error_code() {
        let big = format!(
            "{{\"request\":\"{}\",\"product\":\"Redis\",\"declared_version\":\"8.12\"}}",
            "x".repeat(1_100_000)
        );
        let (status, body) = post_json("/v1/redis", &big).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        let error: Value = serde_json::from_str(&body).expect("JSON error response");
        assert_eq!(error["code"], "INVALID_REQUEST");
    }

    #[tokio::test]
    async fn model_routes_match_core_canonical_json_for_corpus_cases() {
        let cases = [
            ("mongo", "find_where_nolimit"),
            ("es", "match_all"),
            ("redis", "keys_blocked"),
            ("milvus", "search_unfiltered_vector_egress"),
            ("memcached", "flush_all_bare_blocked"),
        ];
        for (model, id) in cases {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../corpus")
                .join(model)
                .join("cases.jsonl");
            let case = std::fs::read_to_string(path)
                .expect("model corpus")
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| serde_json::from_str::<Value>(line).expect("case json"))
                .find(|case| case["id"] == id)
                .unwrap_or_else(|| panic!("missing {model} corpus case {id}"));
            let raw = case["raw"].as_str().expect("raw request");
            let product = case["product"].as_str().expect("product");
            let declared_version = case["declared_version"].as_str().expect("declared version");
            let targets = case
                .get("targets")
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .map(|value| value.as_str().expect("target").to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let expected = match model {
                "mongo" => {
                    let input = liannu::mongo::parse_input(
                        raw,
                        liannu::mongo::MongoDeclaration {
                            product: product.to_string(),
                            declared_version: declared_version.to_string(),
                        },
                        &liannu::mongo::MongoOptions::default(),
                    )
                    .expect("mongo case declaration");
                    liannu::mongo::analyze(&input).to_canonical_json()
                }
                "es" => {
                    let input = liannu::es::parse_input(
                        raw,
                        liannu::es::EsDeclaration {
                            product: product.to_string(),
                            declared_version: declared_version.to_string(),
                        },
                        targets,
                        &liannu::es::EsOptions::default(),
                    )
                    .expect("es case declaration");
                    liannu::es::analyze(&input).to_canonical_json()
                }
                "redis" => {
                    let input = liannu::redis::parse_input(
                        raw,
                        liannu::redis::RedisDeclaration {
                            product: product.to_string(),
                            declared_version: declared_version.to_string(),
                        },
                        &liannu::redis::RedisOptions::default(),
                    )
                    .expect("redis case declaration");
                    liannu::redis::analyze(&input).to_canonical_json()
                }
                "milvus" => {
                    let input = liannu::milvus::parse_input(
                        case["endpoint"].as_str().expect("endpoint"),
                        raw,
                        liannu::milvus::MilvusDeclaration {
                            product: product.to_string(),
                            declared_version: declared_version.to_string(),
                        },
                        &liannu::milvus::MilvusOptions::default(),
                    )
                    .expect("milvus case declaration");
                    liannu::milvus::analyze(&input).to_canonical_json()
                }
                "memcached" => {
                    let input = liannu::memcached::parse_input(
                        raw,
                        liannu::memcached::MemcachedDeclaration {
                            product: product.to_string(),
                            declared_version: declared_version.to_string(),
                        },
                        &liannu::memcached::MemcachedOptions::default(),
                    )
                    .expect("Memcached case declaration");
                    liannu::memcached::analyze(&input).to_canonical_json()
                }
                _ => unreachable!("fixed model case list"),
            };
            let mut body = serde_json::json!({
                "request": raw,
                "product": product,
                "declared_version": declared_version,
            });
            if let Some(endpoint) = case.get("endpoint") {
                body["endpoint"] = endpoint.clone();
            }
            if case.get("targets").is_some() {
                body["targets"] = case["targets"].clone();
            }
            let (status, actual) = post_json(&format!("/v1/{model}"), &body.to_string()).await;
            assert_eq!(status, StatusCode::OK, "{model}: {id}");
            assert_eq!(
                actual,
                format!("{expected}\n"),
                "{model}: {id} differs from CLI JSON"
            );
        }
    }

    #[tokio::test]
    async fn milvus_route_does_not_switch_model_from_endpoint_value() {
        let (status, body) = post_json(
            "/v1/milvus",
            r#"{"request":"{\"collectionName\":\"docs\"}","endpoint":"mongo","product":"Milvus","declared_version":"3.0"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"model\":\"milvus\""), "{body}");
        assert!(body.contains("\"verdict\":\"ERROR\""), "{body}");
    }

    #[tokio::test]
    async fn model_route_rejects_malformed_targets_shape() {
        for targets in ["\"idx\"", "[\"idx\",42]"] {
            let body = format!(
                "{{\"request\":\"{{}}\",\"targets\":{targets},\"product\":\"Elasticsearch\",\"declared_version\":\"9.6.0\"}}"
            );
            let (status, _) = post_json("/v1/es", &body).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "targets={targets}");
        }
    }

    #[tokio::test]
    async fn milvus_route_requires_endpoint_field() {
        let (status, _) = post_json(
            "/v1/milvus",
            r#"{"request":"{}","product":"Milvus","declared_version":"3.0"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn check_block_shape_matches_cli_canonical() {
        let (status, body) = post_json(
            "/v1/check",
            r#"{"dialect":"postgres","sql":"SELECT pg_sleep(1) FROM sys_user"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        // 规范序列化直出：声明序键、拦截判定
        assert!(body.contains("\"verdict\":\"BLOCKED\""), "{body}");
        assert!(body.starts_with("{\"contract_version\":"), "{body}");
    }

    #[tokio::test]
    async fn analyze_includes_advisory_in_declaration_order() {
        let (status, body) =
            post_json("/v1/analyze", r#"{"dialect":"postgres","sql":"SELECT 1"}"#).await;
        assert_eq!(status, StatusCode::OK);
        for key in [
            "\"report\":",
            "\"semantic\":",
            "\"advisory\":",
            "\"lineage\":",
            "\"profile\":",
        ] {
            assert!(body.contains(key), "{key} 缺失: {body}");
        }
    }

    #[tokio::test]
    async fn identifier_corpus_replays_byte_identical_over_http() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/identifiers");
        let cases: Vec<Value> = std::fs::read_to_string(root.join("cases.jsonl"))
            .expect("identifier cases")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect("case json"))
            .collect();
        let service = std::sync::Arc::new(Service::new());
        let router = app(service.clone());

        for case in cases {
            let id = case["id"].as_str().expect("case id");
            let dialect = case["dialect"].as_str().expect("dialect");
            let sql = case["sql"].as_str().expect("SQL");
            let expected = service.analyze(dialect, sql, None).expect("core analysis");
            let body = serde_json::json!({ "dialect": dialect, "sql": sql }).to_string();
            let (status, actual) = post_json_on(&router, "/v1/analyze", &body).await;
            assert_eq!(status, StatusCode::OK, "{id}");
            // cli_json_body 统一带尾换行（与 CLI stdout 逐字节一致，B-2 收口）。
            assert_eq!(
                actual,
                format!("{expected}\n"),
                "{id} HTTP 输出与核心分析不一致"
            );
        }
    }

    #[tokio::test]
    async fn interpret_matches_cli_byte_identical() {
        // /v1/interpret 与 `liannu interpret --format json` 逐字节一致（018 迁移）。
        let (status, body) = post_json(
            "/v1/interpret",
            r#"{"dialect":"postgres","sql":"SELECT pg_sleep(1)"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"interpretation/1\""), "{body}");
        assert!(body.starts_with("{\"contract_version\":"), "{body}");
        let (_, missing) = post_json("/v1/interpret", r#"{"dialect":"postgres"}"#).await;
        // sql 缺失 = 400（typed 请求体的 serde 错误）。
        assert!(missing.contains("missing field `sql`"), "{missing}");
    }

    #[tokio::test]
    async fn explain_route_is_plan_input_only() {
        // 合法计划输入 → 200 与 query-plan-analysis/1（BLOCKED 计划风险是正常结果）。
        let payload = r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0}}]"#;
        let body = serde_json::json!({
            "dialect": "postgres",
            "format_id": "postgres-json",
            "product_version": "16.4",
            "source_kind": "estimated",
            "payload": payload,
        })
        .to_string();
        let (status, body) = post_json("/v1/explain", &body).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            body.contains("\"query-plan-analysis/1\"") && body.contains("\"status\":\"BLOCKED\""),
            "{body}"
        );
        // 计划格式解析失败（载荷损坏）→ 200 与 status=ERROR（规格场景）。
        let body = serde_json::json!({
            "dialect": "postgres",
            "format_id": "postgres-json",
            "product_version": "16.4",
            "payload": "{oops",
        })
        .to_string();
        let (status, body) = post_json("/v1/explain", &body).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            body.contains("\"status\":\"ERROR\"") && body.contains("PLAN_INPUT_MALFORMED"),
            "{body}"
        );
        // 缺 dialect/format 字段 → 400 与稳定英文错误（规格场景）。
        let (status, body) = post_json("/v1/explain", r#"{"payload":"{}"}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body.contains("dialect"), "{body}");
        // 不是 JSON → 400。
        let (status, _) = post_json("/v1/explain", "{bad json").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_fields_and_unknown_dialect_are_400() {
        let (status, _) = post_json("/v1/check", r#"{"sql":"SELECT 1"}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (status, body) =
            post_json("/v1/check", r#"{"dialect":"nosuch","sql":"SELECT 1"}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body.contains("unknown dialect"), "{body}");
        let (status, _) = post_json("/v1/check", "").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn malformed_json_is_400() {
        let (status, _) = post_json("/v1/check", "{\"dialect\":").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn oversized_body_is_413() {
        // 规格要求默认 1 MiB 上限、超出 413（评审发现 E-P2-16 的显式化）
        let big = format!(
            "{{\"dialect\":\"postgres\",\"sql\":\"{}\"}}",
            "1, ".repeat(600_000)
        );
        let (status, _) = post_json("/v1/check", &big).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn exhausted_concurrency_permits_return_429() {
        // 规格「超过限速 SHALL 返回 429」：抽干全部许可后，任何请求立即 429
        //（RATE_LIMITED 稳定码），与 MCP 面同一「超限立即拒绝不排队」语义。
        let service = std::sync::Arc::new(Service::new());
        let mut permits = Vec::new();
        for _ in 0..MAX_CONCURRENCY {
            permits.push(
                service
                    .permits
                    .clone()
                    .try_acquire_owned()
                    .expect("permit available"),
            );
        }
        let response = app(service.clone())
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/v1/check")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"dialect":"postgres","sql":"SELECT 1"}"#))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        let body = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let value: Value = serde_json::from_slice(&body).expect("coded json");
        assert_eq!(value["code"], "RATE_LIMITED");
        // liveness 豁免：许可耗尽时 /v1/health 仍可达（编排器不误重启健康实例）。
        let response = app(service)
            .oneshot(
                axum::http::Request::builder()
                    .method("GET")
                    .uri("/v1/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        drop(permits);
    }

    #[tokio::test]
    async fn workload_route_reports_status() {
        // 阈值命中 → 200 与 BLOCKED（工作负载发现不是安全拦截）。
        let body = serde_json::json!({
            "dialect": "postgres",
            "observations": [{
                "kind": "execution_sample",
                "identity": {"namespace": "pg", "scope": {}, "native_id": "q1"},
                "metrics": [{"metric_id": "duration.execution", "value": {"coefficient": 1200, "scale": 0},
                             "unit": "ms", "statistic": "sample", "temporality": "single", "source_field": "x"}]
            }],
            "policy": {"thresholds": [{"metric_id": "duration.execution", "statistic": "sample",
                        "temporality": "single", "unit": "ms", "op": ">",
                        "value": {"coefficient": 1000, "scale": 0}}]}
        });
        let (status, body_text) = post_json("/v1/workload", body.to_string().as_str()).await;
        assert_eq!(status, StatusCode::OK);
        let body: serde_json::Value = serde_json::from_str(&body_text).expect("json");
        assert_eq!(body["contract_version"], "workload-analysis/1");
        assert_eq!(body["status"], "BLOCKED");
        // 无法解析的请求 → 400。
        let (status, _) = post_json("/v1/workload", r#"{"dialect":1}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        let response = app(std::sync::Arc::new(Service::new()))
            .oneshot(
                axum::http::Request::builder()
                    .uri("/v1/nope")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
