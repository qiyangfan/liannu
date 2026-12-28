//! 多模型证据外壳（031）：非 SQL 模型报告唯一允许共享的层。
//!
//! 字段白名单 = ADR-0087 增补清单（本模块 `FIELD_WHITELIST` 即机器形式）：
//! 契约版本 + 来源身份（模型/产品/版本声明）+ 证据类别 + 采样完整度 +
//! 可选时间窗 + 结论三态 + 负载挂载点。外壳不定义任何模型专属负载字段；
//! 负载整体挂载为 [`serde_json::Value`]（模型侧以自有类型产 Value，外壳只
//! 透传——嵌套映射经 serde_json 有序映射序列化，确定性不依赖插入顺序）。
//!
//! 报告契约只嵌 `contract_version`，不嵌引擎版本：与 workload、query-plan
//! 两份非 SQL 契约同口径，冻结语料不随引擎 bump 重生成。
//!
//! fail-closed：未知字段、未知枚举值、契约版本不符、声明为空、时间窗倒置
//! 一律拒绝（[`parse_envelope`] 与 [`build`] 双入口同口径）。

use crate::report::Verdict;
use serde::{Deserialize, Serialize};

/// 外壳契约版本（独立演进，语义变更走 ADR 增补）。
pub const CONTRACT_VERSION: &str = "model-envelope/1";

pub(crate) fn fixed_contract_version_schema(
    _generator: &mut schemars::SchemaGenerator,
    version: &str,
) -> schemars::Schema {
    serde_json::json!({ "type": "string", "const": version })
        .try_into()
        .expect("fixed contract version schema")
}

fn contract_version_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    fixed_contract_version_schema(generator, CONTRACT_VERSION)
}

/// 外壳自身字段白名单（架构守卫的机器形式；新增字段必须先过 ADR 增补）。
pub const FIELD_WHITELIST: &[&str] = &[
    "contract_version",
    "model",
    "product",
    "declared_version",
    "evidence",
    "completeness",
    "time_window",
    "verdict",
    "payload",
];

/// 模型标识：封闭枚举，未登记模型在解析层直接拒绝（031 spec「来源身份」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ModelKind {
    /// MongoDB 文档/聚合管道（032）。
    Mongodb,
    /// Elasticsearch Query DSL（033）。
    Elasticsearch,
    /// Redis 命令（034）。
    Redis,
    /// Milvus 向量检索（035）。
    Milvus,
    /// Memcached 命令（043）。
    Memcached,
}

/// 证据类别（020 design 决策 5 的四类；封闭枚举）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceCategory {
    /// 静态请求：只证明结构风险，不含任何运行事实。
    StaticRequest,
    /// 来源计划事实。
    Plan,
    /// 单次运行记录（计时边界/单位随来源）。
    RuntimeSample,
    /// 聚合指标（窗口与完整度随来源）。
    Aggregate,
}

/// 采样完整度：unknown 是中性承载，不得双向解释（020 证据边界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SamplingCompleteness {
    Complete,
    Sampled,
    Unknown,
}

/// 时间窗单位：封闭枚举；换算与对齐是提供方职责，外壳只承载显式区间。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TimeWindowUnit {
    /// 毫秒。
    Ms,
    /// 秒。
    S,
    /// 分钟。
    M,
    /// 小时。
    H,
    /// 天。
    D,
}

/// 显式时间窗：整数边界 + 单位；不含墙钟时间与日历语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimeWindow {
    #[schemars(range(min = i64::MIN, max = i64::MAX))]
    pub start: i64,
    #[schemars(range(min = i64::MIN, max = i64::MAX))]
    pub end: i64,
    pub unit: TimeWindowUnit,
}

/// 多模型报告外壳（`model-envelope/1`）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelEnvelope {
    #[schemars(schema_with = "contract_version_schema")]
    pub(crate) contract_version: &'static str,
    pub(crate) model: ModelKind,
    /// 调用方声明的产品边界；引擎承载不改写。
    #[schemars(schema_with = "non_whitespace_string_schema")]
    pub(crate) product: String,
    /// 调用方声明的版本边界；引擎承载不校真伪。
    #[schemars(schema_with = "non_whitespace_string_schema")]
    pub(crate) declared_version: String,
    pub(crate) evidence: EvidenceCategory,
    pub(crate) completeness: SamplingCompleteness,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) time_window: Option<TimeWindow>,
    pub(crate) verdict: Verdict,
    /// 模型负载整体挂载点（透传；模型契约各自定义内部结构）。
    #[schemars(schema_with = "integer_json_value_schema")]
    pub(crate) payload: serde_json::Value,
}

struct IntegerJsonValueSchema;

