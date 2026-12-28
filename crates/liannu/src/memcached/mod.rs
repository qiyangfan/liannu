//! Memcached 1.6.47 文本与 meta 协议命令静态分析。

mod commands_data;

use crate::envelope::{build, EnvelopeBuild, EvidenceCategory, ModelEnvelope, ModelKind};
use commands_data::{CommandEntry, Risk, COMMANDS};
use serde::Serialize;

/// Memcached 分析负载契约版本。
pub const CONTRACT_VERSION: &str = "memcached-analysis/1";

/// 默认输入字节上限。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 64 * 1024;

/// 输入解析选项。
#[derive(Debug, Clone, Copy)]
pub struct MemcachedOptions {
    pub max_input_bytes: usize,
}

impl Default for MemcachedOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

/// 调用方声明的产品身份；版本声明只用于外壳来源字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemcachedDeclaration {
    pub product: String,
    pub declared_version: String,
}

/// 登记表证据等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MemcachedEvidenceGrade {
    OfficialProtocolDocument,
}

/// 可查询的 Memcached 命令登记项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MemcachedCommandEntry {
    pub name: &'static str,
    pub category: &'static str,
    pub min_args: usize,
    pub max_args: Option<usize>,
    pub optional_noreply: bool,
    pub evidence_grade: MemcachedEvidenceGrade,
    pub official_source: &'static str,
    pub section: &'static str,
}

/// 稳定输入错误码。
/// 模型发现码。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MemcachedCode {
    InputMalformed,
    InputTooLarge,
    ArityMismatch,
    UnknownCommand,
    KeyspaceScan,
    DestructiveCommand,
    AdminCommand,
}

/// 一条 Memcached 风险发现。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MemcachedFinding {
    pub code: MemcachedCode,
    pub message: String,
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    crate::envelope::fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// Memcached 模型负载。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct MemcachedPayload {
    #[schemars(schema_with = "contract_version_schema")]
    pub contract_version: &'static str,
    /// 协议命令名；无法解析时为空串。
    pub command: String,
    /// get/gets/gat/gats 请求中的 key 数量，其余命令为 null。
    pub key_count: Option<usize>,
    pub findings: Vec<MemcachedFinding>,
}

/// 已解析的请求形态；内容错误保留为模型内 ERROR 请求。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum MemcachedRequest {
    Command {
        name: String,
        args: Vec<String>,
    },
    Unsupported {
        name: String,
    },
    Invalid {
        code: MemcachedInvalidCode,
        message: String,
    },
}

/// Invalid 通道的稳定码（封闭枚举）：analyze 边界的映射由编译器穷尽——
/// 曾经 `&'static str` 通道靠手写映射臂回接 code:: 串，通配兜底会把未来
/// 新码静默标成 INPUT_MALFORMED（方向安全但码错，评审 2026-12-27 A-3）。
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
pub enum MemcachedInvalidCode {
    Malformed,
    TooLarge,
    ArityMismatch,
}

/// Memcached 分析输入。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct MemcachedInput {
    pub product: String,
    pub declared_version: String,
    pub request: MemcachedRequest,
}

fn lookup(name: &str) -> Option<&'static CommandEntry> {
    COMMANDS
        .binary_search_by(|entry| entry.name.cmp(name))
        .ok()
        .map(|index| &COMMANDS[index])
}

/// 按大小写敏感的协议命令名查询登记项。
pub fn command_registry_entry(name: &str) -> Option<MemcachedCommandEntry> {
    let entry = lookup(name)?;
    Some(MemcachedCommandEntry {
        name: entry.name,
        category: entry.category.as_str(),
        min_args: entry.min_args,
        max_args: entry.max_args,
        optional_noreply: entry.optional_noreply,
        evidence_grade: MemcachedEvidenceGrade::OfficialProtocolDocument,
        official_source: commands_data::official_source(),
        section: entry.section,
    })
}

