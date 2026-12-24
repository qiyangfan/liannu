//! liannu mcp 子命令（016）：18 个只检查不执行的工具，stdio 默认传输；
//! `--http <addr>` 显式开启 Streamable HTTP（默认只绑 127.0.0.1，校验 Origin）。
//!
//! 错误形态按 mcp-server 规格：SQL 被拦截 = 正常结果（isError 假、verdict=BLOCKED）；
//! 用法错误（方言未登记、参数不合法、被限速）= isError 真的执行错误——英文说明、
//! 不含堆栈、不回显 SQL；SQL 超限 = 正常结果（内核 verdict=ERROR、code=SQL_TOO_LARGE）。
//! 策略/目录参数只接受内联 JSON 对象（启动期无登记名字机制——任何名字都按未登记处理），
//! 服务绝不按工具参数打开文件。

use std::collections::BTreeMap;
use std::sync::Arc;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler, ServiceExt};
use schemars::JsonSchema;
use serde::Deserialize;
use tokio::sync::Semaphore;

use liannu::advisory::AdvisoryOptions;
use liannu::catalog::Catalog;
use liannu::dialect::Dialect;

use liannu::{default_policy_json, format_report, Engine, EngineOptions, Policy, PolicyDoc};

/// 并发限速默认（mcp-server 规格：默认 32，超限立即拒绝不排队）。
const MAX_CONCURRENCY: usize = 32;

/// 共享状态：每方言一个引擎 + 并发信号量。
#[derive(Clone)]
pub struct McpServer {
    engines: Arc<BTreeMap<String, Engine>>,
    permits: Arc<Semaphore>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    #[must_use]
    pub fn new() -> Self {
        let mut engines = BTreeMap::new();
        for dialect in Dialect::all() {
            engines.insert(
                dialect.name().to_string(),
                Engine::new(*dialect, EngineOptions::default()).expect("typed dialect"),
            );
        }
        Self {
            engines: Arc::new(engines),
            permits: Arc::new(Semaphore::new(MAX_CONCURRENCY)),
        }
    }

    /// 并发许可：拿不到立即拒绝（isError 真的执行错误，不排队）。
    fn acquire(&self) -> Result<tokio::sync::OwnedSemaphorePermit, CallToolResult> {
        self.permits.clone().try_acquire_owned().map_err(|_| {
            tool_error_result(format!(
                "rate limited: concurrency cap of {MAX_CONCURRENCY} reached; try again later"
            ))
        })
    }

    fn engine_for(&self, dialect: &str) -> Result<(&Engine, Dialect), CallToolResult> {
        let d = Dialect::from_name(dialect).ok_or_else(|| {
            tool_error_result(format!(
                "unknown dialect \"{dialect}\"; see list_dialects for the registered set"
            ))
        })?;
        // 表键是规范名（from_name 大小写不敏感，调用方可能传 "MYSQL"）。
        Ok((
            self.engines
                .get(d.name())
                .ok_or_else(|| tool_error_result(format!("unknown dialect \"{dialect}\"")))?,
            d,
        ))
    }
}

/// 用法错误的执行错误体：isError 真的「正常返回」（规格——客户端能看到说明；
/// Err(McpError) 会被映射成 JSON-RPC 协议错误，内容对调用方不可见）。
/// 英文说明、无堆栈、不回显 SQL。
fn tool_error_result(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

/// 策略参数解析：None → 方言默认清单；内联 JSON 对象 → 构造；其余（登记名、
/// 路径等任何字符串）→ 未登记错误。服务不按工具参数打开任何文件（规格红线）。
fn policy_param(
    policy: &Option<serde_json::Value>,
    dialect: Dialect,
) -> Result<Policy, CallToolResult> {
    match policy {
        None => Policy::new(PolicyDoc::default(), dialect)
            .map_err(|e| tool_error_result(format!("policy rejected: {}", e.message))),
        Some(serde_json::Value::Object(map)) => {
            let doc: PolicyDoc = serde_json::from_value(serde_json::Value::Object(map.clone()))
                .map_err(|e| tool_error_result(format!("invalid inline policy object: {e}")))?;
            Policy::new(doc, dialect)
                .map_err(|e| tool_error_result(format!("policy rejected: {}", e.message)))
        }
        Some(other) => Err(tool_error_result(format!(
            "policy name not registered: policy parameters accept an inline JSON object only \
             (got {}); the server never opens files by tool arguments",
            json_kind(other)
        ))),
    }
}

/// 工具体内的早退：用法错误走 Ok(isError 结果) 而不是 Err(McpError)。
macro_rules! try_tool {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(r) => return Ok(r),
        }
    };
}

