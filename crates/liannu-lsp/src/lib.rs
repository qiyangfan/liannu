//! liannu 语言服务器（015）：**纯协议核**。
//!
//! 分层纪律（ADR-0075）：本 crate 的 lib 是纯函数核——消息序列进、消息序列出，
//! 无时钟、无线程、无 IO、无随机数；wasm32 可编译是纯性的机器证明（CI 门禁）。
//! stdio 传输是 bin 侧薄层（`lsp-server`），桌面与网页宿主共享同一份协议核。
//!
//! 时序策略（防抖 200ms）在宿主侧：核只提供「应用状态变化」与「flush 计算」
//! 两个纯入口；同一段消息序列 + 相同的 flush 时机，桌面与回放输出逐字节一致。
//!
//! 方言确定顺序（规格原文）：文档首行 `-- liannu:dialect=` 声明 → 配置文件
//! 路径规则 → 文档语言标识 → 配置默认方言；都定不了只发「未配置方言」诊断。

pub mod config;
pub mod doc;
pub mod features;
pub mod lex;
pub mod position;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use gen_lsp_types::{
    Code, CodeAction, CodeActionKind, CodeActionResponse, Contents, Diagnostic, DiagnosticSeverity,
    DocumentSymbol, DocumentSymbolResponse, InlayHint, InlayHintKind, Label, MarkupContent,
    MarkupKind, Message, SemanticToken, SemanticTokens, TextEdit, Uri,
};
use liannu::advisory::{AdvisoryLevel, FixCategory};
use liannu::dialect::Dialect;
use liannu::parser_for;
use liannu::profile::ComplexityBand;
use liannu::{
    Engine, EngineOptions, FormatOptions as KernelFormatOptions, FunctionCategory, Policy,
    PolicyDoc,
};

use crate::config::WorkspaceConfig;
use crate::doc::{line_col_to_byte, DocumentStore};
use crate::position::LineIndex;

/// 服务器能力声明（initialize 响应；bin 与回放测试共用，避免双份漂移）。
pub fn server_capabilities() -> serde_json::Value {
    serde_json::json!({
        "capabilities": {
            "textDocumentSync": {
                "openClose": true,
                "change": 2, // incremental
            },
            "completionProvider": { "resolveProvider": false },
            "hoverProvider": true,
            "codeActionProvider": true,
            "documentFormattingProvider": true,
            "documentRangeFormattingProvider": true,
            "documentSymbolProvider": true,
            "semanticTokensProvider": {
                "legend": {
                    "tokenTypes": lex::TOKEN_TYPES,
                    "tokenModifiers": [],
                },
                "full": true,
            },
            "inlayHintProvider": { "resolveProvider": false },
        },
        "serverInfo": { "name": "liannu-lsp", "version": liannu::ENGINE_VERSION },
    })
}

/// 协议核输出：宿主原样转成 LSP 消息（确定性序列化）。
#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    /// publishDiagnostics（version 恒带；didClose 的清空 = 空数组 + version None）。
    PublishDiagnostics {
        uri: String,
        version: Option<i32>,
        diagnostics: Vec<gen_lsp_types::Diagnostic>,
    },
    /// showMessage（内部错误等，宿主决定呈现级别）。
    ShowMessage { level: u32, message: String },
}

/// 请求处理失败（协议层错误）。
#[derive(Debug, Clone, PartialEq)]
pub struct RequestError {
    pub code: i32,
    pub message: String,
}

impl RequestError {
    fn internal(message: String) -> Self {
        Self {
            code: -32603,
            message,
        }
    }
}

/// 协议核。
pub struct Core {
    docs: DocumentStore,
    /// uri → 语言标识（didOpen 时记下；方言确定顺序第 3 位）。
    language_ids: BTreeMap<String, String>,
    /// URI → 按该文档目录级联合并后的配置与策略。
    document_configs: BTreeMap<String, (WorkspaceConfig, PolicyDoc)>,
    config: WorkspaceConfig,
    policy_doc: PolicyDoc,
    /// 脏文档（flush 时重算诊断并清空）。
    dirty: BTreeSet<String>,
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

impl Core {
    pub fn new() -> Self {
        Self {
            docs: DocumentStore::default(),
            language_ids: BTreeMap::new(),
            document_configs: BTreeMap::new(),
            config: WorkspaceConfig::default(),
            policy_doc: PolicyDoc::default(),
            dirty: BTreeSet::new(),
        }
    }

    /// 设置没有文档级配置时使用的回退配置；全部打开文档随后重诊。
    pub fn set_config(&mut self, config: WorkspaceConfig, policy_doc: PolicyDoc) {
        self.config = config;
        self.policy_doc = policy_doc;
        let uris: Vec<String> = self.docs.uris();
        for uri in uris {
            self.dirty.insert(uri);
        }
    }

    /// 设置单个文档的有效配置；宿主负责按文档路径完成发现与级联合并。
    pub fn set_document_config(
        &mut self,
        uri: &str,
        config: WorkspaceConfig,
        policy_doc: PolicyDoc,
    ) {
        self.document_configs
            .insert(uri.to_string(), (config, policy_doc));
        if self.docs.get(uri).is_some() {
            self.dirty.insert(uri.to_string());
        }
    }

    /// 当前打开文档 URI，用于宿主在配置文件变更后重新解析各自的配置链。
    pub fn open_document_uris(&self) -> Vec<String> {
        self.docs.uris()
    }