/// 解析 JSON 命令数组；格式与参数错误保留为 ERROR 报告输入。
pub fn parse_input(
    raw: &str,
    declaration: MemcachedDeclaration,
    options: &MemcachedOptions,
) -> Result<MemcachedInput, crate::envelope::EnvelopeError> {
    let MemcachedDeclaration {
        product,
        declared_version,
    } = declaration;
    crate::envelope::validate_declaration(&product, &declared_version)?;
    let invalid = |code: MemcachedInvalidCode, message: String| {
        Ok(MemcachedInput {
            product: product.clone(),
            declared_version: declared_version.clone(),
            request: MemcachedRequest::Invalid { code, message },
        })
    };
    let value = match crate::envelope::gate_input(
        raw,
        options.max_input_bytes,
        "invalid command json",
        |_| Ok(()),
    ) {
        Ok(value) => value,
        Err(crate::envelope::InputGateError::TooLarge(message)) => {
            return invalid(MemcachedInvalidCode::TooLarge, message)
        }
        Err(crate::envelope::InputGateError::Malformed(message)) => {
            return invalid(MemcachedInvalidCode::Malformed, message)
        }
        Err(crate::envelope::InputGateError::Model(_)) => {
            // 中段钩子是 |_| Ok(())：本模型无前置检查，该臂不可达。
            unreachable!("no-op middle hook never fails")
        }
    };
    let Some(items) = value.as_array() else {
        return invalid(
            MemcachedInvalidCode::Malformed,
            "command input must be a json array of strings; inline and object forms are rejected"
                .to_string(),
        );
    };
    if items.is_empty() {
        return invalid(
            MemcachedInvalidCode::Malformed,
            "command array must not be empty".to_string(),
        );
    }

    let mut parts = Vec::with_capacity(items.len());
    for item in items {
        let Some(text) = item.as_str() else {
            return invalid(
                MemcachedInvalidCode::Malformed,
                "every command array element must be a string".to_string(),
            );
        };
        parts.push(text.to_string());
    }
    let head = parts.remove(0);
    if head.is_empty() || head.chars().any(char::is_whitespace) {
        return invalid(
            MemcachedInvalidCode::Malformed,
            "command name must be one non-empty protocol token".to_string(),
        );
    }

    let compound = parts.first().map(|argument| format!("{head} {argument}"));
    let (name, args, registered) = if let Some((name, entry)) = compound
        .as_deref()
        .and_then(|name| lookup(name).map(|entry| (name, entry)))
    {
        (name.to_string(), parts[1..].to_vec(), Some(entry))
    } else if let Some(entry) = lookup(&head) {
        if head == "stats" && !parts.is_empty() {
            return Ok(MemcachedInput {
                product,
                declared_version,
                request: MemcachedRequest::Unsupported {
                    name: compound.unwrap_or(head),
                },
            });
        }
        (head, parts, Some(entry))
    } else {
        let name = if head == "lru_crawler" || head == "lru" || head == "slabs" {
            compound.unwrap_or(head)
        } else {
            head
        };
        (name, parts, None)
    };

    let Some(entry) = registered else {
        return Ok(MemcachedInput {
            product,
            declared_version,
            request: MemcachedRequest::Unsupported { name },
        });
    };
    if let Err((error_code, message)) = validate_command(entry, &args) {
        return invalid(error_code, message);
    }

    Ok(MemcachedInput {
        product,
        declared_version,
        request: MemcachedRequest::Command { name, args },
    })
}