impl schemars::JsonSchema for IntegerJsonValueSchema {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "IntegerJsonValue".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let child = generator.subschema_for::<Self>();
        schemars::json_schema!({
            "oneOf": [
                { "type": "null" },
                { "type": "boolean" },
                { "type": "integer" },
                { "type": "string" },
                { "type": "array", "items": child.clone() },
                { "type": "object", "additionalProperties": child }
            ]
        })
    }
}

fn non_whitespace_string_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({"type": "string", "pattern": r"[^\s]"})
}

fn integer_json_value_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    generator.subschema_for::<IntegerJsonValueSchema>()
}

impl ModelEnvelope {
    /// 契约版本号。
    pub fn contract_version(&self) -> &'static str {
        self.contract_version
    }

    /// 模型标识。
    pub fn model(&self) -> ModelKind {
        self.model
    }

    /// 调用方声明的产品边界。
    pub fn product(&self) -> &str {
        &self.product
    }

    /// 调用方声明的版本边界。
    pub fn declared_version(&self) -> &str {
        &self.declared_version
    }

    /// 证据类别。
    pub fn evidence(&self) -> EvidenceCategory {
        self.evidence
    }

    /// 采样完整度。
    pub fn completeness(&self) -> SamplingCompleteness {
        self.completeness
    }

    /// 可选时间窗。
    pub fn time_window(&self) -> Option<TimeWindow> {
        self.time_window
    }

    /// 三态结论。
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// 模型负载。
    pub fn payload(&self) -> &serde_json::Value {
        &self.payload
    }

    /// 输入层「请求体不是合法 JSON」的单点判据：ERROR 结论、稳定码
    /// INPUT_MALFORMED、且 message 以该模型的闸门 JSON 解析前缀开头。
    /// 细分的必要：合法 JSON 但形状错也报 INPUT_MALFORMED（同码不同 message，
    /// 两类 message 都被冻结语料钉住）——mcp-server 规格的「非法请求体是工具
    /// 执行错误」只指前者，合法 JSON 形状错是正常 ERROR 报告。MCP 按本判据
    /// 映射 isError——曾经入口对同一段请求字节重跑 serde 解析复推内核分类
    /// （评审 2026-12-27 A-6）。
    pub fn is_input_json_malformed(&self) -> bool {
        if self.verdict != Verdict::Error {
            return false;
        }
        // 闸门 malformed 前缀与各模型 parse_input 的 malformed_prefix 同源；
        // 前缀文本被冻结语料逐字节钉住。
        let prefix = match self.model {
            ModelKind::Mongodb => "invalid request json: ",
            ModelKind::Elasticsearch => "invalid search body json: ",
            ModelKind::Redis | ModelKind::Memcached => "invalid command json: ",
            ModelKind::Milvus => "invalid request body json: ",
        };
        self.payload
            .get("findings")
            .and_then(|f| f.as_array())
            .is_some_and(|findings| {
                findings.iter().any(|f| {
                    f.get("code").and_then(|c| c.as_str()) == Some("INPUT_MALFORMED")
                        && f.get("message")
                            .and_then(|m| m.as_str())
                            .is_some_and(|m| m.starts_with(prefix))
                })
            })
    }

    /// 外壳规范序列化（红线 5 单一来源；字段顺序=声明顺序）。
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("envelope serialization cannot fail")
    }
}

/// 外壳构造入参（[`build`] 消费；字段与外壳一一对应）。
#[derive(Debug, Clone)]
pub struct EnvelopeBuild {
    pub model: ModelKind,
    pub product: String,
    pub declared_version: String,
    pub evidence: EvidenceCategory,
    pub completeness: SamplingCompleteness,
    pub time_window: Option<TimeWindow>,
    pub verdict: Verdict,
    pub payload: serde_json::Value,
}

/// 外壳构造期稳定错误码（对外文本英文；code 稳定可编程匹配）。
pub mod code {
    pub const INVALID_JSON: &str = "ENVELOPE_INVALID_JSON";
    pub const UNKNOWN_FIELD: &str = "ENVELOPE_UNKNOWN_FIELD";
    pub const UNKNOWN_VALUE: &str = "ENVELOPE_UNKNOWN_VALUE";
    pub const CONTRACT_VERSION: &str = "ENVELOPE_CONTRACT_VERSION";
    pub const EMPTY_DECLARATION: &str = "ENVELOPE_EMPTY_DECLARATION";
    pub const TIME_WINDOW_INVERTED: &str = "ENVELOPE_TIME_WINDOW_INVERTED";
    pub const NON_INTEGER_NUMBER: &str = "ENVELOPE_NON_INTEGER_NUMBER";
}

/// 外壳错误：稳定 code + 英文说明（对外文本英文红线）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeError {
    pub code: &'static str,
    pub message: String,
}

impl EnvelopeError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

