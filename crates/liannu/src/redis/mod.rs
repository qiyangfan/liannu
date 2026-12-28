//! Redis 命令静态分析（034）：命令名 + 参数数组（RESP 数组文本形式）→
//! 结构风险报告。
//!
//! 证据骨架 = 官方命令元数据登记表（`commands_data.rs`，生成物）：flags /
//! ACL 类别 / 复杂度带 / arity 逐字段保留，规则判定读登记表类别而非硬编码
//! 命令名。甄别口径（change 034 research.md）：`DESTRUCTIVE` 不是官方 flag、
//! `@dangerous` 是 ACL 类别，破坏性类别自命名不撞官方术语；scripting 组 +
//! EVAL/FCALL/FUNCTION LOAD = 脚本执行面（脚本体不做语义分析——诚实边界）；
//! 大键/热键/TTL 实值/热度是运行时观测，静态一律不声称。
//!
//! Valkey：官方兼容承诺止于 Redis OSS ≤ 7.2，登记表冻结 Redis 8.12；Valkey
//! 特有命令不在表内 → fail-closed 拦截，说明文本附 Valkey-only 提示（注记
//! 只作展示，不参与判定——两个声明下判定逐字节相同）。

mod commands_data;

use crate::envelope::{build, EnvelopeBuild, EvidenceCategory, ModelEnvelope, ModelKind};
use commands_data::{CommandEntry, COMMANDS};
use serde::{Deserialize, Serialize};

/// 负载契约版本。
pub const CONTRACT_VERSION: &str = "redis-analysis/1";

/// 输入上限默认值。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 64 * 1024;

/// 输入选项。
#[derive(Debug, Clone, Copy)]
pub struct RedisOptions {
    pub max_input_bytes: usize,
}

impl Default for RedisOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
        }
    }
}

/// 来源声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedisDeclaration {
    pub product: String,
    pub declared_version: String,
}

/// 登记表证据等级。Redis 命令登记以版本化官方机器可读元数据为依据；复杂度带另按官方
/// complexity 字符串机械推导。该等级描述元数据来源，不等同于 SQL 方言的 A/B 差分裁判等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RedisEvidenceGrade {
    OfficialCommandMetadata,
}

/// Redis 命令登记条目，可由 [`command_registry_entry`] 查询。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedisCommandEntry {
    pub name: &'static str,
    pub arity: i32,
    pub flags: &'static [&'static str],
    pub acl: &'static str,
    pub group: &'static str,
    pub since: &'static str,
    pub complexity_band: &'static str,
    pub evidence_grade: RedisEvidenceGrade,
    pub official_source: &'static str,
}

/// 稳定输入错误码。
/// 拦截码（封闭码表；`DESTRUCTIVE_COMMAND` 为自命名类别——官方无 DESTRUCTIVE
/// flag，`@dangerous` 是 ACL 类别）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RedisCode {
    // 错误级。
    InputMalformed,
    InputTooLarge,
    ArityMismatch,
    // 拦截级。
    UnknownCommand,
    KeyspaceScan,
    UnboundedRead,
    DestructiveCommand,
    AdminCommand,
    ScriptExecution,
    NoExpiryWrite,
}

/// 一条发现。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RedisFinding {
    pub code: RedisCode,
    pub message: String,
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    crate::envelope::fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// 模型负载。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RedisPayload {
    #[schemars(schema_with = "contract_version_schema")]
    pub contract_version: &'static str,
    /// 归一后的命令名（UPPERCASE）；解析失败为空串。
    pub command: String,
    /// 官方登记的引入版本（登记表事实）。
    pub since: &'static str,
    /// 官方复杂度带的机械推导（fast / scaled / other）。
    pub complexity_band: &'static str,
    /// 批量扇出键数（MGET/MSET/DEL/UNLINK/SINTER/SUNION/SDIFF 等按 arity
    /// 可静态计数；其余为 null）。
    pub key_count: Option<usize>,
    pub findings: Vec<RedisFinding>,
}

/// 解析后的请求形态（失败捕获为变体）。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub enum RedisRequest {
    Command {
        name: String,
        args: Vec<String>,
    },
    /// 形合法但未登记：fail-closed 拦截（兜底不能放行）。
    Unsupported {
        name: String,
    },
    Invalid {
        code: RedisInvalidCode,
        message: String,
    },
}

/// Invalid 通道的稳定码（封闭枚举）：analyze 边界的映射由编译器穷尽——
/// 曾经 `&'static str` 通道靠手写映射臂回接 code:: 串，通配兜底会把未来
/// 新码静默标成对应的 INPUT_MALFORMED（方向安全但码错，评审 2026-12-27 A-3）。
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
pub enum RedisInvalidCode {
    Malformed,
    TooLarge,
    ArityMismatch,
}

/// 分析输入。
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct RedisInput {
    pub product: String,
    pub declared_version: String,
    pub request: RedisRequest,
}

/// Valkey 特有命令（官方 valkey.io 有、Redis 8.12 登记表无；只用于
/// UNKNOWN_COMMAND 的展示性提示，不参与判定）。
/// 甄别记录：CLUSTER SYNCSLOTS / DELEX（8.4）/ HOTKEYS GET（8.6）/ HOTKEYS RESET /
/// MSETEX 已被 Redis 8.12 收编（research 初判过时），从本清单剔除。
const VALKEY_ONLY: &[&str] = &[
    "ACL DELROLE",
    "ACL DIGEST",
    "ACL GETROLE",
    "ACL ROLES",
    "ACL SETROLE",
    "CLUSTERSCAN",
    "CLUSTER CANCELSLOTMIGRATIONS",
    "CLUSTER GETSLOTMIGRATIONS",
    "CLUSTER MIGRATESLOTS",
    "COMMANDLOG",
    "COMMANDLOG GET",
    "COMMANDLOG LEN",
    "COMMANDLOG RESET",
    "CONFIG INFO",
    "DELIFEQ",
    "HOTKEYS",
    "INCRX",
    "SCRIPT SHOW",
];

