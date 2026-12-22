//! Mapper 报告契约（014）：MyBatis mapper 面的结果类型。
//!
//! 纯数据 + 文案渲染；XML 抽取、骨架化与内核编排全部在 `liannu-mapper` crate，
//! 这里只承载对外契约（与 `FormatReport` 等同一例：Rust 类型即契约，schema 由
//! `gen_contracts` 统一生成）。内核 finding 不在此复制码表——经语句的
//! `skeletons[].findings`（`SourceFinding` 复用内核 `Code`）嵌入，位置已映射回源文件。

use crate::dialect::{Dialect, Evidence, Tier};
use crate::report::{ParamValue, Params, Position, Severity, Span, Verdict};
use serde::{Deserialize, Serialize};

/// mapper 面的问题码表。`DOLLAR` 是唯一拦截级（运行时字符串拼接即注入面）；
/// 其余全部是「解析不了就不放行」的 error 级。同一主版本内已有码不改义。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MapperCode {
    /// `${}` 运行时字符串拼接（注入点）。
    Dollar,
    /// `<include>` 展开环。
    IncludeCycle,
    /// `<include>` 片段缺失或 refid 解析不出。
    IncludeUnresolved,
    /// 文件不是可解析的 XML 或根元素不是 `<mapper>`。
    XmlUnparsable,
    /// 语句（或 mapper 根）内的未知元素。
    UnknownElement,
    /// 语句没有任何可分析的 SQL 文本。
    EmptyStatement,
    /// `namespace` 属性缺失或为空。
    NamespaceMissing,
    /// `lang` 属性切换了语言驱动（本面只支持默认 XML 语言）。
    LangUnsupported,
    /// `#{(expr)}` 圆括号参数形式（MyBatis 明确不支持）。
    ParamExprInvalid,
    /// `<choose>` 里出现多于一个 `<otherwise>`。
    OtherwiseDuplicate,
    /// 同一 `(namespace, id, databaseId)` 的语句或片段重复（MyBatis 装载期拒载）。
    DuplicateId,
    /// `<choose>` 变体数超过分析预算，语句未完整判定。
    VariantBudgetExceeded,
}