    /// 文本协议通知（无响应）。返回要下发的输出（didClose 清空诊断等）。
    pub fn notify(&mut self, method: &str, params: &serde_json::Value) -> Vec<Output> {
        match method {
            "textDocument/didOpen" => {
                let Some(uri) = params.pointer("/textDocument/uri").and_then(|v| v.as_str()) else {
                    return vec![];
                };
                let version = params
                    .pointer("/textDocument/version")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let text = params
                    .pointer("/textDocument/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let language_id = params
                    .pointer("/textDocument/languageId")
                    .and_then(|v| v.as_str())
                    .unwrap_or("sql");
                self.docs.open(uri, version, text.to_string());
                self.language_ids
                    .insert(uri.to_string(), language_id.to_string());
                self.dirty.insert(uri.to_string());
                vec![]
            }
            "textDocument/didChange" => {
                let Some(uri) = params.pointer("/textDocument/uri").and_then(|v| v.as_str()) else {
                    return vec![];
                };
                let version = params
                    .pointer("/textDocument/version")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let changes: Vec<doc::Change> = params
                    .pointer("/contentChanges")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|c| {
                                let text = c
                                    .get("text")
                                    .and_then(|t| t.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let range = c.get("range").and_then(|r| {
                                    let sl =
                                        r.pointer("/start/line").and_then(|v| v.as_u64())? as u32;
                                    let sc =
                                        r.pointer("/start/character").and_then(|v| v.as_u64())?
                                            as u32;
                                    let el =
                                        r.pointer("/end/line").and_then(|v| v.as_u64())? as u32;
                                    let ec = r.pointer("/end/character").and_then(|v| v.as_u64())?
                                        as u32;
                                    Some((sl, sc, el, ec))
                                });
                                (range, text)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if self.docs.change(uri, version, changes.as_slice()).is_err() {
                    // 应用失败：状态不能撒谎；文档保持客户端上次成功同步的文本，
                    // 请宿主转告用户重新打开（增量序列失步只能由 didOpen 重置）。
                    return vec![Output::ShowMessage {
                        level: 2,
                        message:
                            "liannu-lsp: could not apply incremental change; reopen the document."
                                .to_string(),
                    }];
                }
                self.dirty.insert(uri.to_string());
                vec![]
            }
            "textDocument/didClose" => {
                let Some(uri) = params.pointer("/textDocument/uri").and_then(|v| v.as_str()) else {
                    return vec![];
                };
                self.docs.close(uri);
                self.language_ids.remove(uri);
                self.document_configs.remove(uri);
                self.dirty.remove(uri);
                // 清空必须显式推空数组（协议替换语义）。
                vec![Output::PublishDiagnostics {
                    uri: uri.to_string(),
                    version: None,
                    diagnostics: vec![],
                }]
            }
            _ => vec![],
        }
    }

    /// flush：对全部脏文档重算诊断（dirty 清空）。宿主在防抖窗口到期后调用。
    pub fn flush(&mut self) -> Vec<Output> {
        let uris: Vec<String> = self.dirty.iter().cloned().collect();
        self.dirty.clear();
        let mut out = Vec::new();
        for uri in uris {
            let Some((version, text)) = self.docs.get(&uri) else {
                continue;
            };
            let text = text.to_string();
            let diagnostics = match self.dialect_for(&uri) {
                Ok(dialect) => self.compute_diagnostics(&uri, dialect, &text),
                Err(message) => vec![unconfigured_diagnostic(&message)],
            };
            out.push(Output::PublishDiagnostics {
                uri: uri.clone(),
                version: Some(version),
                diagnostics,
            });
        }
        out
    }

    /// flush 全部打开文档（配置变化后重诊）。
    pub fn flush_all(&mut self) -> Vec<Output> {
        for uri in self.docs.uris() {
            self.dirty.insert(uri);
        }
        self.flush()
    }

    /// 方言确定顺序（规格原文）。Err = 「未配置方言」的原因文案。
    pub fn dialect_for(&self, uri: &str) -> Result<Dialect, String> {
        // 1. 首行声明 `-- liannu:dialect=`
        if let Some((_, text)) = self.docs.get(uri) {
            if let Some(declared) = Dialect::from_first_line(text) {
                return declared.map_err(|name| {
                    format!("first-line declaration names unknown dialect `{name}`")
                });
            }
        }
        // 2. 配置路径规则（最长前缀）。uri 先过 percent-decode——VS Code 对
        // 非 ASCII 路径发编码形态，配置作者写的是解码后的明文路径。
        let path = position::percent_decode(uri.strip_prefix("file://").unwrap_or(uri));
        let config = self.config_for(uri);
        if let Some(d) = config.dialect_for_path(path.as_str()) {
            return Dialect::from_name(&d)
                .ok_or_else(|| format!("config rule names unknown dialect `{d}`"));
        }
        // 3. 语言标识（登记过的方言名；通用 `sql` 不对应任何方言，落到下一条）。
        if let Some(lang) = self.language_ids.get(uri) {
            if !lang.eq_ignore_ascii_case("sql") {
                if let Some(d) = Dialect::from_name(lang) {
                    return Ok(d);
                }
            }
        }
        // 4. 配置默认方言。
        if let Some(d) = &config.dialect {
            return Dialect::from_name(d)
                .ok_or_else(|| format!("config default names unknown dialect `{d}`"));
        }
        Err("no dialect configured (no first-line declaration, path rule, language id match, or config default)".to_string())
    }

    /// 配置策略构造。装载面（bin read_config）已做同一条校验链预检，正常路径
    /// 恒 Ok；仍返回 Result 而不 expect——协议核不得假设调用方先校验过
    /// （set_config 是 pub API，宿主可能直接塞入未校验文档）。
    fn config_for(&self, uri: &str) -> &WorkspaceConfig {
        self.document_configs
            .get(uri)
            .map(|(config, _)| config)
            .unwrap_or(&self.config)
    }

    fn policy_for(&self, uri: &str, dialect: Dialect) -> Result<Policy, String> {
        let policy_doc = self
            .document_configs
            .get(uri)
            .map(|(_, policy_doc)| policy_doc)
            .unwrap_or(&self.policy_doc);
        Policy::new(policy_doc.clone(), dialect)
            .map_err(|e| format!("config policy is invalid: {e}"))
    }

    /// 诊断计算（纯函数：给定方言与文本，结果确定）。
    fn compute_diagnostics(
        &self,
        uri: &str,
        dialect: Dialect,
        text: &str,
    ) -> Vec<gen_lsp_types::Diagnostic> {
        let engine = match Engine::new(dialect, EngineOptions::default()) {
            Ok(e) => e,
            Err(e) => {
                return vec![unconfigured_diagnostic(&format!("engine init failed: {e}"))];
            }
        };
        let policy = match self.policy_for(uri, dialect) {
            Ok(p) => p,
            Err(msg) => return vec![unconfigured_diagnostic(&msg)],
        };
        let analysis = engine.analyze(text, &policy, None);
        let line_index = LineIndex::new(text);
        let fingerprint = analysis.profile.fingerprint.hash.clone();
        let findings: Vec<_> = analysis
            .report
            .findings
            .iter()
            .map(|f| {
                (
                    f.code.word().to_string(),
                    f.severity.word(),
                    f.message.clone(),
                    f.statement,
                    f.location
                        .as_ref()
                        .map(|l| (l.start.line, l.start.offset, l.end.line, l.end.offset)),
                )
            })
            .collect();
        let advisories: Vec<_> = analysis
            .advisory
            .advisories
            .iter()
            .map(|a| {
                let level = match a.level {
                    AdvisoryLevel::Error => "error",
                    AdvisoryLevel::Warning => "warning",
                    AdvisoryLevel::Hint => "hint",
                };
                (
                    a.rule.to_string(),
                    level,
                    a.message.clone(),
                    a.statement,
                    None,
                )
            })
            .collect();
        let input = features::DiagnosticsInput {
            text,
            line_index: &line_index,
            fingerprint: &fingerprint,
            findings: &findings,
            advisories: &advisories,
        };
        let mut diagnostics = features::diagnostics_from_analysis(&input);
        // 被配置停用的审核规则不再呈现（判定结果不受配置停用影响）。
        if let Some(disabled) = self
            .config_for(uri)
            .lint
            .as_ref()
            .and_then(|l| l.disable.as_ref())
        {
            if !disabled.is_empty() {
                diagnostics.retain(|d| match &d.code {
                    Some(Code::String(code)) => !disabled.iter().any(|r| r == code),
                    _ => true,
                });
            }
        }
        diagnostics
    }

    /// 文本请求（返回响应负载或协议错误）。
    pub fn request(
        &mut self,
        method: &str,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        match method {
            "textDocument/formatting" => self.formatting(params),
            "textDocument/rangeFormatting" => self.range_formatting(params),
            "textDocument/completion" => self.completion(params),
            "textDocument/hover" => self.hover(params),
            "textDocument/documentSymbol" => self.document_symbols(params),
            "textDocument/semanticTokens/full" => self.semantic_tokens(params),
            "textDocument/inlayHint" => self.inlay_hints(params),
            "textDocument/codeAction" => self.code_actions(params),
            // 显式计划分析请求（018）：计划只经该入口进来；普通 SQL 文档诊断
            // 不自动获取计划、不连接数据库。
            "liannu/explainPlan" => self.explain_plan(params),
            // 语义解释与血缘（018 VS Code 命令的承载）：从光标所在语句生成
            // interpretation/1 / 血缘输出——薄包装，逻辑全在内核。
            "liannu/interpret" => self.interpret_statement(params),
            "liannu/lineage" => self.lineage_statement(params),
            _ => Err(RequestError {
                code: -32601,
                message: format!("method not supported: {method}"),
            }),
        }
    }

    /// 显式查询计划分析（018）：参数即计划输入信封（方言、格式标识、版本、
    /// 来源类别、内联载荷）；返回与核心库对同一输入逐字节相同的规范计划报告。
    /// 载荷畸形/格式不识别返回 status=ERROR 的报告（协议层成功），不把载荷
    /// 当作 SQL 执行或解释。
    fn explain_plan(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let input: liannu::explain::PlanInput =
            serde_json::from_value(params.clone()).map_err(|e| RequestError {
                code: -32602,
                message: format!("invalid plan input: {e}"),
            })?;
        let report = liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
        serde_json::to_value(&report).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 光标所在语句（字节段；无语句时取整篇）。VS Code 的「解释 SQL /
    /// 查看血缘」按光标定位单条语句。
    fn statement_at(
        &self,
        params: &serde_json::Value,
    ) -> Result<(String, Dialect, String), RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let line = params
            .pointer("/position/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let spans = statement_spans(&text, dialect);
        let span = spans.iter().copied().find(|(start, end)| {
            let start_line = line_of(&text, *start);
            let end_line = line_of(&text, end.saturating_sub(1));
            start_line <= line && line <= end_line
        });
        let segment = match span {
            Some((start, end)) => text[start..end].trim().to_string(),
            None => text.trim().to_string(),
        };
        Ok((uri, dialect, segment))
    }

    /// 语义解释请求（018）：光标语句 → `interpretation/1` JSON。
    fn interpret_statement(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, segment) = self.statement_at(params)?;
        let policy = self
            .policy_for(&uri, dialect)
            .map_err(RequestError::internal)?;
        let engine = Engine::new(dialect, EngineOptions::default())
            .map_err(|e| RequestError::internal(e.to_string()))?;
        let analysis = engine.analyze(&segment, &policy, None);
        let report = liannu::interpret::interpret(&analysis);
        serde_json::to_value(&report).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 血缘请求（018）：光标语句 → 血缘输出 JSON（含 Mermaid）。
    fn lineage_statement(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, segment) = self.statement_at(params)?;
        let policy = self
            .policy_for(&uri, dialect)
            .map_err(RequestError::internal)?;
        let engine = Engine::new(dialect, EngineOptions::default())
            .map_err(|e| RequestError::internal(e.to_string()))?;
        let analysis = engine.analyze(&segment, &policy, None);
        serde_json::to_value(&analysis.lineage).map_err(|e| RequestError::internal(e.to_string()))
    }

    fn doc_text(
        &self,
        params: &serde_json::Value,
    ) -> Result<(String, Dialect, String), RequestError> {
        let uri = params
            .pointer("/textDocument/uri")
            .and_then(|v| v.as_str())
            .ok_or_else(|| RequestError::internal("missing textDocument.uri".into()))?
            .to_string();
        let text = self
            .docs
            .get(&uri)
            .map(|(_, t)| t.to_string())
            .ok_or_else(|| RequestError::internal(format!("document not open: {uri}")))?;
        let dialect = self.dialect_for(&uri).map_err(RequestError::internal)?;
        Ok((uri, dialect, text))
    }

    fn format_options(&self, uri: &str) -> KernelFormatOptions {
        // 配置 `format` 段（009）：未声明的键回落 005 契约默认值；键与取值
        // 都在配置解析时校验过（未知键/未知取值已被拒绝）。
        self.config_for(uri)
            .format
            .as_ref()
            .map(liannu::config::FormatConfig::resolve)
            .unwrap_or_default()
    }

    /// 全文格式化：内核排版器对整篇做语句级处理（拿不准的语句内核原样保留），
    /// 有差异时以单个全文 TextEdit 返回。
    fn formatting(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let options = self.format_options(&uri);
        match liannu::format_sql(&text, dialect, &options) {
            liannu::format::FormatOutcome::Formatted(formatted) => {
                let edit = whole_document_edit(&text, &formatted);
                serde_json::to_value(vec![edit]).map_err(|e| RequestError::internal(e.to_string()))
            }
            liannu::format::FormatOutcome::Passthrough { .. } => Ok(serde_json::json!([])),
        }
    }

    /// 范围格式化：只替换与范围相交的语句段（拿不准的段原样）。
    fn range_formatting(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let start_line = params
            .pointer("/range/start/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let end_line = params
            .pointer("/range/end/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let options = self.format_options(&uri);
        let line_index = LineIndex::new(&text);
        let mut edits = Vec::new();
        for (start, end) in statement_spans(&text, dialect) {
            let sl = line_of(&text, start);
            let el = line_of(&text, end.saturating_sub(1));
            if el < start_line || sl > end_line {
                continue; // 不相交
            }
            let segment = &text[start..end];
            if let liannu::format::FormatOutcome::Formatted(formatted) =
                liannu::format_sql(segment, dialect, &options)
            {
                if formatted != segment {
                    edits.push(TextEdit {
                        range: line_index.to_range(&text, (sl + 1, start), (el + 1, end)),
                        new_text: formatted,
                    });
                }
            }
        }
        serde_json::to_value(edits).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// Completion uses the parser's keyword catalog and replaces the word at the cursor.
    fn completion(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let (_uri, dialect, text) = self.doc_text(params)?;
        let line = params
            .pointer("/position/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let character = params
            .pointer("/position/character")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let offset = line_col_to_byte(&text, line, character)
            .ok_or_else(|| RequestError::internal("position out of range".into()))?;
        let spans = lex::classify(dialect, &text);
        if spans.iter().any(|span| {
            span.start <= offset
                && offset < span.end
                && matches!(span.kind, lex::LexKind::Comment | lex::LexKind::String)
        }) {
            return Ok(serde_json::json!([]));
        }

        let prefix_start = text[..offset]
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
            .last()
            .map_or(offset, |(i, _)| i);
        let prefix = text[prefix_start..offset].to_ascii_uppercase();
        let line_index = LineIndex::new(&text);
        let range = serde_json::json!({
            "start": line_index.to_lsp(&text, line_of(&text, prefix_start) + 1, prefix_start),
            "end": line_index.to_lsp(&text, line_of(&text, offset) + 1, offset),
        });
        let items: Vec<_> = sqlparser::keywords::ALL_KEYWORDS
            .iter()
            .copied()
            .filter(|keyword| keyword.starts_with(&prefix))
            .filter(|keyword| {
                matches!(
                    lex::classify(dialect, keyword).as_slice(),
                    [span] if span.kind == lex::LexKind::Keyword
                )
            })
            .map(|keyword| {
                serde_json::json!({
                    "label": keyword,
                    "kind": 14,
                    "filterText": keyword,
                    "textEdit": { "range": range, "newText": keyword },
                })
            })
            .collect();
        Ok(serde_json::Value::Array(items))
    }

    /// 悬停：函数给出类别与是否被策略禁止；规则编号的说明随诊断走（悬停只给函数）。
    fn hover(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let line = params
            .pointer("/position/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let character = params
            .pointer("/position/character")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let offset = line_col_to_byte(&text, line, character)
            .ok_or_else(|| RequestError::internal("position out of range".into()))?;
        let spans = lex::classify(dialect, &text);
        let Some(span) = spans
            .iter()
            .find(|s| offset >= s.start && offset <= s.end && s.kind == lex::LexKind::Function)
        else {
            return Ok(serde_json::Value::Null);
        };
        let word = &text[span.start..span.end];
        let category = dialect.registry().category_of(word);
        let category_word = match category {
            Some(FunctionCategory::Pure) => "pure",
            Some(FunctionCategory::Nondeterministic) => "nondeterministic",
            Some(FunctionCategory::SideEffecting) => "side-effecting",
            None => "unregistered",
        };
        let forbidden = self.function_prohibited(&uri, dialect, word);
        let verdict = if forbidden {
            "FORBIDDEN by the current policy"
        } else {
            "allowed by the current policy"
        };
        let hover = gen_lsp_types::Hover {
            contents: Contents::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: format!(
                    "**`{word}`** — function registry: {category_word}\n\npolicy: {verdict}"
                ),
            }),
            range: Some(gen_lsp_types::Range {
                start: LineIndex::new(&text).to_lsp(
                    &text,
                    line_of(&text, span.start) + 1,
                    span.start,
                ),
                end: LineIndex::new(&text).to_lsp(&text, line_of(&text, span.end) + 1, span.end),
            }),
        };
        serde_json::to_value(hover).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 函数禁用判定（信息面重放，不是判定面）：直接复用内核 `Policy::forbid_func`
    /// 的同一条规则链（deny 拦类别与清单、strict 按允许清单与登记表 pure 位），
    /// LSP 悬停提示与真实判定共用一个口径，不再各自维护一份语义。
    fn function_prohibited(&self, uri: &str, dialect: Dialect, name: &str) -> bool {
        // 信息面：配置策略不可用时如实按「未配置」处理（false），配置错误由
        // 诊断面呈现，不在这里静默代替判定。
        self.policy_for(uri, dialect)
            .map(|p| p.forbids_function(name))
            .unwrap_or(false)
    }

    /// 大纲：每条语句一个符号；CTE 为子符号。
    fn document_symbols(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let line_index = LineIndex::new(&text);
        let policy = self
            .policy_for(&uri, dialect)
            .map_err(RequestError::internal)?;
        let engine = match Engine::new(dialect, EngineOptions::default()) {
            Ok(e) => e,
            Err(e) => return Err(RequestError::internal(e.to_string())),
        };
        let mut symbols = Vec::new();
        for (start, end) in statement_spans(&text, dialect) {
            let segment = text[start..end].trim_end().to_string();
            let Some(first_non_ws) = text[start..end].find(|c: char| !c.is_whitespace()) else {
                continue;
            };
            let name_pos = start + first_non_ws;
            let kind = engine
                .check(segment.trim(), &policy)
                .statements
                .first()
                .map(|s| s.kind.to_string())
                .unwrap_or_else(|| "other".to_string());
            let children = cte_symbols(dialect, &segment);
            symbols.push(DocumentSymbol::new(
                format!("{kind}: {}", preview(&segment)),
                Some(kind.clone()),
                symbol_kind_for(&kind),
                None,
                None,
                line_index.to_range(
                    &text,
                    (line_of(&text, start) + 1, start),
                    (line_of(&text, end.saturating_sub(1)) + 1, end),
                ),
                line_index.to_range(&text, (line_of(&text, name_pos) + 1, name_pos), {
                    let sel_end = crate::position::floor_boundary(&text, (name_pos + 8).min(end));
                    (line_of(&text, sel_end) + 1, sel_end)
                }),
                if children.is_empty() {
                    None
                } else {
                    Some(children)
                },
            ));
        }
        let response = DocumentSymbolResponse::DocumentSymbolList(symbols);
        serde_json::to_value(response).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 语义高亮（full 模式）：词法分类 → delta 编码（行/列 UTF-16）。
    fn semantic_tokens(
        &self,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RequestError> {
        let (_uri, dialect, text) = self.doc_text(params)?;
        let spans = lex::classify(dialect, &text);
        let line_index = LineIndex::new(&text);
        let mut data: Vec<SemanticToken> = Vec::new();
        let mut prev = gen_lsp_types::Position {
            line: 0,
            character: 0,
        };
        for s in spans {
            let start = line_index.to_lsp(&text, line_of(&text, s.start) + 1, s.start);
            let end_line = line_of(&text, s.end.saturating_sub(1));
            let end_char = line_index.to_lsp(&text, end_line + 1, s.end).character;
            let delta_line = start.line - prev.line;
            let delta_char = if delta_line == 0 {
                start.character - prev.character
            } else {
                start.character
            };
            let length = if start.line as usize == end_line {
                end_char.saturating_sub(start.character)
            } else {
                // 跨行的注释/字符串：LSP length 按 UTF-16 码元计，不是字节。
                text[s.start..s.end]
                    .chars()
                    .map(char::len_utf16)
                    .sum::<usize>() as u32
            };
            data.push(SemanticToken {
                delta_line,
                delta_start: delta_char,
                length,
                token_type: s.kind.legend_index(),
                token_modifiers_bitset: 0,
            });
            prev = start;
        }
        let tokens = SemanticTokens {
            result_id: None,
            data,
        };
        serde_json::to_value(tokens).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 内嵌提示：每条语句起点给复杂度评分与档位（不声明 resolve，一次给全）。
    fn inlay_hints(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let policy = self
            .policy_for(&uri, dialect)
            .map_err(RequestError::internal)?;
        let engine = match Engine::new(dialect, EngineOptions::default()) {
            Ok(e) => e,
            Err(e) => return Err(RequestError::internal(e.to_string())),
        };
        let line_index = LineIndex::new(&text);
        let mut hints = Vec::new();
        for (start, end) in statement_spans(&text, dialect) {
            let segment = text[start..end].trim().to_string();
            if segment.is_empty() {
                continue;
            }
            let profile = engine.analyze(&segment, &policy, None).profile;
            let band = match profile.complexity_band {
                ComplexityBand::Low => "low",
                ComplexityBand::Medium => "medium",
                ComplexityBand::High => "high",
            };
            let pos = line_index.to_lsp(&text, line_of(&text, start) + 1, start);
            hints.push(InlayHint {
                position: pos,
                label: Label::String(format!(
                    "complexity {} · {}",
                    profile.complexity_score, band
                )),
                kind: Some(InlayHintKind::Parameter),
                text_edits: None,
                tooltip: None,
                padding_left: Some(true),
                padding_right: None,
                data: None,
            });
        }
        serde_json::to_value(hints).map_err(|e| RequestError::internal(e.to_string()))
    }

    /// 代码动作：由内核审核结果的 `fix` 字段驱动——带安全级修正的问题项在
    /// 请求范围内给快速修正编辑；不安全修正不自动出编辑。字节偏移来自内核
    /// 字符表换算（021），协议层不做二次字符串搜索。
    fn code_actions(&self, params: &serde_json::Value) -> Result<serde_json::Value, RequestError> {
        let (uri, dialect, text) = self.doc_text(params)?;
        let start_line = params
            .pointer("/range/start/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let end_line = params
            .pointer("/range/end/line")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let mut actions: Vec<CodeActionResponse> = Vec::new();
        if let Ok(engine) = Engine::new(dialect, EngineOptions::default()) {
            let policy = match self.policy_for(&uri, dialect) {
                Ok(p) => p,
                // 策略不可用则没有可判定的修正面：按空动作返回（配置错误由诊断面呈现）。
                Err(_) => {
                    return serde_json::to_value(actions)
                        .map_err(|e| RequestError::internal(e.to_string()))
                }
            };
            let analysis = engine.analyze(&text, &policy, None);
            let line_index = LineIndex::new(&text);
            for advisory in &analysis.advisory.advisories {
                let Some(fix) = &advisory.fix else {
                    continue;
                };
                if fix.safety != FixCategory::Safe {
                    continue;
                }
                let (start_byte, end_byte) = (fix.start_byte as usize, fix.end_byte as usize);
                let fix_line = line_of(&text, start_byte);
                if fix_line < start_line || fix_line > end_line {
                    continue;
                }
                let range = line_index.to_range(
                    &text,
                    (fix_line + 1, start_byte),
                    (line_of(&text, end_byte) + 1, end_byte),
                );
                let changes = HashMap::from([(
                    Uri(uri.to_string()),
                    vec![TextEdit {
                        range,
                        new_text: fix.replacement.clone(),
                    }],
                )]);
                actions.push(CodeActionResponse::CodeAction(CodeAction::new(
                    advisory.message.clone(),
                    Some(CodeActionKind::QuickFix),
                    None,
                    Some(true),
                    None,
                    Some(gen_lsp_types::WorkspaceEdit {
                        changes: Some(changes),
                        document_changes: None,
                        change_annotations: None,
                    }),
                    None,
                    None,
                    None,
                )));
            }
        }
        serde_json::to_value(actions).map_err(|e| RequestError::internal(e.to_string()))
    }
}

/// 「未配置方言」诊断（规格：定不了方言不判定）。
fn unconfigured_diagnostic(message: &str) -> gen_lsp_types::Diagnostic {
    Diagnostic::new(
        gen_lsp_types::Range {
            start: gen_lsp_types::Position {
                line: 0,
                character: 0,
            },
            end: gen_lsp_types::Position {
                line: 0,
                character: 0,
            },
        },
        Some(DiagnosticSeverity::Warning),
        Some(Code::String("NO_DIALECT".to_string())),
        None,
        Some("liannu".to_string()),
        Message::String(format!(
            "No dialect configured; nothing is analyzed. {message}"
        )),
        None,
        None,
        None,
    )
}

/// 整文替换编辑（全文格式化）。
fn whole_document_edit(old: &str, new: &str) -> TextEdit {
    TextEdit {
        range: gen_lsp_types::Range {
            start: gen_lsp_types::Position {
                line: 0,
                character: 0,
            },
            end: gen_lsp_types::Position {
                line: old.matches('\n').count() as u32 + 1,
                character: 0,
            },
        },
        new_text: new.to_string(),
    }
}

/// 文本内行号（0 基）。偏移钳制到字符边界（语句末 `end-1`、名称选取等调用点
/// 可能落在多字节字符中段）。
fn line_of(text: &str, offset: usize) -> usize {
    text[..crate::position::floor_boundary(text, offset)]
        .matches('\n')
        .count()
}

/// 语句段（字节段）：按分号分割（分词器流，字符串/注释里的分号不算）。
fn statement_spans(text: &str, dialect: Dialect) -> Vec<(usize, usize)> {
    let parser_dialect = parser_for(dialect);
    let mut tokenizer = sqlparser::tokenizer::Tokenizer::new(parser_dialect, text);
    let Ok(tokens) = tokenizer.tokenize_with_location() else {
        return vec![(0, text.len())];
    };
    let lines = lex::LineStarts::new(text);
    let mut spans = Vec::new();
    let mut start = 0usize;
    for t in &tokens {
        // end Location 含端点：换算到末字符的下一字节。
        let last = lines
            .byte_at(text, t.span.end.line, t.span.end.column)
            .min(text.len());
        if t.token == sqlparser::tokenizer::Token::SemiColon {
            if !text[start..last].trim().is_empty() {
                spans.push((start, last));
            }
            start = last;
        }
    }
    if !text[start..].trim_end().is_empty() {
        spans.push((start, start + text[start..].trim_end().len()));
    }
    spans.retain(|(s, e)| !text[*s..*e].trim().is_empty());
    spans
}

/// 语句段的符号种类（内核 statement kind → LSP SymbolKind）。
fn symbol_kind_for(kind: &str) -> gen_lsp_types::SymbolKind {
    match kind {
        "query" => gen_lsp_types::SymbolKind::Function,
        "ddl" => gen_lsp_types::SymbolKind::Class,
        _ => gen_lsp_types::SymbolKind::Object,
    }
}

/// 语句预览（大纲名字的第二段）。
fn preview(segment: &str) -> String {
    let head = segment.trim().lines().next().unwrap_or("").trim();
    let mut s: String = head.chars().take(40).collect();
    if head.chars().count() > 40 {
        s.push('…');
    }
    s
}

/// CTE 子符号（sqlparser 直连解析段内 With 的 CTE 名）。
fn cte_symbols(dialect: Dialect, segment: &str) -> Vec<DocumentSymbol> {
    let parser_dialect = parser_for(dialect);
    let Ok(statements) = sqlparser::parser::Parser::new(parser_dialect)
        .try_with_sql(segment)
        .and_then(|mut p| p.parse_statements())
    else {
        return vec![];
    };
    let mut out = Vec::new();
    for st in &statements {
        let sqlparser::ast::Statement::Query(q) = st else {
            continue;
        };
        let Some(with) = &q.with else {
            continue;
        };
        for cte in &with.cte_tables {
            out.push(DocumentSymbol::new(
                cte.alias.name.value.clone(),
                Some("cte".to_string()),
                gen_lsp_types::SymbolKind::Function,
                None,
                None,
                gen_lsp_types::Range {
                    start: gen_lsp_types::Position {
                        line: 0,
                        character: 0,
                    },
                    end: gen_lsp_types::Position {
                        line: 0,
                        character: 0,
                    },
                },
                gen_lsp_types::Range {
                    start: gen_lsp_types::Position {
                        line: 0,
                        character: 0,
                    },
                    end: gen_lsp_types::Position {
                        line: 0,
                        character: 0,
                    },
                },
                None,
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const POSTGRES_DOC: &str = "-- liannu:dialect=postgres\nSELECT pg_sleep(1)";

    fn open(core: &mut Core, uri: &str, text: &str, language_id: &str) {
        let params = serde_json::json!({
            "textDocument": {
                "uri": uri, "languageId": language_id, "version": 1, "text": text
            }
        });
        assert!(core.notify("textDocument/didOpen", &params).is_empty());
    }

    #[test]
    fn first_line_declaration_wins_over_language_id() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", POSTGRES_DOC, "mysql");
        // 首行声明优先于语言标识（规格确定顺序第 1 位）。
        assert_eq!(
            core.dialect_for("file:///a.sql").expect("dialect"),
            Dialect::Postgres
        );
    }

    #[test]
    fn language_id_matches_registered_dialect() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT 1", "mysql");
        assert_eq!(
            core.dialect_for("file:///a.sql").expect("dialect"),
            Dialect::Mysql
        );
    }

    #[test]
    fn generic_sql_language_id_does_not_match() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT 1", "sql");
        assert!(
            core.dialect_for("file:///a.sql").is_err(),
            "通用 sql 不猜方言"
        );
    }

    #[test]
    fn unconfigured_dialect_publishes_only_marker() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT 1", "sql");
        let out = core.flush();
        assert_eq!(out.len(), 1);
        match &out[0] {
            Output::PublishDiagnostics {
                uri,
                version,
                diagnostics,
            } => {
                assert_eq!(uri, "file:///a.sql");
                assert_eq!(*version, Some(1));
                assert_eq!(diagnostics.len(), 1);
                match &diagnostics[0].code {
                    Some(Code::String(c)) => assert_eq!(c, "NO_DIALECT"),
                    other => panic!("unexpected code {other:?}"),
                }
            }
            other => panic!("unexpected output {other:?}"),
        }
    }

    #[test]
    fn diagnostics_carry_version_rule_and_fingerprint() {
        let mut core = Core::new();
        // pg_sleep 是副作用函数：默认策略拦截（postgres）。
        open(&mut core, "file:///a.sql", POSTGRES_DOC, "sql");
        let out = core.flush();
        let Some(Output::PublishDiagnostics { diagnostics, .. }) = out.first() else {
            panic!("publish expected");
        };
        assert!(diagnostics
            .iter()
            .any(|d| { matches!(&d.code, Some(Code::String(c)) if c == "FORBIDDEN_FUNC") }));
        // data 含规则编号与语句指纹。
        let any = diagnostics
            .iter()
            .find(|d| matches!(&d.code, Some(Code::String(c)) if c == "FORBIDDEN_FUNC"))
            .expect("finding");
        let data = any.data.as_ref().expect("data");
        assert!(data.get("rule").is_some());
        assert!(data.get("statement_fingerprint").is_some());
        assert_eq!(any.source.as_deref(), Some("liannu"));
    }

    #[test]
    fn stale_version_never_published() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", POSTGRES_DOC, "sql");
        let _ = core.flush();
        // 连续修改三次（防抖内只算最新版本）：flush 只发一个 publish，version=3。
        for v in 2..=3 {
            let params = serde_json::json!({
                "textDocument": { "uri": "file:///a.sql", "version": v },
                "contentChanges": [ { "text": format!("{POSTGRES_DOC} -- v{v}") } ]
            });
            assert!(core.notify("textDocument/didChange", &params).is_empty());
        }
        let out = core.flush();
        assert_eq!(out.len(), 1, "同一 uri 只发最新版本的诊断");
        match &out[0] {
            Output::PublishDiagnostics { version, .. } => assert_eq!(*version, Some(3)),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn did_close_publishes_empty_array() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT 1", "sql");
        let _ = core.flush();
        let params = serde_json::json!({ "textDocument": { "uri": "file:///a.sql" } });
        let out = core.notify("textDocument/didClose", &params);
        assert_eq!(out.len(), 1);
        match &out[0] {
            Output::PublishDiagnostics {
                diagnostics,
                version,
                ..
            } => {
                assert!(diagnostics.is_empty(), "清空 = 空数组");
                assert_eq!(*version, None, "didClose 清空不带 version");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn out_of_order_and_unknown_notifications_are_tolerated() {
        let mut core = Core::new();
        // 未打开文档的 didChange、未知通知：不 panic、不产出。
        let bad = serde_json::json!({
            "textDocument": { "uri": "file:///ghost.sql", "version": 9 },
            "contentChanges": [ { "text": "x" } ]
        });
        // 未打开文档的修改：不出诊断，只回一条请宿主转告的 showMessage。
        let out = core.notify("textDocument/didChange", &bad);
        assert!(out.iter().all(|o| matches!(o, Output::ShowMessage { .. })));
        assert!(core
            .notify("$/noSuchNotification", &serde_json::json!({}))
            .is_empty());
        // 未知方法请求回「方法不支持」（协议错误码 -32601）。
        let err = core
            .request("textDocument/noSuchMethod", &serde_json::json!({}))
            .expect_err("unknown method");
        assert_eq!(err.code, -32601);
    }

    #[test]
    fn formatting_returns_edit_via_kernel() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "select a,b from t", "mysql");
        let params = serde_json::json!({
            "textDocument": { "uri": "file:///a.sql" },
            "options": { "tabSize": 4, "insertSpaces": true }
        });
        let result = core
            .request("textDocument/formatting", &params)
            .expect("format");
        let edits = result.as_array().expect("edits");
        assert_eq!(edits.len(), 1);
        // 内核语句级处理：结构保留、自适应排版（大小写策略按配置/默认）。
        // 行为发现 5 修复后紧排输入真正排版（此前空白敏感的词流门禁误拦，
        // LSP 拿到的是 passthrough 原文）
        let new_text = edits[0]["newText"].as_str().expect("newText");
        assert!(new_text.contains("SELECT a, b"), "{new_text}");
        assert!(new_text.contains("\nFROM t"), "{new_text}");
    }

    #[test]
    fn quickfix_rewrites_count_one() {
        let mut core = Core::new();
        open(
            &mut core,
            "file:///a.sql",
            "SELECT COUNT(1) FROM orders",
            "mysql",
        );
        let params = serde_json::json!({
            "textDocument": { "uri": "file:///a.sql" },
            "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 30 } },
            "context": { "diagnostics": [] }
        });
        let result = core
            .request("textDocument/codeAction", &params)
            .expect("actions");
        let actions = result.as_array().expect("actions");
        assert_eq!(actions.len(), 1);
        // 标题来自内核审核文案（STY.013），编辑来自 fix 字段。
        assert!(
            actions[0]
                .to_string()
                .contains("COUNT(1) can be written as COUNT(*)."),
            "{}",
            actions[0]
        );
        assert!(actions[0].to_string().contains("quickfix"));
        let edit = actions[0].to_string();
        assert!(edit.contains(r#""newText":"*""#), "{edit}");
    }

    #[test]
    fn disabled_rules_remove_advisory_diagnostics() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT * FROM t", "mysql");
        let baseline = core.flush();
        let Some(Output::PublishDiagnostics { diagnostics, .. }) = baseline.first() else {
            panic!("publish expected");
        };
        assert!(diagnostics
            .iter()
            .any(|d| matches!(&d.code, Some(Code::String(c)) if c == "PERF.001")));
        // 配置停用 PERF.001：重诊后不再出现（判定结果不受影响）。
        let cfg = config::parse("lint:\n  disable: [PERF.001]\n", ".liannu.yaml").expect("cfg");
        core.set_config(cfg, liannu::PolicyDoc::default());
        let out = core.flush_all();
        let Some(Output::PublishDiagnostics { diagnostics, .. }) = out.first() else {
            panic!("publish expected");
        };
        assert!(!diagnostics
            .iter()
            .any(|d| matches!(&d.code, Some(Code::String(c)) if c == "PERF.001")));
    }

    #[test]
    fn config_path_rule_beats_language_id() {
        let mut core = Core::new();
        let cfg = config::parse("dialects:\n  mig/: oracle\n", ".liannu.yaml").expect("cfg");
        core.set_config(cfg, liannu::PolicyDoc::default());
        open(&mut core, "file:///w/mig/x.sql", "SELECT 1", "mysql");
        // 路径规则（第 2 位）压过语言标识（第 3 位）。
        assert_eq!(
            core.dialect_for("file:///w/mig/x.sql").expect("dialect"),
            Dialect::Oracle
        );
    }

    #[test]
    fn documents_use_their_own_workspace_config() {
        let mut core = Core::new();
        let postgres_uri = "file:///work/postgres/query.sql";
        let mysql_uri = "file:///work/mysql/query.sql";
        open(&mut core, postgres_uri, "SELECT 1", "sql");
        open(&mut core, mysql_uri, "SELECT 1", "sql");
        core.set_document_config(
            postgres_uri,
            config::parse(
                "dialect: postgres\nformat:\n  keyword_case: upper\n",
                ".liannu.yaml",
            )
            .expect("postgres config"),
            liannu::PolicyDoc {
                forbidden_functions: vec!["upper".to_string()],
                ..liannu::PolicyDoc::default()
            },
        );
        core.set_document_config(
            mysql_uri,
            config::parse(
                "dialect: mysql\nformat:\n  keyword_case: lower\n",
                ".liannu.yaml",
            )
            .expect("mysql config"),
            liannu::PolicyDoc::default(),
        );

        assert_eq!(core.dialect_for(postgres_uri), Ok(Dialect::Postgres));
        assert_eq!(core.dialect_for(mysql_uri), Ok(Dialect::Mysql));
        assert_eq!(
            core.format_options(postgres_uri).keyword_case,
            liannu::format::doc::KeywordCase::Upper
        );
        assert_eq!(
            core.format_options(mysql_uri).keyword_case,
            liannu::format::doc::KeywordCase::Lower
        );
        assert!(core.function_prohibited(postgres_uri, Dialect::Postgres, "upper"));
        assert!(!core.function_prohibited(mysql_uri, Dialect::Mysql, "upper"));
    }

    #[test]
    fn completion_returns_keyword_candidates_for_the_current_prefix() {
        let mut core = Core::new();
        open(
            &mut core,
            "file:///completion.sql",
            "SELECT sel",
            "postgres",
        );

        let result = core
            .request(
                "textDocument/completion",
                &serde_json::json!({
                    "textDocument": { "uri": "file:///completion.sql" },
                    "position": { "line": 0, "character": 10 }
                }),
            )
            .expect("completion request");

        let items = result.as_array().expect("completion item array");
        assert!(items.iter().any(|item| item["label"] == "SELECT"));
        assert!(items
            .iter()
            .all(|item| item["textEdit"]["newText"].is_string()));
    }

    #[test]
    fn semantic_tokens_are_delta_encoded() {
        let mut core = Core::new();
        open(&mut core, "file:///a.sql", "SELECT 1", "mysql");
        let params = serde_json::json!({ "textDocument": { "uri": "file:///a.sql" } });
        let result = core
            .request("textDocument/semanticTokens/full", &params)
            .expect("tokens");
        let data = result["data"].as_array().expect("data array");
        assert!(!data.is_empty());
        // 第一条 delta_line=0、delta_start=0（SELECT 在文档起点）。
        assert_eq!(data[0], serde_json::json!(0));
        assert_eq!(data[1], serde_json::json!(0));
    }

    #[test]
    fn multibyte_comment_does_not_crash_token_and_symbol_requests() {
        let mut core = Core::new();
        // 文档以中文行注释收尾（无尾换行）：语义 token 的 end-1 与大纲的语句末
        // 都落在多字节字符中段——切片必须钳制到字符边界而不是 panic。
        open(&mut core, "file:///a.sql", "SELECT 1 -- 中文注释", "mysql");
        let params = serde_json::json!({ "textDocument": { "uri": "file:///a.sql" } });
        assert!(core
            .request("textDocument/semanticTokens/full", &params)
            .is_ok());
        assert!(core.request("textDocument/documentSymbol", &params).is_ok());
    }

    #[test]
    fn cjk_symbol_selection_is_char_boundary_safe() {
        let mut core = Core::new();
        // 大纲名选取取语句头 8 字节；中文名落在多字节中段时不得 panic。
        open(&mut core, "file:///a.sql", "SELECT 中文", "mysql");
        let params = serde_json::json!({ "textDocument": { "uri": "file:///a.sql" } });
        assert!(core.request("textDocument/documentSymbol", &params).is_ok());
    }

    #[test]
    fn multibyte_statement_end_does_not_crash_range_formatting() {
        let mut core = Core::new();
        // 语句以多字节字符收尾（无分号无尾换行）：end-1 在字符中段。
        open(&mut core, "file:///a.sql", "SELECT 中文", "mysql");
        let params = serde_json::json!({
            "textDocument": { "uri": "file:///a.sql" },
            "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 13 } }
        });
        assert!(core
            .request("textDocument/rangeFormatting", &params)
            .is_ok());
    }

    #[test]
    fn quickfix_count_scan_is_offset_safe_under_length_changing_lowercase() {
        let mut core = Core::new();
        // `İ` 的小写展开比原文多一个字节：任何按小写文本找偏移的实现都会错位
        // （把 COUNT 扫成 OUNT）。内核经字符表换算字节偏移，天然免疫这类
        // 长度变化——偏移安全由内核承担，协议层不再做字符串搜索。
        open(
            &mut core,
            "file:///a.sql",
            "SELECT İ, COUNT(1) FROM t",
            "mysql",
        );
        let params = serde_json::json!({
            "textDocument": { "uri": "file:///a.sql" },
            "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 24 } },
            "context": { "diagnostics": [] }
        });
        let result = core
            .request("textDocument/codeAction", &params)
            .expect("actions");
        let actions = result.as_array().expect("actions");
        assert_eq!(actions.len(), 1);
        assert!(
            actions[0].to_string().contains("COUNT(1)"),
            "旧文本取自原文: {}",
            actions[0]
        );
        assert!(
            actions[0]
                .to_string()
                .contains("COUNT(1) can be written as COUNT(*)."),
            "{}",
            actions[0]
        );
    }

    #[test]
    fn path_rule_matches_percent_encoded_uri() {
        // VS Code 对非 ASCII 路径发编码形态；配置作者写解码后的明文前缀。
        let mut core = Core::new();
        let cfg = config::parse("dialects:\n  中文/: oracle\n", ".liannu.yaml").expect("cfg");
        core.set_config(cfg, liannu::PolicyDoc::default());
        open(
            &mut core,
            "file:///w/%E4%B8%AD%E6%96%87/x.sql",
            "SELECT 1",
            "mysql",
        );
        assert_eq!(
            core.dialect_for("file:///w/%E4%B8%AD%E6%96%87/x.sql")
                .expect("dialect"),
            Dialect::Oracle
        );
    }

    #[test]
    fn interpret_and_lineage_requests_serve_editor_commands() {
        // liannu/interpret 与 liannu/lineage（018 VS Code 命令承载）：光标语句 →
        // 各自契约的 JSON，与内核同口径。
        let mut core = Core::new();
        open(
            &mut core,
            "file:///a.sql",
            "-- liannu:dialect=postgres\nSELECT pg_sleep(1);\nSELECT 2;",
            "sql",
        );
        let params = serde_json::json!({
            "textDocument": { "uri": "file:///a.sql" },
            "position": { "line": 1, "character": 5 }
        });
        let report = core
            .request("liannu/interpret", &params)
            .expect("interpret");
        assert_eq!(report["contract_version"], "interpretation/1");
        assert!(report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|f| f["code"] == "FORBIDDEN_FUNC"));
        let lineage = core.request("liannu/lineage", &params).expect("lineage");
        assert!(lineage["mermaid"].is_string(), "{lineage}");
    }

    #[test]
    fn explain_plan_request_matches_kernel() {
        // 显式计划请求：与核心库对同一输入逐字节相同的规范报告（规格场景）。
        let mut core = Core::new();
        let params = serde_json::json!({
            "dialect": "postgres",
            "format_id": "postgres-json",
            "product_version": "16.4",
            "source_kind": "estimated",
            "payload": r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0}}]"#
        });
        let result = core
            .request("liannu/explainPlan", &params)
            .expect("plan report");
        assert_eq!(result["status"], "BLOCKED");
        assert_eq!(result["contract_version"], "query-plan-analysis/1");
        let expected = {
            let input: liannu::explain::PlanInput =
                serde_json::from_value(params.clone()).expect("input");
            liannu::explain::explain(&input, &liannu::explain::PlanOptions::default())
        };
        assert_eq!(
            result,
            serde_json::to_value(expected).expect("kernel value")
        );
    }

    #[test]
    fn explain_plan_rejects_invalid_envelope_and_reports_payload_errors() {
        let mut core = Core::new();
        // 信封不合法：协议层错误（-32602），稳定英文说明。
        let err = core
            .request("liannu/explainPlan", &serde_json::json!({ "dialect": 3 }))
            .expect_err("invalid envelope");
        assert_eq!(err.code, -32602);
        // 载荷畸形：报告照常返回（status=ERROR + 稳定错误码），不当 SQL 解释。
        let params = serde_json::json!({
            "dialect": "postgres",
            "format_id": "postgres-json",
            "product_version": "16.4",
            "payload": "{oops"
        });
        let result = core.request("liannu/explainPlan", &params).expect("report");
        assert_eq!(result["status"], "ERROR");
        assert_eq!(result["error"]["code"], "PLAN_INPUT_MALFORMED");
    }

    #[test]
    fn inlay_hints_carry_score_and_band() {
        let mut core = Core::new();
        open(
            &mut core,
            "file:///a.sql",
            "SELECT * FROM t WHERE a = 1",
            "mysql",
        );
        let params = serde_json::json!({ "textDocument": { "uri": "file:///a.sql" } });
        let result = core
            .request("textDocument/inlayHint", &params)
            .expect("hints");
        let hints = result.as_array().expect("hints");
        assert_eq!(hints.len(), 1);
        let label = hints[0]["label"].as_str().expect("label");
        assert!(label.contains("complexity"), "{label}");
    }
}
