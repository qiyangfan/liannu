//! MCP HTTP 传输集成测试（016 任务 4.1）：默认只绑本机、Origin 校验
//! （对不上 403、不带 Origin 照常）、无会话（不应答 Mcp-Session-Id）。

// 集成测试拉起子进程与发 HTTP 是合法的；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::io::Write;
use std::process::{Command, Stdio};

/// 空闲端口探测（防冲突）。
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .expect("bind probe")
        .local_addr()
        .expect("addr")
        .port()
}

fn post_json(port: u16, origin: Option<&str>, body: &str) -> (u16, String, Option<String>) {
    post_json_with_version(port, origin, None, None, None, body)
}

fn post_json_with_version(
    port: u16,
    origin: Option<&str>,
    protocol_version: Option<&str>,
    method: Option<&str>,
    name: Option<&str>,
    body: &str,
) -> (u16, String, Option<String>) {
    let mut req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(o) = origin {
        req.push_str(&format!("Origin: {o}\r\n"));
    }
    if let Some(version) = protocol_version {
        req.push_str(&format!("MCP-Protocol-Version: {version}\r\n"));
    }
    if let Some(method) = method {
        req.push_str(&format!("MCP-Method: {method}\r\n"));
    }
    if let Some(name) = name {
        req.push_str(&format!("MCP-Name: {name}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(body);
    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    conn.write_all(req.as_bytes()).expect("write");
    let mut response = String::new();
    std::io::Read::read_to_string(&mut conn, &mut response).expect("read");
    let status = response
        .lines()
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    let session = response.lines().find_map(|l| {
        l.strip_prefix("Mcp-Session-Id:")
            .map(|v| v.trim().to_string())
    });
    let body = response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_string())
        .unwrap_or_default();
    (status, body, session)
}

fn initialize_body() -> String {
    serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": { "name": "liannu-test", "version": "0" }
        }
    })
    .to_string()
}

fn request_body(id: u64, method: &str, mut params: serde_json::Value) -> String {
    params
        .as_object_mut()
        .expect("request params object")
        .insert(
            "_meta".to_string(),
            serde_json::json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {
                    "name": "liannu-test",
                    "version": "0"
                },
                "io.modelcontextprotocol/clientCapabilities": {}
            }),
        );
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    })
    .to_string()
}

fn post(port: u16, origin: Option<&str>) -> (u16, Option<String>) {
    let (status, _, session) = post_json(port, origin, &initialize_body());
    (status, session)
}

/// 测试子进程收口：断言中途失败（panic 展开）也要 kill+wait，不留孤儿服务。
struct ServerGuard(std::process::Child);

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn spawn_http(port: u16) -> ServerGuard {
    ServerGuard(
        Command::new(env!("CARGO_BIN_EXE_liannu"))
            .args([
                "mcp",
                "--http",
                &format!("127.0.0.1:{port}"),
                "--allow-origin",
                "https://agent.example",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn liannu mcp --http"),
    )
}

fn wait_listening(port: u16) -> bool {
    for _ in 0..50 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

#[test]
fn http_origin_validation_and_stateless() {
    let port = free_port();
    let _child = spawn_http(port);
    assert!(wait_listening(port), "server listens");

    // 带而不对：403。
    let (status, _) = post(port, Some("https://evil.example"));
    assert_eq!(status, 403, "mismatched origin is rejected");

    // 带而对：照常（成功路径的精确状态码由 rmcp 决定；这里只断不是 403）。
    let (status_ok, _) = post(port, Some("https://agent.example"));
    assert_ne!(status_ok, 403, "matching origin works");

    // 不带 Origin：照常。
    let (status_none, _) = post(port, None);
    assert_ne!(status_none, 403, "missing origin works");

    // 无会话：任何响应都不应带 Mcp-Session-Id。
    let (_, session) = post(port, None);
    assert!(
        session.is_none(),
        "stateless server must not answer Mcp-Session-Id"
    );
    // 进程由 ServerGuard::drop 收口（断言失败路径同样不留孤儿）。
}

#[test]
fn http_transport_calls_each_model_tool() {
    let port = free_port();
    let _child = spawn_http(port);
    assert!(wait_listening(port), "server listens");

    let list_request = request_body(1, "tools/list", serde_json::json!({}));
    let (status, body, session) = post_json_with_version(
        port,
        None,
        Some("2026-07-28"),
        Some("tools/list"),
        None,
        &list_request,
    );
    assert_eq!(status, 200, "tools/list response: {body}");
    assert!(session.is_none(), "stateless server has no session id");
    let list: serde_json::Value = serde_json::from_str(&body).expect("tools/list json");
    let tools = list["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 18, "tool list: {tools:?}");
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
            .unwrap_or_else(|| panic!("missing {name}: {tools:?}"));
        assert!(tool["outputSchema"].is_object(), "{name} outputSchema");
    }

    let cases = [
        (
            "check_mongo",
            serde_json::json!({
                "request": r#"{"find":"users","filter":{"$where":"this.emailVerified === false"}}"#,
                "product": "MongoDB",
                "declared_version": "9.0"
            }),
        ),
        (
            "check_es",
            serde_json::json!({
                "request": r#"{"query":{"match_all":{}}}"#,
                "product": "Elasticsearch",
                "declared_version": "9.6.0",
                "targets": []
            }),
        ),
        (
            "check_redis",
            serde_json::json!({
                "request": r#"["KEYS","*"]"#,
                "product": "Redis",
                "declared_version": "8.12"
            }),
        ),
        (
            "check_milvus",
            serde_json::json!({
                "request": r#"{"collectionName":"docs","data":[[0.1,0.2,0.3,0.4]],"annsField":"embedding","limit":16384,"outputFields":["embedding","title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}"#,
                "endpoint": "search",
                "product": "Milvus",
                "declared_version": "3.0"
            }),
        ),
        (
            "check_memcached",
            serde_json::json!({
                "request": r#"["flush_all"]"#,
                "product": "Memcached",
                "declared_version": "1.6.47"
            }),
        ),
    ];
    for (index, (tool, arguments)) in cases.iter().enumerate() {
        let id = index as u64 + 2;
        let request = request_body(
            id,
            "tools/call",
            serde_json::json!({"name": tool, "arguments": arguments}),
        );
        let (status, body, _) = post_json_with_version(
            port,
            None,
            Some("2026-07-28"),
            Some("tools/call"),
            Some(tool),
            &request,
        );
        assert_eq!(status, 200, "{tool}: {body}");
        let response: serde_json::Value = serde_json::from_str(&body).expect("tool call json");
        assert_eq!(response["id"], id, "{tool}: response id");
        assert_ne!(response["result"]["isError"], true, "{tool}: {body}");
        assert_eq!(
            response["result"]["structuredContent"]["verdict"],
            "BLOCKED"
        );
    }

    for (index, (tool, arguments)) in cases.into_iter().enumerate() {
        let id = index as u64 + 6;
        let mut arguments = arguments;
        arguments["request"] = serde_json::json!("not json");
        let request = request_body(
            id,
            "tools/call",
            serde_json::json!({"name": tool, "arguments": arguments}),
        );
        let (status, body, _) = post_json_with_version(
            port,
            None,
            Some("2026-07-28"),
            Some("tools/call"),
            Some(tool),
            &request,
        );
        assert_eq!(status, 200, "{tool}: {body}");
        let response: serde_json::Value = serde_json::from_str(&body).expect("tool error json");
        assert_eq!(response["id"], id, "{tool}: response id");
        assert_eq!(response["result"]["isError"], true, "{tool}: {body}");
        assert!(!body.contains("not json"), "{tool}: request was echoed");
    }
}