/// 解析 JSON，并在 serde_json 覆盖重复键之前拒绝歧义对象。
pub(crate) fn parse_json_value(raw: &str) -> Result<serde_json::Value, String> {
    if let Some(key) = duplicate_json_key(raw) {
        return Err(format!("duplicate JSON object key {key:?}"));
    }
    serde_json::from_str(raw).map_err(|e| e.to_string())
}

/// 模型入口共用的来源声明闸门：product / declared_version 非空白（fail-closed
/// 与外壳构造同码同文案）。声明为空是调用方用法错误层（Err）。
pub(crate) fn validate_declaration(
    product: &str,
    declared_version: &str,
) -> Result<(), EnvelopeError> {
    if product.trim().is_empty() {
        return Err(EnvelopeError::new(
            code::EMPTY_DECLARATION,
            "product declaration must not be empty",
        ));
    }
    if declared_version.trim().is_empty() {
        return Err(EnvelopeError::new(
            code::EMPTY_DECLARATION,
            "declared_version must not be empty",
        ));
    }
    Ok(())
}

/// 模型入口共用的大小闸门：超限时返回统一文案，由调用方配对各自模型的
/// `*_INPUT_TOO_LARGE` 稳定码转入 Invalid 负载（ERROR 报告）。
pub(crate) fn size_overflow(raw: &str, max_input_bytes: usize) -> Option<String> {
    (raw.len() > max_input_bytes).then(|| {
        format!(
            "input is {} bytes; limit is {} bytes",
            raw.len(),
            max_input_bytes
        )
    })
}

/// 输入闸门前两步的失败（大小超限 / JSON 解析失败，含重复键拒绝）。
/// 模型专属的形状检查（对象 / 数组 / 字段白名单）不在此列，由各模型在
/// [`gate_input`] 通过后自行执行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InputGateError {
    /// 超过大小上限；文案即 [`size_overflow`] 的统一文案。
    TooLarge(String),
    /// 中段钩子失败：文案由钩子给出（稳定码属于模型自己的 InvalidCode
    /// 枚举，钩子闭包直接捕获构造，Err 臂按模型口径映射）。
    Model(String),
    /// JSON 解析失败；文案为「模型前缀: serde 错误」，与既有逐字节一致。
    Malformed(String),
}

/// 模型入口共用的闸门（大小 → 中段钩子 → JSON 解析），替代五份手工排布的
/// 「size_overflow → 模型前置检查 → parse_json_value」序列：闸门顺序与重复键
/// 拒绝口径在此单点固化，调用方只负责把失败映射到自家稳定码。中段钩子承载
/// 模型自己的前置检查（milvus 的端点身份等）——曾经五份手工排布收敛时
/// milvus 因「端点解析插在大小与 JSON 之间」的规格优先序旁路了本函数，
/// 闸门再加第三步时它会静默缺失（评审 2026-12-27 A-2，钩子位补齐）。
pub(crate) fn gate_input(
    raw: &str,
    max_input_bytes: usize,
    malformed_prefix: &str,
    middle: impl FnOnce(&str) -> Result<(), String>,
) -> Result<serde_json::Value, InputGateError> {
    if let Some(message) = size_overflow(raw, max_input_bytes) {
        return Err(InputGateError::TooLarge(message));
    }
    if let Err(message) = middle(raw) {
        return Err(InputGateError::Model(message));
    }
    parse_json_value(raw)
        .map_err(|error| InputGateError::Malformed(format!("{malformed_prefix}: {error}")))
}

/// 外壳结论的统一规则（031–043 五模型同口径）：输入层拒绝（内容非法）
/// 一律 ERROR；有静态发现即 BLOCKED；干净即 PASS。此前 mongo/es/redis/
/// milvus 各写一份 `is_empty ? Pass : Blocked`，memcached 另写一份按码
/// 扫描的三态，口径漂移无门禁。
/// JSON 数值 → i64 的统一提取（es/milvus 共用）：u64 上限钳到 i64::MAX。
/// 曾经两份逐字节相同的拷贝分居两个模块，溢出口径漂移会让两模型对同一
/// 数值形态判定不一致（评审 2026-12-27 A-4）。
pub(crate) fn json_as_int(value: &serde_json::Value) -> Option<i64> {
    match value {
        serde_json::Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_u64().map(|u| i64::try_from(u).unwrap_or(i64::MAX))),
        _ => None,
    }
}

/// 码枚举 → 对外词（与 serde SCREAMING_SNAKE_CASE 序列化一致）。
/// mongo/es 的 pub `code_name` 是同一三行序列化往返的两份拷贝且全仓无外部
/// 消费者，收敛于此（评审 2026-12-27 A-4）。
#[cfg(test)]
pub(crate) fn code_word<T: serde::Serialize>(code: &T) -> String {
    let value = serde_json::to_value(code).expect("code serialization cannot fail");
    value
        .as_str()
        .expect("code serializes to a string")
        .to_string()
}

