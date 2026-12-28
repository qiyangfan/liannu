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
    let exit_code = run(connection);
    // 收口：run 返回即 Connection 已 drop，join IO 线程防僵尸（rust-analyzer #22521）。
    if let Err(e) = io_threads.join() {
        eprintln!("liannu-lsp: io thread panic on exit: {e:?}");
        std::process::exit(1);
    }
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}

/// 单主循环：初始化 → 消息分发（通知进核、请求经核回响应）→ 防抖 flush →
/// shutdown/exit 干净退出；管道断裂（client 消失）显式退出。返回即连接已关闭。
fn run(connection: Connection) -> i32 {
    let (id, init_params) = match connection.initialize_start() {
        Ok(p) => p,
        Err(_) => return 0,
    };
    let initialize_result = liannu_lsp::server_capabilities();
    if connection.initialize_finish(id, initialize_result).is_err() {
        // 客户端在握手窗口断开：进程随宿主消失。
        return 0;
    }

    let mut core = Core::new();
    // 防抖时限：Some(到期时刻) 表示有待算文档。
    let mut deadline: Option<Instant> = None;
    // 保存客户端工作区列表；每个 didOpen 按文档 URI 选根并发现最近配置链。
    let mut workspace_params = init_params.clone();

    loop {
        // 有待算文档：按剩余时限等待；否则无限等。
        let timeout = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        let received = match timeout {
            Some(t) => match connection.receiver.recv_timeout(t) {
                Ok(m) => Some(m),
                Err(e) if e.is_timeout() => None, // 防抖到期
                Err(_) => return 0,               // 通道关闭（死接收者）：显式退出而非裸 panic
            },
            None => match connection.receiver.recv() {
                Ok(m) => Some(m),
                Err(_) => return 0, // 管道断裂（client 消失）：显式退出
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
                        return 0;
                    }
                    Ok(false) => {}
                    Err(_) => return 1, // shutdown 后未收到有效 exit。
                }
                let resp = handle_request(&mut core, &mut workspace_params, &req, &connection);
                let _ = connection.sender.send(Message::Response(resp));
            }
            Message::Notification(n) => {
                match n.method.as_str() {
                    "exit" => return 1, // 未经 shutdown 的 exit 是协议失败。
                    "textDocument/didOpen" => {
                        if let Some(uri) = n
                            .params
                            .pointer("/textDocument/uri")
                            .and_then(|v| v.as_str())
                        {
                            match read_document_config(&workspace_params, uri) {
                                Ok((cfg, policy_doc)) => {
                                    core.set_document_config(uri, cfg, policy_doc);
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
                        // 配置文件保存 → 各文档重读自己的配置链；坏配置保留该文档
                        // 上一次成功的设置。
                        for uri in core.open_document_uris() {
                            match read_document_config(&workspace_params, &uri) {
                                Ok((cfg, policy_doc)) => {
                                    core.set_document_config(&uri, cfg, policy_doc);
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
                        let out = core.flush_all();
                        send_outputs(&connection, &out);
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

/// 初始化请求处理：路由进协议核，并兼容延后提供的工作区根。
fn handle_request(
    core: &mut Core,
    workspace_params: &mut serde_json::Value,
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
            // 兼容 initialize 未给 workspace 信息、后续请求才补充根目录的客户端。
            if workspace_roots(workspace_params).is_empty()
                && !workspace_roots(&req.params).is_empty()
            {
                *workspace_params = req.params.clone();
                for uri in core.open_document_uris() {
                    match read_document_config(workspace_params, &uri) {
                        Ok((cfg, policy_doc)) => {
                            core.set_document_config(&uri, cfg, policy_doc);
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
                let out = core.flush_all();
                send_outputs(connection, &out);
            }
            match core.request(&req.method, &req.params) {
                Ok(result) => Response::new_ok(req.id.clone(), result),
                Err(e) => Response::new_err(req.id.clone(), e.code, e.message),
            }
        }
    }
}

/// 从 LSP 初始化参数读取全部本地工作区根；旧客户端的 rootUri 作为单根回退。
fn workspace_roots(params: &serde_json::Value) -> Vec<std::path::PathBuf> {
    let mut roots: Vec<_> = params
        .get("workspaceFolders")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|folder| folder.get("uri").and_then(serde_json::Value::as_str))
        .filter_map(file_uri_path)
        .map(normalize_path)
        .collect();
    if roots.is_empty() {
        if let Some(root) = params
            .get("rootUri")
            .and_then(serde_json::Value::as_str)
            .and_then(file_uri_path)
        {
            roots.push(normalize_path(root));
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

fn file_uri_path(uri: &str) -> Option<std::path::PathBuf> {
    let encoded = uri.strip_prefix("file://")?;
    let decoded = liannu_lsp::position::percent_decode(encoded);
    let path = std::path::PathBuf::from(decoded);
    path.is_absolute().then_some(path)
}

fn normalize_path(path: std::path::PathBuf) -> std::path::PathBuf {
    path.canonicalize().unwrap_or(path)
}

fn cap_workspace_root_at_home(
    root: std::path::PathBuf,
    document_dir: &std::path::Path,
    home: &std::path::Path,
) -> std::path::PathBuf {
    if document_dir.starts_with(home) && home.starts_with(&root) {
        home.to_path_buf()
    } else {
        root
    }
}

/// 选出包含文档的最深工作区根，避免多个 workspaceFolders 时总用列表第一项。
fn workspace_root_for_document(
    params: &serde_json::Value,
    document_uri: &str,
) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let document = file_uri_path(document_uri)?;
    let directory = normalize_path(document.parent()?.to_path_buf());
    workspace_roots(params)
        .into_iter()
        .filter(|root| directory.starts_with(root))
        .max_by_key(|root| root.components().count())
        .map(|root| {
            let bounded = std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .map(normalize_path)
                .map(|home| cap_workspace_root_at_home(root.clone(), &directory, &home))
                .unwrap_or(root);
            (bounded, directory)
        })
}

fn config_file_for_dir(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let yaml = dir.join(".liannu.yaml");
    if yaml.is_file() {
        return Some(yaml);
    }
    let json = dir.join(".liannu.json");
    json.is_file().then_some(json)
}

/// 按文档所在目录向上发现配置，到其工作区根为止，并按 009 规则由远到近合并。
fn read_document_config(
    params: &serde_json::Value,
    document_uri: &str,
) -> Result<(WorkspaceConfig, liannu::PolicyDoc), String> {
    let Some((root, mut dir)) = workspace_root_for_document(params, document_uri) else {
        return Ok((WorkspaceConfig::default(), liannu::PolicyDoc::default()));
    };
    let mut files = Vec::new();
    loop {
        if let Some(path) = config_file_for_dir(&dir) {
            files.push(path);
        }
        if dir == root {
            break;
        }
        let Some(parent) = dir.parent() else {
            break;
        };
        dir = parent.to_path_buf();
    }

    let mut effective = WorkspaceConfig::default();
    let mut policy_doc = liannu::PolicyDoc::default();
    for path in files.into_iter().rev() {
        let path_text = path.to_string_lossy();
        let (layer, layer_policy) = read_config(&path_text)?;
        if layer.policy_file.is_some() {
            policy_doc = layer_policy;
        }
        effective = layer.merged_over(effective);
    }
    Ok((effective, policy_doc))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct TestWorkspace(PathBuf);

    impl TestWorkspace {
        fn new() -> Self {
            static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("liannu-lsp-config-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&path).expect("create test workspace");
            Self(path)
        }
    }

    impl Drop for TestWorkspace {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn file_uri(path: &std::path::Path) -> String {
        format!("file://{}", path.display())
    }

    #[test]
    fn document_config_uses_its_workspace_and_nearest_config_chain() {
        let temp = TestWorkspace::new();
        let first = temp.0.join("first");
        let second = temp.0.join("second");
        let nested = second.join("db");
        std::fs::create_dir_all(&first).expect("create first workspace directory");
        std::fs::create_dir_all(&nested).expect("create nested workspace directory");
        std::fs::write(first.join(".liannu.yaml"), "dialect: mysql\n")
            .expect("write first workspace config");
        std::fs::write(
            second.join(".liannu.yaml"),
            "dialect: postgres\nformat:\n  indent: 4\n",
        )
        .expect("write parent config");
        std::fs::write(nested.join(".liannu.yaml"), "dialect: oracle\n")
            .expect("write nested config");

        let params = serde_json::json!({
            "workspaceFolders": [
                { "uri": file_uri(&first) },
                { "uri": file_uri(&second) },
            ]
        });
        let document_uri = file_uri(&nested.join("query.sql"));
        let (config, _) = read_document_config(&params, &document_uri).expect("document config");

        assert_eq!(config.dialect.as_deref(), Some("oracle"));
        assert_eq!(config.format.and_then(|format| format.indent), Some(4));
    }

    #[test]
    fn config_search_does_not_cross_above_home() {
        let temp = TestWorkspace::new();
        let home = temp.0.join("home");
        let document_dir = home.join("project");
        std::fs::create_dir_all(&document_dir).expect("create document directory");
        let root = normalize_path(temp.0.clone());
        let home = normalize_path(home);
        let document_dir = normalize_path(document_dir);

        assert_eq!(cap_workspace_root_at_home(root, &document_dir, &home), home);
    }
}
