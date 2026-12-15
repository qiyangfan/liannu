//! 诊断管线（协议核的纯计算面）：内核 analyze（判定 + 审核）→ LSP 诊断。
//!
//! - 严重度映射按规格：内核拦截/严重 → 错误；审核警告 → 警告；审核提示 → 信息；
//! - `data` 含规则编号与语句指纹；来源 `liannu`；`codeDescription` 链到规则文档；
//! - 位置来自内核 finding 的 Span（行/列 1 起按字符）经行索引换算为 LSP
//!   （0 起、UTF-16 码元）；审核项内核暂无位置，落 0:0（规格「位置尽力提供」）。

use gen_lsp_types::{
    Code, CodeDescription, Diagnostic, DiagnosticSeverity, Message, PublishDiagnosticsParams, Uri,
};

/// 规则文档链接：仓库内规则框架规格（每码可锚点跳转）。
fn rule_doc_url(code: &str) -> String {
    format!("https://github.com/qiyangfan/liannu/blob/main/openspec/specs/rule-framework/spec.md#{code}")
}

/// 内核 finding/advisory 的投影形态（code 词、级别、message、语句号、位置）。
pub type KernelItem = (
    String,
    &'static str,
    String,
    usize,
    Option<(usize, usize, usize, usize)>,
);

/// 一次诊断计算的输入快照（全部值已解析，纯函数无状态）。
pub struct DiagnosticsInput<'a> {
    pub text: &'a str,
    pub line_index: &'a super::position::LineIndex,
    /// 语句指纹（内核 profile 的 BLAKE3）。
    pub fingerprint: &'a str,
    /// 内核判定 finding（code 词、级别、message、语句号、位置）。
    pub findings: &'a [KernelItem],
    /// 审核结果（规则号、级别、message、语句号、位置——内核暂无位置，恒 None）。
    pub advisories: &'a [KernelItem],
}

/// 把一次 analyze 的结果映射为诊断清单。
pub fn diagnostics_from_analysis(input: &DiagnosticsInput<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (code, severity, message, statement, loc) in input.findings {
        let sev = match *severity {
            "block" | "error" => DiagnosticSeverity::Error,
            _ => DiagnosticSeverity::Warning,
        };
        out.push(build(
            input, code, sev, message, *statement, *loc, "judgment",
        ));
    }
    for (code, level, message, statement, loc) in input.advisories {
        let sev = match *level {
            "error" => DiagnosticSeverity::Error,
            "warning" => DiagnosticSeverity::Warning,
            _ => DiagnosticSeverity::Information,
        };
        out.push(build(
            input, code, sev, message, *statement, *loc, "advisory",
        ));
    }
    out
}

fn build(
    input: &DiagnosticsInput<'_>,
    code: &str,
    severity: DiagnosticSeverity,
    message: &str,
    statement: usize,
    loc: Option<(usize, usize, usize, usize)>,
    family: &str,
) -> Diagnostic {
    let range = loc
        .map(|(l0, o0, l1, o1)| input.line_index.to_range(input.text, (l0, o0), (l1, o1)))
        .unwrap_or(gen_lsp_types::Range {
            start: gen_lsp_types::Position {
                line: 0,
                character: 0,
            },
            end: gen_lsp_types::Position {
                line: 0,
                character: 0,
            },
        });
    Diagnostic::new(
        range,
        Some(severity),
        Some(Code::String(code.to_string())),
        Some(CodeDescription {
            href: Uri(rule_doc_url(code)),
        }),
        Some("liannu".to_string()),
        Message::String(format!("{message} ({family}, statement {statement})")),
        None,
        None,
        Some(serde_json::json!({
            "rule": code,
            "statement_fingerprint": input.fingerprint,
        })),
    )
}

/// publishDiagnostics 参数（version 恒带——过期禁绝的服务端保证）。
pub fn publish_params(
    uri: &str,
    version: i32,
    diagnostics: Vec<Diagnostic>,
) -> PublishDiagnosticsParams {
    PublishDiagnosticsParams {
        uri: Uri(uri.to_string()),
        diagnostics,
        version: Some(version),
    }
}