impl MapperCode {
    /// 对外词（SCREAMING_SNAKE_CASE，与序列化形态一致）。
    pub fn word(self) -> &'static str {
        match self {
            MapperCode::Dollar => "DOLLAR",
            MapperCode::IncludeCycle => "INCLUDE_CYCLE",
            MapperCode::IncludeUnresolved => "INCLUDE_UNRESOLVED",
            MapperCode::XmlUnparsable => "XML_UNPARSABLE",
            MapperCode::UnknownElement => "UNKNOWN_ELEMENT",
            MapperCode::EmptyStatement => "EMPTY_STATEMENT",
            MapperCode::NamespaceMissing => "NAMESPACE_MISSING",
            MapperCode::LangUnsupported => "LANG_UNSUPPORTED",
            MapperCode::ParamExprInvalid => "PARAM_EXPR_INVALID",
            MapperCode::OtherwiseDuplicate => "OTHERWISE_DUPLICATE",
            MapperCode::DuplicateId => "DUPLICATE_ID",
            MapperCode::VariantBudgetExceeded => "VARIANT_BUDGET_EXCEEDED",
        }
    }

    /// 新增码时编译器强制在这里归类。
    pub fn severity(self) -> Severity {
        match self {
            MapperCode::Dollar => Severity::Block,
            _ => Severity::Error,
        }
    }

    /// 英文文案按码与 params 渲染；params 键由 liannu-mapper 的构造点保证。
    pub(crate) fn render(self, params: &Params) -> String {
        let get = |k: &str| params.get(k).and_then(ParamValue::as_str).unwrap_or("");
        match self {
            MapperCode::Dollar => {
                let token = get("token");
                match get("context") {
                    "wrapper" => format!(
                        "`{token}` is substituted verbatim from a MyBatis-Plus Wrapper segment \
                         (`customSqlSegment` includes WHERE, `sqlSegment` does not): the \
                         substituted text becomes part of the SQL statement and its origin is \
                         unverified by this scan — conservatively blocked as a potential \
                         injection surface"
                    ),
                    "bind" => format!(
                        "`{token}` reads a `<bind>` variable via MyBatis `${{}}` substitution: \
                         the OGNL result becomes part of the SQL statement and its origin is \
                         unverified by this scan — conservatively blocked as a potential \
                         injection surface; bind the value with `#{{}}` instead"
                    ),
                    "path" => format!(
                        "`{token}` resolves a parameter path with MyBatis `${{}}` substitution: \
                         the dynamic key selects which bound parameter is read — a dynamic \
                         binding-path risk, not a demonstrated change of the SQL syntax; the \
                         mapper XML cannot verify the key's origin, so it must come from a \
                         trusted allow-list (conservatively blocked)"
                    ),
                    _ => format!(
                        "`{token}` is substituted verbatim by MyBatis `${{}}` string substitution: \
                         the substituted text becomes part of the SQL statement and its origin is \
                         unverified by this scan, so untrusted data could change the SQL \
                         structure — conservatively blocked as a potential injection surface; \
                         pass the value as a `#{{}}` bind parameter instead"
                    ),
                }
            }
            MapperCode::IncludeCycle => format!(
                "circular `<include>` chain through fragment \"{}\"; MyBatis itself overflows \
                 the stack, so the chain is not expanded",
                get("fragment")
            ),
            MapperCode::IncludeUnresolved => format!(
                "`<include refid=\"{}\">` cannot be resolved against the provided files; the \
                 statement is not analyzed as-is (fail-closed)",
                get("refid")
            ),
            MapperCode::XmlUnparsable => format!(
                "mapper file is not a valid MyBatis mapper document: {}",
                get("detail")
            ),
            MapperCode::UnknownElement => format!(
                "unknown element `<{}>` inside a statement; MyBatis rejects it at load time",
                get("element")
            ),
            MapperCode::EmptyStatement => "statement contains no SQL text".to_string(),
            MapperCode::NamespaceMissing => {
                "mapper `namespace` attribute is missing or empty; statements are not analyzed"
                    .to_string()
            }
            MapperCode::LangUnsupported => format!(
                "`lang=\"{}\"` switches the scripting driver; static extraction supports the \
                 default XML language only",
                get("lang")
            ),
            MapperCode::ParamExprInvalid => format!(
                "`{}`: expression-based parameters are not supported by MyBatis",
                get("token")
            ),
            MapperCode::OtherwiseDuplicate => {
                "more than one `<otherwise>` in a `<choose>`; MyBatis rejects this at load time"
                    .to_string()
            }
            MapperCode::DuplicateId => {
                let kind = if get("kind") == "fragment" {
                    "`<sql>` fragment"
                } else {
                    "statement"
                };
                format!(
                    "duplicate {kind} id \"{}.{}\" in the same namespace{}; MyBatis rejects \
                     duplicate ids at load time",
                    get("namespace"),
                    get("id"),
                    match get("database_id") {
                        "" => String::new(),
                        d => format!(" (databaseId `{d}`)"),
                    }
                )
            }
            MapperCode::VariantBudgetExceeded => format!(
                "choose variants ({}) exceed the analysis budget ({}); only the first {} \
                 variants are analyzed and the statement is not fully verified (fail-closed)",
                get("count"),
                get("budget"),
                get("budget"),
            ),
        }
    }
}

/// mapper 级 finding：码、级别、英文 message、文件序号、语句序号（文件级为空）、
/// 位置（源文件坐标，尽力提供）、params 与修正提示。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MapperFinding {
    pub code: MapperCode,
    pub severity: Severity,
    pub message: String,
    pub file: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Span>,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

impl MapperFinding {
    /// 由码与 params 构造：级别与文案由码派生，三者不可能不一致。
    pub fn new(code: MapperCode, file: u32, params: Params) -> Self {
        Self {
            code,
            severity: code.severity(),
            message: code.render(&params),
            file,
            statement: None,
            location: None,
            params,
            suggestion: None,
        }
    }