/// 工具结果：结构化契约 + 英文摘要与同一份 JSON 的文本。
fn structured_result(summary: String, json: String) -> Result<CallToolResult, McpError> {
    let value: serde_json::Value =
        serde_json::from_str(&json).expect("kernel canonical json is valid");
    let mut result = CallToolResult::structured(value);
    result.content = vec![ContentBlock::text(summary), ContentBlock::text(json)];
    Ok(result)
}

fn json_kind(v: &serde_json::Value) -> &'static str {
    match v {
        serde_json::Value::String(_) => "a string",
        serde_json::Value::Number(_) => "a number",
        serde_json::Value::Bool(_) => "a boolean",
        serde_json::Value::Array(_) => "an array",
        serde_json::Value::Null => "null",
        _ => "an object",
    }
}

fn catalog_param(catalog: &Option<serde_json::Value>) -> Result<Option<Catalog>, CallToolResult> {
    match catalog {
        None => Ok(None),
        Some(serde_json::Value::Object(map)) => {
            let c: Catalog = serde_json::from_value(serde_json::Value::Object(map.clone()))
                .map_err(|e| tool_error_result(format!("invalid inline catalog object: {e}")))?;
            Ok(Some(c))
        }
        Some(other) => Err(tool_error_result(format!(
            "catalog name not registered: catalog parameters accept an inline JSON object only \
             (got {}); the server never opens files by tool arguments",
            json_kind(other)
        ))),
    }
}

