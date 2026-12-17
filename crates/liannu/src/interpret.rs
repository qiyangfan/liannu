//! 语义解释报告（ADR-0018；018 迁移）：把一次 `analyze` 的结果汇成说明。
//!
//! 四种输出：文字（终端）、JSON（规范形态）、Markdown（工单与评审）、Mermaid（单图）。
//! 公开操作名为 `interpret`（018：旧名 `explain` 让位给查询计划分析）；契约版本
//! `interpretation/1`。解释里不出现「可能」「大概」：说不清的地方直接写「未解析」及原因（含糊词门禁）。

use serde::Serialize;

use crate::Analysis;

impl crate::report::Severity {
    /// 文字输出的级别词。
    pub fn severity_word(self) -> &'static str {
        match self {
            crate::report::Severity::Block => "block",
            crate::report::Severity::Error => "error",
        }
    }
}

/// 解释报告的 JSON 形态（规范形态；问题项是瘦身形态：编号、级别、参数、位置标识）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct InterpretationReport {
    pub contract_version: &'static str,
    /// 结论与原因（判定报告的瘦身形态）。
    pub verdict: crate::report::Verdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<crate::report::Code>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// 安全问题项（瘦身：码 + 级别 + 参数 + 位置标识）。
    pub findings: Vec<SlimFinding>,
    /// 语义问题项（编号 + 级别 + 参数）。
    pub semantic: Vec<SlimSemantic>,
    /// 画像摘要（评分与主要指标）。
    pub profile_summary: ProfileSummary,
    /// 血缘（Mermaid 图）。
    pub lineage_mermaid: String,
    /// 未解析的引用（含糊词门禁：只写「未解析」及原因）。
    pub unresolved: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SlimFinding {
    pub code: crate::report::Code,
    pub severity: crate::report::Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::report::Span>,
    pub params: crate::report::Params,
}

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SlimSemantic {
    pub rule: &'static str,
    pub severity: crate::semantic::SemanticSeverity,
    pub params: crate::report::Params,
}

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct ProfileSummary {
    pub complexity_score: i64,
    pub complexity_band: String,
    pub tables: i64,
    pub joins: i64,
    pub max_in_list_length: i64,
    pub fingerprint: String,
}

/// 从 analyze 结果汇成解释报告（018：公开名从 `explain` 迁为 `interpret`）。
pub fn interpret(analysis: &Analysis) -> InterpretationReport {
    let report = &analysis.report;
    let unresolved = report
        .resolved
        .as_ref()
        .map(|section| {
            section
                .columns
                .iter()
                .filter(|c| {
                    matches!(
                        c.status,
                        crate::resolve::ResolveStatus::NotFound
                            | crate::resolve::ResolveStatus::CatalogMissing
                    )
                })
                .map(|c| {
                    format!(
                        "{} (scope {}): {}",
                        c.text,
                        c.scope,
                        match c.status {
                            crate::resolve::ResolveStatus::NotFound => "unresolved: not found",
                            crate::resolve::ResolveStatus::CatalogMissing => {
                                "unresolved: catalog missing or incomplete"
                            }
                            _ => "unresolved",
                        }
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    InterpretationReport {
        contract_version: "interpretation/1",
        verdict: report.verdict,
        code: report.code,
        reason: Some(report.reason.clone()).filter(|r| !r.is_empty()),
        findings: report
            .findings
            .iter()
            .map(|f| SlimFinding {
                code: f.code,
                severity: f.severity,
                location: f.location,
                params: f.params.clone(),
            })
            .collect(),
        semantic: analysis
            .semantic
            .iter()
            .map(|s| SlimSemantic {
                rule: s.rule,
                severity: s.severity,
                params: s.params.clone(),
            })
            .collect(),
        profile_summary: ProfileSummary {
            complexity_score: analysis.profile.complexity_score,
            complexity_band: analysis.profile.complexity_band.to_string(),
            tables: analysis.profile.metrics.tables,
            joins: analysis.profile.metrics.joins,
            max_in_list_length: analysis.profile.metrics.max_in_list_length,
            fingerprint: analysis.profile.fingerprint.hash.clone(),
        },
        lineage_mermaid: analysis.lineage.mermaid.clone(),
        unresolved,
    }
}

/// 文字输出（终端形态；英文；中文文案目录在 009 交付）。
pub fn render_text(report: &InterpretationReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("verdict: {}\n", report.verdict_json()));
    if let Some(reason) = &report.reason {
        out.push_str(&format!("reason: {reason}\n"));
    }
    for f in &report.findings {
        out.push_str(&format!(
            "- [{}] {}\n",
            f.severity.severity_word(),
            f.code.word()
        ));
        if let Some(loc) = &f.location {
            out.push_str(&format!(
                "  at line {} col {}\n",
                loc.start.line, loc.start.column
            ));
        }
    }
    for s in &report.semantic {
        out.push_str(&format!("- ({}) {}\n", s.severity.word(), s.rule));
    }
    out.push_str(&format!(
        "complexity: {} ({})\n",
        report.profile_summary.complexity_score, report.profile_summary.complexity_band
    ));
    if !report.unresolved.is_empty() {
        out.push_str("unresolved references:\n");
        for u in &report.unresolved {
            out.push_str(&format!("- {u}\n"));
        }
    }
    out.push_str(&report.lineage_mermaid);
    out
}

impl InterpretationReport {
    fn verdict_json(&self) -> &'static str {
        self.verdict.word()
    }
}

/// Markdown 输出（贴进工单与评审）。
pub fn render_markdown(report: &InterpretationReport) -> String {
    let mut out = String::from("# liannu interpret\n\n");
    out.push_str(&format!("- verdict: **{}**\n", report.verdict_json()));
    if let Some(reason) = &report.reason {
        out.push_str(&format!("- reason: `{reason}`\n"));
    }
    out.push_str(&format!(
        "- complexity: {} ({})\n\n",
        report.profile_summary.complexity_score, report.profile_summary.complexity_band
    ));
    if !report.findings.is_empty() {
        out.push_str("## findings\n\n");
        for f in &report.findings {
            // params 用规范 JSON（BTreeMap 键序）；Debug 形态会把内部枚举泄进工单文本
            let params = serde_json::to_string(&f.params).unwrap_or_default();
            out.push_str(&format!(
                "- {} ({}): {}\n",
                f.code.word(),
                f.severity.severity_word(),
                params
            ));
        }
        out.push('\n');
    }
    if !report.semantic.is_empty() {
        out.push_str("## semantic\n\n");
        for s in &report.semantic {
            let params = serde_json::to_string(&s.params).unwrap_or_default();
            out.push_str(&format!(
                "- {} ({}): {}\n",
                s.rule,
                s.severity.word(),
                params
            ));
        }
        out.push('\n');
    }
    if !report.unresolved.is_empty() {
        out.push_str("## unresolved\n\n");
        for u in &report.unresolved {
            out.push_str(&format!("- {u}\n"));
        }
        out.push('\n');
    }
    out.push_str("## lineage\n\n```mermaid\n");
    out.push_str(&report.lineage_mermaid);
    out.push_str("```\n");
    out
}