pub(crate) fn verdict_for(has_error_level: bool, has_findings: bool) -> Verdict {
    if has_error_level {
        Verdict::Error
    } else if has_findings {
        Verdict::Blocked
    } else {
        Verdict::Pass
    }
}

/// 扫描原始 JSON 文本中的对象级重复键（serde 会以 last-wins 静默覆盖）。
/// 供外壳解析、模型输入与 Policy/Catalog/主体绑定等文本入口共用：凡调用方
/// 提供的、驱动判定的 JSON 文档一律拒绝歧义键。
pub fn duplicate_json_key(raw: &str) -> Option<String> {
    fn skip_ws(bytes: &[u8], pos: &mut usize) {
        while bytes.get(*pos).is_some_and(u8::is_ascii_whitespace) {
            *pos += 1;
        }
    }

    fn string_end(bytes: &[u8], pos: &mut usize) -> Option<(usize, usize)> {
        if bytes.get(*pos) != Some(&b'"') {
            return None;
        }
        let start = *pos;
        *pos += 1;
        while let Some(&byte) = bytes.get(*pos) {
            match byte {
                b'\\' => {
                    *pos += 2;
                }
                b'"' => {
                    *pos += 1;
                    return Some((start, *pos));
                }
                0..=0x1f => return None,
                _ => *pos += 1,
            }
        }
        None
    }

    fn value(bytes: &[u8], raw: &str, pos: &mut usize, depth: usize) -> Option<String> {
        if depth > 128 {
            return None;
        }
        skip_ws(bytes, pos);
        match bytes.get(*pos).copied()? {
            b'"' => {
                string_end(bytes, pos)?;
                None
            }
            b'{' => {
                *pos += 1;
                skip_ws(bytes, pos);
                let mut keys = std::collections::BTreeSet::new();
                if bytes.get(*pos) == Some(&b'}') {
                    *pos += 1;
                    return None;
                }
                loop {
                    skip_ws(bytes, pos);
                    let (start, end) = string_end(bytes, pos)?;
                    let key: String = serde_json::from_str(&raw[start..end]).ok()?;
                    if !keys.insert(key.clone()) {
                        return Some(key);
                    }
                    skip_ws(bytes, pos);
                    if bytes.get(*pos) != Some(&b':') {
                        return None;
                    }
                    *pos += 1;
                    if let Some(key) = value(bytes, raw, pos, depth + 1) {
                        return Some(key);
                    }
                    skip_ws(bytes, pos);
                    match bytes.get(*pos) {
                        Some(b',') => *pos += 1,
                        Some(b'}') => {
                            *pos += 1;
                            return None;
                        }
                        _ => return None,
                    }
                }
            }
            b'[' => {
                *pos += 1;
                skip_ws(bytes, pos);
                if bytes.get(*pos) == Some(&b']') {
                    *pos += 1;
                    return None;
                }
                loop {
                    if let Some(key) = value(bytes, raw, pos, depth + 1) {
                        return Some(key);
                    }
                    skip_ws(bytes, pos);
                    match bytes.get(*pos) {
                        Some(b',') => *pos += 1,
                        Some(b']') => {
                            *pos += 1;
                            return None;
                        }
                        _ => return None,
                    }
                }
            }
            _ => {
                while bytes
                    .get(*pos)
                    .is_some_and(|b| !b.is_ascii_whitespace() && !matches!(*b, b',' | b']' | b'}'))
                {
                    *pos += 1;
                }
                None
            }
        }
    }

    let mut pos = 0;
    value(raw.as_bytes(), raw, &mut pos, 0)
}

fn is_integer_number(number: &serde_json::Number) -> bool {
    let raw = number.to_string();
    let (mantissa, exponent) = raw.find(['e', 'E']).map_or((raw.as_str(), None), |index| {
        (&raw[..index], Some(&raw[index + 1..]))
    });
    let exponent = exponent.map_or(0, |value| {
        value.parse::<i64>().unwrap_or_else(|_| {
            if value.starts_with('-') {
                i64::MIN
            } else {
                i64::MAX
            }
        })
    });
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut nonzero = false;
    let mut trailing_zeroes = 0u64;
    for digit in integer.bytes().chain(fraction.bytes()) {
        if !digit.is_ascii_digit() {
            continue;
        }
        if digit == b'0' {
            if nonzero {
                trailing_zeroes += 1;
            }
        } else {
            nonzero = true;
            trailing_zeroes = 0;
        }
    }
    if !nonzero {
        return true;
    }
    let scale = exponent.saturating_sub(fraction.len() as i64);
    scale >= 0 || trailing_zeroes >= scale.unsigned_abs()
}