// ---------- 工具参数结构（schemars 派生 inputSchema） ----------

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SqlParams {
    /// The SQL text to inspect.
    pub sql: String,
    /// Registered dialect name (see list_dialects).
    pub dialect: String,
    /// Inline policy JSON object (registered names are not supported).
    #[serde(default)]
    pub policy: Option<serde_json::Value>,
    /// Inline catalog JSON object (registered names are not supported).
    #[serde(default)]
    pub catalog: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GuardParams {
    /// The SQL text to inspect.
    pub sql: String,
    /// Registered dialect name (see list_dialects).
    pub dialect: String,
    /// Row filter in the CLI syntax: `column:eq` (single value) or `column:in:N`
    /// (N values, bound by the caller when executing the plan).
    pub filter: String,
    /// Inline policy JSON object (registered names are not supported).
    #[serde(default)]
    pub policy: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DialectParams {
    /// Registered dialect name.
    pub dialect: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PolicyParams {
    /// Registered dialect name.
    pub dialect: String,
    /// Inline policy JSON object.
    pub policy: serde_json::Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExplainPlanParams {
    /// Registered dialect name (see list_dialects).
    pub dialect: String,
    /// Registered plan format id (e.g. postgres-json, mysql-tree).
    pub plan_format: String,
    /// Product/format version; required by SQLite and text profiles.
    #[serde(default)]
    pub plan_version: Option<String>,
    /// Plan source kind: "estimated" or "actual" (default estimated).
    #[serde(default)]
    pub source_kind: Option<String>,
    /// Inline plan payload (raw JSON/XML/rows/plan text). The server never
    /// reads files, executes SQL, or generates plans.
    pub payload: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WorkloadParams {
    /// Normalized workload input JSON (dialect / observations / policy). The
    /// server analyzes imported data only; it never connects to databases.
    pub input: String,
}

/// 模型工具公共参数（036）：模型请求 JSON 文本 + 显式来源声明（产品/版本）。
/// 每个工具只服务自己的模型，不依据负载内容猜测归属（020 design 决策 7）。
macro_rules! model_params {
    ($name:ident) => {
        #[derive(Debug, Deserialize, JsonSchema)]
        pub struct $name {
            /// Model request JSON text (Extended JSON command doc / search body /
            /// RESP command array / RESTful v2 request).
            pub request: String,
            /// Declared product boundary (carried verbatim in the envelope).
            pub product: String,
            /// Declared version boundary (carried verbatim in the envelope).
            pub declared_version: String,
        }
    };
}

model_params!(MongoParams);
model_params!(RedisParams);
model_params!(MemcachedParams);

/// ES 工具参数：多一个 targets（索引目标 inventory，URL 来源）。
#[derive(Debug, Deserialize, JsonSchema)]
pub struct EsParams {
    /// Model request JSON text (search body).
    pub request: String,
    /// Declared product boundary (carried verbatim in the envelope).
    pub product: String,
    /// Declared version boundary (carried verbatim in the envelope).
    pub declared_version: String,
    /// Index targets (pure inventory from the request URL).
    #[serde(default)]
    pub targets: Option<Vec<String>>,
}
model_params!(MilvusParams);

/// Milvus 额外的端点身份参数（020：不按负载猜模型）。
#[derive(Debug, Deserialize, JsonSchema)]
pub struct MilvusToolParams {
    /// Model request JSON text (RESTful v2 request body).
    pub request: String,
    /// Endpoint identity: search, query, hybrid_search, get, insert, upsert,
    /// delete, collections/*, index/*.
    pub endpoint: String,
    /// Declared product boundary (carried verbatim in the envelope).
    pub product: String,
    /// Declared version boundary (carried verbatim in the envelope).
    pub declared_version: String,
}

/// 只用于生成 MCP 输出 schema，不构造运行时值。
#[allow(dead_code)]
#[derive(JsonSchema)]
struct DialectListRow {
    dialect: String,
    tier: String,
    evidence: String,
    default_enabled: bool,
    registry_version: String,
    execution_syntax: liannu::dialect::exec_syntax::ExecutionSyntax,
}

/// 只用于生成 MCP 输出 schema，不构造运行时值。
#[allow(dead_code)]
#[derive(JsonSchema)]
struct PolicyValidationOutput {
    valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// 只用于生成 MCP 输出 schema，不构造运行时值。
#[allow(dead_code)]
#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
struct ModelEnvelopeOutput<P: JsonSchema> {
    contract_version: String,
    model: liannu::ModelKind,
    product: String,
    declared_version: String,
    evidence: liannu::EvidenceCategory,
    completeness: liannu::SamplingCompleteness,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_window: Option<liannu::TimeWindow>,
    verdict: liannu::Verdict,
    payload: P,
}

// ---------- 服务端（工具路由 + ServerHandler 同体生成） ----------

#[tool_router]
impl McpServer {
    #[tool(
        description = "Full SQL verdict report (verdict, findings, statements, tables).",
        output_schema = rmcp::handler::server::tool::schema_for_type::<liannu::Report>()
    )]
    fn check_sql(&self, Parameters(p): Parameters<SqlParams>) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        let catalog = try_tool!(catalog_param(&p.catalog));
        let report = engine.check_with_catalog(&p.sql, &policy, catalog.as_ref());
        let json = report.to_canonical_json();
        structured_result(format!("verdict: {}", report.verdict.word()), json)
    }

    #[tool(
        description = "Row-filter guarded execution plan; refused queries carry the verdict report and no SQL.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<liannu::Guarded>()
    )]
    fn guard_sql(
        &self,
        Parameters(p): Parameters<GuardParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        // 过滤条件解析单一来源在内核（CLI 同款语法）；行级值不进 MCP——
        // guard 产物计划只含参数名，值由调用方在执行时绑定。
        let filter = try_tool!(liannu::parse_filter(&p.filter)
            .map_err(|e| tool_error_result(format!("invalid filter: {e}"))));
        match engine.guard(&p.sql, &policy, &filter) {
            Ok(guarded) => {
                let summary = match &guarded {
                    liannu::Guarded::Execute { .. } => "status: execute".to_string(),
                    liannu::Guarded::Blocked(_) => {
                        "status: blocked (no SQL is returned)".to_string()
                    }
                };
                structured_result(summary, guarded.to_canonical_json())
            }
            Err(e) => Ok(tool_error_result(format!("guard input error: {e}"))),
        }
    }

    #[tool(
        description = "Advisory review report (PERF/QUALITY packs; warnings and hints, not verdicts).",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::advisory::AdvisoryReport,
        >()
    )]
    fn lint_sql(&self, Parameters(p): Parameters<SqlParams>) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        let catalog = try_tool!(catalog_param(&p.catalog));
        let analysis = engine.analyze_with_options(
            &p.sql,
            &policy,
            catalog.as_ref(),
            &AdvisoryOptions::default(),
        );
        let json = serde_json::to_string(&analysis.advisory).expect("advisory serialization");
        structured_result(
            format!("advisories: {}", analysis.advisory.advisories.len()),
            json,
        )
    }

    #[tool(
        description = "Formatter result (statement-level layout; uncertain statements pass through unchanged).",
        output_schema = rmcp::handler::server::tool::schema_for_type::<liannu::FormatReport>()
    )]
    fn format_sql(&self, Parameters(p): Parameters<SqlParams>) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let d = try_tool!(Dialect::from_name(&p.dialect)
            .ok_or_else(|| tool_error_result(format!("unknown dialect \"{}\"", p.dialect))));
        let report = format_report(&p.sql, d, &liannu::FormatOptions::default());
        let json = serde_json::to_string(&report).expect("format serialization");
        let summary = match &report {
            liannu::FormatReport::Formatted { changed, .. } => format!("changed: {changed}"),
            liannu::FormatReport::Passthrough { reason, .. } => format!("passthrough: {reason:?}"),
        };
        structured_result(summary, json)
    }

    #[tool(
        description = "Plain-language interpretation report (interpretation/1) with lineage diagram for the query.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::interpret::InterpretationReport,
        >()
    )]
    fn interpret_sql(
        &self,
        Parameters(p): Parameters<SqlParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        let catalog = try_tool!(catalog_param(&p.catalog));
        let analysis = engine.analyze_with_options(
            &p.sql,
            &policy,
            catalog.as_ref(),
            &AdvisoryOptions::default(),
        );
        let report = liannu::interpret::interpret(&analysis);
        let json = serde_json::to_string(&report).expect("interpretation serialization");
        structured_result(format!("verdict: {}", report.verdict.word()), json)
    }

    #[tool(
        description = "Query plan analysis (query-plan-analysis/1) for a caller-provided database plan payload; the server never connects to databases or executes SQL.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::explain::PlanReport,
        >()
    )]
    fn explain_plan(
        &self,
        Parameters(p): Parameters<ExplainPlanParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let _ = try_tool!(Dialect::from_name(&p.dialect).ok_or_else(|| {
            tool_error_result(format!(
                "unknown dialect \"{}\"; see list_dialects for the registered set",
                p.dialect
            ))
        }));
        // source_kind 字符串经 serde 反序列化；未知词是用法错误（isError 真）。
        // "dynamic" 能反序列化：交给内核返回稳定的 PLAN_SOURCE_UNSUPPORTED 报告
        // （动态计划不属于静态轮廓，不伪装成静态估算）。
        let source_kind = try_tool!(match &p.source_kind {
            None => Ok(liannu::explain::PlanSourceKind::Estimated),
            Some(value) => serde_json::from_value::<liannu::explain::PlanSourceKind>(
                serde_json::Value::String(value.clone()),
            )
            .map_err(|_| {
                tool_error_result(format!(
                    "invalid source_kind \"{value}\": use \"estimated\", \"actual\" or \"dynamic\""
                ))
            }),
        });
        let input = liannu::explain::PlanInput {
            dialect: p.dialect.clone(),
            format_id: p.plan_format.clone(),
            product_version: p.plan_version.clone(),
            source_kind,
            payload: p.payload,
            sql: None,
        };
        // BLOCKED/ERROR 状态报告是正常工具结果（isError 假）：状态在报告里，
        // 不伪装成无发现的 PASS（mcp-server 规格）。
        let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
        let json = report.to_canonical_json();
        let summary = match report.status {
            liannu::explain::PlanStatus::Pass => "status: PASS (no plan findings)".to_string(),
            liannu::explain::PlanStatus::Blocked => {
                "status: BLOCKED (review needed; not a security block)".to_string()
            }
            liannu::explain::PlanStatus::Error => {
                "status: ERROR (input rejected; see the stable error code)".to_string()
            }
        };
        structured_result(summary, json)
    }

    #[tool(
        description = "Workload analysis (workload-analysis/1) on caller-imported execution samples and aggregate observations; the server never connects to databases.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::workload::WorkloadReport,
        >()
    )]
    fn workload_analyze(
        &self,
        Parameters(p): Parameters<WorkloadParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let parsed = try_tool!(liannu::workload::parse_input(
            &p.input,
            &liannu::workload::WorkloadOptions::default()
        )
        .map_err(|e| tool_error_result(format!("invalid workload input: {e}"))));
        let engine = try_tool!(liannu::Engine::new(
            parsed.dialect,
            liannu::EngineOptions::default()
        )
        .map_err(|e| tool_error_result(format!("engine error: {}", e.message))));
        let report = liannu::workload::analyze(&parsed, &|sql, dialect| {
            engine.sql_fingerprint(dialect, sql)
        });
        let text = report.to_canonical_json();
        let summary = format!("workload analysis: {:?}", report.status);
        structured_result(summary, text)
    }

    #[tool(
        description = "MongoDB request analysis (Extended JSON v2 command doc) returned as the model-envelope/1 evidence shell.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            ModelEnvelopeOutput<liannu::mongo::MongoPayload>,
        >()
    )]
    fn check_mongo(
        &self,
        Parameters(p): Parameters<MongoParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let input = try_tool!(liannu::mongo::parse_input(
            &p.request,
            liannu::mongo::MongoDeclaration {
                product: p.product.clone(),
                declared_version: p.declared_version.clone(),
            },
            &liannu::mongo::MongoOptions::default(),
        )
        .map_err(|e| tool_error_result(format!("invalid declaration: {e}"))));
        if matches!(
            &input.request,
            liannu::mongo::MongoRequest::Invalid { code, .. }
                if *code == liannu::mongo::code::INPUT_MALFORMED
        ) && serde_json::from_str::<serde_json::Value>(&p.request).is_err()
        {
            return Ok(tool_error_result(
                "invalid MongoDB request JSON".to_string(),
            ));
        }
        let report = liannu::mongo::analyze(&input);
        structured_result(
            format!("mongodb analysis: {}", report.verdict().word()),
            report.to_canonical_json(),
        )
    }

    #[tool(
        description = "Elasticsearch search-body analysis (Query DSL, field surface frozen at 9.6) returned as the model-envelope/1 evidence shell.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            ModelEnvelopeOutput<liannu::es::EsPayload>,
        >()
    )]
    fn check_es(&self, Parameters(p): Parameters<EsParams>) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let input = try_tool!(liannu::es::parse_input(
            &p.request,
            liannu::es::EsDeclaration {
                product: p.product.clone(),
                declared_version: p.declared_version.clone(),
            },
            p.targets.clone().unwrap_or_default(),
            &liannu::es::EsOptions::default(),
        )
        .map_err(|e| tool_error_result(format!("invalid declaration: {e}"))));
        if matches!(
            &input.request,
            liannu::es::EsRequest::Invalid { code, .. }
                if *code == liannu::es::code::INPUT_MALFORMED
        ) && serde_json::from_str::<serde_json::Value>(&p.request).is_err()
        {
            return Ok(tool_error_result(
                "invalid Elasticsearch request JSON".to_string(),
            ));
        }
        let report = liannu::es::analyze(&input);
        structured_result(
            format!("elasticsearch analysis: {}", report.verdict().word()),
            report.to_canonical_json(),
        )
    }

    #[tool(
        description = "Redis command analysis (RESP array form, official 8.12 registry) returned as the model-envelope/1 evidence shell.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            ModelEnvelopeOutput<liannu::redis::RedisPayload>,
        >()
    )]
    fn check_redis(
        &self,
        Parameters(p): Parameters<RedisParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let input = try_tool!(liannu::redis::parse_input(
            &p.request,
            liannu::redis::RedisDeclaration {
                product: p.product.clone(),
                declared_version: p.declared_version.clone(),
            },
            &liannu::redis::RedisOptions::default(),
        )
        .map_err(|e| tool_error_result(format!("invalid declaration: {e}"))));
        if matches!(
            &input.request,
            liannu::redis::RedisRequest::Invalid { code, .. }
                if *code == liannu::redis::code::INPUT_MALFORMED
        ) && serde_json::from_str::<serde_json::Value>(&p.request).is_err()
        {
            return Ok(tool_error_result("invalid Redis request JSON".to_string()));
        }
        let report = liannu::redis::analyze(&input);
        structured_result(
            format!("redis analysis: {}", report.verdict().word()),
            report.to_canonical_json(),
        )
    }

    #[tool(
        description = "Memcached text and meta protocol command analysis returned as the model-envelope/1 evidence shell.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            ModelEnvelopeOutput<liannu::memcached::MemcachedPayload>,
        >()
    )]
    fn check_memcached(
        &self,
        Parameters(p): Parameters<MemcachedParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let input = try_tool!(liannu::memcached::parse_input(
            &p.request,
            liannu::memcached::MemcachedDeclaration {
                product: p.product.clone(),
                declared_version: p.declared_version.clone(),
            },
            &liannu::memcached::MemcachedOptions::default(),
        )
        .map_err(|e| tool_error_result(format!("invalid declaration: {e}"))));
        if matches!(
            &input.request,
            liannu::memcached::MemcachedRequest::Invalid { code, .. }
                if *code == liannu::memcached::code::INPUT_MALFORMED
        ) && serde_json::from_str::<serde_json::Value>(&p.request).is_err()
        {
            return Ok(tool_error_result(
                "invalid Memcached request JSON".to_string(),
            ));
        }
        let report = liannu::memcached::analyze(&input);
        structured_result(
            format!("memcached analysis: {}", report.verdict().word()),
            report.to_canonical_json(),
        )
    }

    #[tool(
        description = "Milvus vector-search request analysis (RESTful v2 JSON by endpoint, frozen at 3.0) returned as the model-envelope/1 evidence shell.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            ModelEnvelopeOutput<liannu::milvus::MilvusPayload>,
        >()
    )]
    fn check_milvus(
        &self,
        Parameters(p): Parameters<MilvusToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let input = try_tool!(liannu::milvus::parse_input(
            &p.endpoint,
            &p.request,
            liannu::milvus::MilvusDeclaration {
                product: p.product.clone(),
                declared_version: p.declared_version.clone(),
            },
            &liannu::milvus::MilvusOptions::default(),
        )
        .map_err(|e| tool_error_result(format!("invalid declaration: {e}"))));
        if matches!(
            &input.request,
            liannu::milvus::MilvusRequest::Invalid { code, .. }
                if *code == liannu::milvus::code::INPUT_MALFORMED
        ) && serde_json::from_str::<serde_json::Value>(&p.request).is_err()
        {
            return Ok(tool_error_result("invalid Milvus request JSON".to_string()));
        }
        let report = liannu::milvus::analyze(&input);
        structured_result(
            format!("milvus analysis: {}", report.verdict().word()),
            report.to_canonical_json(),
        )
    }

    #[tool(
        description = "Column-level lineage output (edges, mermaid diagram).",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::lineage::LineageOutput,
        >()
    )]
    fn lineage_sql(
        &self,
        Parameters(p): Parameters<SqlParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        let catalog = try_tool!(catalog_param(&p.catalog));
        let analysis = engine.analyze_with_options(
            &p.sql,
            &policy,
            catalog.as_ref(),
            &AdvisoryOptions::default(),
        );
        let json = serde_json::to_string(&analysis.lineage).expect("lineage serialization");
        structured_result(
            format!("lineage edges: {}", analysis.lineage.edges.len()),
            json,
        )
    }

    #[tool(
        description = "Unified analysis: verdict + advisories + lineage + profile in one pass.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<liannu::Analysis>()
    )]
    fn analyze_sql(
        &self,
        Parameters(p): Parameters<SqlParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let (engine, d) = try_tool!(self.engine_for(&p.dialect));
        let policy = try_tool!(policy_param(&p.policy, d));
        let _ = d;
        let catalog = try_tool!(catalog_param(&p.catalog));
        let analysis = engine.analyze_with_options(
            &p.sql,
            &policy,
            catalog.as_ref(),
            &AdvisoryOptions::default(),
        );
        let json = analysis.to_canonical_json();
        structured_result(format!("verdict: {}", analysis.report.verdict.word()), json)
    }

    #[tool(
        description = "List registered dialects with evidence tiers.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<Vec<DialectListRow>>()
    )]
    fn list_dialects(&self) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        structured_result("registered dialects".to_string(), liannu::dialects_json())
    }

    #[tool(
        description = "List advisory rule metadata (ids, severities, fix categories).",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            Vec<liannu::advisory::RuleMetadata>,
        >()
    )]
    fn list_rules(&self) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let json = serde_json::to_string(&liannu::advisory::RULES).expect("rules serialization");
        structured_result(format!("rules: {}", liannu::advisory::RULES.len()), json)
    }

    #[tool(
        description = "Default policy document for a dialect.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<
            liannu::DefaultPolicyDoc<'static>,
        >()
    )]
    fn get_default_policy(
        &self,
        Parameters(p): Parameters<DialectParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let d = try_tool!(Dialect::from_name(&p.dialect)
            .ok_or_else(|| tool_error_result(format!("unknown dialect \"{}\"", p.dialect))));
        structured_result(
            format!("default policy for {}", d.name()),
            default_policy_json(d),
        )
    }

    #[tool(
        description = "Validate a policy document (inline JSON object); rejects unknown keys and bad matchers.",
        output_schema = rmcp::handler::server::tool::schema_for_type::<PolicyValidationOutput>()
    )]
    fn validate_policy(
        &self,
        Parameters(p): Parameters<PolicyParams>,
    ) -> Result<CallToolResult, McpError> {
        let _permit = try_tool!(self.acquire());
        let d = try_tool!(Dialect::from_name(&p.dialect)
            .ok_or_else(|| tool_error_result(format!("unknown dialect \"{}\"", p.dialect))));
        let doc: PolicyDoc = try_tool!(serde_json::from_value(p.policy.clone())
            .map_err(|e| tool_error_result(format!("invalid policy document: {e}"))));
        match Policy::new(doc, d) {
            Ok(_) => structured_result(
                "policy is valid".to_string(),
                serde_json::json!({ "valid": true }).to_string(),
            ),
            Err(e) => structured_result(
                "policy is invalid".to_string(),
                serde_json::json!({ "valid": false, "error": e.message }).to_string(),
            ),
        }
    }
}