fn validate_command(
    entry: &CommandEntry,
    args: &[String],
) -> Result<(), (MemcachedInvalidCode, String)> {
    let arity_matches =
        args.len() >= entry.min_args && entry.max_args.is_none_or(|maximum| args.len() <= maximum);
    if !arity_matches {
        return Err((
            MemcachedInvalidCode::ArityMismatch,
            format!(
                "command {} expects {}..{} arguments; received {}",
                entry.name,
                entry.min_args,
                entry
                    .max_args
                    .map_or_else(|| "unbounded".to_string(), |value| value.to_string()),
                args.len()
            ),
        ));
    }
    if entry.name != "flush_all"
        && entry.optional_noreply
        && args.len() > entry.min_args
        && args.last().map(String::as_str) != Some("noreply")
    {
        return Err((
            MemcachedInvalidCode::Malformed,
            format!(
                "command {} only accepts noreply as its optional trailing argument",
                entry.name
            ),
        ));
    }

    for index in entry.integer_args {
        if !args
            .get(*index)
            .is_some_and(|value| value.parse::<i128>().is_ok())
        {
            return Err((
                MemcachedInvalidCode::Malformed,
                format!(
                    "command {} argument {} must be an integer",
                    entry.name,
                    index + 1
                ),
            ));
        }
    }
    for index in entry.decimal_args {
        let valid = args
            .get(*index)
            .and_then(|value| value.parse::<f64>().ok())
            .is_some_and(f64::is_finite);
        if !valid {
            return Err((
                MemcachedInvalidCode::Malformed,
                format!(
                    "command {} argument {} must be a finite number",
                    entry.name,
                    index + 1
                ),
            ));
        }
    }
    if let Some(start) = entry.key_start {
        let keys = args.iter().skip(start);
        let multiple_keys = matches!(entry.name, "get" | "gets" | "gat" | "gats");
        for key in keys.take(if multiple_keys { usize::MAX } else { 1 }) {
            if key.is_empty()
                || key.len() > 250
                || key
                    .chars()
                    .any(|character| character.is_control() || character.is_whitespace())
            {
                return Err((
                    MemcachedInvalidCode::Malformed,
                    format!(
                        "command {} contains a key that violates the 250-byte key limit",
                        entry.name
                    ),
                ));
            }
        }
    }

    match entry.name {
        "flush_all" => validate_flush_all(args)?,
        "lru mode" if !matches!(args.first().map(String::as_str), Some("flat" | "segmented")) => {
            return Err((
                MemcachedInvalidCode::Malformed,
                "lru mode expects flat or segmented".to_string(),
            ));
        }
        "lru_crawler crawl" if !valid_class_list(&args[0], false) => {
            return Err((
                MemcachedInvalidCode::Malformed,
                "lru_crawler crawl expects class ids or all".to_string(),
            ));
        }
        "lru_crawler metadump" | "lru_crawler mgdump" if !valid_class_list(&args[0], true) => {
            return Err((
                MemcachedInvalidCode::Malformed,
                "lru_crawler dump expects class ids, all, or hash".to_string(),
            ));
        }
        "shutdown" if args.first().is_some_and(|value| value != "graceful") => {
            return Err((
                MemcachedInvalidCode::Malformed,
                "shutdown only accepts graceful as an argument".to_string(),
            ));
        }
        "slabs automove" if !matches!(args.first().map(String::as_str), Some("0" | "1" | "2")) => {
            return Err((
                MemcachedInvalidCode::Malformed,
                "slabs automove expects 0, 1, or 2".to_string(),
            ));
        }
        "watch"
            if args.iter().any(|argument| {
                !matches!(
                    argument.as_str(),
                    "fetchers"
                        | "mutations"
                        | "evictions"
                        | "connevents"
                        | "proxyreqs"
                        | "proxyevents"
                        | "proxyuser"
                        | "deletions"
                )
            }) =>
        {
            return Err((
                MemcachedInvalidCode::Malformed,
                "watch contains an unregistered watcher".to_string(),
            ));
        }
        _ => {}
    }
    Ok(())
}

fn validate_flush_all(args: &[String]) -> Result<(), (MemcachedInvalidCode, String)> {
    let valid = match args {
        [] => true,
        [noreply] if noreply == "noreply" => true,
        [delay] => delay.parse::<i128>().is_ok(),
        [delay, noreply] => delay.parse::<i128>().is_ok() && noreply == "noreply",
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err((
            MemcachedInvalidCode::Malformed,
            "flush_all expects [delay] [noreply] in protocol order".to_string(),
        ))
    }
}

