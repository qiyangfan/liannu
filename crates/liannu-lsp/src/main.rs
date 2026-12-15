//! liannu-lsp 的 stdio 传输（bin）：`lsp-server` 的 Connection 三 IO 线程 +
//! 单主循环。bin 内零判定逻辑——协议核（lib）做全部工作。
//!
//! 时序：didOpen 后立即 flush（新文档要快）；didChange 防抖 200ms（规格字面），
//! 窗口内新修改刷新时限；防抖到期 → core.flush()。$/cancelRequest 收下不中断
//! （判定亚毫秒），每请求仍恰一条响应。退出路径显式 drop Connection 并 join
//! IO 线程（不留僵尸）；stdio 断裂走显式退出而非裸 panic。

#![allow(clippy::disallowed_methods)]
// 防抖窗口需要读时钟：bin 是入口 crate（进程生命周期归入口，与 CLI 同理），
// 核心库的零 IO 清单不约束传输层。
#![allow(clippy::disallowed_types)]

use std::time::{Duration, Instant};

use liannu_lsp::{config::WorkspaceConfig, Core, Output};
use lsp_server::{Connection, Message, Notification, Request as LspRequest, Response};

/// 防抖窗口（规格字面：修改后防抖 200 毫秒再计算）。
const DEBOUNCE: Duration = Duration::from_millis(200);

fn main() {
    let (connection, io_threads) = Connection::stdio();
    run(connection);
    // 收口：run 返回即 Connection 已 drop，join IO 线程防僵尸（rust-analyzer #22521）。
    if let Err(e) = io_threads.join() {
        eprintln!("liannu-lsp: io thread panic on exit: {e:?}");
        std::process::exit(1);
    }
}

/// 单主循环：初始化 → 消息分发（通知进核、请求经核回响应）→ 防抖 flush →
/// shutdown/exit 干净退出；管道断裂（client 消失）显式退出。返回即连接已关闭。
fn run(connection: Connection) {
    let (id, _params) = match connection.initialize_start() {
        Ok(p) => p,
        Err(_) => return,
    };
    let initialize_result = liannu_lsp::server_capabilities();
    if connection.initialize_finish(id, initialize_result).is_err() {
        // 客户端在握手窗口断开：进程随宿主消失。
        return;
    }

    let mut core = Core::new();
    // 防抖时限：Some(到期时刻) 表示有待算文档。
    let mut deadline: Option<Instant> = None;
    // 配置文件路径（workspace 根下的 .liannu.yaml/.liannu.json），watched-file 事件触发重载。
    let mut config_path: Option<String> = None;

    loop {
        // 有待算文档：按剩余时限等待；否则无限等。
        let timeout = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        let received = match timeout {
            Some(t) => match connection.receiver.recv_timeout(t) {
                Ok(m) => Some(m),
                Err(e) if e.is_timeout() => None, // 防抖到期
                Err(_) => return,                 // 通道关闭（死接收者）：显式退出而非裸 panic
            },
            None => match connection.receiver.recv() {
                Ok(m) => Some(m),
                Err(_) => return, // 管道断裂（client 消失）：显式退出
            },
        };
        let Some(msg) = received else {
            // 防抖到期：flush 后继续等消息。
            let out = core.flush();
            send_outputs(&connection, &out);
            deadline = None;
            continue;
        };

        match msg {
            Message::Request(req) => {
                match connection.handle_shutdown(&req) {
                    Ok(true) => {
                        // shutdown 应答已由 handle_shutdown 发出；exit 由退出路径收口。
                        return;
                    }
                    Ok(false) => {}
                    Err(_) => return, // 通道已断：进程随宿主消失
                }
                let resp = handle_request(&mut core, &mut config_path, &req, &connection);
                let _ = connection.sender.send(Message::Response(resp));
            }
            Message::Notification(n) => {
                match n.method.as_str() {
                    "exit" => return, // shutdown 后的 exit：干净退出
                    "textDocument/didOpen" => {
                        let out = core.notify("textDocument/didOpen", &n.params);
                        send_outputs(&connection, &out);
                        // 打开即算（新文档要快）：立即 flush 该文档。
                        let out = core.flush();
                        send_outputs(&connection, &out);
                        deadline = None;
                    }
                    "textDocument/didChange" => {
                        let out = core.notify("textDocument/didChange", &n.params);
                        send_outputs(&connection, &out);
                        deadline = Some(Instant::now() + DEBOUNCE);
                    }
                    "textDocument/didClose" => {
                        let out = core.notify("textDocument/didClose", &n.params);
                        send_outputs(&connection, &out);
                    }
                    "workspace/didChangeWatchedFiles" => {
                        // 配置文件保存 → 重载配置 → 全部重诊。
                        if let Some(path) = &config_path {
                            if let Some((cfg, policy_doc)) = read_config(path) {
                                core.set_config(cfg, policy_doc);
                                let out = core.flush_all();
                                send_outputs(&connection, &out);
                            }
                        }
                    }
                    _ => {
                        let out = core.notify(&n.method, &n.params);
                        send_outputs(&connection, &out);
                    }
                }
            }
            Message::Response(_) => {
                // 服务器不发起请求；客户端响应忽略（$/cancelRequest 是通知）。
            }
        }
    }
}