/// ServerHandler 的元信息（工具路由由 #[tool_router] 生成）。
#[tool_handler]
impl ServerHandler for McpServer {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        let mut info = rmcp::model::ServerConfig::new(
            rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .build(),
        );
        let mut impl_info = rmcp::model::Implementation::from_build_env();
        impl_info.name = "liannu".to_string();
        impl_info.version = liannu::ENGINE_VERSION.to_string();
        info.server_info = impl_info;
        info.instructions = Some(
            "Check SQL before executing: call check_sql first, then guard_sql to obtain an \
             executable plan, then execute only that plan. This server never executes SQL."
                .to_string(),
        );
        info
    }
}

fn shared_server_factory(
    server: McpServer,
) -> impl Fn() -> Result<McpServer, std::io::Error> + Send + Sync + 'static {
    move || Ok(server.clone())
}

/// HTTP 形态：rmcp 的 StreamableHttpService（tower Service）+ axum 直跑。
/// 无会话（legacy_session_mode=false，2026-07-28 版协议一律 stateless）；
/// Origin 校验交给 rmcp 内建 allowed_origins（对不上 403，不带 Origin 照常）。
async fn serve_http(
    factory: impl Fn() -> Result<McpServer, std::io::Error> + Send + Sync + 'static,
    listener: tokio::net::TcpListener,
    allowed_origins: Vec<String>,
) -> Result<(), String> {
    use rmcp::transport::streamable_http_server::{
        tower::StreamableHttpServerConfig, StreamableHttpService,
    };
    // #[non_exhaustive] 结构：只能走 builder 链。
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false) // 无会话：2026-07-28 版协议一律 stateless
        .with_json_response(true)
        .with_allowed_origins(allowed_origins);
    let service: StreamableHttpService<
        McpServer,
        rmcp::transport::streamable_http_server::session::local::LocalSessionManager,
    > = StreamableHttpService::new(factory, Default::default(), config);
    let router = axum::Router::new().route_service("/mcp", service);
    axum::serve(listener, router)
        .await
        .map_err(|e| e.to_string())
}
pub fn serve(http_addr: Option<String>, allow_origins: Vec<String>) -> i32 {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("error: cannot start async runtime: {e}");
            return 2;
        }
    };
    runtime.block_on(async move {
        let server = McpServer::new();
        match http_addr {
            None => {
                let service = match server.serve(rmcp::transport::stdio()).await {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("error: mcp stdio server failed to start: {e}");
                        return 2;
                    }
                };
                if let Err(e) = service.waiting().await {
                    eprintln!("error: mcp stdio server stopped: {e}");
                    return 1;
                }
                0
            }
            Some(addr) => {
                // Streamable HTTP：默认只绑 127.0.0.1；显式地址才对外。
                let listener = match tokio::net::TcpListener::bind(&addr).await {
                    Ok(l) => l,
                    Err(e) => {
                        eprintln!("error: cannot bind {addr}: {e}");
                        return 2;
                    }
                };
                eprintln!("liannu mcp: listening on {addr}");
                match serve_http(shared_server_factory(server), listener, allow_origins).await {
                    Ok(()) => 0,
                    Err(e) => {
                        eprintln!("error: mcp http server stopped: {e}");
                        1
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_lookup_is_case_insensitive() {
        // from_name 大小写不敏感；engines 表按规范名取——大写名不得误拒。
        let server = McpServer::new();
        assert!(server.engine_for("MYSQL").is_ok());
        assert!(server.engine_for("Postgres").is_ok());
        assert!(server.engine_for("db2").is_err(), "未登记名仍拒绝");
    }

    #[tokio::test]
    async fn http_factory_clones_share_concurrency_cap() {
        let factory = shared_server_factory(McpServer::new());
        let first = factory().expect("first server clone");
        let next = factory().expect("next server clone");
        let mut held = Vec::new();
        for _ in 0..MAX_CONCURRENCY {
            held.push(first.acquire().expect("permit within shared cap"));
        }
        assert!(next.acquire().is_err(), "factory clones share one cap");
    }

    #[tokio::test]
    async fn concurrency_cap_rejects_immediately() {
        // 规格「并发超限不排队」：占满 32 个许可后，第 33 个调用立即被拒。
        let server = McpServer::new();
        let mut held = Vec::new();
        for _ in 0..MAX_CONCURRENCY {
            held.push(server.acquire().expect("permit within cap"));
        }
        let err = server.acquire().expect_err("33rd call is rejected");
        assert_eq!(
            err.is_error,
            Some(true),
            "rate limited is a tool execution error"
        );
        let text: String = err
            .content
            .iter()
            .filter_map(|c| match c {
                rmcp::model::ContentBlock::Text(t) => Some(t.text.clone()),
                _ => None,
            })
            .collect();
        assert!(text.contains("rate limited"), "{text}");
        drop(held); // 释放后可再取
        assert!(server.acquire().is_ok());
    }
}
