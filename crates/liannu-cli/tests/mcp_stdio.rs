//! MCP stdio 集成测试（016 任务 2.x/3.x）：握手、17 工具、结果与 CLI 逐字节一致、
//! 错误形态（用法错误 isError 真 / 拦截与超限 isError 假）、参数路径红线。

// 集成测试拉起子进程是合法的；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

struct Session {
    child: Child,
    stdin: std::process::ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
    next_id: i64,
}

impl Session {
    fn spawn() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_liannu"))
            .args(["mcp"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn liannu mcp");
        let stdin = child.stdin.take().expect("stdin");
        let reader = BufReader::new(child.stdout.take().expect("stdout"));
        Self {
            child,
            stdin,
            reader,
            next_id: 1,
        }
    }

    fn frame(body: &str) -> Vec<u8> {
        // MCP stdio 传输：换行分隔 JSON（不是 LSP 的 Content-Length 帧）。
        format!("{body}\n").into_bytes()
    }

    fn send(&mut self, body: &str) {
        self.stdin
            .write_all(&Self::frame(body))
            .expect("write frame");
        self.stdin.flush().expect("flush");
    }

    fn read(&mut self) -> serde_json::Value {
        let mut line = String::new();
        if self.reader.read_line(&mut line).expect("read line") == 0 {
            panic!("server closed early");
        }
        serde_json::from_str(line.trim()).expect("json line")
    }

    fn request(&mut self, method: &str, mut params: serde_json::Value) -> serde_json::Value {
        let id = self.next_id;
        self.next_id += 1;
        let meta = serde_json::json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": {
                "name": "liannu-test",
                "version": "0"
            },
            "io.modelcontextprotocol/clientCapabilities": {}
        });
        if let Some(object) = params.as_object_mut() {
            object.insert("_meta".to_string(), meta);
        } else {
            params = serde_json::json!({ "_meta": meta });
        }
        self.send(
            serde_json::json!({
                "jsonrpc": "2.0", "id": id, "method": method, "params": params
            })
            .to_string()
            .as_str(),
        );
        loop {
            let msg = self.read();
            if msg["id"] == serde_json::json!(id) {
                return msg;
            }
        }
    }

    /// 调工具并返回 (isError, structuredContent, content 文本)。
    fn call_tool(
        &mut self,
        name: &str,
        arguments: serde_json::Value,
    ) -> (bool, serde_json::Value, String) {
        let msg = self.request(
            "tools/call",
            serde_json::json!({ "name": name, "arguments": arguments }),
        );
        let result = &msg["result"];
        let is_error = result["isError"].as_bool().unwrap_or(false);
        let text: String = result["content"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|c| c["text"].as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        (is_error, result["structuredContent"].clone(), text)
    }

    fn shutdown(mut self) {
        drop(self.stdin);
        let _ = self.child.wait();
    }
}

#[test]
fn mcp_stdio_lists_tools_and_output_schemas() {
    let mut s = Session::spawn();
    let msg = s.request("tools/list", serde_json::json!({}));
    let tools = msg["result"]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    // `mcp-server` 清单含 18 个固定工具（019 workload + 036 四模型 + 043 Memcached），每个都有 inputSchema、outputSchema 与 description。
    let expected = [
        "check_sql",
        "guard_sql",
        "lint_sql",
        "format_sql",
        "interpret_sql",
        "explain_plan",
        "lineage_sql",
        "analyze_sql",
        "list_dialects",
        "list_rules",
        "get_default_policy",
        "validate_policy",
        "workload_analyze",
        "check_mongo",
        "check_es",
        "check_redis",
        "check_milvus",
        "check_memcached",
    ];
    assert_eq!(names.len(), expected.len(), "tool count: {names:?}");
    for name in expected {
        assert!(names.contains(&name), "missing tool {name}: {names:?}");
    }
    for t in tools {
        assert!(t["inputSchema"].is_object(), "inputSchema missing");
        assert!(
            t["outputSchema"].is_object(),
            "outputSchema missing for {}: {t}",
            t["name"]
        );
        assert!(t["description"].is_string(), "description missing");
    }
    for name in [
        "check_mongo",
        "check_es",
        "check_redis",
        "check_milvus",
        "check_memcached",
    ] {
        let tool = tools
            .iter()
            .find(|tool| tool["name"] == name)
            .expect("model tool");
        assert_eq!(
            tool["outputSchema"]["additionalProperties"], false,
            "{name} envelope schema must reject unknown fields"
        );
    }
    s.shutdown();
}

