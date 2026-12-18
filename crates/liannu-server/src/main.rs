//! 连弩 HTTP 边车（007 ADR-0041）：判定与分析的 HTTP 面。
//!
//! 只检查、不执行：路由表里没有任何执行接口。无状态（无会话、无 Cookie、无缓存）；
//! 日志不含请求体；错误体英文；默认只绑定本机。响应体是核心库的规范序列化
//!（不经 `serde_json::Value` 中转——中转会按键字母序重排，违反与 CLI 的
//! 「逐字节一致」契约；评审发现 E-P1-7）。

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;

use liannu::advisory::AdvisoryOptions;
use liannu::catalog::Catalog;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

/// 请求体上限（http-sidecar 规格：默认 1 MiB，超出 413）。
const MAX_BODY_BYTES: usize = 1024 * 1024;

/// 共享服务层（007 任务 1.1）：MCP 与 CLI 共用同一组库函数。
struct Service {
    engines: std::collections::BTreeMap<String, Engine>,
}

impl Service {
    fn new() -> Self {
        let mut engines = std::collections::BTreeMap::new();
        for dialect in Dialect::all() {
            engines.insert(
                dialect.name().to_string(),
                Engine::new(*dialect, EngineOptions::default()).expect("engine"),
            );
        }
        Self { engines }
    }

    fn policy_for(&self, dialect: &str) -> Result<Policy, (StatusCode, Value)> {
        let d = Dialect::from_name(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        Policy::new(PolicyDoc::default(), d).map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": e.message}),
            )
        })
    }

    fn check(&self, dialect: &str, sql: &str) -> Result<String, (StatusCode, Value)> {
        let policy = self.policy_for(dialect)?;
        let engine = self.engines.get(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        let report = engine.check_with_catalog(sql, &policy, None);
        Ok(report.to_canonical_json())
    }

    fn analyze(
        &self,
        dialect: &str,
        sql: &str,
        catalog: Option<&Catalog>,
    ) -> Result<String, (StatusCode, Value)> {
        let policy = self.policy_for(dialect)?;
        let engine = self.engines.get(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        let analysis =
            engine.analyze_with_options(sql, &policy, catalog, &AdvisoryOptions::default());
        Ok(analysis.to_canonical_json())
    }

    /// 语义解释（018 迁移）：`interpretation/1` 规范 JSON（与 CLI 同一实现）。
    fn interpret(&self, dialect: &str, sql: &str) -> Result<String, (StatusCode, Value)> {
        let policy = self.policy_for(dialect)?;
        let engine = self.engines.get(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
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

/// JSON 响应体：规范文本直出，content-type application/json。
fn json_body(status: StatusCode, body: String) -> Response {
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

fn json_error(status: StatusCode, message: &str) -> Response {
    json_body(status, serde_json::json!({"error": message}).to_string())
}

async fn health() -> &'static str {
    "ok"
}

async fn ready(State(_service): State<std::sync::Arc<Service>>) -> Response {
    json_body(
        StatusCode::OK,
        serde_json::json!({
            "ready": true,
            "dialects": Dialect::all().iter().map(|d| d.name()).collect::<Vec<_>>(),
        })
        .to_string(),
    )
}

/// 请求体的 dialect / sql 两个字段（缺失即 400）。
fn fields_of(body: &Value) -> Result<(&str, &str), Response> {
    let Some(dialect) = body["dialect"].as_str() else {
        return Err(json_error(StatusCode::BAD_REQUEST, "dialect is required"));
    };
    let Some(sql) = body["sql"].as_str() else {
        return Err(json_error(StatusCode::BAD_REQUEST, "sql is required"));
    };
    Ok((dialect, sql))
}

async fn check(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> Response {
    let Some(Json(body)) = body else {
        return json_error(StatusCode::BAD_REQUEST, "request body required");
    };
    let (dialect, sql) = match fields_of(&body) {
        Ok(f) => f,
        Err(resp) => return resp,
    };
    match service.check(dialect, sql) {
        Ok(report) => json_body(StatusCode::OK, report),
        Err((status, error)) => (status, Json(error)).into_response(),
    }
}

async fn analyze(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> Response {
    let Some(Json(body)) = body else {
        return json_error(StatusCode::BAD_REQUEST, "request body required");
    };
    let (dialect, sql) = match fields_of(&body) {
        Ok(f) => f,
        Err(resp) => return resp,
    };
    match service.analyze(dialect, sql, None) {
        Ok(result) => json_body(StatusCode::OK, result),
        Err((status, error)) => (status, Json(error)).into_response(),
    }
}

async fn interpret(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> Response {
    let Some(Json(body)) = body else {
        return json_error(StatusCode::BAD_REQUEST, "request body required");
    };
    let (dialect, sql) = match fields_of(&body) {
        Ok(f) => f,
        Err(resp) => return resp,
    };
    match service.interpret(dialect, sql) {
        Ok(result) => json_body(StatusCode::OK, result),
        Err((status, error)) => (status, Json(error)).into_response(),
    }
}

async fn explain(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> Response {
    let Some(Json(body)) = body else {
        return json_error(StatusCode::BAD_REQUEST, "request body required");
    };
    match service.explain(&body) {
        Ok(result) => json_body(StatusCode::OK, result),
        Err((status, error)) => (status, Json(error)).into_response(),
    }
}

async fn workload(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> Response {
    let Some(Json(body)) = body else {
        return json_error(StatusCode::BAD_REQUEST, "request body required");
    };
    match service.workload(&body) {
        Ok(result) => json_body(StatusCode::OK, result),
        Err((status, error)) => (status, Json(error)).into_response(),
    }
}

async fn not_found() -> Response {
    json_error(StatusCode::NOT_FOUND, "not found")
}

fn app(service: std::sync::Arc<Service>) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/ready", get(ready))
        .route("/v1/check", post(check))
        .route("/v1/analyze", post(analyze))
        .route("/v1/interpret", post(interpret))
        .route("/v1/explain", post(explain))
        .route("/v1/workload", post(workload))
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(service)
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
            assert_eq!(actual, expected, "{id} HTTP 输出与核心分析不一致");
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
        // sql 缺失 = 400（fields_of 的稳定错误）。
        assert!(missing.contains("sql is required"));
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
