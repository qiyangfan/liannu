//! 协议回放一致性（015 任务 6.1）：同一段协议消息序列经 lib 与桌面二进制，
//! 输出消息序列逐字节一致（规格「桌面与网页是同一份逻辑」的机器化 + 乱序容忍）。

// 测试拉起子进程与读时钟是合法的；零 IO 禁令针对核心库本体。
// 回放拉起子进程与读时钟是合法的；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// 组装一段 JSON-RPC 消息（Content-Length 分帧）。
fn frame(body: &str) -> Vec<u8> {
    format!("Content-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

/// 从流里读完整一条消息（头 + 体）。
fn read_message(reader: &mut BufReader<std::process::ChildStdout>) -> Option<String> {
    let mut content_length: Option<usize> = None;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None; // EOF
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break; // 头结束
        }
        if let Some(v) = trimmed.strip_prefix("Content-Length:") {
            content_length = v.trim().parse().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    std::io::Read::read_exact(reader, &mut buf).ok()?;
    Some(String::from_utf8(buf).expect("utf8"))
}

/// 回放序列：initialize → didOpen（首行声明方言，触发立即诊断）→ 五连改（防抖收敛
/// 为一版）→ 格式化与悬停与代码动作与大纲与语义 token 与内嵌提示 → shutdown。
/// 乱序混入：未打开文档的 didChange、未知方法请求、未知通知——都不让服务器出错。
const SCRIPT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}
{"jsonrpc":"2.0","method":"initialized","params":{}}
{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///a.sql","languageId":"sql","version":1,"text":"-- liannu:dialect=postgres\nSELECT pg_sleep(1)"}}}
{"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///ghost.sql","version":9},"contentChanges":[{"text":"x"}]}}
{"jsonrpc":"2.0","id":99,"method":"textDocument/noSuchMethod","params":{}}
{"jsonrpc":"2.0","method":"$/unknown","params":{}}
{"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///a.sql","version":2},"contentChanges":[{"text":"-- liannu:dialect=postgres\nSELECT pg_sleep(1) -- v2"}]}}
{"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///a.sql","version":3},"contentChanges":[{"text":"-- liannu:dialect=postgres\nSELECT pg_sleep(1) -- v3"}]}}
{"jsonrpc":"2.0","id":2,"method":"textDocument/formatting","params":{"textDocument":{"uri":"file:///a.sql"},"options":{"tabSize":4,"insertSpaces":true}}}
{"jsonrpc":"2.0","id":3,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///a.sql"},"position":{"line":1,"character":8}}}
{"jsonrpc":"2.0","id":4,"method":"textDocument/codeAction","params":{"textDocument":{"uri":"file:///a.sql"},"range":{"start":{"line":0,"character":0},"end":{"line":2,"character":0}},"context":{"diagnostics":[]}}}
{"jsonrpc":"2.0","id":5,"method":"textDocument/documentSymbol","params":{"textDocument":{"uri":"file:///a.sql"}}}
{"jsonrpc":"2.0","id":6,"method":"textDocument/semanticTokens/full","params":{"textDocument":{"uri":"file:///a.sql"}}}
{"jsonrpc":"2.0","id":7,"method":"textDocument/inlayHint","params":{"textDocument":{"uri":"file:///a.sql"},"range":{"start":{"line":0,"character":0},"end":{"line":3,"character":0}}}}
{"jsonrpc":"2.0","id":8,"method":"shutdown","params":null}
{"jsonrpc":"2.0","method":"exit"}
"#;

fn normalize(line: &str) -> String {
    // 只保留 id/method 与负载结构（服务器不回显请求时序噪声）。
    let v: serde_json::Value = serde_json::from_str(line).expect("server emits json");
    let mut obj = serde_json::Map::new();
    if let Some(id) = v.get("id") {
        obj.insert("id".into(), id.clone());
    }
    if let Some(m) = v.get("method") {
        obj.insert("method".into(), m.clone());
    }
    if let Some(p) = v.get("params") {
        obj.insert("params".into(), p.clone());
    }
    if let Some(r) = v.get("result") {
        obj.insert("result".into(), r.clone());
    }
    if let Some(e) = v.get("error") {
        obj.insert("error".into(), e.clone());
    }
    serde_json::to_string(&serde_json::Value::Object(obj)).expect("serialize")
}

#[test]
fn desktop_binary_and_lib_replay_agree() {
    // 桌面二进制：按输出同步驱动（每一步等它的可观察后果，再发下一步）——
    // 时序由「读发布诊断」对齐，不靠睡眠猜。
    let bin = env!("CARGO_BIN_EXE_liannu-lsp");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn liannu-lsp");
    let start = std::time::Instant::now();
    let mut stdin = child.stdin.take().expect("stdin");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    let mut binary_out: Vec<String> = Vec::new();

    let send = |stdin: &mut std::process::ChildStdin, line: &str| {
        stdin.write_all(&frame(line)).expect("write frame");
        stdin.flush().expect("flush stdin");
    };

    send(&mut stdin, SCRIPT.lines().next().expect("initialize"));
    binary_out.push(normalize(
        &read_message(&mut reader).expect("init response"),
    ));
    send(&mut stdin, SCRIPT.lines().nth(1).expect("initialized"));
    send(&mut stdin, SCRIPT.lines().nth(2).expect("didOpen"));
    binary_out.push(normalize(&read_message(&mut reader).expect("open publish")));
    // 乱序混入：未打开文档的 didChange（回 showMessage）+ 未知请求/通知。
    send(&mut stdin, SCRIPT.lines().nth(3).expect("ghost change"));
    binary_out.push(normalize(&read_message(&mut reader).expect("show message")));
    send(&mut stdin, SCRIPT.lines().nth(4).expect("unknown request"));
    binary_out.push(normalize(&read_message(&mut reader).expect("err 99")));
    send(
        &mut stdin,
        SCRIPT.lines().nth(5).expect("unknown notification"),
    );
    // 两连发 didChange（防抖窗口内）：等版本 3 的发布（过期版本不得出现）。
    send(&mut stdin, SCRIPT.lines().nth(6).expect("change v2"));
    send(&mut stdin, SCRIPT.lines().nth(7).expect("change v3"));
    // 防抖窗口：300ms 无消息 → 服务器在 200ms 到期时 flush（发布版本 3——
    // 过期版本不得出现）。窗口由输出同步锚定，不靠进程启动时序。
    std::thread::sleep(std::time::Duration::from_millis(300));
    binary_out.push(normalize(&read_message(&mut reader).expect("v3 publish")));
    // 六个请求各等一条响应。
    for line in SCRIPT.lines().skip(8).take(6) {
        send(&mut stdin, line);
        binary_out.push(normalize(&read_message(&mut reader).expect("response")));
    }
    send(&mut stdin, SCRIPT.lines().nth(14).expect("shutdown"));
    binary_out.push(normalize(
        &read_message(&mut reader).expect("shutdown response"),
    ));
    send(&mut stdin, SCRIPT.lines().nth(15).expect("exit"));
    drop(stdin);
    assert!(child.wait().expect("wait for clean exit").success());
    let _ = start;

    // lib：同一序列（消息方法名相同），收集核的输出。initialize 响应与
    // 二进制同源（server_capabilities 单一来源）。
    let lib_out = lib_replay();

    assert!(!binary_out.is_empty(), "server produced no output");
    if std::env::var("REPLAY_DEBUG").is_ok() {
        for (i, b) in binary_out.iter().enumerate() {
            eprintln!("BIN[{i}]: {b:.140}");
        }
        for (i, l) in lib_out.iter().enumerate() {
            eprintln!("LIB[{i}]: {l:.140}");
        }
    }
    assert_eq!(binary_out.len(), lib_out.len(), "输出消息条数一致");
    for (b, l) in binary_out.iter().zip(lib_out.iter()) {
        assert_eq!(b, l, "桌面二进制与 lib 输出不一致");
    }
}

#[test]
fn exit_without_shutdown_returns_failure_status() {
    let bin = env!("CARGO_BIN_EXE_liannu-lsp");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn liannu-lsp");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));

    stdin
        .write_all(&frame(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        ))
        .expect("write initialize");
    stdin.flush().expect("flush initialize");
    read_message(&mut reader).expect("initialize response");
    stdin
        .write_all(&frame(
            r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        ))
        .expect("write initialized");
    stdin.flush().expect("flush initialized");

    stdin
        .write_all(&frame(r#"{"jsonrpc":"2.0","method":"exit"}"#))
        .expect("write exit");
    stdin.flush().expect("flush exit");
    drop(stdin);
    let status = child.wait().expect("wait for server exit");

    assert!(
        !status.success(),
        "exit without shutdown must fail (status: {status:?}, binary: {bin})"
    );
}

/// lib 侧同一序列的预期输出（协议核直驱；与桌面二进制同参同序）。
fn lib_replay() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // initialize 响应（与二进制同源：server_capabilities）。
    out.push(normalize(
        &serde_json::json!({"id":1,"result":liannu_lsp::server_capabilities()}).to_string(),
    ));
    let mut core = liannu_lsp::Core::new();
    let push = |o: &[liannu_lsp::Output], out: &mut Vec<String>| {
        for item in o {
            match item {
                liannu_lsp::Output::PublishDiagnostics {
                    uri,
                    version,
                    diagnostics,
                } => {
                    let params = liannu_lsp::features::publish_params(
                        uri,
                        version.unwrap_or(0),
                        diagnostics.clone(),
                    );
                    let mut v = serde_json::to_value(&params).expect("serialize");
                    if version.is_none() {
                        v["version"] = serde_json::Value::Null;
                    }
                    out.push(normalize(
                        &serde_json::json!({"method":"textDocument/publishDiagnostics","params":v})
                            .to_string(),
                    ));
                }
                liannu_lsp::Output::ShowMessage { level, message } => {
                    out.push(normalize(
                        &serde_json::json!({"method":"window/showMessage","params":{"type":level,"message":message}})
                            .to_string(),
                    ));
                }
            }
        }
    };

    let lines: Vec<&str> = SCRIPT.lines().collect();
    let open1: serde_json::Value = serde_json::from_str(lines[2]).expect("json");
    push(
        &core.notify("textDocument/didOpen", &open1["params"]),
        &mut out,
    );
    push(&core.flush(), &mut out); // 打开即算
                                   // 乱序混入：ghost didChange（ShowMessage）+ 未知通知（无输出）。
    let ghost: serde_json::Value = serde_json::from_str(lines[3]).expect("json");
    push(
        &core.notify("textDocument/didChange", &ghost["params"]),
        &mut out,
    );
    // 未知方法请求：桌面回 -32601（时序在变更之前）。
    out.push(normalize(
        &serde_json::json!({"id":99,"error":{"code":-32601,"message":"method not supported: textDocument/noSuchMethod"}})
            .to_string(),
    ));
    // didChange 两连发（防抖收敛：桌面侧 200ms 后 flush 一次）。
    let c2: serde_json::Value = serde_json::from_str(lines[6]).expect("json");
    push(
        &core.notify("textDocument/didChange", &c2["params"]),
        &mut out,
    );
    let c3: serde_json::Value = serde_json::from_str(lines[7]).expect("json");
    push(
        &core.notify("textDocument/didChange", &c3["params"]),
        &mut out,
    );
    push(&core.flush(), &mut out); // 防抖到期：version=3 的诊断

    for (id, method, params) in [
        (2, "textDocument/formatting", lines[8]),
        (3, "textDocument/hover", lines[9]),
        (4, "textDocument/codeAction", lines[10]),
        (5, "textDocument/documentSymbol", lines[11]),
        (6, "textDocument/semanticTokens/full", lines[12]),
        (7, "textDocument/inlayHint", lines[13]),
    ] {
        let p: serde_json::Value = serde_json::from_str(params).expect("json");
        match core.request(method, &p["params"]) {
            Ok(result) => out.push(normalize(
                &serde_json::json!({"id":id,"result":result}).to_string(),
            )),
            Err(e) => out.push(normalize(
                &serde_json::json!({"id":id,"error":{"code":e.code,"message":e.message}})
                    .to_string(),
            )),
        }
    }
    // shutdown 响应。
    out.push(normalize(
        &serde_json::json!({"id":8,"result":null}).to_string(),
    ));
    out
}