fn contains_non_integer_number(value: &serde_json::Value) -> bool {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            serde_json::Value::Number(number) if !is_integer_number(number) => return true,
            serde_json::Value::Array(items) => pending.extend(items),
            serde_json::Value::Object(fields) => pending.extend(fields.values()),
            _ => {}
        }
    }
    false
}

/// 构造外壳：声明非空 + 整数负载 + 时间窗不倒置（fail-closed 与解析入口同口径）。
pub fn build(b: EnvelopeBuild) -> Result<ModelEnvelope, EnvelopeError> {
    if b.product.trim().is_empty() {
        return Err(EnvelopeError::new(
            code::EMPTY_DECLARATION,
            "product declaration must not be empty",
        ));
    }
    if b.declared_version.trim().is_empty() {
        return Err(EnvelopeError::new(
            code::EMPTY_DECLARATION,
            "declared_version must not be empty",
        ));
    }
    if contains_non_integer_number(&b.payload) {
        return Err(EnvelopeError::new(
            code::NON_INTEGER_NUMBER,
            "payload must contain only integer JSON numbers",
        ));
    }
    if let Some(w) = &b.time_window {
        if w.end < w.start {
            return Err(EnvelopeError::new(
                code::TIME_WINDOW_INVERTED,
                format!("time window end ({}) is before start ({})", w.end, w.start),
            ));
        }
    }
    Ok(ModelEnvelope {
        contract_version: CONTRACT_VERSION,
        model: b.model,
        product: b.product,
        declared_version: b.declared_version,
        evidence: b.evidence,
        completeness: b.completeness,
        time_window: b.time_window,
        verdict: b.verdict,
        payload: b.payload,
    })
}

/// 解析外壳 JSON（消费方/工具侧入口）：未知字段、未知枚举值、契约版本不符
/// 一律拒绝；拒绝信息含稳定 code 与具体未知项名。
pub fn parse_envelope(raw: &str) -> Result<ModelEnvelope, EnvelopeError> {
    if let Some(key) = duplicate_json_key(raw) {
        return Err(EnvelopeError::new(
            code::INVALID_JSON,
            format!("duplicate JSON object key {key:?}"),
        ));
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawEnvelope {
        contract_version: String,
        model: ModelKind,
        product: String,
        declared_version: String,
        evidence: EvidenceCategory,
        completeness: SamplingCompleteness,
        #[serde(default)]
        time_window: Option<TimeWindow>,
        verdict: Verdict,
        payload: serde_json::Value,
    }
    let raw: RawEnvelope = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            let text = e.to_string();
            let code = if text.contains("unknown field") {
                code::UNKNOWN_FIELD
            } else if text.contains("unknown variant") {
                code::UNKNOWN_VALUE
            } else {
                code::INVALID_JSON
            };
            return Err(EnvelopeError::new(code, text));
        }
    };
    if raw.contract_version != CONTRACT_VERSION {
        return Err(EnvelopeError::new(
            code::CONTRACT_VERSION,
            format!(
                "unsupported contract_version {:?}; expected {:?}",
                raw.contract_version, CONTRACT_VERSION
            ),
        ));
    }
    build(EnvelopeBuild {
        model: raw.model,
        product: raw.product,
        declared_version: raw.declared_version,
        evidence: raw.evidence,
        completeness: raw.completeness,
        time_window: raw.time_window,
        verdict: raw.verdict,
        payload: raw.payload,
    })
}

// ---------------------------------------------------------------------------
// 统一分析门面（031–043 五模型同构入口的单点收敛）
// ---------------------------------------------------------------------------

/// 模型分析共用输入。模型专用参数由 `ModelAnalysisRequest` 的变体承载。
#[derive(Debug, Clone, Copy)]
pub struct ModelAnalysisInput<'a> {
    pub raw: &'a str,
    pub product: &'a str,
    pub declared_version: &'a str,
    pub max_input_bytes: usize,
}

