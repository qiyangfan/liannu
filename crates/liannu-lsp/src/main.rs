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

use liannu_lsp::config::WorkspaceConfig;
use liannu_lsp::{config, Core, Output};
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
    let (id, init_params) = match connection.initialize_start() {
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
    // initialize 里就探测（首窗诊断即吃方言路径规则/默认方言，不等首个请求）。
    let mut config_path = workspace_config_path(&init_params);
    if let Some(path) = &config_path {
        match read_config(path) {
            Ok((cfg, policy_doc)) => core.set_config(cfg, policy_doc),
            Err(e) => {
                // 配置坏了不静默回退：给出可见告警，保持默认（无配置）判定面。
                send_outputs(
                    &connection,
                    &[Output::ShowMessage {
                        level: 2,
                        message: format!("liannu-lsp: {e}"),
                    }],
                );
            }
        }
    }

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
                        // 配置文件保存 → 重载配置 → 全部重诊；改坏了给出可见告警，
                        // 判定面保持上一次成功的配置。
                        if let Some(path) = &config_path {
                            match read_config(path) {
                                Ok((cfg, policy_doc)) => {
                                    core.set_config(cfg, policy_doc);
                                    let out = core.flush_all();
                                    send_outputs(&connection, &out);
                                }
                                Err(e) => send_outputs(
                                    &connection,
                                    &[Output::ShowMessage {
                                        level: 2,
                                        message: format!("liannu-lsp: {e}"),
                                    }],
                                ),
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
            // initialize 未给出 workspace 信息的客户端：首次带 workspace 参数的
            // 请求里补探测配置路径。
            if config_path.is_none() {
                if let Some(path) = workspace_config_path(&req.params) {
                    *config_path = Some(path.clone());
                    match read_config(&path) {
                        Ok((cfg, policy_doc)) => {
                            core.set_config(cfg, policy_doc);
                            let out = core.flush_all();
                            send_outputs(connection, &out);
                        }
                        Err(e) => send_outputs(
                            connection,
                            &[Output::ShowMessage {
                                level: 2,
                                message: format!("liannu-lsp: {e}"),
                            }],
                        ),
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

/// 从 initialize（或请求）参数里取 workspace 根并探测配置文件路径
/// （`.liannu.yaml` 优先，其次 `.liannu.json`）。
fn workspace_config_path(params: &serde_json::Value) -> Option<String> {
    let root = params
        .pointer("/workspaceFolders/0/uri")
        .and_then(|v| v.as_str())
        .or_else(|| params.pointer("/rootUri").and_then(|v| v.as_str()))?;
    // LSP uri 按 RFC 3986 编码；非 ASCII 路径不解码就探测不到配置文件。
    let base = liannu_lsp::position::percent_decode(root.strip_prefix("file://").unwrap_or(root));
    let yaml = format!("{base}/.liannu.yaml");
    if std::path::Path::new(&yaml).exists() {
        return Some(yaml);
    }
    let json = format!("{base}/.liannu.json");
    std::path::Path::new(&json).exists().then_some(json)
}

/// 读配置文件：.liannu.yaml（规格主形态）或 .liannu.json（CLI 既有形态）；
/// 策略文件按 config 里的 policy_file 路径读取（相对配置文件所在目录）。
/// 失败返回 Err（宿主给可见告警）——安全策略装载失败静默回默认是 fail-open。
fn read_config(path: &str) -> Result<(WorkspaceConfig, liannu::PolicyDoc), String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("cannot read config {path}: {e}"))?;
    let file_name = std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cfg = config::parse(&text, &file_name)?;
    let mut policy_doc = liannu::PolicyDoc::default();
    if let Some(policy_file) = &cfg.policy_file {
        let base = std::path::Path::new(path)
            .parent()
            .unwrap_or(std::path::Path::new("."));
        let full = base.join(policy_file);
        let ptext = std::fs::read_to_string(&full)
            .map_err(|e| format!("cannot read policy file {}: {e}", full.display()))?;
        // 装载面走内核统一入口（重复键拒绝）+ 构造即校验预检：校验链与方言无关，
        // 任选一个登记方言预跑即可。serde 直通会让「serde 能过、Policy::new 必炸」
        // 的文档进入协议核（policy_for 曾经 expect 兜底 → 坏策略文件崩溃整个 LSP），
        // 重复键则被 last-wins 静默吞掉——两个方向都违反 fail-closed（红线 2）。
        let doc = liannu::PolicyDoc::from_json(&ptext)
            .map_err(|e| format!("policy file {} is invalid: {e}", full.display()))?;
        liannu::Policy::new(doc.clone(), liannu::Dialect::Postgres)
            .map_err(|e| format!("policy file {} is invalid: {e}", full.display()))?;
        policy_doc = doc;
    }
    Ok((cfg, policy_doc))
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
