//! 连弩 HTTP 边车（007 ADR-0041）：判定与分析的 HTTP 面。
//!
//! 只检查、不执行：路由表里没有任何执行接口。无状态（无会话、无 Cookie、无缓存）；
//! 日志不含请求体；错误体英文；默认只绑定本机。

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;

use liannu::advisory::AdvisoryOptions;
use liannu::catalog::Catalog;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

/// 共享服务层（007 任务 1.1）：MCP 与 CLI 共用同一组库函数。
struct Service {
    engines: std::collections::BTreeMap<String, Engine>,
    policy: Policy,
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
        Self {
            engines,
            policy: Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy"),
        }
    }

    fn check(&self, dialect: &str, sql: &str) -> Result<Value, (StatusCode, Value)> {
        let engine = self.engines.get(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        let policy = Policy::new(
            PolicyDoc::default(),
            Dialect::from_name(dialect).unwrap_or(Dialect::Postgres),
        )
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": e.message}),
            )
        })?;
        let report = engine.check_with_catalog(sql, &policy, None);
        Ok(serde_json::to_value(&report).expect("serialize"))
    }

    fn analyze(
        &self,
        dialect: &str,
        sql: &str,
        catalog: Option<&Catalog>,
    ) -> Result<Value, (StatusCode, Value)> {
        let engine = self.engines.get(dialect).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": format!("unknown dialect \"{dialect}\"")}),
            )
        })?;
        let policy = Policy::new(
            PolicyDoc::default(),
            Dialect::from_name(dialect).unwrap_or(Dialect::Postgres),
        )
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                serde_json::json!({"error": e.message}),
            )
        })?;
        let analysis =
            engine.analyze_with_options(sql, &policy, catalog, &AdvisoryOptions::default());
        Ok(serde_json::json!({
            "report": analysis.report,
            "semantic": analysis.semantic,
            "advisory": analysis.advisory,
            "lineage": analysis.lineage,
            "profile": analysis.profile,
        }))
    }
}

async fn health() -> &'static str {
    "ok"
}

async fn ready(State(service): State<std::sync::Arc<Service>>) -> Json<Value> {
    Json(serde_json::json!({
        "ready": true,
        "dialects": Dialect::all().iter().map(|d| d.name()).collect::<Vec<_>>(),
    }))
}

async fn check(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> (StatusCode, Json<Value>) {
    let Some(Json(body)) = body else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "request body required"})),
        );
    };
    let Some(dialect) = body["dialect"].as_str() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "dialect is required"})),
        );
    };
    let Some(sql) = body["sql"].as_str() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "sql is required"})),
        );
    };
    match service.check(dialect, sql) {
        Ok(report) => (StatusCode::OK, Json(report)),
        Err((status, error)) => (status, Json(error)),
    }
}

async fn analyze(
    State(service): State<std::sync::Arc<Service>>,
    body: Option<Json<Value>>,
) -> (StatusCode, Json<Value>) {
    let Some(Json(body)) = body else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "request body required"})),
        );
    };
    let Some(dialect) = body["dialect"].as_str() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "dialect is required"})),
        );
    };
    let Some(sql) = body["sql"].as_str() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "sql is required"})),
        );
    };
    match service.analyze(dialect, sql, None) {
        Ok(result) => (StatusCode::OK, Json(result)),
        Err((status, error)) => (status, Json(error)),
    }
}

async fn not_found() -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({"error": "not found"})),
    )
}

fn app(service: std::sync::Arc<Service>) -> Router {
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/ready", get(ready))
        .route("/v1/check", post(check))
        .route("/v1/analyze", post(analyze))
        .fallback(not_found)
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