#[test]
fn check_sql_matches_cli_byte_identical() {
    let mut s = Session::spawn();
    let (is_error, content, _) = s.call_tool(
        "check_sql",
        serde_json::json!({ "sql": "SELECT pg_sleep(1)", "dialect": "postgres" }),
    );
    assert!(!is_error, "拦截也是正常结果");
    assert_eq!(content["verdict"], "BLOCKED");

    // 与命令行逐字节一致：structuredContent 解析出的值 == liannu check --json 的值。
    let out = Command::new(env!("CARGO_BIN_EXE_liannu"))
        .args([
            "check",
            "--dialect",
            "postgres",
            "--format",
            "json",
            "SELECT pg_sleep(1)",
        ])
        .output()
        .expect("run cli");
    let cli: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&out.stdout)).expect("cli json");
    assert_eq!(content, cli, "工具结果与命令行逐字节一致");
    s.shutdown();
}

fn load_model_case(model: &str, id: &str) -> serde_json::Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus")
        .join(model)
        .join("cases.jsonl");
    let text = std::fs::read_to_string(path).expect("model corpus cases");
    let mut case = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<serde_json::Value>(line).expect("case json"))
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("missing {model} corpus case {id}"));
    let object = case.as_object_mut().expect("case object");
    object.remove("id");
    let raw = object.remove("raw").expect("raw request");
    object.insert("request".to_string(), raw);
    case
}