/// 模型分析请求：专用参数只能和对应模型一起构造。
#[derive(Debug, Clone, Copy)]
pub enum ModelAnalysisRequest<'a> {
    Mongodb(ModelAnalysisInput<'a>),
    Elasticsearch {
        input: ModelAnalysisInput<'a>,
        targets: &'a [String],
    },
    Redis(ModelAnalysisInput<'a>),
    Milvus {
        input: ModelAnalysisInput<'a>,
        endpoint: &'a str,
    },
    Memcached(ModelAnalysisInput<'a>),
}

/// 五模型统一分析入口：按请求变体分派到各家 `parse_input` + `analyze`。
pub fn analyze_model_request(
    request: ModelAnalysisRequest<'_>,
) -> Result<ModelEnvelope, EnvelopeError> {
    match request {
        ModelAnalysisRequest::Mongodb(input) => crate::mongo::parse_input(
            input.raw,
            crate::mongo::MongoDeclaration {
                product: input.product.to_string(),
                declared_version: input.declared_version.to_string(),
            },
            &crate::mongo::MongoOptions {
                max_input_bytes: input.max_input_bytes,
            },
        )
        .map(|parsed| crate::mongo::analyze(&parsed)),
        ModelAnalysisRequest::Elasticsearch { input, targets } => crate::es::parse_input(
            input.raw,
            crate::es::EsDeclaration {
                product: input.product.to_string(),
                declared_version: input.declared_version.to_string(),
            },
            targets.to_vec(),
            &crate::es::EsOptions {
                max_input_bytes: input.max_input_bytes,
            },
        )
        .map(|parsed| crate::es::analyze(&parsed)),
        ModelAnalysisRequest::Redis(input) => crate::redis::parse_input(
            input.raw,
            crate::redis::RedisDeclaration {
                product: input.product.to_string(),
                declared_version: input.declared_version.to_string(),
            },
            &crate::redis::RedisOptions {
                max_input_bytes: input.max_input_bytes,
            },
        )
        .map(|parsed| crate::redis::analyze(&parsed)),
        ModelAnalysisRequest::Milvus { input, endpoint } => crate::milvus::parse_input(
            endpoint,
            input.raw,
            crate::milvus::MilvusDeclaration {
                product: input.product.to_string(),
                declared_version: input.declared_version.to_string(),
            },
            &crate::milvus::MilvusOptions {
                max_input_bytes: input.max_input_bytes,
            },
        )
        .map(|parsed| crate::milvus::analyze(&parsed)),
        ModelAnalysisRequest::Memcached(input) => crate::memcached::parse_input(
            input.raw,
            crate::memcached::MemcachedDeclaration {
                product: input.product.to_string(),
                declared_version: input.declared_version.to_string(),
            },
            &crate::memcached::MemcachedOptions {
                max_input_bytes: input.max_input_bytes,
            },
        )
        .map(|parsed| crate::memcached::analyze(&parsed)),
    }
}

/// Compatibility entry for callers using the original model-plus-parameter API.
/// Prefer `analyze_model_request` so irrelevant model parameters cannot be passed.
#[deprecated(note = "use analyze_model_request with a model-specific request variant")]
pub fn analyze_model(
    model: ModelKind,
    raw: &str,
    declaration: (&str, &str),
    targets: &[String],
    endpoint: &str,
    max_input_bytes: usize,
) -> Result<ModelEnvelope, EnvelopeError> {
    let input = ModelAnalysisInput {
        raw,
        product: declaration.0,
        declared_version: declaration.1,
        max_input_bytes,
    };
    let request = match model {
        ModelKind::Mongodb => ModelAnalysisRequest::Mongodb(input),
        ModelKind::Elasticsearch => ModelAnalysisRequest::Elasticsearch { input, targets },
        ModelKind::Redis => ModelAnalysisRequest::Redis(input),
        ModelKind::Milvus => ModelAnalysisRequest::Milvus { input, endpoint },
        ModelKind::Memcached => ModelAnalysisRequest::Memcached(input),
    };
    analyze_model_request(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Verdict;
    use serde_json::json;

    fn sample_payload() -> serde_json::Value {
        json!({"command": "KEYS", "args": ["*"], "key_count": 1})
    }

    fn good_build() -> EnvelopeBuild {
        EnvelopeBuild {
            model: ModelKind::Redis,
            product: "Redis".to_string(),
            declared_version: "8.12".to_string(),
            evidence: EvidenceCategory::StaticRequest,
            completeness: SamplingCompleteness::Complete,
            time_window: None,
            verdict: Verdict::Blocked,
            payload: sample_payload(),
        }
    }

    // —— 构造校验（fail-closed） ——

    #[test]
    fn registered_model_accepts_and_carries_declaration() {
        let env = build(good_build()).expect("build");
        assert_eq!(env.model, ModelKind::Redis);
        assert_eq!(env.product, "Redis");
        assert_eq!(env.declared_version, "8.12");
        assert_eq!(env.contract_version, CONTRACT_VERSION);
    }

    #[test]
    fn memcached_model_kind_is_registered_and_unknown_values_stay_rejected() {
        assert_eq!(
            serde_json::from_str::<ModelKind>("\"memcached\"").expect("registered model"),
            ModelKind::Memcached
        );
        assert!(serde_json::from_str::<ModelKind>("\"not_registered\"").is_err());
    }

    #[test]
    fn empty_product_rejected() {
        let mut b = good_build();
        b.product = "  ".to_string();
        let e = build(b).expect_err("empty product");
        assert_eq!(e.code, code::EMPTY_DECLARATION);
    }

    #[test]
    fn empty_version_rejected() {
        let mut b = good_build();
        b.declared_version = String::new();
        assert_eq!(
            build(b).expect_err("empty version").code,
            code::EMPTY_DECLARATION
        );
    }

    #[test]
    fn inverted_time_window_rejected() {
        let mut b = good_build();
        b.time_window = Some(TimeWindow {
            start: 100,
            end: 50,
            unit: TimeWindowUnit::Ms,
        });
        assert_eq!(
            build(b).expect_err("inverted").code,
            code::TIME_WINDOW_INVERTED
        );
    }

    #[test]
    fn ordered_time_window_accepted() {
        let mut b = good_build();
        b.time_window = Some(TimeWindow {
            start: 0,
            end: 100,
            unit: TimeWindowUnit::S,
        });
        assert!(build(b).is_ok());
    }

    // —— 序列化确定性 + 白名单守卫 ——

    #[test]
    fn serialization_is_byte_stable() {
        let env = build(good_build()).expect("build");
        let a = env.to_canonical_json();
        let b = env.to_canonical_json();
        assert_eq!(a, b);
        // 字段顺序 = 声明顺序（白名单顺序）。
        let expected_prefix = format!(
            r#"{{"contract_version":"{CONTRACT_VERSION}","model":"redis","product":"Redis""#
        );
        assert!(a.starts_with(&expected_prefix), "field order drifted: {a}");
    }

    #[test]
    fn field_whitelist_gate() {
        // 缺省时间窗：键集合 = 白名单去掉 time_window。
        let none = build(good_build()).expect("build");
        let v: serde_json::Value = serde_json::to_value(&none).expect("serialize");
        let keys: Vec<&str> = v
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert!(
            keys.iter().all(|k| FIELD_WHITELIST.contains(k)),
            "unknown key in {keys:?}"
        );
        assert!(
            !keys.contains(&"time_window"),
            "absent window must not emit an empty shell"
        );
        // 提供时间窗：键集合 = 全白名单。
        let mut b = good_build();
        b.time_window = Some(TimeWindow {
            start: 0,
            end: 1,
            unit: TimeWindowUnit::D,
        });
        let some = build(b).expect("build");
        let v: serde_json::Value = serde_json::to_value(&some).expect("serialize");
        let keys: Vec<&str> = v
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys.len(), FIELD_WHITELIST.len());
        for k in keys {
            assert!(FIELD_WHITELIST.contains(&k), "key {k} outside whitelist");
        }
    }

    #[test]
    fn payload_is_passthrough_not_translated() {
        let env = build(good_build()).expect("build");
        let v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        assert_eq!(v["payload"], sample_payload());
    }

    #[test]
    fn build_rejects_non_integral_json_numbers_at_any_payload_depth() {
        for raw in [
            r#"{"nested":[{"value":1.5}]}"#,
            r#"{"nested":[{"value":1e-1}]}"#,
        ] {
            let mut b = good_build();
            b.payload = serde_json::from_str(raw).expect("valid JSON");
            assert!(build(b).is_err(), "accepted {raw}");
        }
    }

    #[test]
    fn build_accepts_mathematical_integer_json_numbers() {
        for raw in [
            r#"{"value":1.0}"#,
            r#"{"value":1e0}"#,
            r#"{"value":1.2300e2}"#,
        ] {
            let mut b = good_build();
            b.payload = serde_json::from_str(raw).expect("valid JSON");
            assert!(build(b).is_ok(), "rejected {raw}");
        }
    }

    #[test]
    fn build_accepts_integer_json_payload_values() {
        let mut b = good_build();
        b.payload = json!({"nested": [null, true, "text", -2, 0, 3, {"count": 4}]});
        assert!(build(b).is_ok());
    }

    // —— 解析入口（fail-closed） ——

    #[test]
    fn parse_round_trip_is_byte_identical() {
        let env = build(good_build()).expect("build");
        let text = env.to_canonical_json();
        let parsed = parse_envelope(&text).expect("parse");
        assert_eq!(parsed.to_canonical_json(), text);
    }

    #[test]
    fn parse_rejects_unknown_field() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v.as_object_mut()
            .expect("object")
            .insert("extra".to_string(), json!(1));
        let e = parse_envelope(&v.to_string()).expect_err("unknown field");
        assert_eq!(e.code, code::UNKNOWN_FIELD);
        assert!(e.message.contains("extra"));
    }

    #[test]
    fn parse_rejects_unknown_enum_value() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v["evidence"] = json!("hologram");
        let e = parse_envelope(&v.to_string()).expect_err("unknown enum");
        assert_eq!(e.code, code::UNKNOWN_VALUE);
        assert!(e.message.contains("hologram"));
    }

    #[test]
    fn parse_rejects_unknown_model() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v["model"] = json!("foo");
        let e = parse_envelope(&v.to_string()).expect_err("unknown model");
        assert_eq!(e.code, code::UNKNOWN_VALUE);
    }

    #[test]
    fn parse_rejects_wrong_contract_version() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v["contract_version"] = json!("model-envelope/2");
        let e = parse_envelope(&v.to_string()).expect_err("version");
        assert_eq!(e.code, code::CONTRACT_VERSION);
    }

    #[test]
    fn parse_rejects_malformed_json() {
        let e = parse_envelope("not json").expect_err("malformed");
        assert_eq!(e.code, code::INVALID_JSON);
    }

    #[test]
    fn parse_rejects_floating_point_numbers_at_any_payload_depth() {
        let raw = r#"{"contract_version":"model-envelope/1","model":"redis","product":"Redis","declared_version":"8.12","evidence":"static_request","completeness":"complete","verdict":"PASS","payload":{"nested":[{"value":1.5}]}}"#;
        assert!(parse_envelope(raw).is_err());
    }

    #[test]
    fn json_value_rejects_nested_and_escaped_duplicate_keys() {
        let error = parse_json_value(r#"{"outer":{"key":1,"k\u0065y":2}}"#)
            .expect_err("escaped duplicate key");
        assert!(error.contains("duplicate JSON object key"));
        assert!(parse_json_value(r#"{"text":"quoted \\\"key\\\" and { braces }"}"#).is_ok());
    }

    #[test]
    fn parse_rejects_duplicate_keys_inside_payload() {
        let env = build(good_build()).expect("build");
        let canonical = env.to_canonical_json();
        let payload_start =
            canonical.find("\"payload\":").expect("payload field") + "\"payload\":".len();
        let raw = format!(
            "{}{{\"duplicate\":1,\"duplicate\":2}}}}",
            &canonical[..payload_start]
        );
        let error = parse_envelope(&raw).expect_err("duplicate payload key");
        assert_eq!(error.code, code::INVALID_JSON);
    }

    #[test]
    fn parse_rejects_empty_declaration() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v["product"] = json!("");
        let e = parse_envelope(&v.to_string()).expect_err("empty declaration");
        assert_eq!(e.code, code::EMPTY_DECLARATION);
    }

    #[test]
    fn parse_rejects_inverted_window() {
        let env = build(good_build()).expect("build");
        let mut v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
        v["time_window"] = json!({"start": 9, "end": 1, "unit": "ms"});
        let e = parse_envelope(&v.to_string()).expect_err("inverted window");
        assert_eq!(e.code, code::TIME_WINDOW_INVERTED);
    }

    // —— 三态封闭 ——

    #[test]
    fn verdicts_are_the_closed_three() {
        for verdict in [Verdict::Pass, Verdict::Blocked, Verdict::Error] {
            let mut b = good_build();
            b.verdict = verdict;
            let env = build(b).expect("build");
            let v: serde_json::Value = serde_json::to_value(&env).expect("serialize");
            let word = v["verdict"].as_str().expect("verdict string");
            assert!(matches!(word, "PASS" | "BLOCKED" | "ERROR"));
        }
    }
}

#[cfg(test)]
mod input_malformed_guard {
    use super::{ModelAnalysisInput, ModelAnalysisRequest};
    // 评审 2026-12-27 A-6 判据钉子：五模型的闸门级畸形（请求体不是合法 JSON）
    // 对每一模型都须被单点判据识别。

    #[test]
    fn every_model_flags_malformed_input() {
        let requests = [
            (
                ModelAnalysisRequest::Mongodb(ModelAnalysisInput {
                    raw: "not json",
                    product: "t",
                    declared_version: "1",
                    max_input_bytes: 1024,
                }),
                "mongodb",
            ),
            (
                ModelAnalysisRequest::Elasticsearch {
                    input: ModelAnalysisInput {
                        raw: "not json",
                        product: "t",
                        declared_version: "1",
                        max_input_bytes: 1024,
                    },
                    targets: &[],
                },
                "elasticsearch",
            ),
            (
                ModelAnalysisRequest::Redis(ModelAnalysisInput {
                    raw: "not json",
                    product: "t",
                    declared_version: "1",
                    max_input_bytes: 1024,
                }),
                "redis",
            ),
            (
                ModelAnalysisRequest::Milvus {
                    input: ModelAnalysisInput {
                        raw: "not json",
                        product: "t",
                        declared_version: "1",
                        max_input_bytes: 1024,
                    },
                    endpoint: "search",
                },
                "milvus",
            ),
            (
                ModelAnalysisRequest::Memcached(ModelAnalysisInput {
                    raw: "not json",
                    product: "t",
                    declared_version: "1",
                    max_input_bytes: 1024,
                }),
                "memcached",
            ),
        ];
        for (request, kind) in requests {
            let report = crate::envelope::analyze_model_request(request)
                .expect("malformed input yields an envelope");
            assert!(
                report.is_input_json_malformed(),
                "{kind}: 闸门级畸形应被单点判据识别"
            );
        }
    }
}