    pub fn with_statement(mut self, statement: usize) -> Self {
        self.statement = Some(statement);
        self
    }

    pub fn with_location(mut self, location: Span) -> Self {
        self.location = Some(location);
        self
    }

    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }
}

/// 语句种类词表。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MapperStatementKind {
    Select,
    Insert,
    Update,
    Delete,
    SelectKey,
}

/// 单条骨架过内核的结果：verdict、原因与已映射回源文件坐标的内核 finding。
/// `Code` 直接复用内核枚举（契约单一来源，不复制码表）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SkeletonResult {
    pub verdict: Verdict,
    pub reason: String,
    pub findings: Vec<SkeletonFinding>,
}

/// 内核 finding 的映射形态：与内核 `Finding` 同构，location 已是源文件坐标。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SkeletonFinding {
    pub code: crate::report::Code,
    pub severity: Severity,
    pub message: String,
    pub statement: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Span>,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

/// mapper 报告里的语句：身份、种类、骨架数与分析状态。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MapperStatement {
    pub index: usize,
    pub file: u32,
    /// 语句 id（`<selectKey>` 带 `!selectKey` 后缀，同 MyBatis 注册名）。
    pub id: String,
    pub kind: MapperStatementKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database_id: Option<String>,
    pub skeleton_count: usize,
    /// false 表示该语句因结构问题（缺 include、环、lang 切换等）未完成判定。
    pub analyzed: bool,
    pub skeletons: Vec<SkeletonResult>,
}

/// 每个输入文件的汇总。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MapperFileReport {
    pub index: u32,
    pub statement_count: usize,
    pub finding_count: usize,
    pub analyzed: bool,
}

/// mapper 判定报告。verdict 派生与内核同构（ERROR 优先于 BLOCKED）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct MapperReport {
    pub contract_version: &'static str,
    pub engine_version: &'static str,
    pub dialect: Dialect,
    pub dialect_tier: Tier,
    pub dialect_evidence: Evidence,
    pub verdict: Verdict,
    pub reason: String,
    pub file_count: usize,
    pub statement_count: usize,
    pub files: Vec<MapperFileReport>,
    pub statements: Vec<MapperStatement>,
    pub findings: Vec<MapperFinding>,
}

/// 便捷构造：源文件坐标的 `Position`（行 1 起、列 1 起按字符、offset 0 起按字节）。
pub fn position(line: usize, column: usize, offset: usize) -> Position {
    Position {
        line,
        column,
        offset,
    }
}

impl MapperReport {
    /// 唯一的构造入口：按 `(文件、语句、位置、码)` 稳定排序后派生 verdict 与 reason。
    pub fn build(
        dialect: Dialect,
        mut findings: Vec<MapperFinding>,
        statements: Vec<MapperStatement>,
        file_count: usize,
        files: Vec<MapperFileReport>,
    ) -> Self {
        // Span 没实现 Ord（内核类型），排序键手工取原语：文件、语句、起点与终点字节、码。
        let key = |f: &MapperFinding| {
            (
                f.file,
                f.statement,
                f.location
                    .as_ref()
                    .map(|s| s.start.offset)
                    .unwrap_or(usize::MAX),
                f.location
                    .as_ref()
                    .map(|s| s.end.offset)
                    .unwrap_or(usize::MAX),
                f.code,
            )
        };
        findings.sort_by_key(key);
        let has_error = findings.iter().any(|f| f.severity == Severity::Error)
            || statements
                .iter()
                .any(|s| s.skeletons.iter().any(|k| k.verdict == Verdict::Error));
        let has_block = findings.iter().any(|f| f.severity == Severity::Block)
            || statements
                .iter()
                .any(|s| s.skeletons.iter().any(|k| k.verdict == Verdict::Blocked));
        let verdict = if has_error {
            Verdict::Error
        } else if has_block {
            Verdict::Blocked
        } else {
            Verdict::Pass
        };
        let reason = match verdict {
            Verdict::Pass => String::new(),
            Verdict::Blocked | Verdict::Error => findings
                .first()
                .map(|f| f.message.clone())
                .or_else(|| {
                    statements
                        .iter()
                        .flat_map(|s| &s.skeletons)
                        .find_map(|k| (k.verdict == Verdict::Error).then(|| k.reason.clone()))
                })
                .unwrap_or_default(),
        };
        let statement_count = statements.len();
        Self {
            contract_version: crate::CONTRACT_VERSION,
            engine_version: crate::ENGINE_VERSION,
            dialect,
            // 引擎自 2.0 起只出 Certified 一档（实验档已废弃），mapper 面同口径。
            dialect_tier: Tier::Certified,
            dialect_evidence: dialect.evidence(),
            verdict,
            reason,
            file_count,
            statement_count,
            files,
            statements,
            findings,
        }
    }