#[test]
fn model_tools_match_cli_byte_identical() {
    let cases = [
        ("check_mongo", "mongo", "find_where_nolimit"),
        ("check_es", "es", "match_all"),
        ("check_redis", "redis", "keys_blocked"),
        ("check_milvus", "milvus", "search_unfiltered_vector_egress"),
        ("check_memcached", "memcached", "flush_all_bare_blocked"),
    ];
    let mut s = Session::spawn();
    for (tool, model, id) in cases {
        let arguments = load_model_case(model, id);
        let (is_error, structured, content_text) = s.call_tool(tool, arguments.clone());
        assert!(!is_error, "{tool}: model findings are normal tool results");

        let mut cli_args = vec![model.to_string()];
        if let Some(endpoint) = arguments.get("endpoint").and_then(|v| v.as_str()) {
            cli_args.extend(["--endpoint".to_string(), endpoint.to_string()]);
        }
        cli_args.extend([
            "--product".to_string(),
            arguments["product"].as_str().expect("product").to_string(),
            "--declared-version".to_string(),
            arguments["declared_version"]
                .as_str()
                .expect("declared_version")
                .to_string(),
        ]);
        if let Some(targets) = arguments.get("targets").and_then(|v| v.as_array()) {
            for target in targets.iter().filter_map(|v| v.as_str()) {
                cli_args.extend(["--target".to_string(), target.to_string()]);
            }
        }
        let mut cli_in = Command::new(env!("CARGO_BIN_EXE_liannu"))
            .args(&cli_args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn cli");
        cli_in
            .stdin
            .as_mut()
            .expect("cli stdin")
            .write_all(arguments["request"].as_str().expect("request").as_bytes())
            .expect("write cli stdin");
        let out = cli_in.wait_with_output().expect("run cli");
        let cli_text = String::from_utf8(out.stdout)
            .expect("cli stdout utf8")
            .trim_end()
            .to_string();
        let result_text = content_text
            .split_once('\n')
            .map(|(_, json)| json)
            .unwrap_or_else(|| panic!("{tool}: missing JSON content text: {content_text}"));
        assert_eq!(result_text, cli_text, "{tool}: JSON text differs from CLI");
        assert_eq!(
            structured,
            serde_json::from_str::<serde_json::Value>(&cli_text).expect("cli json"),
            "{tool}: structuredContent differs from CLI JSON"
        );
    }
    s.shutdown();
}

#[test]
fn malformed_model_requests_are_tool_errors_without_request_echo() {
    let cases = [
        ("check_mongo", "mongo", "find_where_nolimit"),
        ("check_es", "es", "match_all"),
        ("check_redis", "redis", "keys_blocked"),
        ("check_milvus", "milvus", "search_unfiltered_vector_egress"),
        ("check_memcached", "memcached", "flush_all_bare_blocked"),
    ];
    let mut s = Session::spawn();
    for (tool, model, id) in cases {
        let mut arguments = load_model_case(model, id);
        arguments["request"] = serde_json::json!("not json");
        let (is_error, _, text) = s.call_tool(tool, arguments);
        assert!(is_error, "{tool}: malformed request is a tool error");
        assert!(!text.is_empty(), "{tool}: error has English content");
        assert!(!text.contains("not json"), "{tool}: input is not echoed");
    }
    let (is_error, structured, _) = s.call_tool(
        "check_mongo",
        serde_json::json!({
            "request": r#"["KEYS","*"]"#,
            "product": "MongoDB",
            "declared_version": "9.0"
        }),
    );
    assert!(!is_error, "valid JSON in another model shape is a report");
    assert_eq!(structured["verdict"], "ERROR");
    s.shutdown();
}

#[test]
fn usage_errors_are_tool_execution_errors_without_sql_echo() {
    let mut s = Session::spawn();
    // 方言未登记：isError 真。
    let (is_error, _content, text) = s.call_tool(
        "check_sql",
        serde_json::json!({ "sql": "SELECT 1", "dialect": "db2" }),
    );
    assert!(is_error, "方言未登记是执行错误");
    assert!(text.contains("unknown dialect"), "{text}");
    assert!(!text.contains("SELECT 1"), "不回显 SQL: {text}");

    // 策略参数传路径：按未登记名处理（规格红线，绝对/相对/file:// 三形态）。
    for p in ["/etc/hosts", "../../etc/hosts", "file:///etc/hosts"] {
        let (is_error, _content, text) = s.call_tool(
            "check_sql",
            serde_json::json!({ "sql": "SELECT 1", "dialect": "mysql", "policy": p }),
        );
        assert!(is_error, "策略 {p} 应按未登记名处理");
        assert!(text.contains("not registered"), "{text}");
        assert!(!text.contains("root:"), "不得含文件内容");
    }
    s.shutdown();
}

#[test]
fn blocked_sql_is_a_normal_result() {
    let mut s = Session::spawn();
    let (is_error, content, _) = s.call_tool(
        "check_sql",
        serde_json::json!({ "sql": "DELETE FROM t", "dialect": "postgres" }),
    );
    assert!(!is_error, "拦截是正常结果");
    assert_eq!(content["verdict"], "BLOCKED");
    s.shutdown();
}

#[test]
fn oversized_sql_is_error_verdict_not_usage_error() {
    let mut s = Session::spawn();
    // 65 KiB：超过内核默认 64 KiB 上限 → verdict=ERROR、code=SQL_TOO_LARGE，
    // isError 为假（与命令行一致）。
    let big = format!("SELECT {}, 1", "1, ".repeat(24 * 1024));
    assert!(big.len() > 64 * 1024, "fixture must exceed the limit");
    let (is_error, content, _) = s.call_tool(
        "check_sql",
        serde_json::json!({ "sql": big, "dialect": "mysql" }),
    );
    assert!(!is_error, "超限不是用法错误");
    assert_eq!(content["verdict"], "ERROR");
    let codes: Vec<&str> = content["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["code"].as_str())
        .collect();
    assert!(codes.contains(&"SQL_TOO_LARGE"), "{codes:?}");
    s.shutdown();
}

#[test]
fn repeated_calls_are_deterministic() {
    let mut s = Session::spawn();
    let (_, a, _) = s.call_tool(
        "analyze_sql",
        serde_json::json!({ "sql": "SELECT 1", "dialect": "postgres" }),
    );
    let (_, b, _) = s.call_tool(
        "analyze_sql",
        serde_json::json!({ "sql": "SELECT 1", "dialect": "postgres" }),
    );
    assert_eq!(a.to_string(), b.to_string(), "重复调用逐字节一致");
    s.shutdown();
}

/// 真实 MCP 客户端验证（016 任务 5.3）：rmcp 官方 SDK 的 client 走 stdio 连
/// `liannu mcp`——tools/list 18 工具 + check_sql 一条判定（verdict=BLOCKED）。
#[tokio::test]
async fn real_rmcp_client_lists_tools_and_checks() {
    use rmcp::model::CallToolRequestParams;
    use rmcp::service::{serve_client, RunningService};
    use rmcp::transport::async_rw::AsyncRwTransport;
    use tokio::process::{Child, Command};

    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_liannu"))
        .args(["mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn liannu mcp");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");

    let transport = AsyncRwTransport::new_client(stdout, stdin);
    let service: RunningService<rmcp::RoleClient, ()> =
        serve_client((), transport).await.expect("client handshake");

    let tools = service.list_tools(None).await.expect("tools/list");
    assert_eq!(tools.tools.len(), 18, "18 tools (043 adds check_memcached)");

    let params = CallToolRequestParams::new("check_sql").with_arguments(
        serde_json::json!({ "sql": "SELECT pg_sleep(1)", "dialect": "postgres" })
            .as_object()
            .expect("object")
            .clone(),
    );
    // call_tool 直接返回 CallToolResult（call_tool_once 的便利形态）。
    let result = service.call_tool(params).await.expect("call check_sql");
    let structured = result.structured_content.expect("structured content");
    assert_eq!(structured["verdict"], "BLOCKED");

    let _ = service.cancel().await;
    let _ = child.kill().await;
}

/// explain_plan（018）：合法计划 → BLOCKED 是正常结果（isError 假）；
/// 不支持的格式 → ERROR 报告同样作为正常工具结果，含稳定错误码。
#[test]
fn explain_plan_statuses_are_normal_tool_results() {
    let mut s = Session::spawn();
    // BLOCKED：postgres Seq Scan 命中 PLAN.001。
    let (is_error, structured, _) = s.call_tool(
        "explain_plan",
        serde_json::json!({
            "dialect": "postgres",
            "plan_format": "postgres-json",
            "plan_version": "16.4",
            "payload": r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0}}]"#
        }),
    );
    assert!(!is_error, "BLOCKED 状态报告不是工具执行错误");
    assert_eq!(structured["status"], "BLOCKED");
    assert_eq!(structured["contract_version"], "query-plan-analysis/1");
    // ERROR：未知格式（稳定错误码，不伪装成 PASS）。
    let (is_error, structured, _) = s.call_tool(
        "explain_plan",
        serde_json::json!({
            "dialect": "postgres",
            "plan_format": "no-such-format",
            "payload": "{}"
        }),
    );
    assert!(!is_error, "ERROR 状态报告仍是正常工具结果");
    assert_eq!(structured["status"], "ERROR");
    assert_eq!(structured["error"]["code"], "PLAN_FORMAT_UNKNOWN");
    // 用法错误（非法 source_kind）才是执行错误（isError 真）。
    let (is_error, _, _) = s.call_tool(
        "explain_plan",
        serde_json::json!({
            "dialect": "postgres",
            "plan_format": "postgres-json",
            "source_kind": "dynamic",
            "payload": "{}"
        }),
    );
    assert!(!is_error, "dynamic 是稳定 ERROR 报告而不是用法错误");
    let (is_error, _, text) = s.call_tool(
        "explain_plan",
        serde_json::json!({
            "dialect": "postgres",
            "plan_format": "postgres-json",
            "source_kind": "sometimes",
            "payload": "{}"
        }),
    );
    assert!(is_error, "非法参数值 = 工具执行错误: {text}");
    // 阈值随参数进入 PlanInput：同一计划配置 PLAN.003 阈值后产出具名发现。
    let (is_error, structured, _) = s.call_tool(
        "explain_plan",
        serde_json::json!({
            "dialect": "postgres",
            "plan_format": "postgres-json",
            "plan_version": "16.4",
            "source_kind": "actual",
            "payload": r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"big","Plan Rows":10,"Total Cost":1.0,"Actual Rows":200,"Actual Loops":1,"Plans":[]}}]"#,
            "plan003_ratio_min": 10
        }),
    );
    assert!(!is_error);
    assert_eq!(structured["status"], "BLOCKED");
    assert!(
        structured["findings"]
            .as_array()
            .is_some_and(|f| f.iter().any(|x| x["rule"] == "PLAN.003")),
        "{structured}"
    );
    s.shutdown();
}