/// 登记表查找（表按名字典序，二分）。
fn lookup(name: &str) -> Option<&'static CommandEntry> {
    COMMANDS
        .binary_search_by(|e| e.name.cmp(name))
        .ok()
        .map(|i| &COMMANDS[i])
}

/// 查询一个 Redis 8.12 命令登记条目；命令名按 ASCII 大小写不敏感匹配。
pub fn command_registry_entry(name: &str) -> Option<RedisCommandEntry> {
    let normalized = name.to_ascii_uppercase();
    let entry = lookup(&normalized)?;
    Some(RedisCommandEntry {
        name: entry.name,
        arity: entry.arity,
        flags: entry.flags,
        acl: entry.acl,
        group: entry.group,
        since: entry.since,
        complexity_band: entry.band.as_str(),
        evidence_grade: entry.evidence_grade,
        official_source: entry.official_source,
    })
}

/// 解析输入（入口边界调用）。
///
/// 来源声明为空是调用方用法错误层（Err）；输入内容问题（大小 / 歧义键与
/// 非法 JSON / 非数组 / 非字符串元素 / arity 不合）捕获为 `Invalid`，产出
/// ERROR 报告。inline 遗留形态与对象形态一律拒收（spec 输入形态场景）；
/// JSON 须经共享歧义键闸门（031 红线，与其他模型入口同口径）。
pub fn parse_input(
    raw: &str,
    declaration: RedisDeclaration,
    options: &RedisOptions,
) -> Result<RedisInput, crate::envelope::EnvelopeError> {
    let RedisDeclaration {
        product,
        declared_version,
    } = declaration;
    crate::envelope::validate_declaration(&product, &declared_version)?;
    let invalid = |code: RedisInvalidCode, message: String| {
        Ok(RedisInput {
            product: product.clone(),
            declared_version: declared_version.clone(),
            request: RedisRequest::Invalid { code, message },
        })
    };
    let value: serde_json::Value = match crate::envelope::gate_input(
        raw,
        options.max_input_bytes,
        "invalid command json",
        |_| Ok(()),
    ) {
        Ok(v) => v,
        Err(crate::envelope::InputGateError::TooLarge(message)) => {
            return invalid(RedisInvalidCode::TooLarge, message)
        }
        Err(crate::envelope::InputGateError::Malformed(message)) => {
            return invalid(RedisInvalidCode::Malformed, message)
        }
        Err(crate::envelope::InputGateError::Model(_)) => {
            // 中段钩子是 |_| Ok(())：本模型无前置检查，该臂不可达。
            unreachable!("no-op middle hook never fails")
        }
    };
    // 数组形态：首元素命令名（大小写不敏感，按登记归一），其余为字符串参数。
    let Some(items) = value.as_array() else {
        return invalid(
            RedisInvalidCode::Malformed,
            "command input must be a json array of strings (RESP array form); inline \
             legacy format and object form are rejected"
                .to_string(),
        );
    };
    if items.is_empty() {
        return invalid(
            RedisInvalidCode::Malformed,
            "command array must not be empty".to_string(),
        );
    }
    let mut parts: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        match item.as_str() {
            Some(s) => parts.push(s.to_string()),
            None => {
                return invalid(
                    RedisInvalidCode::Malformed,
                    "every array element must be a string (RESP bulk string form)".to_string(),
                )
            }
        }
    }
    let head = parts.remove(0).to_ascii_uppercase();
    // 容器子命令归一：RESP 里 "CONFIG SET x" 的命令名是 CONFIG、子命令是首参数；
    // 登记表按官方全名（CONFIG SET）登记——首查裸名，未中且首参数可拼接时按
    // 全名重查，命中则子命令并入命令名。
    let (name, args, entry) = if let Some(entry) = lookup(&head) {
        (head.clone(), parts, entry)
    } else if let Some(first) = parts.first() {
        let joined = format!("{head} {}", first.to_ascii_uppercase());
        match lookup(&joined) {
            Some(entry) => (joined, parts[1..].to_vec(), entry),
            None => {
                // 展示名用拼接全名（如 CONFIG INFO），Valkey-only 提示按全名匹配。
                return Ok(RedisInput {
                    product,
                    declared_version,
                    request: RedisRequest::Unsupported { name: joined },
                });
            }
        }
    } else {
        return Ok(RedisInput {
            product,
            declared_version,
            request: RedisRequest::Unsupported { name: head },
        });
    };
    // arity 官方语义：个数含命令名本身（容器子命令的全名占多个词）。
    // 正数=固定个数；负数=最少 |arity| 个词（即全名词数之外至少 |arity|-词数 个参数）。
    let words = name.split_whitespace().count();
    let required = entry.arity.unsigned_abs() as usize;
    let required_args = required.saturating_sub(words);
    let ok = if entry.arity > 0 {
        args.len() == required_args
    } else {
        args.len() >= required_args
    };
    if !ok {
        return invalid(
            RedisInvalidCode::ArityMismatch,
            format!(
                "command {name} expects {} arguments (official arity {}), got {}",
                if entry.arity > 0 {
                    format!("exactly {required_args}")
                } else {
                    format!("at least {required_args}")
                },
                entry.arity,
                args.len()
            ),
        );
    }
    if let Some(message) = command_shape_error(&name, &args) {
        return invalid(RedisInvalidCode::ArityMismatch, message);
    }
    Ok(RedisInput {
        product,
        declared_version,
        request: RedisRequest::Command { name, args },
    })
}