fn valid_class_list(value: &str, allow_hash: bool) -> bool {
    if value == "all" || (allow_hash && value == "hash") {
        return true;
    }
    !value.is_empty()
        && value.split(',').all(|class_id| {
            !class_id.is_empty() && class_id.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// 分析一个 Memcached 命令数组并构造共享证据外壳。
pub fn analyze(input: &MemcachedInput) -> ModelEnvelope {
    let (command, key_count, findings) = match &input.request {
        MemcachedRequest::Invalid {
            code: error_code,
            message,
        } => (
            String::new(),
            None,
            vec![MemcachedFinding {
                code: match *error_code {
                    MemcachedInvalidCode::TooLarge => MemcachedCode::InputTooLarge,
                    MemcachedInvalidCode::ArityMismatch => MemcachedCode::ArityMismatch,
                    MemcachedInvalidCode::Malformed => MemcachedCode::InputMalformed,
                },
                message: message.clone(),
            }],
        ),
        MemcachedRequest::Unsupported { name } => {
            (
                name.clone(),
                None,
                vec![MemcachedFinding {
                    code: MemcachedCode::UnknownCommand,
                    message: if name.starts_with("stats ") {
                        format!("{name} is not registered; stats arguments are undocumented and may change")
                    } else {
                        format!("{name} is not registered; Memcached command names are lowercase and case-sensitive")
                    },
                }],
            )
        }
        MemcachedRequest::Command { name, args } => {
            let entry = lookup(name).expect("parsed command must have a registry entry");
            let key_count = match name.as_str() {
                "get" | "gets" => Some(args.len()),
                "gat" | "gats" => Some(args.len() - 1),
                _ => None,
            };
            let findings = match entry.risk {
                Risk::Pass => Vec::new(),
                Risk::Destructive => vec![MemcachedFinding {
                    code: MemcachedCode::DestructiveCommand,
                    message: "flush_all invalidates entries updated before its execution time without immediately releasing memory; disable it with the server -F option".to_string(),
                }],
                Risk::Administration => vec![MemcachedFinding {
                    code: MemcachedCode::AdminCommand,
                    message: if name == "shutdown" {
                        "shutdown stops the daemon and is enabled only with the server -A option".to_string()
                    } else {
                        format!("{name} changes daemon operation or exposes an operator interface")
                    },
                }],
                Risk::KeyspaceScan => vec![MemcachedFinding {
                    code: MemcachedCode::KeyspaceScan,
                    message: format!("{name} enumerates cached keys; the server -X option disables stats cachedump and lru_crawler metadump"),
                }],
            };
            (name.clone(), key_count, findings)
        }
    };

    let verdict = crate::envelope::verdict_for(
        findings.iter().any(|finding| {
            matches!(
                finding.code,
                MemcachedCode::InputMalformed
                    | MemcachedCode::InputTooLarge
                    | MemcachedCode::ArityMismatch
            )
        }),
        !findings.is_empty(),
    );
    let payload = serde_json::to_value(MemcachedPayload {
        contract_version: CONTRACT_VERSION,
        command,
        key_count,
        findings,
    })
    .expect("Memcached payload serialization cannot fail");
    build(EnvelopeBuild {
        model: ModelKind::Memcached,
        product: input.product.clone(),
        declared_version: input.declared_version.clone(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: crate::envelope::SamplingCompleteness::Complete,
        time_window: None,
        verdict,
        payload,
    })
    .expect("validated Memcached declaration and integer payload")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Verdict;

    fn report(raw: &str) -> ModelEnvelope {
        let input = parse_input(
            raw,
            MemcachedDeclaration {
                product: "Memcached".to_string(),
                declared_version: "1.6.47".to_string(),
            },
            &MemcachedOptions::default(),
        )
        .expect("declaration");
        analyze(&input)
    }

    fn has_code(envelope: &ModelEnvelope, code: &str) -> bool {
        envelope.payload["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == code)
    }

    #[test]
    fn flush_all_variants_are_blocked_and_single_key_deletes_pass() {
        for raw in [
            r#"["flush_all"]"#,
            r#"["flush_all","120"]"#,
            r#"["flush_all","noreply"]"#,
            r#"["flush_all","120","noreply"]"#,
        ] {
            let envelope = report(raw);
            assert_eq!(envelope.verdict, Verdict::Blocked, "{raw}");
            assert!(has_code(&envelope, "DESTRUCTIVE_COMMAND"), "{raw}");
        }
        for raw in [r#"["delete","k"]"#, r#"["md","k","I"]"#] {
            let envelope = report(raw);
            assert_eq!(envelope.verdict, Verdict::Pass, "{raw}");
            assert!(!has_code(&envelope, "DESTRUCTIVE_COMMAND"), "{raw}");
        }
        let envelope = report(r#"["flush_all"]"#);
        assert_eq!(envelope.model(), ModelKind::Memcached);
        assert_eq!(envelope.evidence(), EvidenceCategory::StaticRequest);
        assert_eq!(
            envelope.completeness(),
            crate::envelope::SamplingCompleteness::Complete
        );
        assert_eq!(envelope.payload["contract_version"], CONTRACT_VERSION);
    }

    #[test]
    fn administration_and_keyspace_dump_commands_are_blocked() {
        for raw in [
            r#"["shutdown"]"#,
            r#"["cache_memlimit","64"]"#,
            r#"["watch","fetchers"]"#,
            r#"["stats","cachedump","1","100"]"#,
            r#"["lru_crawler","metadump","all"]"#,
            r#"["lru_crawler","mgdump","all"]"#,
        ] {
            let envelope = report(raw);
            assert_eq!(envelope.verdict, Verdict::Blocked, "{raw}");
        }
        assert!(has_code(
            &report(r#"["stats","cachedump","1","100"]"#),
            "KEYSPACE_SCAN"
        ));
        assert!(has_code(
            &report(r#"["lru_crawler","metadump","all"]"#),
            "KEYSPACE_SCAN"
        ));
        assert!(has_code(
            &report(r#"["lru_crawler","mgdump","all"]"#),
            "KEYSPACE_SCAN"
        ));
        let stats = report(r#"["stats"]"#);
        assert_eq!(stats.verdict, Verdict::Pass);
        assert!(!has_code(&stats, "KEYSPACE_SCAN"));
    }

    #[test]
    fn command_case_and_unregistered_stats_shapes_fail_closed() {
        for raw in [r#"["GET","k"]"#, r#"["stats","sizes"]"#, r#"["foobar"]"#] {
            let envelope = report(raw);
            assert_eq!(envelope.verdict, Verdict::Blocked, "{raw}");
            assert!(has_code(&envelope, "UNKNOWN_COMMAND"), "{raw}");
        }
        assert_eq!(
            command_registry_entry("get")
                .expect("get entry")
                .evidence_grade,
            MemcachedEvidenceGrade::OfficialProtocolDocument
        );
        assert!(command_registry_entry("GET").is_none());
    }

    #[test]
    fn invalid_input_shape_arity_key_and_numbers_are_errors() {
        for raw in [
            "{}",
            "[]",
            r#"["set","k"]"#,
            r#"["get","key with spaces"]"#,
            r#"["set","k","zero","0","0"]"#,
            r#"["get",42]"#,
        ] {
            assert_eq!(report(raw).verdict, Verdict::Error, "{raw}");
        }
        let long_key = format!(r#"["get","{}"]"#, "k".repeat(251));
        assert_eq!(report(&long_key).verdict, Verdict::Error);
    }

    #[test]
    fn multikey_reads_report_count_and_version_is_declaration_only() {
        let first = report(r#"["get","k1","k2","k3"]"#);
        assert_eq!(first.verdict, Verdict::Pass);
        assert_eq!(first.payload["key_count"], 3);

        let second = analyze(
            &parse_input(
                r#"["get","k1","k2","k3"]"#,
                MemcachedDeclaration {
                    product: "Memcached".to_string(),
                    declared_version: "1.6.30".to_string(),
                },
                &MemcachedOptions::default(),
            )
            .expect("declaration"),
        );
        assert_eq!(first.verdict, second.verdict);
        assert_eq!(first.payload, second.payload);
    }

    #[test]
    fn oversized_input_is_an_error_report() {
        // 与 redis/mongo 同口径：超限是稳定 ERROR 报告，不是绑定层异常。
        let raw = serde_json::to_string(&["get", &"x".repeat(70 * 1024)]).expect("request json");
        let input = parse_input(
            &raw,
            MemcachedDeclaration {
                product: "Memcached".to_string(),
                declared_version: "1.6.47".to_string(),
            },
            &MemcachedOptions::default(),
        )
        .expect("declaration");
        assert!(matches!(
            input.request,
            MemcachedRequest::Invalid { ref code, .. } if matches!(code, MemcachedInvalidCode::TooLarge)
        ));
        let envelope = analyze(&input);
        assert_eq!(envelope.verdict, Verdict::Error);
        assert!(has_code(&envelope, "INPUT_TOO_LARGE"));
    }

    #[test]
    fn bare_compound_commands_fail_on_missing_arguments_instead_of_panicking() {
        // validate_command 对 crawl/metadump/mgdump 直接取 args[0]，安全性依赖
        // 「登记表 min_args≥1 + arity 校验前置」的数据-代码耦合；本用例把
        // 「缺参走 ARITY_MISMATCH 而非 panic」钉死，登记项调整时此处先红。
        for raw in [
            r#"["lru_crawler","crawl"]"#,
            r#"["lru_crawler","metadump"]"#,
            r#"["lru_crawler","mgdump"]"#,
        ] {
            let envelope = report(raw);
            assert_eq!(envelope.verdict, Verdict::Error, "{raw}");
            assert!(has_code(&envelope, "ARITY_MISMATCH"), "{raw}");
        }
    }

    #[test]
    fn every_registered_name_is_anchored_in_the_frozen_official_documents() {
        // 人工甄别（043 D3：官方无机器可读元数据，不建生成管线）的机器化下限：
        // 每个登记名必须能在冻结官方文档中溯源——字面包含，或进例外清单并
        // 断言其出处行真实存在。新增无出处条目时此处先红。
        const SNAPSHOT: &str =
            include_str!("../../../../corpus/memcached/metadata/protocol-1.6.47.txt");
        const MAN_PAGE: &str =
            include_str!("../../../../corpus/memcached/metadata/memcached-1.6.47.1");
        for entry in COMMANDS {
            if SNAPSHOT.contains(entry.name) {
                continue;
            }
            let anchored = match entry.name {
                // protocol.txt:1057 `lru <tune|mode|temp_ttl> <option list>`
                "lru mode" | "lru temp_ttl" => SNAPSHOT.contains("lru <tune|mode|temp_ttl>"),
                // protocol.txt:1093 `lru_crawler <enable|disable>`
                "lru_crawler disable" | "lru_crawler enable" => {
                    SNAPSHOT.contains("lru_crawler <enable|disable>")
                }
                // protocol.txt:1149 散文引用 + 手册页 -X 明文（风险级的直接出处）
                "stats cachedump" => SNAPSHOT.contains("Similar to \"cachedump\"")
                    && MAN_PAGE.contains(
                        "Disables the \"stats cachedump\" and \"lru_crawler metadump\" commands.",
                    ),
                _ => false,
            };
            assert!(
                anchored,
                "registered name {:?} has no anchor in the frozen official documents",
                entry.name
            );
        }
    }

    #[test]
    fn registry_is_sorted_and_each_entry_has_a_protocol_section() {
        assert!(COMMANDS.windows(2).all(|pair| pair[0].name < pair[1].name));
        assert!(COMMANDS.iter().all(|entry| !entry.section.is_empty()));
        let flush_all = command_registry_entry("flush_all").expect("flush_all");
        assert!(flush_all.optional_noreply);
        assert_eq!(flush_all.official_source, commands_data::official_source());
        let cachedump = command_registry_entry("stats cachedump").expect("cachedump");
        assert_eq!(cachedump.min_args, 0);
        assert_eq!(cachedump.max_args, None);
    }

    #[test]
    fn multikey_validation_checks_every_key_and_payload_has_no_runtime_fields() {
        assert_eq!(
            report(r#"["get","first","second with spaces"]"#).verdict,
            Verdict::Error
        );
        let payload = report(r#"["get","first","second"]"#).payload;
        let keys = payload
            .as_object()
            .expect("payload object")
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            keys,
            ["command", "contract_version", "findings", "key_count"]
                .into_iter()
                .collect()
        );
    }
}