/// workload_analyze（019）：阈值命中 → BLOCKED 正常工具结果；
/// 畸形输入 → isError 真（用法错误）。
#[test]
fn workload_analyze_statuses_are_normal_tool_results() {
    let mut s = Session::spawn();
    let input = serde_json::json!({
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
    let (is_error, structured, _) = s.call_tool(
        "workload_analyze",
        serde_json::json!({ "input": input.to_string() }),
    );
    assert!(!is_error, "BLOCKED 状态报告不是工具执行错误");
    assert_eq!(structured["status"], "BLOCKED");
    assert_eq!(structured["contract_version"], "workload-analysis/1");
    // 畸形输入：用法错误（isError 真）。
    let (is_error, _, _) = s.call_tool("workload_analyze", serde_json::json!({ "input": "{oops" }));
    assert!(is_error, "畸形输入是工具用法错误");
}

/// analyze_sql 标识符匹配烟雾案（023 任务 3.3 MCP 侧）：带引号引用按方言
/// 事实判方向——PG 引号精确 → SEM.001；SQLite 引号折叠 → 不误报。
#[test]
fn analyze_sql_identifier_matching_semantics() {
    let mut s = Session::spawn();
    let catalog = serde_json::json!({
        "version": 1, "default_schema": "public",
        "schemas": [{"name": "public", "tables": [
            {"name": "foo", "columns": [{"name": "id", "nullable": false}]}
        ]}]
    });
    // PG：引号精确——"FOO" 不命中 foo → SEM.001（error 级语义项，verdict 仍 PASS）。
    let (is_error, structured, _) = s.call_tool(
        "analyze_sql",
        serde_json::json!({
            "sql": "SELECT * FROM \"FOO\"",
            "dialect": "postgres",
            "catalog": catalog,
        }),
    );
    assert!(!is_error);
    let rules: Vec<&str> = structured["semantic"]
        .as_array()
        .expect("semantic")
        .iter()
        .filter_map(|f| f["rule"].as_str())
        .collect();
    assert!(rules.contains(&"SEM.001"), "{rules:?}");
    assert_eq!(
        structured["report"]["verdict"], "PASS",
        "语义项不进安全判定"
    );
    // SQLite：引号也折叠——"FOO" 命中目录，不误报。
    let (is_error, structured, _) = s.call_tool(
        "analyze_sql",
        serde_json::json!({
            "sql": "SELECT * FROM \"FOO\"",
            "dialect": "sqlite",
            "catalog": catalog,
        }),
    );
    assert!(!is_error);
    let rules: Vec<&str> = structured["semantic"]
        .as_array()
        .expect("semantic")
        .iter()
        .filter_map(|f| f["rule"].as_str())
        .collect();
    assert!(!rules.contains(&"SEM.001"), "{rules:?}");

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/identifiers");
    let cases: Vec<serde_json::Value> = std::fs::read_to_string(root.join("cases.jsonl"))
        .expect("identifier cases")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("case json"))
        .collect();
    let expected: std::collections::BTreeMap<String, String> =
        std::fs::read_to_string(root.join("expected.jsonl"))
            .expect("identifier expectations")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
                (
                    row["id"].as_str().expect("id").to_string(),
                    row["expected"].as_str().expect("expected").to_string(),
                )
            })
            .collect();
    assert_eq!(cases.len(), expected.len());
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let (is_error, _, content) = s.call_tool(
            "analyze_sql",
            serde_json::json!({
                "sql": case["sql"],
                "dialect": case["dialect"],
                "catalog": case["catalog"],
            }),
        );
        assert!(!is_error, "{id}");
        let (_, actual) = content.split_once('\n').expect("JSON content line");
        assert_eq!(actual, expected[id], "{id} MCP 输出与冻结期望不一致");
    }
    s.shutdown();
}
