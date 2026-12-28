//! 坏策略文件的 LSP 行为（修复 2026-12-27 评审 P1-2）：策略文档能过 serde、
//! `Policy::new` 必炸的形态（坏 selector、空成员）进入协议核后 SHALL 降级为
//! 错误诊断，SHALL NOT panic 崩溃整个语言服务器；文档级重复键由内核
//! `PolicyDoc::from_json` 拒绝（bin 装载面唯一入口），SHALL NOT 被 last-wins 吞掉。

use liannu_lsp::{Core, Output};

/// 打开一份首行声明 postgres 的文档并触发诊断，返回核的全部输出。
fn diagnostics_after_open_with_policy(doc: &str) -> Vec<Output> {
    let mut core = Core::new();
    core.set_config(
        liannu_lsp::config::WorkspaceConfig::default(),
        serde_json::from_str(doc).expect("test doc is serde-valid by construction"),
    );
    let open: serde_json::Value = serde_json::from_str(
        r#"{"textDocument":{"uri":"file:///a.sql","languageId":"sql","version":1,"text":"-- liannu:dialect=postgres\nSELECT pg_sleep(1)"}}"#,
    )
    .expect("json");
    let mut out = core.notify("textDocument/didOpen", &open);
    out.extend(core.flush());
    out
}

/// Diagnostic.message 在 gen-lsp-types 0.11 是 String/MarkupContent 双形态枚举。
fn diagnostic_text(d: &gen_lsp_types::Diagnostic) -> String {
    match &d.message {
        gen_lsp_types::Message::String(s) => s.clone(),
        gen_lsp_types::Message::MarkupContent(m) => m.value.clone(),
    }
}

fn assert_degrades_to_error_diagnostic(doc: &str, label: &str) {
    let out = diagnostics_after_open_with_policy(doc);
    // 生产路径上 bin 装载面预检保证坏文档进不了 set_config（保持上次好配置）；
    // 这里钉的是协议核对直接塞入坏文档（pub API 误用）的兜底：不判定、给可见
    // 错误诊断、进程与后续请求都活着。
    let bad = out.iter().any(|o| match o {
        Output::PublishDiagnostics { diagnostics, .. } => diagnostics
            .iter()
            .any(|d| diagnostic_text(d).contains("config policy is invalid")),
        _ => false,
    });
    assert!(
        bad,
        "{label}: expected an error diagnostic for the invalid policy"
    );
    let judged = out.iter().any(|o| match o {
        Output::PublishDiagnostics { diagnostics, .. } => diagnostics
            .iter()
            .any(|d| diagnostic_text(d).contains("pg_sleep")),
        _ => false,
    });
    assert!(
        !judged,
        "{label}: judgment SHALL NOT run on an unbuildable policy (no silent default)"
    );
    // 存活：后续请求正常返回错误码而不是 panic。
    let mut core = Core::new();
    core.set_config(
        liannu_lsp::config::WorkspaceConfig::default(),
        serde_json::from_str(doc).expect("test doc is serde-valid by construction"),
    );
    let p: serde_json::Value = serde_json::from_str(
        r#"{"textDocument":{"uri":"file:///a.sql"},"position":{"line":1,"character":8}}"#,
    )
    .expect("json");
    let _ = core.request("textDocument/hover", &p);
}

#[test]
fn invalid_column_selector_degrades_to_error_diagnostic() {
    // 列模式含两个通配符：serde 能过，Policy::new（构造即校验）必拒。
    assert_degrades_to_error_diagnostic(
        r#"{"column_rules":[{"select":{"kind":"column_pattern","pattern":"*_*_phone"},"action":{"kind":"omit"}}]}"#,
        "bad selector",
    );
}

#[test]
fn empty_function_list_member_degrades_to_error_diagnostic() {
    // 空成员：validate_doc 拒绝。
    assert_degrades_to_error_diagnostic(
        r#"{"forbidden_functions":["pg_sleep",""]}"#,
        "empty member",
    );
}

#[test]
fn duplicate_policy_key_is_rejected_at_the_loading_entry() {
    // bin 装载面（read_config）统一走 PolicyDoc::from_json：文档级重复键在此
    // 拒绝，不进判定面。
    let err = liannu::PolicyDoc::from_json(
        r#"{"forbidden_functions":["a"],"forbidden_functions":["b"]}"#,
    )
    .expect_err("duplicate key must be rejected");
    assert!(
        err.message.contains("duplicate JSON object key"),
        "unexpected error: {err}"
    );
}