/// 分析入口。不变量：`input` 经 [`parse_input`] 构造（声明非空由其保证）。
pub fn analyze(input: &RedisInput) -> ModelEnvelope {
    let (verdict, payload) = match &input.request {
        RedisRequest::Invalid { code, message } => {
            let redis_code = match *code {
                RedisInvalidCode::TooLarge => RedisCode::InputTooLarge,
                RedisInvalidCode::ArityMismatch => RedisCode::ArityMismatch,
                RedisInvalidCode::Malformed => RedisCode::InputMalformed,
            };
            (
                // Invalid 一律 ERROR（031 口径）：输入层拒绝不属于静态发现。
                crate::report::Verdict::Error,
                RedisPayload {
                    contract_version: CONTRACT_VERSION,
                    command: String::new(),
                    since: "",
                    complexity_band: "other",
                    key_count: None,
                    findings: vec![RedisFinding {
                        code: redis_code,
                        message: message.clone(),
                    }],
                },
            )
        }
        RedisRequest::Unsupported { name } => {
            let valkey_hint = if VALKEY_ONLY.contains(&name.as_str()) {
                "; this name is a Valkey-only command per valkey.io (the registry is \
                 frozen at Redis 8.12)"
            } else {
                ""
            };
            (
                crate::report::Verdict::Blocked,
                RedisPayload {
                    contract_version: CONTRACT_VERSION,
                    command: name.clone(),
                    since: lookup(name).map(|e| e.since).unwrap_or(""),
                    complexity_band: lookup(name).map(|e| e.band.as_str()).unwrap_or("other"),
                    key_count: None,
                    findings: vec![RedisFinding {
                        code: RedisCode::UnknownCommand,
                        message: format!(
                            "command {name:?} is not in the Redis 8.12 registry; refusing \
                             closed{valkey_hint}"
                        ),
                    }],
                },
            )
        }
        RedisRequest::Command { name, args } => {
            let entry = lookup(name).expect("registry entry exists for parsed command");
            let findings = run_rules(name, args, entry);
            let verdict = crate::envelope::verdict_for(false, !findings.is_empty());
            (
                verdict,
                RedisPayload {
                    contract_version: CONTRACT_VERSION,
                    command: name.clone(),
                    since: entry.since,
                    complexity_band: entry.band.as_str(),
                    key_count: batch_key_count(name, args),
                    findings,
                },
            )
        }
    };
    build(EnvelopeBuild {
        model: ModelKind::Redis,
        product: input.product.clone(),
        declared_version: input.declared_version.clone(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: crate::envelope::SamplingCompleteness::Complete,
        time_window: None,
        verdict,
        payload: serde_json::to_value(&payload).expect("redis payload serialization cannot fail"),
    })
    .expect("redis envelope declaration is non-empty by construction")
}

/// 批量扇出键数（静态可数的命令族）。
fn batch_key_count(name: &str, args: &[String]) -> Option<usize> {
    match name {
        "MGET" | "DEL" | "UNLINK" | "SINTER" | "SUNION" | "SDIFF" => Some(args.len()),
        "MSET" => Some(args.len() / 2),
        _ => None,
    }
}

fn command_shape_error(name: &str, args: &[String]) -> Option<String> {
    match name {
        "MSET" if !args.len().is_multiple_of(2) => {
            Some("MSET requires an even number of key/value arguments".to_string())
        }
        "BITCOUNT" if args.len() == 2 => {
            Some("BITCOUNT start and end arguments must be provided together".to_string())
        }
        "BITCOUNT" if args.len() > 4 => {
            Some("BITCOUNT accepts at most one BYTE/BIT mode".to_string())
        }
        "BITCOUNT"
            if args.len() == 4
                && !matches!(args[3].to_ascii_uppercase().as_str(), "BYTE" | "BIT") =>
        {
            Some("BITCOUNT mode must be BYTE or BIT".to_string())
        }
        "SORT" | "SORT_RO" => sort_has_limit(name, args).err(),
        _ => None,
    }
}

fn sort_has_limit(name: &str, args: &[String]) -> Result<bool, String> {
    let mut has_limit = false;
    let mut pos = 1;
    while pos < args.len() {
        let option = args[pos].to_ascii_uppercase();
        match option.as_str() {
            "BY" | "GET" => {
                if pos + 1 >= args.len() {
                    return Err(format!("SORT {option} requires a pattern"));
                }
                pos += 2;
            }
            "LIMIT" => {
                if pos + 2 >= args.len() {
                    return Err("SORT LIMIT requires offset and count".to_string());
                }
                let offset = args[pos + 1]
                    .parse::<i64>()
                    .map_err(|_| "SORT LIMIT offset must be an integer".to_string())?;
                let count = args[pos + 2]
                    .parse::<i64>()
                    .map_err(|_| "SORT LIMIT count must be an integer".to_string())?;
                if offset < 0 || count < 0 {
                    return Err("SORT LIMIT offset and count must be non-negative".to_string());
                }
                has_limit = true;
                pos += 3;
            }
            "ASC" | "DESC" | "ALPHA" => pos += 1,
            "STORE" if name == "SORT_RO" => return Err("SORT_RO does not accept STORE".to_string()),
            "STORE" => {
                if pos + 1 >= args.len() {
                    return Err("SORT STORE requires a destination key".to_string());
                }
                pos += 2;
            }
            _ => return Err(format!("unknown {name} option {:?}", args[pos])),
        }
    }
    Ok(has_limit)
}

/// 规则集：固定顺序，每码至多一条发现。分类读登记表（flags/group/band），
/// 参数形状类用官方选项词表。
fn run_rules(name: &str, args: &[String], entry: &CommandEntry) -> Vec<RedisFinding> {
    let mut findings = Vec::new();

    // 阻塞式全键空间扫描（官方 KEYS 页 WARNING：不要在常规应用代码使用）。
    if name == "KEYS" {
        findings.push(RedisFinding {
            code: RedisCode::KeyspaceScan,
            message: "KEYS performs a blocking scan over the whole keyspace (official: \
                      O(N) over all keys, \"don't use KEYS in your regular application \
                      code\" — use SCAN for incremental iteration)"
                .to_string(),
        });
    }

    // 无界集合读（官方复杂度以键内元素数为变量的命令族；形状可判定的按形状）。
    if let Some(note) = unbounded_read_shape(name, args) {
        findings.push(RedisFinding {
            code: RedisCode::UnboundedRead,
            message: note,
        });
    }

    // 破坏性（自命名甄别口径：官方无 DESTRUCTIVE flag、ACL 类别不可推导，
    // 登记表 destructive 字段即数据单点，名单维护在 gen_redis_commands 生成器）。
    if entry.destructive {
        let effect = match name {
            "SFLUSH" | "TRIMSLOTS" => "removes keys in the requested slot ranges",
            _ => "discards data at keyserver scale",
        };
        findings.push(RedisFinding {
            code: RedisCode::DestructiveCommand,
            message: format!(
                "{name} {effect} (official ACL categories: {}; \
                 key patterns do not constrain this command's target)",
                entry.acl
            ),
        });
    }

    // 管理面：登记表 admin flag（官方：normal applications will never need these）。
    if entry.flags.contains(&"ADMIN") {
        findings.push(RedisFinding {
            code: RedisCode::AdminCommand,
            message: format!(
                "{name} is an administrative command (official command flag admin; ACL \
                 categories: {} — \"normal applications will never need to use these\")",
                entry.acl
            ),
        });
    }

    // 脚本执行面（scripting 组 + 求值/装载形态；脚本体不做语义分析）。
    if entry.group == "SCRIPTING"
        && (name.starts_with("EVAL") || name.starts_with("FCALL") || name == "FUNCTION LOAD")
    {
        findings.push(RedisFinding {
            code: RedisCode::ScriptExecution,
            message: format!(
                "{name} is a server-side script execution surface (official: complexity \
                 \"depends on the script that is executed\"); the script body is NOT \
                 semantically analyzed — no claim is made about what it does"
            ),
        });
    }

    // 无过期写入（官方 SET 选项词表；覆盖清除既有 TTL 语义随说明）。
    if let Some(note) = no_expiry_write(name, args) {
        findings.push(RedisFinding {
            code: RedisCode::NoExpiryWrite,
            message: note,
        });
    }

    findings
}

/// 无界集合读形状（按官方复杂度与参数形状；返回说明或 None）。
fn unbounded_read_shape(name: &str, args: &[String]) -> Option<String> {
    let note = match name {
        "SMEMBERS" => Some(
            "SMEMBERS materializes the whole set (official: O(N) where N \
                           is the set cardinality) — use SSCAN/SCARD instead"
                .to_string(),
        ),
        "HGETALL" | "HKEYS" | "HVALS" => Some(format!(
            "{name} materializes the whole hash (official: O(N) where N is \
             the size of the hash) — use HSCAN/HMGET instead"
        )),
        "SINTER" | "SUNION" | "SDIFF" => Some(format!(
            "{name} materializes the full result set (official O(N*M) worst case / O(N) \
             over all given sets)"
        )),
        "ZUNION" | "ZINTER" => Some(format!(
            "{name} materializes the union/intersection server-side (official \
             O(N)+O(M*log(M)))"
        )),
        "SORT" | "SORT_RO" => {
            let bounded = sort_has_limit(name, args).unwrap_or(false);
            if bounded {
                None
            } else {
                Some(format!(
                    "{name} without a valid LIMIT materializes and sorts the whole list (official: \
                     O(N+M*log(M)); ACL category includes @dangerous)"
                ))
            }
        }
        "SPOP" => {
            if args.len() >= 2 {
                Some(
                    "SPOP with count removes and returns multiple members (official: \
                      O(N) where N is the passed count)"
                        .to_string(),
                )
            } else {
                None
            }
        }
        "BITCOUNT" => {
            if args.len() >= 2 {
                None
            } else {
                Some(
                    "BITCOUNT over the whole key (official: O(N); segment large bitmaps \
                      with start/end arguments)"
                        .to_string(),
                )
            }
        }
        "ZRANGE" => {
            let stop = args.get(2).map(String::as_str).unwrap_or("");
            let reverse = args
                .iter()
                .skip(3)
                .any(|arg| arg.eq_ignore_ascii_case("REV"));
            let mode = args.iter().skip(3).find_map(|arg| {
                if arg.eq_ignore_ascii_case("BYSCORE") {
                    Some("BYSCORE")
                } else if arg.eq_ignore_ascii_case("BYLEX") {
                    Some("BYLEX")
                } else {
                    None
                }
            });
            let unbounded = match mode {
                Some("BYSCORE") if reverse => stop.eq_ignore_ascii_case("-inf"),
                Some("BYSCORE") => stop.eq_ignore_ascii_case("+inf"),
                Some("BYLEX") if reverse => stop == "-",
                Some("BYLEX") => stop == "+",
                _ => stop == "-1",
            };
            (unbounded && !has_finite_sorted_limit(args)).then(|| {
                format!(
                    "{name} reads to the end of the sorted set (stop {stop:?}; official range semantics)"
                )
            })
        }
        "ZREVRANGE" => {
            let stop = args.get(2).map(String::as_str).unwrap_or("");
            (stop == "-1").then(|| {
                format!(
                    "{name} reads to the end of the sorted set (stop {stop:?}; official range semantics)"
                )
            })
        }
        "ZRANGEBYSCORE" | "ZRANGEBYLEX" | "ZREVRANGEBYSCORE" | "ZREVRANGEBYLEX" => {
            let stop = args.get(2).map(String::as_str).unwrap_or("");
            let unbounded = match name {
                "ZRANGEBYSCORE" => stop.eq_ignore_ascii_case("+inf"),
                "ZRANGEBYLEX" => stop == "+",
                "ZREVRANGEBYSCORE" => stop.eq_ignore_ascii_case("-inf"),
                "ZREVRANGEBYLEX" => stop == "-",
                _ => false,
            };
            (unbounded && !has_finite_sorted_limit(args)).then(|| {
                format!(
                    "{name} reads to the end of the sorted set (stop {stop:?}; official range semantics)"
                )
            })
        }
        "LRANGE" | "GETRANGE" => {
            // 最后一个区间端点为 -1 / +inf = 读到集合末尾（无界尾段）。
            let end = args.last().map(|s| s.as_str()).unwrap_or("");
            if end == "-1" || end == "+inf" {
                Some(format!(
                    "{name} reads to the end of the collection (end index {end}; official \
                     O(N)/O(log(N)+M) over the requested range)"
                ))
            } else {
                None
            }
        }
        _ => None,
    };
    note
}

/// LIMIT 给出有限且合法的 offset/count 时，排序集范围读取的结果数有界。
fn has_finite_sorted_limit(args: &[String]) -> bool {
    args.iter()
        .enumerate()
        .skip(3)
        .find(|(_, arg)| arg.eq_ignore_ascii_case("LIMIT"))
        .is_some_and(|(index, _)| {
            args.get(index + 1)
                .and_then(|value| value.parse::<u64>().ok())
                .zip(
                    args.get(index + 2)
                        .and_then(|value| value.parse::<u64>().ok()),
                )
                .is_some()
        })
}

/// 无过期写入形状：SET 无显式过期选项；KEEPTTL 不保证已有 TTL。
fn no_expiry_write(name: &str, args: &[String]) -> Option<String> {
    match name {
        "SET" => {
            let mut index = 2;
            let mut has_expiry = false;
            while index < args.len() {
                if matches!(
                    args[index].to_ascii_uppercase().as_str(),
                    "EX" | "PX" | "EXAT" | "PXAT"
                ) {
                    if has_expiry {
                        return Some(
                            "SET without a single valid explicit expiry option (KEEPTTL only \
                             preserves an existing TTL, which is statically unknown); a \
                             successful SET discards any previous TTL when KEEPTTL is absent \
                             (official semantics) — this is a structural unbounded-retention \
                             fact, not proof of misconfiguration"
                                .to_string(),
                        );
                    }
                    let valid_value = args
                        .get(index + 1)
                        .and_then(|value| value.parse::<u64>().ok())
                        .is_some_and(|value| value > 0);
                    if !valid_value {
                        return Some(
                            "SET without a valid explicit expiry option (KEEPTTL only preserves \
                             an existing TTL, which is statically unknown); a successful SET \
                             discards any previous TTL when KEEPTTL is absent (official \
                             semantics) — this is a structural unbounded-retention fact, not \
                             proof of misconfiguration"
                                .to_string(),
                        );
                    }
                    has_expiry = true;
                    index += 2;
                } else {
                    index += 1;
                }
            }
            if has_expiry {
                None
            } else {
                Some(
                    "SET without an explicit expiry option (KEEPTTL only preserves an existing \
                      TTL, which is statically unknown); a successful SET discards any \
                      previous TTL when KEEPTTL is absent (official semantics) — this is a \
                      structural unbounded-retention fact, not proof of misconfiguration"
                        .to_string(),
                )
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Verdict;

    fn decl() -> RedisDeclaration {
        RedisDeclaration {
            product: "Redis".to_string(),
            declared_version: "8.12".to_string(),
        }
    }

    fn analyze_args(args: &[&str]) -> ModelEnvelope {
        let raw = serde_json::to_string(
            &args
                .iter()
                .map(|s| serde_json::Value::String(s.to_string()))
                .collect::<Vec<_>>(),
        )
        .expect("args json");
        let input = parse_input(&raw, decl(), &RedisOptions::default()).expect("declaration");
        analyze(&input)
    }

    fn codes(env: &ModelEnvelope) -> Vec<RedisCode> {
        env.payload["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .map(|f| serde_json::from_value::<RedisCode>(f["code"].clone()).expect("code"))
            .collect()
    }

    fn message(env: &ModelEnvelope, code: RedisCode) -> String {
        let name = serde_json::to_value(code)
            .expect("code")
            .as_str()
            .expect("string")
            .to_string();
        env.payload["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .find(|f| f["code"].as_str() == Some(name.as_str()))
            .map(|f| f["message"].as_str().expect("msg").to_string())
            .unwrap_or_default()
    }

    // —— 输入形态 ——

    #[test]
    fn array_form_accepted() {
        let env = analyze_args(&["GET", "user:1"]);
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", codes(&env));
        assert_eq!(env.payload["command"].as_str(), Some("GET"));
    }

    #[test]
    fn inline_form_rejected() {
        let env = analyze_args(&["GET user:1"]);
        // ["GET user:1"] 是「单元素命令名带空格」——未登记命令；真正的 inline
        // 形态（字符串输入）走 INPUT_MALFORMED。
        assert!(matches!(env.verdict, Verdict::Blocked | Verdict::Error));
        let raw = "\"GET user:1\"";
        let input = parse_input(raw, decl(), &RedisOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            RedisRequest::Invalid { code, .. } if *code == RedisInvalidCode::Malformed
        ));
    }

    #[test]
    fn object_form_rejected() {
        let input =
            parse_input(r#"{"cmd":"GET"}"#, decl(), &RedisOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            RedisRequest::Invalid { code, .. } if *code == RedisInvalidCode::Malformed
        ));
    }

    #[test]
    fn non_string_element_rejected() {
        let input =
            parse_input(r#"["GET",1]"#, decl(), &RedisOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            RedisRequest::Invalid { code, .. } if *code == RedisInvalidCode::Malformed
        ));
    }

    #[test]
    fn arity_mismatch_error() {
        let env = analyze_args(&["GET"]);
        assert_eq!(env.verdict, Verdict::Error);
        assert!(codes(&env).contains(&RedisCode::ArityMismatch));
    }

    #[test]
    fn malformed_variable_arity_command_shapes_are_rejected() {
        for args in [
            &["MSET", "k1", "v1", "k2"][..],
            &["BITCOUNT", "bitmap", "0"][..],
        ] {
            let env = analyze_args(args);
            assert_eq!(env.verdict, Verdict::Error, "{args:?}");
            assert!(codes(&env).contains(&RedisCode::ArityMismatch), "{args:?}");
        }
    }

    #[test]
    fn empty_declaration_is_usage_error() {
        let e = parse_input(
            r#"["GET","k"]"#,
            RedisDeclaration {
                product: String::new(),
                declared_version: "8.12".to_string(),
            },
            &RedisOptions::default(),
        )
        .expect_err("empty product");
        assert_eq!(e.code, crate::envelope::code::EMPTY_DECLARATION);
    }

    #[test]
    fn oversized_input_error() {
        let raw = serde_json::to_string(&["GET", &"x".repeat(70 * 1024)]).expect("request json");
        let input = parse_input(&raw, decl(), &RedisOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            RedisRequest::Invalid { code, .. } if *code == RedisInvalidCode::TooLarge
        ));
    }

    // 共享 JSON 闸门：数组元素对象里的歧义键在 serde 静默覆盖之前拒绝（与其他模型同口径）。
    #[test]
    fn duplicate_json_keys_rejected() {
        let raw = r#"["SET", {"a":1,"a":2}]"#;
        let input = parse_input(raw, decl(), &RedisOptions::default()).expect("declaration");
        assert!(matches!(
            &input.request,
            RedisRequest::Invalid { code, message }
                if *code == RedisInvalidCode::Malformed && message.contains("duplicate JSON object key")
        ));
    }

    #[test]
    fn empty_declaration_rejected_at_entry() {
        let err = parse_input(
            r#"["GET","k"]"#,
            RedisDeclaration {
                product: " ".to_string(),
                declared_version: "8.12".to_string(),
            },
            &RedisOptions::default(),
        )
        .expect_err("empty product");
        assert_eq!(err.code, crate::envelope::code::EMPTY_DECLARATION);
    }

    // —— 未登记命令 fail-closed ——

    #[test]
    fn registry_query_exposes_official_metadata_and_source() {
        let entry = command_registry_entry("keys").expect("KEYS registry entry");
        assert_eq!(entry.name, "KEYS");
        assert_eq!(entry.complexity_band, "scaled");
        assert!(entry
            .acl
            .split_whitespace()
            .any(|category| category == "@DANGEROUS"));
        assert_eq!(
            entry.evidence_grade,
            RedisEvidenceGrade::OfficialCommandMetadata
        );
        assert_eq!(
            entry.official_source,
            "https://github.com/redis/redis/blob/048c952b2e2625af56ed152431a18556804a322d/src/commands/keys.json"
        );
        assert!(command_registry_entry("not-a-command").is_none());
    }

    #[test]
    fn valkey_only_list_stays_disjoint_from_registry() {
        for name in VALKEY_ONLY {
            assert!(
                lookup(name).is_none(),
                "{name} 已进入 Redis 登记表——从 VALKEY_ONLY 清单剔除"
            );
        }
    }

    #[test]
    fn unknown_command_blocked() {
        let env = analyze_args(&["FOOBAR", "k"]);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(codes(&env).contains(&RedisCode::UnknownCommand));
    }

    #[test]
    fn registry_container_placeholder_is_not_an_executable_command() {
        let env = analyze_args(&["CONFIG", "CONFIG"]);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(codes(&env).contains(&RedisCode::UnknownCommand));
    }

    #[test]
    fn command_subcommand_minimum_arity_does_not_underflow() {
        let raw = r#"["COMMAND","COMMAND"]"#;
        let input = parse_input(raw, decl(), &RedisOptions::default()).expect("declaration");
        assert!(
            matches!(input.request, RedisRequest::Command { ref name, .. } if name == "COMMAND COMMAND")
        );
    }

    #[test]
    fn registered_read_passes() {
        let env = analyze_args(&["SCARD", "followers:1"]);
        assert_eq!(env.verdict, Verdict::Pass, "{:?}", codes(&env));
    }

    #[test]
    fn valkey_only_name_gets_display_hint() {
        let env = analyze_args(&["CONFIG", "INFO"]);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert!(message(&env, RedisCode::UnknownCommand).contains("Valkey-only"));
    }

    // —— KEYSPACE_SCAN ——

    #[test]
    fn keys_blocked_scan_passes() {
        let env = analyze_args(&["KEYS", "*"]);
        assert!(codes(&env).contains(&RedisCode::KeyspaceScan));
        let env2 = analyze_args(&["SCAN", "0", "MATCH", "user:*", "COUNT", "100"]);
        assert!(!codes(&env2).contains(&RedisCode::KeyspaceScan));
    }

    // —— UNBOUNDED_READ ——

    #[test]
    fn smembers_blocked_scard_passes() {
        let env = analyze_args(&["SMEMBERS", "followers:123"]);
        assert!(codes(&env).contains(&RedisCode::UnboundedRead));
        let env2 = analyze_args(&["SCARD", "followers:123"]);
        assert!(!codes(&env2).contains(&RedisCode::UnboundedRead));
    }

    #[test]
    fn lrange_full_blocked_bounded_passes() {
        let env = analyze_args(&["LRANGE", "feed:9", "0", "-1"]);
        assert!(codes(&env).contains(&RedisCode::UnboundedRead));
        let env2 = analyze_args(&["LRANGE", "feed:9", "0", "49"]);
        assert!(!codes(&env2).contains(&RedisCode::UnboundedRead));
    }

    #[test]
    fn zrange_byscore_checks_the_range_stop_before_options() {
        let unbounded = analyze_args(&["ZRANGE", "z", "-inf", "+inf", "BYSCORE"]);
        assert!(codes(&unbounded).contains(&RedisCode::UnboundedRead));
        let bounded = analyze_args(&["ZRANGE", "z", "0", "100", "BYSCORE"]);
        assert!(!codes(&bounded).contains(&RedisCode::UnboundedRead));
        let limited = analyze_args(&["ZRANGE", "z", "-inf", "+inf", "BYSCORE", "LIMIT", "0", "10"]);
        assert!(!codes(&limited).contains(&RedisCode::UnboundedRead));
    }

    #[test]
    fn reverse_sorted_set_ranges_detect_unbounded_lower_bound() {
        for args in [
            &["ZRANGE", "z", "+inf", "-inf", "BYSCORE", "REV"][..],
            &["ZREVRANGEBYSCORE", "z", "+inf", "-inf"][..],
            &["ZRANGE", "z", "+", "-", "BYLEX", "REV"][..],
            &["ZREVRANGEBYLEX", "z", "+", "-"][..],
        ] {
            let env = analyze_args(args);
            assert!(codes(&env).contains(&RedisCode::UnboundedRead), "{args:?}");
        }
        let bounded = analyze_args(&["ZRANGE", "z", "100", "0", "BYSCORE", "REV"]);
        assert!(!codes(&bounded).contains(&RedisCode::UnboundedRead));
        for args in [
            &["ZRANGEBYSCORE", "z", "-inf", "+inf", "LIMIT", "0", "10"][..],
            &["ZRANGEBYLEX", "z", "-", "+", "LIMIT", "0", "10"][..],
            &["ZREVRANGEBYSCORE", "z", "+inf", "-inf", "LIMIT", "0", "10"][..],
            &["ZREVRANGEBYLEX", "z", "+", "-", "LIMIT", "0", "10"][..],
        ] {
            let limited = analyze_args(args);
            assert!(
                !codes(&limited).contains(&RedisCode::UnboundedRead),
                "{args:?}"
            );
        }
    }

    #[test]
    fn hgetall_and_hash_field_lists_are_unbounded_hmget_passes() {
        for command in ["HGETALL", "HKEYS", "HVALS"] {
            let env = analyze_args(&[command, "user:1:profile"]);
            assert!(codes(&env).contains(&RedisCode::UnboundedRead), "{command}");
        }
        let env = analyze_args(&["HMGET", "user:1:profile", "name", "email"]);
        assert!(!codes(&env).contains(&RedisCode::UnboundedRead));
    }

    #[test]
    fn sort_without_limit_blocked() {
        let env = analyze_args(&["SORT", "biglist"]);
        assert!(codes(&env).contains(&RedisCode::UnboundedRead));
        for args in [
            &["SORT", "LIMIT"][..],
            &["SORT", "biglist", "BY", "LIMIT"][..],
            &["SORT", "biglist", "GET", "LIMIT"][..],
        ] {
            let env = analyze_args(args);
            assert!(codes(&env).contains(&RedisCode::UnboundedRead), "{args:?}");
        }
        let bounded = analyze_args(&["SORT", "biglist", "LIMIT", "0", "10"]);
        assert!(!codes(&bounded).contains(&RedisCode::UnboundedRead));
    }

    // —— DESTRUCTIVE_COMMAND ——

    #[test]
    fn flushall_blocked_del_single_passes() {
        let env = analyze_args(&["FLUSHALL", "ASYNC"]);
        assert!(codes(&env).contains(&RedisCode::DestructiveCommand));
        let env2 = analyze_args(&["DEL", "session:42"]);
        assert!(!codes(&env2).contains(&RedisCode::DestructiveCommand));
        assert_eq!(env2.payload["key_count"].as_i64(), Some(1));
    }

    #[test]
    fn keyspace_wide_sflush_and_trimslots_are_destructive() {
        for args in [
            &["SFLUSH", "0", "16383"][..],
            &["TRIMSLOTS", "RANGES", "1", "0", "16383"][..],
        ] {
            let env = analyze_args(args);
            assert_eq!(env.verdict, Verdict::Blocked, "{args:?}");
            assert!(
                codes(&env).contains(&RedisCode::DestructiveCommand),
                "{args:?}: {:?}",
                codes(&env)
            );
        }
    }

    // —— ADMIN_COMMAND ——

    #[test]
    fn config_set_blocked_data_command_passes() {
        let env = analyze_args(&["CONFIG", "SET", "maxmemory", "0"]);
        assert!(codes(&env).contains(&RedisCode::AdminCommand));
        let env2 = analyze_args(&["GET", "cache:user:42"]);
        assert!(!codes(&env2).contains(&RedisCode::AdminCommand));
    }

    // —— SCRIPT_EXECUTION ——

    #[test]
    fn eval_blocked_with_honest_boundary() {
        let env = analyze_args(&["EVAL", "return redis.call('GET',KEYS[1])", "1", "k"]);
        assert!(codes(&env).contains(&RedisCode::ScriptExecution));
        let msg = message(&env, RedisCode::ScriptExecution).to_lowercase();
        assert!(msg.contains("not"), "说明必须写明不做语义分析");
        assert!(!msg.contains("safe"), "不得声称脚本安全");
    }

    #[test]
    fn mget_passes_script_check() {
        let env = analyze_args(&["MGET", "k1", "k2"]);
        assert!(!codes(&env).contains(&RedisCode::ScriptExecution));
        assert_eq!(env.payload["key_count"].as_i64(), Some(2));
    }

    // —— NO_EXPIRY_WRITE ——

    #[test]
    fn set_requires_a_well_formed_expiry_value_and_append_is_not_an_expiry_rule() {
        let unbounded = analyze_args(&["SET", "cache:page:42", "v"]);
        assert!(codes(&unbounded).contains(&RedisCode::NoExpiryWrite));
        let valid = analyze_args(&["SET", "session:42", "v", "EX", "3600"]);
        assert!(!codes(&valid).contains(&RedisCode::NoExpiryWrite));
        let malformed = analyze_args(&["SET", "session:42", "v", "EX", "oops"]);
        assert!(codes(&malformed).contains(&RedisCode::NoExpiryWrite));
        let missing = analyze_args(&["SET", "session:42", "v", "PX"]);
        assert!(codes(&missing).contains(&RedisCode::NoExpiryWrite));
        let keepttl = analyze_args(&["SET", "session:42", "v", "KEEPTTL"]);
        assert!(codes(&keepttl).contains(&RedisCode::NoExpiryWrite));
        let append = analyze_args(&["APPEND", "k", "suffix"]);
        assert!(!codes(&append).contains(&RedisCode::NoExpiryWrite));
    }

    // —— Valkey 声明不影响判定 ——

    #[test]
    fn valkey_declaration_same_verdict() {
        let raw = r#"["KEYS","*"]"#;
        let a = parse_input(
            raw,
            RedisDeclaration {
                product: "Redis".to_string(),
                declared_version: "8.12".to_string(),
            },
            &RedisOptions::default(),
        )
        .expect("declaration");
        let b = parse_input(
            raw,
            RedisDeclaration {
                product: "Valkey".to_string(),
                declared_version: "9.2".to_string(),
            },
            &RedisOptions::default(),
        )
        .expect("declaration");
        let fa = analyze(&a);
        let fb = analyze(&b);
        let pa = serde_json::to_value(&fa).expect("a");
        let pb = serde_json::to_value(&fb).expect("b");
        // 除来源身份字段外逐字节一致。
        assert_eq!(pa["verdict"], pb["verdict"]);
        assert_eq!(pa["payload"], pb["payload"]);
        assert_eq!(pa["evidence"], pb["evidence"]);
    }

    // —— 边界声明 ——

    #[test]
    fn no_runtime_facts_in_payload() {
        let env = analyze_args(&["GET", "k"]);
        let text = env.payload.to_string().to_lowercase();
        assert!(!text.contains("ttl_value"));
        assert!(!text.contains("memory_usage"));
        assert!(!text.contains("hotness"));
        assert!(!text.contains("slowlog"));
    }

    // —— 外壳承载 ——

    #[test]
    fn envelope_fields_correct() {
        let env = analyze_args(&["KEYS", "*"]);
        assert_eq!(env.model, ModelKind::Redis);
        assert_eq!(env.evidence, EvidenceCategory::StaticRequest);
        assert_eq!(env.verdict, Verdict::Blocked);
        assert_eq!(
            env.payload["contract_version"].as_str(),
            Some(CONTRACT_VERSION)
        );
    }
}