/// 初始化请求处理：路由进协议核或本地（配置路径探测）。
fn handle_request(
    core: &mut Core,
    config_path: &mut Option<String>,
    req: &LspRequest,
    connection: &Connection,
) -> Response {
    match req.method.as_str() {
        "shutdown" => Response::new_ok(req.id.clone(), serde_json::Value::Null),
        "initialize" => Response::new_err(
            req.id.clone(),
            -32600,
            "initialize may only be sent once".to_string(),
        ),
        _ => {
            // 请求里第一次出现 workspace 文件相关请求时，记录工作区配置路径。
            if config_path.is_none() {
                if let Some(root) = req
                    .params
                    .pointer("/workspaceFolders/0/uri")
                    .and_then(|v| v.as_str())
                {
                    let base = root.strip_prefix("file://").unwrap_or(root);
                    let yaml = format!("{base}/.liannu.yaml");
                    let json = format!("{base}/.liannu.json");
                    *config_path = Some(if std::path::Path::new(&yaml).exists() {
                        yaml
                    } else {
                        json
                    });
                    if let Some((cfg, policy_doc)) = read_config(config_path.as_deref().unwrap()) {
                        core.set_config(cfg, policy_doc);
                        let out = core.flush_all();
                        send_outputs(connection, &out);
                    }
                }
            }
            match core.request(&req.method, &req.params) {
                Ok(result) => Response::new_ok(req.id.clone(), result),
                Err(e) => Response::new_err(req.id.clone(), e.code, e.message),
            }
        }
    }
}

/// 读配置文件：.liannu.yaml（规格主形态）或 .liannu.json（CLI 既有形态）；
/// 策略文件按 config 里的 policy_file 路径读取（相对配置文件所在目录）。
fn read_config(path: &str) -> Option<(WorkspaceConfig, liannu::PolicyDoc)> {
    let text = std::fs::read_to_string(path).ok()?;
    let file_name = std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cfg = WorkspaceConfig::parse(&text, &file_name).ok()?;
    let mut policy_doc = liannu::PolicyDoc::default();
    if let Some(policy_file) = &cfg.policy_file {
        let base = std::path::Path::new(path)
            .parent()
            .unwrap_or(std::path::Path::new("."));
        let full = base.join(policy_file);
        if let Ok(ptext) = std::fs::read_to_string(&full) {
            if let Ok(doc) = serde_json::from_str::<liannu::PolicyDoc>(&ptext) {
                policy_doc = doc;
            }
        }
    }
    Some((cfg, policy_doc))
}

/// 协议核输出 → LSP 消息。
fn send_outputs(connection: &Connection, out: &[Output]) {
    for o in out {
        match o {
            Output::PublishDiagnostics {
                uri,
                version,
                diagnostics,
            } => {
                let params = liannu_lsp::features::publish_params(
                    uri,
                    version.unwrap_or(0),
                    diagnostics.clone(),
                );
                // didClose 清空不带 version（协议：version 可缺省）。
                let mut params = params;
                if version.is_none() {
                    params.version = None;
                }
                let _ = connection
                    .sender
                    .send(Message::Notification(Notification::new(
                        "textDocument/publishDiagnostics".to_string(),
                        serde_json::to_value(params)
                            .expect("diagnostics serialization cannot fail"),
                    )));
            }
            Output::ShowMessage { level, message } => {
                let _ = connection
                    .sender
                    .send(Message::Notification(Notification::new(
                        "window/showMessage".to_string(),
                        serde_json::json!({ "type": level, "message": message }),
                    )));
            }
        }
    }
}
