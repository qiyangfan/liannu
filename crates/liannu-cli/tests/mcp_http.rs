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

fn post(port: u16, origin: Option<&str>) -> (u16, Option<String>) {
    let body = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2026-07-28",
            "capabilities": {},
            "clientInfo": { "name": "liannu-test", "version": "0" }
        }
    })
    .to_string();
    let mut req = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(o) = origin {
        req.push_str(&format!("Origin: {o}\r\n"));
    }
    req.push_str("\r\n");
    req.push_str(&body);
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