    /// 规范序列化（与人读输出、CLI JSON 输出、语料回放共用）。
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("mapper report serialization cannot fail")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&str, &str)]) -> Params {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), ParamValue::Str((*v).to_string())))
            .collect()
    }

    #[test]
    fn dollar_is_the_only_block_code() {
        for code in [
            MapperCode::Dollar,
            MapperCode::IncludeCycle,
            MapperCode::IncludeUnresolved,
            MapperCode::XmlUnparsable,
            MapperCode::UnknownElement,
            MapperCode::EmptyStatement,
            MapperCode::NamespaceMissing,
            MapperCode::LangUnsupported,
            MapperCode::ParamExprInvalid,
            MapperCode::OtherwiseDuplicate,
            MapperCode::DuplicateId,
            MapperCode::VariantBudgetExceeded,
        ] {
            let expected = match code {
                MapperCode::Dollar => Severity::Block,
                _ => Severity::Error,
            };
            assert_eq!(code.severity(), expected, "{}", code.word());
        }
    }

    #[test]
    fn dollar_message_covers_four_contexts() {
        let p = params(&[("token", "${q}"), ("context", "text")]);
        let m = MapperCode::Dollar.render(&p);
        assert!(m.contains("string substitution"), "{m}");
        let p = params(&[("token", "${pattern}"), ("context", "bind")]);
        assert!(MapperCode::Dollar.render(&p).contains("<bind>"));
        let p = params(&[("token", "${ew.sqlSegment}"), ("context", "wrapper")]);
        assert!(MapperCode::Dollar.render(&p).contains("customSqlSegment"));
        let p = params(&[("token", "${key}"), ("context", "path")]);
        assert!(MapperCode::Dollar.render(&p).contains("parameter path"));
    }

    /// 030（D1）：四类上下文的说明必须表达「来源未验证的潜在注入面」——静态可见
    /// 的替换点不等于已证实的注入向量；path 上下文只声称动态绑定路径风险。
    #[test]
    fn dollar_copy_claims_unverified_origin_not_proven_vector() {
        for (context, token) in [
            ("text", "${q}"),
            ("wrapper", "${ew.sqlSegment}"),
            ("bind", "${pattern}"),
        ] {
            let p = params(&[("token", token), ("context", context)]);
            let m = MapperCode::Dollar.render(&p);
            assert!(m.contains("potential injection surface"), "{m}");
            assert!(m.contains("unverified"), "{m}");
            assert!(!m.contains("injection vector"), "{m}");
        }
        let p = params(&[("token", "${key}"), ("context", "path")]);
        let m = MapperCode::Dollar.render(&p);
        assert!(m.contains("dynamic binding-path risk"), "{m}");
        assert!(
            m.contains("not a demonstrated change of the SQL syntax"),
            "{m}"
        );
        assert!(!m.contains("injection vector"), "{m}");
    }

    #[test]
    fn duplicate_id_message_covers_statement_and_fragment() {
        let mut p = params(&[
            ("kind", "statement"),
            ("namespace", "com.a.Mapper"),
            ("id", "s"),
        ]);
        p.insert(
            "database_id".to_string(),
            ParamValue::Str("postgres".to_string()),
        );
        let m = MapperCode::DuplicateId.render(&p);
        assert!(m.contains("duplicate statement id"), "{m}");
        assert!(m.contains("com.a.Mapper.s"), "{m}");
        assert!(m.contains("databaseId `postgres`"), "{m}");
        let p = params(&[
            ("kind", "fragment"),
            ("namespace", "com.a.Mapper"),
            ("id", "cols"),
        ]);
        let m = MapperCode::DuplicateId.render(&p);
        assert!(m.contains("`<sql>` fragment"), "{m}");
        assert!(!m.contains("databaseId"), "{m}");
    }

    #[test]
    fn variant_budget_message_states_truncation() {
        let p = params(&[("count", "129"), ("budget", "64")]);
        let m = MapperCode::VariantBudgetExceeded.render(&p);
        assert!(m.contains("(129)"), "{m}");
        assert!(m.contains("(64)"), "{m}");
        assert!(m.contains("not fully verified"), "{m}");
    }

    #[test]
    fn verdict_error_outranks_blocked() {
        // error 级 finding 在场即 ERROR，即使同时有 block（与内核「ERROR 优先于 BLOCKED」同构）。
        let mut f = MapperFinding::new(MapperCode::Dollar, 0, params(&[("token", "${q}")]));
        f = f.with_location(Span {
            start: position(1, 1, 0),
            end: position(1, 5, 4),
        });
        let mut err = MapperFinding::new(MapperCode::EmptyStatement, 0, Params::default());
        err = err.with_statement(0);
        let report = MapperReport::build(Dialect::Mysql, vec![f, err], vec![], 1, vec![]);
        assert_eq!(report.verdict, Verdict::Error);
        assert_eq!(report.statement_count, 0);
    }

    /// mapper 语句桩（verdict 派生矩阵用；build 是唯一构造入口，全 pub 字段组装）。
    fn stmt_with(index: usize, skeletons: &[(&str, Verdict)]) -> MapperStatement {
        MapperStatement {
            index,
            file: 0,
            id: format!("s{index}"),
            kind: MapperStatementKind::Select,
            database_id: None,
            skeleton_count: skeletons.len(),
            analyzed: true,
            skeletons: skeletons
                .iter()
                .map(|(reason, verdict)| SkeletonResult {
                    verdict: *verdict,
                    reason: (*reason).to_string(),
                    findings: Vec::new(),
                })
                .collect(),
        }
    }

    /// 杀 crates/liannu/src/mapper_report.rs:324:60: replace == with != in MapperReport::build
    /// 杀 crates/liannu/src/mapper_report.rs:327:63: replace == with != in MapperReport::build
    /// 杀 crates/liannu/src/mapper_report.rs:329:13: replace || with && in MapperReport::build
    /// 杀 crates/liannu/src/mapper_report.rs:331:63: replace == with != in MapperReport::build
    /// verdict 派生矩阵（现有用例只测过 Block+Error 混合）：①单 Block → BLOCKED
    /// （324 翻转误 ERROR）；②纯 Error finding → ERROR（324 亦被杀）；③骨架 Error
    /// → ERROR 且 reason 取骨架 reason（327 翻转误 PASS）；④骨架 Blocked → BLOCKED
    /// （329 收窄误 PASS、331 翻转误 PASS）；⑤骨架 Pass → PASS 对照。
    #[test]
    fn verdict_matrix_block_error_skeleton_pass() {
        // ① 单 Block finding。
        let report = MapperReport::build(
            Dialect::Mysql,
            vec![MapperFinding::new(
                MapperCode::Dollar,
                0,
                params(&[("token", "${q}")]),
            )],
            vec![],
            1,
            vec![],
        );
        assert_eq!(report.verdict, Verdict::Blocked);
        assert!(report
            .to_canonical_json()
            .contains(r#""verdict":"BLOCKED""#));
        // ② 纯 Error finding。
        let report = MapperReport::build(
            Dialect::Mysql,
            vec![MapperFinding::new(
                MapperCode::EmptyStatement,
                0,
                Params::default(),
            )],
            vec![],
            1,
            vec![],
        );
        assert_eq!(report.verdict, Verdict::Error);
        // ③ 骨架 Error：verdict ERROR 且 reason 用骨架 reason。
        let report = MapperReport::build(
            Dialect::Mysql,
            vec![],
            vec![stmt_with(0, &[("skeleton error reason", Verdict::Error)])],
            1,
            vec![],
        );
        assert_eq!(report.verdict, Verdict::Error);
        assert_eq!(report.reason, "skeleton error reason");
        // ④ 骨架 Blocked：findings 为空时仅骨架拦截也必须 BLOCKED。
        let report = MapperReport::build(
            Dialect::Mysql,
            vec![],
            vec![stmt_with(
                0,
                &[("skeleton blocked reason", Verdict::Blocked)],
            )],
            1,
            vec![],
        );
        assert_eq!(report.verdict, Verdict::Blocked);
        // ⑤ 骨架 Pass：无问题即 PASS，reason 为空。
        let report = MapperReport::build(
            Dialect::Mysql,
            vec![],
            vec![stmt_with(0, &[("clean", Verdict::Pass)])],
            1,
            vec![],
        );
        assert_eq!(report.verdict, Verdict::Pass);
        assert_eq!(report.reason, "");
    }

    /// 杀 crates/liannu/src/mapper_report.rs:372:9: replace to_canonical_json -> String with "xyzzy".into()
    /// 杀 crates/liannu/src/mapper_report.rs:372:9: replace to_canonical_json -> String with String::new()
    /// 规范序列化：契约版本打头、码与 verdict 用序列化词、同输入逐字节一致
    /// （to_canonical_json 在本模块零覆盖，mapper_replay 属跨 crate 集成测试，
    /// 漏抓跑批口径疑未纳入——见文件头第 5 条）。
    #[test]
    fn canonical_json_is_stable_and_typed() {
        let build = || {
            MapperReport::build(
                Dialect::Mysql,
                vec![MapperFinding::new(
                    MapperCode::Dollar,
                    0,
                    params(&[("token", "${q}")]),
                )],
                vec![],
                1,
                vec![],
            )
        };
        let text = build().to_canonical_json();
        assert!(text.starts_with(r#"{"contract_version":""#), "{text}");
        assert!(text.contains(r#""code":"DOLLAR""#), "{text}");
        assert!(text.contains(r#""verdict":"BLOCKED""#), "{text}");
        assert_eq!(
            text,
            build().to_canonical_json(),
            "确定性：同输入逐字节一致"
        );
    }

    /// 杀 crates/liannu/src/mapper_report.rs:48:9: replace MapperCode::word -> &'static str with "xyzzy"
    /// 12 个码逐一精确断言 word()（现只在消息断言里间接出现），并断言词表与
    /// serde 序列化同源（serde_json::to_string == "\"word\""）。
    #[test]
    fn mapper_code_words_match_serialization() {
        for (code, word) in [
            (MapperCode::Dollar, "DOLLAR"),
            (MapperCode::IncludeCycle, "INCLUDE_CYCLE"),
            (MapperCode::IncludeUnresolved, "INCLUDE_UNRESOLVED"),
            (MapperCode::XmlUnparsable, "XML_UNPARSABLE"),
            (MapperCode::UnknownElement, "UNKNOWN_ELEMENT"),
            (MapperCode::EmptyStatement, "EMPTY_STATEMENT"),
            (MapperCode::NamespaceMissing, "NAMESPACE_MISSING"),
            (MapperCode::LangUnsupported, "LANG_UNSUPPORTED"),
            (MapperCode::ParamExprInvalid, "PARAM_EXPR_INVALID"),
            (MapperCode::OtherwiseDuplicate, "OTHERWISE_DUPLICATE"),
            (MapperCode::DuplicateId, "DUPLICATE_ID"),
            (MapperCode::VariantBudgetExceeded, "VARIANT_BUDGET_EXCEEDED"),
        ] {
            assert_eq!(code.word(), word, "word 词表");
            assert_eq!(
                serde_json::to_string(&code).expect("serialize").as_str(),
                format!(r#""{word}""#),
                "{word} 词表与序列化同源"
            );
        }
    }
}
