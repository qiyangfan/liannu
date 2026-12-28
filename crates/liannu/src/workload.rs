//! 工作负载性能分析（019）：分析调用方导入的执行样本与聚合观测。
//! 纯计算、零 IO（红线 1）；不连接数据库、不采集、不持有时钟与凭据。
//! 独立契约 `workload-analysis/1`，与 `Analysis`/`advisory/1`/计划分析分层
//! （ADR-0021 口径）：阈值发现只要求性能复核，绝不改变 `report.verdict`。
//!
//! 口径（019 design）：
//! - metric envelope = 语义 ID + 精确十进制（coefficient×10^-scale）+ 单位 +
//!   统计函数 + temporality；比较只发生在同语义同单位上，无默认阈值。
//! - 计数器差分属外部适配层：核心只按声明的 temporality 评估，累计值冒充
//!   窗口增量时逐项跳过并写明原因。
//! - 身份空间分离：来源原生身份 `(namespace, scope, native_id)` 与连弩指纹
//!   并列存储，不互相同一；SQL 文本只用于指纹，报告不回显原文。
//! - 排序按调用方声明的单指标降序，身份键稳定 tie-break；无综合分数。

use crate::dialect::Dialect;
use serde::Serialize;

/// 契约版本（独立于引擎发布版本；规格「报告标识其独立契约版本」）。
pub const CONTRACT_VERSION: &str = "workload-analysis/1";

/// 静态登记的公共 metric 语义族（design 2；方言专属信号用 source_metric 前缀
/// 受 scope 限定，不冒充可跨来源比较的公共指标）。
const REGISTERED_METRICS: &[&str] = &[
    "duration.execution",
    "duration.wall_clock",
    "duration.queue",
    "duration.total",
    "rows.read",
    "bytes.read",
    "bytes.spilled",
    "executions.count",
    "cpu.time",
];

/// 稳定错误/跳过码（规格「不完整和不兼容输入明确报告」）。
pub mod code {
    pub const UNIT_INCOMPATIBLE: &str = "WORKLOAD_UNIT_INCOMPATIBLE";
    pub const METRIC_UNKNOWN: &str = "WORKLOAD_METRIC_UNKNOWN";
    pub const METRIC_MISSING: &str = "WORKLOAD_METRIC_MISSING";
    pub const TEMPORALITY_MISMATCH: &str = "WORKLOAD_TEMPORALITY_MISMATCH";
    pub const TOO_MANY_RECORDS: &str = "WORKLOAD_TOO_MANY_RECORDS";
    pub const INPUT_TOO_LARGE: &str = "WORKLOAD_INPUT_TOO_LARGE";
    pub const SQL_UNPARSEABLE: &str = "WORKLOAD_SQL_UNPARSEABLE";
    pub const STATISTIC_MISMATCH: &str = "WORKLOAD_STATISTIC_MISMATCH";
    pub const VALUE_OVERFLOW: &str = "WORKLOAD_VALUE_OVERFLOW";
    pub const SAMPLING_NOTED: &str = "WORKLOAD_SAMPLING_NOTED";
    pub const FIELD_MISSING: &str = "WORKLOAD_FIELD_MISSING";
    pub const INPUT_INVALID: &str = "WORKLOAD_INPUT_INVALID";
}

/// 精确十进制：coefficient × 10^-scale（非负；不做浮点）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Decimal {
    pub coefficient: i128,
    pub scale: u32,
}

impl Decimal {
    /// 同值对齐 scale 后的整数比较；溢出返回 None（调用方产出稳定错误）。
    fn aligned_cmp(&self, other: &Decimal) -> Option<std::cmp::Ordering> {
        let (a, b) = if self.scale >= other.scale {
            let diff = self.scale - other.scale;
            let factor = 10i128.checked_pow(diff)?;
            let scaled = other.coefficient.checked_mul(factor)?;
            (self.coefficient, scaled)
        } else {
            let diff = other.scale - self.scale;
            let factor = 10i128.checked_pow(diff)?;
            let scaled = self.coefficient.checked_mul(factor)?;
            (scaled, other.coefficient)
        };
        Some(a.cmp(&b))
    }

    /// 对齐到最大 scale 后精确求和（checked；任何溢出返回 None）。
    fn checked_sum(values: &[&Decimal]) -> Option<Decimal> {
        let max_scale = values.iter().map(|v| v.scale).max()?;
        let mut acc: i128 = 0;
        for v in values {
            let factor = 10i128.checked_pow(max_scale - v.scale)?;
            acc = acc.checked_add(v.coefficient.checked_mul(factor)?)?;
        }
        Some(Decimal {
            coefficient: acc,
            scale: max_scale,
        })
    }

    /// 精确除以正整数 n：找最小 k ≤ 40 使 coefficient·10^k 被 n 整除；
    /// 不存在（无限小数）则返回 None——不四舍五入、不虚构精度。
    fn checked_div_exact(&self, n: i128) -> Option<Decimal> {
        debug_assert!(n > 0);
        for k in 0..=40u32 {
            let num = self.coefficient.checked_mul(10i128.checked_pow(k)?)?;
            if num % n == 0 {
                return Some(Decimal {
                    coefficient: num / n,
                    scale: self.scale + k,
                });
            }
        }
        None
    }
}

/// 输入上限（强类型选项；默认值经 019 design 9 的有界口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkloadOptions {
    /// 单次调用最大 observation 记录数。
    pub max_records: usize,
    /// 输入载荷最大字节数。
    pub max_input_bytes: usize,
}

impl Default for WorkloadOptions {
    fn default() -> Self {
        Self {
            max_records: 1000,
            max_input_bytes: 16 * 1024 * 1024,
        }
    }
}

/// 来源身份 `(namespace, scope, native_id)`；scope 是声明的结构化 allowlist。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, schemars::JsonSchema)]
pub struct SourceIdentity {
    pub namespace: String,
    /// 结构化来源范围（adapter 证明的实例/库/schema/角色等键值）。
    pub scope: std::collections::BTreeMap<String, String>,
    pub native_id: String,
}

/// 来源身份 + 连弩指纹并列（两个身份空间，从不互相同一）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct IdentityGroup {
    pub identity: SourceIdentity,
    /// SQL 文本可解析时的 `liannu-fingerprint/1` 哈希；缺失 = 未计算（原因在 skips）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liannu_fingerprint: Option<String>,
}

/// 观测的 metric envelope。
#[derive(Debug, Clone, PartialEq)]
pub struct MetricValue {
    pub metric_id: String,
    pub value: Decimal,
    pub unit: String,
    pub statistic: String,
    /// single（单次样本）/ window（窗口增量）/ cumulative（自重置累计）。
    pub temporality: String,
    /// 来源字段名（可追溯，不参与比较）。
    pub source_field: String,
}

/// 单次执行样本。
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionSample {
    pub identity: SourceIdentity,
    pub sql: Option<String>,
    pub metrics: Vec<MetricValue>,
}

/// 来源侧聚合观测（窗口与样本数按来源声明保留，不展开为虚构单次执行）。
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateObservation {
    pub identity: SourceIdentity,
    pub window_start: Option<String>,
    pub window_end: Option<String>,
    pub source_sample_count: Option<i64>,
    pub sampled: bool,
    pub metrics: Vec<MetricValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Observation {
    ExecutionSample(ExecutionSample),
    Aggregate(AggregateObservation),
}

/// 调用方策略：显式阈值 + 可选单指标排名。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkloadPolicy {
    pub thresholds: Vec<Threshold>,
    pub ranking: Option<RankingSpec>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Threshold {
    pub metric_id: String,
    pub statistic: String,
    pub temporality: String,
    pub unit: String,
    /// 比较符：仅 ">"（严格大于；与既有 PERF 阈值口径一致）。
    pub op: String,
    pub value: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RankingSpec {
    pub metric_id: String,
    pub statistic: String,
    pub unit: String,
    pub temporality: String,
}

/// 可从完整导入样本推导的统计函数（design 2：与来源声明口径分开标识）。
const DERIVED_STATISTICS: &[&str] = &["sum", "min", "max", "mean"];

/// 调用方声明的关联证据引用（design 79）：只表示外部声明的关联，连弩不验证
/// SQL 与计划/样本来自同一执行；报告并列保留，不派生任何发现。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, schemars::JsonSchema)]
pub struct RelatedEvidence {
    /// 关联目标（来源身份一侧）。
    pub target: SourceIdentity,
    /// 引用工件类型：advisory / profile / query-plan-analysis。
    pub reference_kind: String,
    /// 调用方提供的工件稳定标识（原文保留，不解释）。
    pub reference_id: String,
    /// 调用方声明的关联类型（如 same-execution）。
    pub association_kind: String,
}

/// 由完整导入样本组推导的统计（任务 4.3）：全部标记 observed_input；
/// 不推导 percentile——不完整采样不生成总体分位数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ObservedStats {
    pub identity: SourceIdentity,
    pub metric_id: String,
    pub unit: String,
    pub count: Decimal,
    pub sum: Decimal,
    pub min: Decimal,
    pub max: Decimal,
    /// sum/count 不能以有限小数精确表示时省略（不四舍五入）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean: Option<Decimal>,
}

impl ObservedStats {
    /// 阈值求值与排名回退共用的 statistic → 值分派（评审 2026-12-27 C-3：
    /// 曾经两处手写 match，新增推导统计要同步两处）。mean 缺失（精度不可
    /// 表达）返回 None。
    fn pick(&self, statistic: &str) -> Option<&Decimal> {
        match statistic {
            "sum" => Some(&self.sum),
            "min" => Some(&self.min),
            "max" => Some(&self.max),
            _ => self.mean.as_ref(),
        }
    }
}

/// 输入（解析后的强类型形态；JSON 解析在入口边界完成）。
#[derive(Debug, Clone, PartialEq)]
pub struct WorkloadInput {
    pub dialect: Dialect,
    pub observations: Vec<Observation>,
    pub policy: WorkloadPolicy,
    pub related_evidence: Vec<RelatedEvidence>,
}

/// 阈值发现。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct WorkloadFinding {
    pub identity: SourceIdentity,
    pub metric_id: String,
    pub statistic: String,
    pub temporality: String,
    pub unit: String,
    pub observed: Decimal,
    /// 比较口径与阈值（"> value"），展示精确比较而非结论。
    pub threshold_op: String,
    pub threshold_value: Decimal,
    /// 命中值来自导入样本的推导统计（observed_input）而非来源声明时为 true。
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub observed_input: bool,
}

/// 跳过/缺口项（稳定码 + 结构化参数；按身份与 metric ID 排序）。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, schemars::JsonSchema)]
pub struct WorkloadSkip {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_namespace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_native_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_id: Option<String>,
    pub reason: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct RankedGroup {
    pub identity: SourceIdentity,
    pub metric_id: String,
    pub statistic: String,
    pub unit: String,
    pub temporality: String,
    pub value: Decimal,
}

/// 工作负载报告（`workload-analysis/1`）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct WorkloadReport {
    pub contract_version: &'static str,
    pub dialect: Dialect,
    pub status: WorkloadStatus,
    /// complete / sampled / missing_metrics 的组合以稳定词表表达。
    pub completeness: Vec<&'static str>,
    pub groups: Vec<IdentityGroup>,
    pub findings: Vec<WorkloadFinding>,
    pub skipped: Vec<WorkloadSkip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranking: Option<Vec<RankedGroup>>,
    /// 导入样本推导统计（observed_input；空时节省略）。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub observed_stats: Vec<ObservedStats>,
    /// 调用方声明的关联证据（外部声明并列保留；空时节省略）。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related_evidence: Vec<RelatedEvidence>,
    pub record_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkloadStatus {
    Pass,
    Blocked,
    Error,
}

/// 工作负载报告规范序列化（红线 5 单一来源；字段顺序=声明顺序）。
impl WorkloadReport {
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("workload serialization cannot fail")
    }
}

/// 解析并规范化输入 JSON（入口边界调用；核心拿到强类型输入）。
/// 校验顺序：载荷大小 → 记录数 → 信封字段 → metric envelope。
pub fn parse_input(raw: &str, options: &WorkloadOptions) -> Result<WorkloadInput, WorkloadError> {
    if raw.len() > options.max_input_bytes {
        return Err(WorkloadError {
            code: code::INPUT_TOO_LARGE,
            message: format!(
                "input is {} bytes; limit is {} bytes",
                raw.len(),
                options.max_input_bytes
            ),
        });
    }
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| WorkloadError {
        code: code::INPUT_INVALID,
        message: format!("invalid workload input json: {e}"),
    })?;
    let dialect = Dialect::from_name(value.get("dialect").and_then(Value::as_str).ok_or_else(
        || WorkloadError {
            code: code::INPUT_INVALID,
            message: "missing dialect".to_string(),
        },
    )?)
    .ok_or_else(|| WorkloadError {
        code: code::INPUT_INVALID,
        message: "unknown dialect".to_string(),
    })?;
    let observations_value = value
        .get("observations")
        .and_then(Value::as_array)
        .ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: "missing observations array".to_string(),
        })?;
    if observations_value.len() > options.max_records {
        return Err(WorkloadError {
            code: code::TOO_MANY_RECORDS,
            message: format!(
                "{} observations exceed the limit of {}",
                observations_value.len(),
                options.max_records
            ),
        });
    }

    let policy = parse_policy(value.get("policy"))?;
    let related_evidence = parse_related_evidence(value.get("related_evidence"))?;
    let mut observations = Vec::new();
    for (i, obs) in observations_value.iter().enumerate() {
        observations.push(parse_observation(obs, i)?);
    }
    Ok(WorkloadInput {
        dialect,
        observations,
        policy,
        related_evidence,
    })
}

use serde_json::Value;

/// 策略解析：阈值 + 可选排名。
fn parse_policy(value: Option<&Value>) -> Result<WorkloadPolicy, WorkloadError> {
    let mut policy = WorkloadPolicy::default();
    let Some(v) = value else {
        return Ok(policy);
    };
    if let Some(thresholds) = v.get("thresholds").and_then(Value::as_array) {
        for t in thresholds {
            let metric_id = str_field(t, "metric_id")?;
            let statistic = str_field(t, "statistic")?;
            let temporality = str_field(t, "temporality")?;
            let unit = str_field(t, "unit")?;
            let op = str_field(t, "op")?;
            if op != ">" {
                return Err(WorkloadError {
                    code: code::INPUT_INVALID,
                    message: format!("unsupported comparison op: {op} (only \">\")"),
                });
            }
            let value = parse_decimal(t.get("value").ok_or_else(|| WorkloadError {
                code: code::INPUT_INVALID,
                message: "threshold missing value".to_string(),
            })?)?;
            policy.thresholds.push(Threshold {
                metric_id,
                statistic,
                temporality,
                unit,
                op,
                value,
            });
        }
    }
    if let Some(r) = v.get("ranking").filter(|&r| !r.is_null()) {
        policy.ranking = Some(RankingSpec {
            metric_id: str_field(r, "metric_id")?,
            statistic: str_field(r, "statistic")?,
            unit: str_field(r, "unit")?,
            temporality: str_field(r, "temporality")?,
        });
    }
    Ok(policy)
}

fn parse_observation(obs: &Value, index: usize) -> Result<Observation, WorkloadError> {
    let kind = str_field(obs, "kind")?;
    let identity = parse_identity(obs.get("identity").ok_or_else(|| WorkloadError {
        code: code::INPUT_INVALID,
        message: format!("observation {index} missing identity"),
    })?)?;
    let metrics_value = obs
        .get("metrics")
        .and_then(Value::as_array)
        .ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: format!("observation {index} missing metrics array"),
        })?;
    let mut metrics = Vec::new();
    for m in metrics_value {
        metrics.push(parse_metric(m)?);
    }
    match kind.as_str() {
        "execution_sample" => Ok(Observation::ExecutionSample(ExecutionSample {
            identity,
            sql: obs
                .get("sql")
                .and_then(Value::as_str)
                .map(|s| s.to_string()),
            metrics,
        })),
        "aggregate_observation" => Ok(Observation::Aggregate(AggregateObservation {
            identity,
            window_start: obs
                .get("window")
                .and_then(|w| w.get("start"))
                .and_then(Value::as_str)
                .map(|s| s.to_string()),
            window_end: obs
                .get("window")
                .and_then(|w| w.get("end"))
                .and_then(Value::as_str)
                .map(|s| s.to_string()),
            source_sample_count: obs.get("source_sample_count").and_then(Value::as_i64),
            sampled: obs.get("sampled").and_then(Value::as_bool).unwrap_or(false),
            metrics,
        })),
        other => Err(WorkloadError {
            code: code::INPUT_INVALID,
            message: format!("unknown observation kind: {other}"),
        }),
    }
}

fn parse_identity(value: &Value) -> Result<SourceIdentity, WorkloadError> {
    let namespace = str_field(value, "namespace")?;
    let native_id = str_field(value, "native_id")?;
    let mut scope = std::collections::BTreeMap::new();
    if let Some(scope_value) = value.get("scope").and_then(Value::as_object) {
        for (k, v) in scope_value {
            let s = v
                .as_str()
                .ok_or_else(|| WorkloadError {
                    code: code::INPUT_INVALID,
                    message: format!("scope key {k} must be a string"),
                })?
                .to_string();
            scope.insert(k.clone(), s);
        }
    }
    Ok(SourceIdentity {
        namespace,
        scope,
        native_id,
    })
}

fn parse_metric(m: &Value) -> Result<MetricValue, WorkloadError> {
    Ok(MetricValue {
        metric_id: str_field(m, "metric_id")?,
        value: parse_decimal(m.get("value").ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: "metric missing value".to_string(),
        })?)?,
        unit: str_field(m, "unit")?,
        statistic: str_field(m, "statistic")?,
        temporality: str_field(m, "temporality")?,
        source_field: m
            .get("source_field")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
    })
}

/// 关联证据解析：引用类型在 allowlist 内，标识与关联类型非空；目标身份复用
/// 观测同一解析（结构校验，不要求目标存在于 observations）。
fn parse_related_evidence(value: Option<&Value>) -> Result<Vec<RelatedEvidence>, WorkloadError> {
    const REFERENCE_KINDS: &[&str] = &["advisory", "profile", "query-plan-analysis"];
    let Some(list) = value.and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::with_capacity(list.len());
    for item in list {
        let reference_kind = str_field(item, "reference_kind")?;
        if !REFERENCE_KINDS.contains(&reference_kind.as_str()) {
            return Err(WorkloadError {
                code: code::INPUT_INVALID,
                message: format!("unknown related evidence reference kind: {reference_kind}"),
            });
        }
        let reference_id = str_field(item, "reference_id")?;
        if reference_id.is_empty() {
            return Err(WorkloadError {
                code: code::INPUT_INVALID,
                message: "related evidence reference_id must not be empty".to_string(),
            });
        }
        let association_kind = str_field(item, "association_kind")?;
        if association_kind.is_empty() {
            return Err(WorkloadError {
                code: code::INPUT_INVALID,
                message: "related evidence association_kind must not be empty".to_string(),
            });
        }
        let target = parse_identity(item.get("target").ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: "related evidence missing target identity".to_string(),
        })?)?;
        out.push(RelatedEvidence {
            target,
            reference_kind,
            reference_id,
            association_kind,
        });
    }
    Ok(out)
}

fn parse_decimal(value: &Value) -> Result<Decimal, WorkloadError> {
    let coefficient = value
        .get("coefficient")
        .and_then(Value::as_number)
        .and_then(serde_json::Number::as_i128)
        .ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: "decimal missing integer coefficient".to_string(),
        })?;
    let scale = value
        .get("scale")
        .and_then(Value::as_u64)
        .ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: "decimal missing scale".to_string(),
        })?;
    if coefficient < 0 {
        return Err(WorkloadError {
            code: code::INPUT_INVALID,
            message: "metric values are non-negative".to_string(),
        });
    }
    if scale > 18 {
        return Err(WorkloadError {
            code: code::INPUT_INVALID,
            message: "decimal scale beyond supported precision (18)".to_string(),
        });
    }
    Ok(Decimal {
        coefficient,
        scale: scale as u32,
    })
}

fn str_field(value: &Value, key: &str) -> Result<String, WorkloadError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .ok_or_else(|| WorkloadError {
            code: code::INPUT_INVALID,
            message: format!("missing string field: {key}"),
        })
}

/// 稳定错误（码 + 英文说明；入口按输入错误边界处理）。
#[derive(Debug, Clone, PartialEq)]
pub struct WorkloadError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for WorkloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

/// 阈值求值的累计态（评审 2026-12-27 C-3）：曾经 findings/skipped 与三个
/// 布尔以 4 个 `&mut` 随 eval_threshold 的 13 参数列穿行，新增口径要同步改
/// 签名与两处调用点。收编后 eval_threshold 只收「阈值 × 观测 × 累计态」。
struct Accumulator {
    findings: Vec<WorkloadFinding>,
    skipped: Vec<WorkloadSkip>,
    has_gap: bool,
    has_finding: bool,
    has_error: bool,
}

impl Accumulator {
    fn push_skip(&mut self, identity: &SourceIdentity, metric_id: &str, reason: &'static str) {
        self.skipped.push(WorkloadSkip {
            identity_namespace: Some(identity.namespace.clone()),
            identity_native_id: Some(identity.native_id.clone()),
            metric_id: Some(metric_id.to_string()),
            reason,
        });
    }
}

/// 一次阈值求值的观测上下文（声明指标与推导统计共用的参数对象）。
struct ObservedMetric<'a> {
    identity: &'a SourceIdentity,
    metric_id: &'a str,
    statistic: &'a str,
    temporality: &'a str,
    unit: &'a str,
    value: &'a Decimal,
    observed_input: bool,
}

/// 单次阈值求值（声明指标与推导统计共用）：metric/statistic/temporality/unit
/// 全部同义才比较；单位不兼容计缺口，溢出记跳过，命中推发现。
fn eval_threshold(threshold: &Threshold, observed: &ObservedMetric<'_>, acc: &mut Accumulator) {
    let ObservedMetric {
        identity,
        metric_id,
        statistic,
        temporality,
        unit,
        value,
        observed_input,
    } = observed;
    if threshold.metric_id != *metric_id {
        return;
    }
    if threshold.statistic != *statistic {
        acc.push_skip(identity, metric_id, code::STATISTIC_MISMATCH);
        return;
    }
    if threshold.temporality != *temporality {
        // 累计值冒充窗口增量：逐项跳过并写明（规格场景）。
        acc.push_skip(identity, metric_id, code::TEMPORALITY_MISMATCH);
        return;
    }
    if threshold.unit != *unit {
        // 单位不兼容：稳定错误（不隐式换算不舍入，不产生数值比较）。
        acc.push_skip(identity, metric_id, code::UNIT_INCOMPATIBLE);
        acc.has_gap = true;
        acc.has_error = true;
        return;
    }
    match value.aligned_cmp(&threshold.value) {
        Some(std::cmp::Ordering::Greater) => {
            acc.has_finding = true;
            acc.findings.push(WorkloadFinding {
                identity: (*identity).clone(),
                metric_id: (*metric_id).to_string(),
                statistic: (*statistic).to_string(),
                temporality: (*temporality).to_string(),
                unit: (*unit).to_string(),
                observed: (*value).clone(),
                threshold_op: threshold.op.clone(),
                threshold_value: threshold.value.clone(),
                observed_input: *observed_input,
            });
        }
        Some(_) => {}
        None => {
            acc.push_skip(identity, metric_id, code::VALUE_OVERFLOW);
            acc.has_gap = true;
        }
    }
}

/// 分析（纯函数）：校验 → 分组 → 阈值发现 → 排名 → 状态推导。
/// 输入已由 `parse_input` 规范化；本函数不再解析 JSON。
pub fn analyze(
    input: &WorkloadInput,
    fingerprint_of: &dyn Fn(&str, Dialect) -> Option<String>,
) -> WorkloadReport {
    let mut groups: std::collections::BTreeMap<SourceIdentity, IdentityGroup> =
        std::collections::BTreeMap::new();
    let mut acc = Accumulator {
        findings: Vec::new(),
        skipped: Vec::new(),
        has_gap: false,
        has_finding: false,
        has_error: false,
    };
    let mut completeness: Vec<&'static str> = Vec::new();
    // 无效单位（策略与观测单位不同义）：不进行数值比较，报告级稳定错误
    // （规格「无法按策略评估时返回错误」；不得以零值或默认单位继续）。

    // 观测按身份排序后处理（输出确定；身份键稳定）。
    let mut ordered: Vec<&Observation> = input.observations.iter().collect();
    ordered.sort_by_key(|o| match o {
        Observation::ExecutionSample(s) => s.identity.clone(),
        Observation::Aggregate(a) => a.identity.clone(),
    });

    for obs in ordered {
        let (identity, sql, metrics, is_aggregate, sampled, has_window) = match obs {
            Observation::ExecutionSample(s) => (
                s.identity.clone(),
                s.sql.clone(),
                &s.metrics,
                false,
                false,
                false,
            ),
            Observation::Aggregate(a) => {
                let has_window = a.window_start.is_some() && a.window_end.is_some();
                (
                    a.identity.clone(),
                    None,
                    &a.metrics,
                    true,
                    a.sampled,
                    has_window,
                )
            }
        };
        let group = groups.entry(identity.clone()).or_insert(IdentityGroup {
            identity: identity.clone(),
            liannu_fingerprint: None,
        });
        // SQL 指纹：可解析才算（解析失败只记跳过，不阻止指标分析）。
        if let Some(sql_text) = &sql {
            if group.liannu_fingerprint.is_none() {
                match fingerprint_of(sql_text, input.dialect) {
                    Some(hash) => group.liannu_fingerprint = Some(hash),
                    None => acc.skipped.push(WorkloadSkip {
                        identity_namespace: Some(identity.namespace.clone()),
                        identity_native_id: Some(identity.native_id.clone()),
                        metric_id: None,
                        reason: code::SQL_UNPARSEABLE,
                    }),
                }
            }
        }
        if sampled && !completeness.contains(&code::SAMPLING_NOTED) {
            completeness.push(code::SAMPLING_NOTED);
            acc.has_gap = true;
        }
        if is_aggregate && !has_window && !completeness.contains(&code::FIELD_MISSING) {
            // 聚合观测无窗口边界：完整度缺口（不虚构窗口）。
            completeness.push(code::FIELD_MISSING);
            acc.has_gap = true;
        }

        for m in metrics {
            // 未知 metric：保留为不透明观测并跳过策略求值（不拒绝整批）。
            if !REGISTERED_METRICS.contains(&m.metric_id.as_str())
                && !m.metric_id.starts_with("source_metric.")
            {
                acc.push_skip(&identity, &m.metric_id, code::METRIC_UNKNOWN);
                continue;
            }
            // 阈值求值：语义 + 统计 + temporality + 单位全部同义才比较。
            for t in &input.policy.thresholds {
                // 可推导统计（sum/min/max/mean）对单次样本不在声明口径上求值，
                // 统一推迟到下方推导统计处（observed_input）。
                let is_sample = !is_aggregate && m.statistic == "sample";
                if is_sample
                    && m.statistic != t.statistic
                    && DERIVED_STATISTICS.contains(&t.statistic.as_str())
                {
                    continue;
                }
                eval_threshold(
                    t,
                    &ObservedMetric {
                        identity: &identity,
                        metric_id: &m.metric_id,
                        statistic: &m.statistic,
                        temporality: &m.temporality,
                        unit: &m.unit,
                        value: &m.value,
                        observed_input: false,
                    },
                    &mut acc,
                );
            }
        }
    }

    // 推导统计（任务 4.3）：完整导入样本组（同身份 + metric + unit、statistic=
    // sample、temporality=single）→ count/sum/min/max/mean，全部标记
    // observed_input；不推导 percentile（不完整采样不生成总体分位数）。
    let mut derived: std::collections::BTreeMap<(SourceIdentity, String, String), Vec<&Decimal>> =
        std::collections::BTreeMap::new();
    for obs in &input.observations {
        if let Observation::ExecutionSample(s) = obs {
            for m in &s.metrics {
                if m.statistic != "sample"
                    || m.temporality != "single"
                    || (!REGISTERED_METRICS.contains(&m.metric_id.as_str())
                        && !m.metric_id.starts_with("source_metric."))
                {
                    continue;
                }
                derived
                    .entry((s.identity.clone(), m.metric_id.clone(), m.unit.clone()))
                    .or_default()
                    .push(&m.value);
            }
        }
    }
    let mut observed_stats: Vec<ObservedStats> = Vec::new();
    for ((identity, metric_id, unit), values) in &derived {
        let Some(sum) = Decimal::checked_sum(values) else {
            acc.skipped.push(WorkloadSkip {
                identity_namespace: Some(identity.namespace.clone()),
                identity_native_id: Some(identity.native_id.clone()),
                metric_id: Some(metric_id.clone()),
                reason: code::VALUE_OVERFLOW,
            });
            continue;
        };
        let min = values
            .iter()
            .copied()
            .min_by(|a, b| a.aligned_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .expect("derived group is non-empty");
        let max = values
            .iter()
            .copied()
            .max_by(|a, b| a.aligned_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .expect("derived group is non-empty");
        let mean = sum.checked_div_exact(values.len() as i128);
        observed_stats.push(ObservedStats {
            identity: identity.clone(),
            metric_id: metric_id.clone(),
            unit: unit.clone(),
            count: Decimal {
                coefficient: values.len() as i128,
                scale: 0,
            },
            sum,
            min: min.clone(),
            max: max.clone(),
            mean,
        });
    }
    // 推导统计上的阈值求值：statistic ∈ {sum,min,max,mean} 且 temporality=single。
    for t in &input.policy.thresholds {
        if !DERIVED_STATISTICS.contains(&t.statistic.as_str()) || t.temporality != "single" {
            continue;
        }
        for stats in &observed_stats {
            if t.metric_id != stats.metric_id || t.unit != stats.unit {
                continue;
            }
            let value = stats.pick(&t.statistic);
            let Some(value) = value else {
                // 精度不可表达（如 1/3）：不四舍五入求值，列缺口复核。
                acc.push_skip(&stats.identity, &stats.metric_id, code::STATISTIC_MISMATCH);
                acc.has_gap = true;
                continue;
            };
            eval_threshold(
                t,
                &ObservedMetric {
                    identity: &stats.identity,
                    metric_id: &stats.metric_id,
                    statistic: &t.statistic.clone(),
                    temporality: "single",
                    unit: &stats.unit,
                    value,
                    observed_input: true,
                },
                &mut acc,
            );
        }
    }

    // 排名：调用方声明单指标；缺少该口径的分组列为不可排序跳过。
    let mut ranking = None;
    if let Some(spec) = &input.policy.ranking {
        let mut ranked = Vec::new();
        for identity in groups.keys() {
            let mut best: Option<&MetricValue> = None;
            for obs in &input.observations {
                let (obs_identity, metrics) = match obs {
                    Observation::ExecutionSample(s) => (&s.identity, &s.metrics),
                    Observation::Aggregate(a) => (&a.identity, &a.metrics),
                };
                if *obs_identity != *identity {
                    continue;
                }
                for m in metrics {
                    if m.metric_id == spec.metric_id
                        && m.statistic == spec.statistic
                        && m.unit == spec.unit
                        && m.temporality == spec.temporality
                    {
                        // 同组同口径取最大（组内聚合口径单一）。
                        if best.is_none_or(|b| {
                            m.value
                                .aligned_cmp(&b.value)
                                .is_some_and(|o| o == std::cmp::Ordering::Greater)
                        }) {
                            best = Some(m);
                        }
                    }
                }
            }
            match best {
                Some(m) => ranked.push(RankedGroup {
                    identity: identity.clone(),
                    metric_id: m.metric_id.clone(),
                    statistic: m.statistic.clone(),
                    unit: m.unit.clone(),
                    temporality: m.temporality.clone(),
                    value: m.value.clone(),
                }),
                None => {
                    // 声明口径缺失时的推导统计回退（observed_input）。
                    let derived_value = if DERIVED_STATISTICS.contains(&spec.statistic.as_str())
                        && spec.temporality == "single"
                    {
                        observed_stats.iter().find_map(|s| {
                            if s.identity == *identity
                                && s.metric_id == spec.metric_id
                                && s.unit == spec.unit
                            {
                                s.pick(&spec.statistic).cloned()
                            } else {
                                None
                            }
                        })
                    } else {
                        None
                    };
                    match derived_value {
                        Some(value) => ranked.push(RankedGroup {
                            identity: identity.clone(),
                            metric_id: spec.metric_id.clone(),
                            statistic: spec.statistic.clone(),
                            unit: spec.unit.clone(),
                            temporality: spec.temporality.clone(),
                            value,
                        }),
                        None => acc.skipped.push(WorkloadSkip {
                            identity_namespace: Some(identity.namespace.clone()),
                            identity_native_id: Some(identity.native_id.clone()),
                            metric_id: Some(spec.metric_id.clone()),
                            reason: code::METRIC_MISSING,
                        }),
                    }
                }
            }
        }
        // 降序 + 身份键稳定 tie-break（除零风险：Decimal 比较精确）。
        ranked.sort_by(|a, b| {
            let ord = b
                .value
                .aligned_cmp(&a.value)
                .unwrap_or(std::cmp::Ordering::Equal);
            ord.then_with(|| a.identity.cmp(&b.identity))
        });
        ranking = Some(ranked);
    }

    // 完整度：缺失 metric（策略要求但未见）登记为缺口。
    for t in &input.policy.thresholds {
        let mut found = false;
        for obs in &input.observations {
            let metrics = match obs {
                Observation::ExecutionSample(s) => &s.metrics,
                Observation::Aggregate(a) => &a.metrics,
            };
            if metrics.iter().any(|m| m.metric_id == t.metric_id) {
                found = true;
            }
        }
        if !found {
            acc.skipped.push(WorkloadSkip {
                identity_namespace: None,
                identity_native_id: None,
                metric_id: Some(t.metric_id.clone()),
                reason: code::METRIC_MISSING,
            });
            acc.has_gap = true;
        }
    }
    acc.skipped.sort();
    acc.findings.sort_by(|a, b| {
        a.identity
            .cmp(&b.identity)
            .then_with(|| a.metric_id.cmp(&b.metric_id))
    });

    let status = if acc.has_error {
        WorkloadStatus::Error
    } else if acc.has_finding || acc.has_gap {
        WorkloadStatus::Blocked
    } else {
        WorkloadStatus::Pass
    };
    if completeness.is_empty() && !acc.has_gap {
        completeness.push("complete");
    }
    completeness.sort();
    // 关联证据：外部声明并列保留（稳定排序）；不派生发现、不改状态。
    let mut related = input.related_evidence.clone();
    related.sort();
    WorkloadReport {
        contract_version: CONTRACT_VERSION,
        dialect: input.dialect,
        status,
        completeness,
        groups: groups.into_values().collect(),
        findings: acc.findings,
        skipped: acc.skipped,
        ranking,
        observed_stats,
        related_evidence: related,
        record_count: input.observations.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs_json(kind: &str, metric_id: &str, coef: i64, unit: &str, statistic: &str) -> String {
        format!(
            r#"{{"kind":"{kind}","identity":{{"namespace":"pg","scope":{{"db":"app"}},"native_id":"q1"}},
                "metrics":[{{"metric_id":"{metric_id}","value":{{"coefficient":{coef},"scale":0}},
                "unit":"{unit}","statistic":"{statistic}","temporality":"window","source_field":"x"}}]}}"#
        )
    }

    #[test]
    fn threshold_hit_is_blocked_and_reported() {
        // 规格场景：执行耗时 1200ms、阈值 1000ms → BLOCKED + 发现。
        let raw = format!(
            r#"{{"dialect":"postgres",
                "observations":[{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"sample",
                "temporality":"single","unit":"ms","op":">","value":{{"coefficient":1000,"scale":0}}}}]}}}}"#,
            obs_json(
                "execution_sample",
                "duration.execution",
                1200,
                "ms",
                "sample"
            )
            .replace("\"temporality\":\"window\"", "\"temporality\":\"single\""),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.status, WorkloadStatus::Blocked);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].observed.coefficient, 1200);
        assert_eq!(report.findings[0].threshold_value.coefficient, 1000);
        // 重复分析逐字节一致（确定性）。
        let again = analyze(
            &parse_input(&raw, &WorkloadOptions::default()).expect("parse"),
            &|_, _| None,
        );
        assert_eq!(report.to_canonical_json(), again.to_canonical_json());
    }

    #[test]
    fn no_threshold_means_no_slow_finding() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}]}}"#,
            obs_json(
                "execution_sample",
                "duration.execution",
                9999,
                "ms",
                "sample"
            )
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.status, WorkloadStatus::Pass);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn cumulative_is_not_window_count() {
        // 累计计数冒充窗口次数：策略要 window、观测是 cumulative → 逐项跳过。
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],
                "policy":{{"thresholds":[{{"metric_id":"executions.count","statistic":"sum",
                "temporality":"window","unit":"count","op":">","value":{{"coefficient":10,"scale":0}}}}]}}}}"#,
            obs_json(
                "aggregate_observation",
                "executions.count",
                999,
                "count",
                "sum"
            )
            .replace(
                "\"temporality\":\"window\"",
                "\"temporality\":\"cumulative\""
            ),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report
            .skipped
            .iter()
            .any(|s| s.reason == code::TEMPORALITY_MISMATCH));
        assert!(report.findings.is_empty());
        assert_eq!(
            report.status,
            WorkloadStatus::Blocked,
            "数据完整度缺口需复核"
        );
    }

    #[test]
    fn unit_mismatch_is_stable_error_skip() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"sample",
                "temporality":"single","unit":"s","op":">","value":{{"coefficient":1,"scale":0}}}}]}}}}"#,
            obs_json(
                "execution_sample",
                "duration.execution",
                1200,
                "ms",
                "sample"
            )
            .replace("\"temporality\":\"window\"", "\"temporality\":\"single\""),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report
            .skipped
            .iter()
            .any(|s| s.reason == code::UNIT_INCOMPATIBLE));
        assert!(report.findings.is_empty());
        // 无效单位 = 报告级稳定错误（不进行数值比较；不换算默认单位）。
        assert_eq!(report.status, WorkloadStatus::Error);
        let text = report.to_canonical_json();
        assert!(text.contains(r#""status":"ERROR""#), "{text}");
    }

    #[test]
    fn unparseable_sql_is_skipped_not_fatal() {
        // SQL 样本不可解析：指纹跳过（SQL_UNPARSEABLE），指标分析继续。
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"sample",
                "temporality":"single","unit":"ms","op":">","value":{{"coefficient":1000,"scale":0}}}}]}}}}"#,
            obs_json(
                "execution_sample",
                "duration.execution",
                1200,
                "ms",
                "sample"
            )
            .replace("\"temporality\":\"window\"", "\"temporality\":\"single\"")
            .replace(
                r#""metrics":["#,
                r#""sql":"SELECT ~~~ FROM )))","metrics":["#
            ),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report
            .skipped
            .iter()
            .any(|s| s.reason == code::SQL_UNPARSEABLE));
        // 指标照常求值：1200 > 1000 仍然命中。
        assert_eq!(report.findings.len(), 1);
        assert!(report.groups[0].liannu_fingerprint.is_none());
    }

    #[test]
    fn all_registered_dialects_round_trip() {
        // 规格：14 种登记方言标识均可表达，不自动补齐遥测字段。
        const DIALECTS: &[&str] = &[
            "postgres",
            "mysql",
            "sqlite",
            "duckdb",
            "clickhouse",
            "oracle",
            "mssql",
            "snowflake",
            "bigquery",
            "redshift",
            "hive",
            "spark",
            "databricks",
            "teradata",
        ];
        assert_eq!(DIALECTS.len(), 14);
        for name in DIALECTS {
            let raw = format!(
                r#"{{"dialect":"{name}","observations":[{}]}}"#,
                obs_json(
                    "aggregate_observation",
                    "duration.execution",
                    10,
                    "ms",
                    "mean"
                )
                .replace(r#""scope":{{"db":"app"}}"#, r#""scope":{{}}"#)
            );
            let input = parse_input(&raw, &WorkloadOptions::default())
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let report = analyze(&input, &|_, _| None);
            assert_eq!(report.dialect.name(), *name, "{name} 往返一致");
        }
    }

    #[test]
    fn sensitive_sql_is_not_echoed() {
        // 隐私边界：SQL 原文/字面量不回显，只输出指纹与结构字段。
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}]}}"#,
            obs_json("execution_sample", "duration.execution", 10, "ms", "sample")
                .replace("\"temporality\":\"window\"", "\"temporality\":\"single\"")
                .replace(
                    r#""metrics":["#,
                    r#""sql":"SELECT a FROM t WHERE pw = 'hunter2-secret'","metrics":["#
                ),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|sql, dialect| {
            let engine =
                crate::Engine::new(dialect, crate::EngineOptions::default()).expect("engine");
            engine.sql_fingerprint(dialect, sql)
        });
        let text = report.to_canonical_json();
        assert!(!text.contains("hunter2-secret"), "{text}");
        assert!(!text.contains("SELECT"), "{text}");
        // 指纹仍已计算（可解析样本）。
        assert!(report.groups[0].liannu_fingerprint.is_some());
    }

    #[test]
    fn unknown_metric_kept_and_skipped() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}]}}"#,
            obs_json(
                "execution_sample",
                "vendor.custom_metric",
                1,
                "units",
                "sample"
            )
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report
            .skipped
            .iter()
            .any(|s| s.reason == code::METRIC_UNKNOWN));
    }

    #[test]
    fn too_many_records_rejected() {
        let mut rows = Vec::new();
        for i in 0..2001 {
            rows.push(format!(
                r#"{{"kind":"execution_sample","identity":{{"namespace":"pg","scope":{{}},"native_id":"q{i}"}},"metrics":[]}}"#
            ));
        }
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}]}}"#,
            rows.join(",")
        );
        let err = parse_input(&raw, &WorkloadOptions::default()).expect_err("over limit");
        assert_eq!(err.code, code::TOO_MANY_RECORDS);
    }

    #[test]
    fn decimal_precision_survives() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"mean",
                "temporality":"window","unit":"ms","op":">","value":{{"coefficient":15,"scale":1}}}}]}}}}"#,
            r#"{"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{},"native_id":"q1"},
                "window":{"start":"w1","end":"w2"},
                "metrics":[{"metric_id":"duration.execution","value":{"coefficient":25,"scale":1},
                "unit":"ms","statistic":"mean","temporality":"window","source_field":"x"}]}"#
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        // 观测 2.5 > 阈值 1.5 命中；发现携带精确十进制（25/10、15/10），无浮点。
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].observed.coefficient, 25);
        assert_eq!(report.findings[0].observed.scale, 1);
        let text = report.to_canonical_json();
        assert!(text.contains(r#""coefficient":15"#), "{text}");
    }

    #[test]
    fn decimal_coefficient_accepts_full_i128_range() {
        let input: Value = serde_json::from_str(
            r#"{"coefficient":170141183460469231731687303715884105727,"scale":0}"#,
        )
        .expect("i128 max is valid JSON");
        assert_eq!(
            parse_decimal(&input).expect("i128 max").coefficient,
            i128::MAX
        );

        let overflow: Value = serde_json::from_str(
            r#"{"coefficient":170141183460469231731687303715884105728,"scale":0}"#,
        )
        .expect("larger integer is valid JSON");
        assert_eq!(
            parse_decimal(&overflow)
                .expect_err("outside i128 range")
                .code,
            code::INPUT_INVALID
        );
    }

    #[test]
    fn threshold_comparison_overflow_is_a_completeness_gap() {
        let raw = r#"{"dialect":"postgres",
            "observations":[{"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{},"native_id":"q1"},
                "window":{"start":"w1","end":"w2"},
                "metrics":[{"metric_id":"duration.execution","value":{"coefficient":170141183460469231731687303715884105727,"scale":0},
                    "unit":"ms","statistic":"mean","temporality":"window","source_field":"x"}]}],
            "policy":{"thresholds":[{"metric_id":"duration.execution","statistic":"mean","temporality":"window",
                "unit":"ms","op":">","value":{"coefficient":1,"scale":18}}]}}"#;
        let input = parse_input(raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);

        assert_eq!(report.status, WorkloadStatus::Blocked);
        assert!(report
            .skipped
            .iter()
            .any(|skip| skip.reason == code::VALUE_OVERFLOW));
    }

    #[test]
    fn ranking_desc_with_identity_tiebreak() {
        let raw = r#"{"dialect":"postgres",
            "observations":[
                {"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{"db":"a"},"native_id":"q2"},
                 "window":{"start":"w1","end":"w2"},
                 "metrics":[{"metric_id":"duration.total","value":{"coefficient":500,"scale":0},"unit":"ms","statistic":"sum","temporality":"window","source_field":"x"}]},
                {"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{"db":"a"},"native_id":"q1"},
                 "window":{"start":"w1","end":"w2"},
                 "metrics":[{"metric_id":"duration.total","value":{"coefficient":700,"scale":0},"unit":"ms","statistic":"sum","temporality":"window","source_field":"x"}]},
                {"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{"db":"a"},"native_id":"q3"},
                 "window":{"start":"w1","end":"w2"},
                 "metrics":[{"metric_id":"duration.total","value":{"coefficient":700,"scale":0},"unit":"ms","statistic":"sum","temporality":"window","source_field":"x"}]}
            ],
            "policy":{"ranking":{"metric_id":"duration.total","statistic":"sum","unit":"ms","temporality":"window"}}}"#;
        let input = parse_input(raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        let ranking = report.ranking.expect("ranking requested");
        assert_eq!(ranking.len(), 3);
        // 降序：700（q1、q3 并列，身份键升序 q1 先）→ 500（q2）。
        assert_eq!(ranking[0].identity.native_id, "q1");
        assert_eq!(ranking[1].identity.native_id, "q3");
        assert_eq!(ranking[2].identity.native_id, "q2");
    }

    /// 同身份的单次执行样本（statistic=sample、temporality=single）。
    fn sample_ms(coef: i64) -> String {
        format!(
            r#"{{"kind":"execution_sample","identity":{{"namespace":"pg","scope":{{"db":"app"}},"native_id":"q1"}},
                "metrics":[{{"metric_id":"duration.execution","value":{{"coefficient":{coef},"scale":0}},
                "unit":"ms","statistic":"sample","temporality":"single","source_field":"elapsed"}}]}}"#
        )
    }

    #[test]
    fn observed_stats_derived_and_threshold_evaluated() {
        // 任务 4.3：三个完整导入样本 → count/sum/min/max/mean（observed_input）。
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{},{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"mean",
                "temporality":"single","unit":"ms","op":">","value":{{"coefficient":150,"scale":0}}}}]}}}}"#,
            sample_ms(100),
            sample_ms(200),
            sample_ms(300),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.observed_stats.len(), 1);
        let stats = &report.observed_stats[0];
        assert_eq!(stats.count.coefficient, 3);
        assert_eq!(stats.sum.coefficient, 600);
        assert_eq!(stats.min.coefficient, 100);
        assert_eq!(stats.max.coefficient, 300);
        assert_eq!(
            stats.mean.as_ref().expect("200 可精确表示").coefficient,
            200
        );
        // 推导均值 200 > 150 → 发现，且带 observed_input 标记。
        assert_eq!(report.findings.len(), 1);
        assert!(report.findings[0].observed_input);
        assert_eq!(report.findings[0].statistic, "mean");
        assert_eq!(report.findings[0].observed.coefficient, 200);
        assert_eq!(report.status, WorkloadStatus::Blocked);
        // 序列化携带 observed_input 标记（推导值不冒充来源声明）。
        let text = report.to_canonical_json();
        assert!(text.contains(r#""observed_input":true"#), "{text}");
    }

    #[test]
    fn inexact_mean_is_omitted_and_gapped() {
        // sum=4、count=3 → 1.333…：mean 省略（不四舍五入），阈值不可求值 → 缺口。
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{},{}],
                "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"mean",
                "temporality":"single","unit":"ms","op":">","value":{{"coefficient":0,"scale":0}}}}]}}}}"#,
            sample_ms(1),
            sample_ms(1),
            sample_ms(2),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        let stats = &report.observed_stats[0];
        assert!(stats.mean.is_none(), "无限小数不得虚构");
        let text = report.to_canonical_json();
        assert!(!text.contains("\"mean\""), "{text}");
        assert_eq!(report.findings.len(), 0);
        assert!(report
            .skipped
            .iter()
            .any(|s| s.reason == code::STATISTIC_MISMATCH));
        assert_eq!(report.status, WorkloadStatus::Blocked);
    }

    #[test]
    fn samples_and_aggregates_stay_separate() {
        // 同一身份的样本与聚合不隐式相加：声明口径与推导口径各自独立求值。
        let aggregate = r#"{"kind":"aggregate_observation","identity":{"namespace":"pg","scope":{"db":"app"},"native_id":"q1"},
            "window":{"start":"w1","end":"w2"},
            "metrics":[{"metric_id":"duration.execution","value":{"coefficient":500,"scale":0},"unit":"ms","statistic":"sum","temporality":"window","source_field":"x"}]}"#;
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{},{aggregate}],
                "policy":{{"thresholds":[
                    {{"metric_id":"duration.execution","statistic":"sum","temporality":"window","unit":"ms","op":">","value":{{"coefficient":400,"scale":0}}}},
                    {{"metric_id":"duration.execution","statistic":"sum","temporality":"single","unit":"ms","op":">","value":{{"coefficient":150,"scale":0}}}}]}}}}"#,
            sample_ms(100),
            sample_ms(100),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.findings.len(), 2, "两条口径各自命中，不合并不相加");
        let by_temporality: Vec<_> = report
            .findings
            .iter()
            .map(|f| f.temporality.as_str())
            .collect();
        assert!(by_temporality.contains(&"window"));
        assert!(by_temporality.contains(&"single"));
        // window 命中来自来源声明（无 observed_input 标记）；single 命中来自推导。
        let window_hit = report
            .findings
            .iter()
            .find(|f| f.temporality == "window")
            .expect("window hit");
        assert!(!window_hit.observed_input);
        assert_eq!(window_hit.observed.coefficient, 500);
        let single_hit = report
            .findings
            .iter()
            .find(|f| f.temporality == "single")
            .expect("single hit");
        assert!(single_hit.observed_input);
        assert_eq!(single_hit.observed.coefficient, 200);
    }

    #[test]
    fn ranking_falls_back_to_observed_stats() {
        // 声明口径缺失：排名按推导 mean 单指标降序，不虚构窗口。
        let q2 = sample_ms(100).replace(r#""native_id":"q1""#, r#""native_id":"q2""#);
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{},{}],
                "policy":{{"ranking":{{"metric_id":"duration.execution","statistic":"mean","unit":"ms","temporality":"single"}}}}}}"#,
            sample_ms(100),
            sample_ms(300),
            q2,
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        let ranking = report.ranking.expect("ranking requested");
        assert_eq!(ranking.len(), 2);
        assert_eq!(ranking[0].identity.native_id, "q1");
        assert_eq!(ranking[0].value.coefficient, 200); // (100+300)/2
        assert_eq!(ranking[0].statistic, "mean");
        assert_eq!(ranking[1].identity.native_id, "q2");
        assert_eq!(ranking[1].value.coefficient, 100);
    }

    #[test]
    fn related_evidence_preserved_and_isolated() {
        // 显式关联：报告并列保留声明与两侧身份；不派生发现、不改状态。
        let evidence = r#"[{"target":{"namespace":"pg","scope":{"db":"app"},"native_id":"q1"},
            "reference_kind":"query-plan-analysis","reference_id":"plan-2026-12-17-001","association_kind":"same-execution"},
            {"target":{"namespace":"pg","scope":{"db":"app"},"native_id":"q1"},
            "reference_kind":"advisory","reference_id":"adv-001","association_kind":"explains-sample"}]"#;
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],"related_evidence":{evidence}}}"#,
            sample_ms(1200),
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        // 无阈值 → PASS；关联证据并列保留（稳定排序：advisory 先于 query-plan）。
        assert_eq!(report.status, WorkloadStatus::Pass);
        assert_eq!(report.findings.len(), 0);
        assert_eq!(report.related_evidence.len(), 2);
        assert_eq!(report.related_evidence[0].reference_kind, "advisory");
        assert_eq!(
            report.related_evidence[1].reference_kind,
            "query-plan-analysis"
        );
        assert_eq!(
            report.related_evidence[1].reference_id,
            "plan-2026-12-17-001"
        );
        assert_eq!(report.related_evidence[1].target.native_id, "q1");
        // advisory 引用不冒充运行事实：findings 仍为空（上文已断言），
        // 序列化保留声明与关联类型，无任何「连弩已验证」标记。
        let text = report.to_canonical_json();
        assert!(
            text.contains(r#""association_kind":"same-execution""#),
            "{text}"
        );
        assert!(!text.contains("verified"), "{text}");

        // 未知引用类型 → 稳定输入错误；空标识同样拒绝。
        for bad in [
            r#""reference_kind":"telemetry""#,
            r#""reference_kind":"advisory","reference_id":""#,
            r#""reference_kind":"advisory","reference_id":"a","association_kind":""#,
        ] {
            let bad = format!(
                r#"{{"dialect":"postgres","observations":[{}],"related_evidence":[{{"target":{{"namespace":"pg","scope":{{}},"native_id":"q1"}},{bad}}}]}}"#,
                sample_ms(1),
            );
            let err = parse_input(&bad, &WorkloadOptions::default()).expect_err("reject");
            assert_eq!(err.code, code::INPUT_INVALID);
        }
    }

    #[test]
    fn unassociated_similar_fingerprints_stay_independent() {
        // 未提供关联声明：相同指纹文本的两个来源身份保持两条独立分组。
        let a = sample_ms(100);
        let b = sample_ms(100).replace(r#""native_id":"q1""#, r#""native_id":"q2""#);
        let raw = format!(r#"{{"dialect":"postgres","observations":[{a},{b}]}}"#);
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.groups.len(), 2, "身份空间并列，不因指纹相似合并");
        assert_eq!(report.record_count, 2);
    }

    /// 可配 scale / statistic / temporality 的 metric JSON（现有 helper 写死
    /// scale=0 与 temporality=window，混 scale 用例需要本构造器）。
    fn metric_json(
        metric_id: &str,
        coef: i64,
        scale: u32,
        unit: &str,
        statistic: &str,
        temporality: &str,
    ) -> String {
        format!(
            r#"{{"metric_id":"{metric_id}","value":{{"coefficient":{coef},"scale":{scale}}},"unit":"{unit}","statistic":"{statistic}","temporality":"{temporality}","source_field":"x"}}"#
        )
    }

    /// 单次执行样本观测（身份 native_id 与 metric 列表可配）。
    fn sample_obs(native_id: &str, metrics: &[String]) -> String {
        format!(
            r#"{{"kind":"execution_sample","identity":{{"namespace":"pg","scope":{{}},"native_id":"{native_id}"}},"metrics":[{}]}}"#,
            metrics.join(",")
        )
    }

    /// 聚合观测（窗口两端可独立缺省：缺一端即完整度缺口用例）。
    fn aggregate_obs(
        native_id: &str,
        start: Option<&str>,
        end: Option<&str>,
        metrics: &[String],
    ) -> String {
        let window = match (start, end) {
            (Some(s), Some(e)) => format!(r#""window":{{"start":"{s}","end":"{e}"}},"#),
            (Some(s), None) => format!(r#""window":{{"start":"{s}"}},"#),
            (None, Some(e)) => format!(r#""window":{{"end":"{e}"}},"#),
            (None, None) => String::new(),
        };
        format!(
            r#"{{"kind":"aggregate_observation","identity":{{"namespace":"pg","scope":{{}},"native_id":"{native_id}"}},{}"metrics":[{}]}}"#,
            window,
            metrics.join(",")
        )
    }

    /// 杀 crates/liannu/src/workload.rs:327:18: replace > with == in parse_input
    /// 杀 crates/liannu/src/workload.rs:327:18: replace > with >= in parse_input
    /// 杀 crates/liannu/src/workload.rs:358:33: replace > with >= in parse_input
    /// 输入与记录两道上限都必须是严格 >：恰好达限放行，超一字节/超一条拒绝。
    #[test]
    fn input_and_record_limits_are_exact_boundaries() {
        let row = r#"{"kind":"execution_sample","identity":{"namespace":"pg","scope":{},"native_id":"q1"},"metrics":[]}"#;
        let two = format!(r#"{{"dialect":"postgres","observations":[{row},{row}]}}"#);
        // 字节与记录同时恰好达限：Ok（>= 变异在相等处误拒，两个位点一并杀）。
        let opts = WorkloadOptions {
            max_input_bytes: two.len(),
            max_records: 2,
        };
        assert!(parse_input(&two, &opts).is_ok(), "恰好达限必须放行");
        // 超一字节：INPUT_TOO_LARGE（== 变异在 raw.len()=limit+1 处不触发 → 误放行）。
        let opts = WorkloadOptions {
            max_input_bytes: two.len() - 1,
            max_records: 2,
        };
        let err = parse_input(&two, &opts).expect_err("超一字节必须拒");
        assert_eq!(err.code, code::INPUT_TOO_LARGE);
        // 超一条：TOO_MANY_RECORDS（回归对照）。
        let opts = WorkloadOptions {
            max_input_bytes: two.len(),
            max_records: 1,
        };
        let err = parse_input(&two, &opts).expect_err("超一条必须拒");
        assert_eq!(err.code, code::TOO_MANY_RECORDS);
    }

    /// 杀 crates/liannu/src/workload.rs:584:14: replace > with == in parse_decimal
    /// 杀 crates/liannu/src/workload.rs:584:14: replace > with >= in parse_decimal
    /// scale 上限 18 是闭区间：18 放行、19 拒绝。
    #[test]
    fn decimal_scale_boundary_is_18() {
        for (scale, ok) in [(18u64, true), (19u64, false)] {
            let row = sample_obs(
                "q1",
                &[metric_json(
                    "duration.execution",
                    1,
                    scale as u32,
                    "ms",
                    "sample",
                    "single",
                )],
            );
            let raw = format!(r#"{{"dialect":"postgres","observations":[{row}]}}"#);
            match parse_input(&raw, &WorkloadOptions::default()) {
                Ok(_) => assert!(ok, "scale {scale} 应放行"),
                Err(e) => {
                    assert!(!ok, "scale {scale} 应拒绝");
                    assert_eq!(e.code, code::INPUT_INVALID);
                }
            }
        }
    }

    /// 杀 crates/liannu/src/workload.rs:61:36: replace >= with < in Decimal::aligned_cmp
    /// 杀 crates/liannu/src/workload.rs:67:36: replace - with + in Decimal::aligned_cmp
    /// 杀 crates/liannu/src/workload.rs:67:36: replace - with / in Decimal::aligned_cmp
    /// 三个混合 scale 方向各配一对观测/阈值（现有用例全部同 scale，本簇零覆盖）：
    /// T_a 观测 scale0 < 阈值 scale1 → else 支（< 变异在 then 支做 0-1 下溢 panic；
    ///   / 变异在 else 支做 1/0 除零 panic）；T_b 差=1 时 + 变异把 factor 抬成
    ///   10^(和) 翻转比较；T_c 差=4 时 / 变异整除得 3 → 翻转。
    #[test]
    fn aligned_cmp_mixed_scales_both_directions() {
        let a = sample_obs(
            "qa",
            &[metric_json(
                "duration.execution",
                2,
                0,
                "ms",
                "sample",
                "single",
            )],
        );
        let b = sample_obs(
            "qb",
            &[metric_json("rows.read", 25, 2, "count", "sample", "single")],
        );
        let c = sample_obs(
            "qc",
            &[metric_json("cpu.time", 250, 2, "s", "sample", "single")],
        );
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{a},{b},{c}],
            "policy":{{"thresholds":[
                {{"metric_id":"duration.execution","statistic":"sample","temporality":"single","unit":"ms","op":">","value":{{"coefficient":15,"scale":1}}}},
                {{"metric_id":"rows.read","statistic":"sample","temporality":"single","unit":"count","op":">","value":{{"coefficient":3500,"scale":3}}}},
                {{"metric_id":"cpu.time","statistic":"sample","temporality":"single","unit":"s","op":">","value":{{"coefficient":2499999,"scale":6}}}}]}}}}"#
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        // 2 > 1.5 命中；0.25 < 3.5 不命中；2.50 > 2.499999 命中。
        assert_eq!(report.findings.len(), 2, "qa 与 qc 命中，qb 不命中");
        let hit_a = report
            .findings
            .iter()
            .find(|f| f.identity.native_id == "qa")
            .expect("qa 命中");
        assert_eq!((hit_a.observed.coefficient, hit_a.observed.scale), (2, 0));
        let hit_c = report
            .findings
            .iter()
            .find(|f| f.identity.native_id == "qc")
            .expect("qc 命中");
        assert_eq!((hit_c.observed.coefficient, hit_c.observed.scale), (250, 2));
        assert!(report.findings.iter().all(|f| f.identity.native_id != "qb"));
    }

    /// 杀 crates/liannu/src/workload.rs:80:55: replace - with + in Decimal::checked_sum
    /// 杀 crates/liannu/src/workload.rs:98:39: replace + with - in Decimal::checked_div_exact
    /// 混 scale 样本组的精确求和与精确均值：1.5（scale1）+ 0.25（scale2）同身份，
    /// sum == {175, 2}（+ 变异得 265000）、mean == {875, 3}（- 变异 scale 得 1）。
    #[test]
    fn mixed_scale_samples_sum_and_mean_exact() {
        let s1 = sample_obs(
            "q1",
            &[metric_json(
                "duration.execution",
                15,
                1,
                "ms",
                "sample",
                "single",
            )],
        );
        let s2 = sample_obs(
            "q1",
            &[metric_json(
                "duration.execution",
                25,
                2,
                "ms",
                "sample",
                "single",
            )],
        );
        let raw = format!(r#"{{"dialect":"postgres","observations":[{s1},{s2}]}}"#);
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.observed_stats.len(), 1);
        let stats = &report.observed_stats[0];
        assert_eq!(
            stats.count,
            Decimal {
                coefficient: 2,
                scale: 0
            }
        );
        assert_eq!(
            stats.sum,
            Decimal {
                coefficient: 175,
                scale: 2
            },
            "混 scale 精确求和"
        );
        // min/max 保留各自样本的解析形态（0.25 = {25,2}、1.5 = {15,1}），不做统一 scale
        assert_eq!(
            stats.min,
            Decimal {
                coefficient: 25,
                scale: 2
            }
        );
        assert_eq!(
            stats.max,
            Decimal {
                coefficient: 15,
                scale: 1
            }
        );
        assert_eq!(
            stats.mean,
            Some(Decimal {
                coefficient: 875,
                scale: 3
            }),
            "混 scale 精确均值（175/2=87.5 有限小数）"
        );
        assert_eq!(report.status, WorkloadStatus::Pass);
    }

    /// 杀 crates/liannu/src/workload.rs:734:59: replace && with || in analyze
    /// 聚合观测只有 window.start 无 end：has_window 必须为假 → FIELD_MISSING +
    /// Blocked；对照两端齐全 → 无缺口 Pass（|| 变异下 has_window 恒真被杀）。
    #[test]
    fn aggregate_window_needs_both_ends() {
        let partial = aggregate_obs(
            "q1",
            Some("w1"),
            None,
            &[metric_json(
                "duration.execution",
                10,
                0,
                "ms",
                "mean",
                "window",
            )],
        );
        let raw = format!(r#"{{"dialect":"postgres","observations":[{partial}]}}"#);
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report.completeness.contains(&code::FIELD_MISSING));
        assert_eq!(report.status, WorkloadStatus::Blocked);
        let full = aggregate_obs(
            "q1",
            Some("w1"),
            Some("w2"),
            &[metric_json(
                "duration.execution",
                10,
                0,
                "ms",
                "mean",
                "window",
            )],
        );
        let raw = format!(r#"{{"dialect":"postgres","observations":[{full}]}}"#);
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(!report.completeness.contains(&code::FIELD_MISSING));
        assert_eq!(report.status, WorkloadStatus::Pass);
    }

    /// 杀 crates/liannu/src/workload.rs:790:47: replace && with || in analyze
    /// 样本带非 sample 统计（sum）时不得被推导推迟门吞掉：is_sample 必须为假，
    /// 直接走 eval_threshold → STATISTIC_MISMATCH（|| 变异下静默 continue 被杀）。
    #[test]
    fn sample_with_aggregate_statistic_skips_as_mismatch() {
        let s = sample_obs(
            "q1",
            &[metric_json(
                "duration.execution",
                100,
                0,
                "ms",
                "sum",
                "window",
            )],
        );
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{s}],
            "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"mean","temporality":"single","unit":"ms","op":">","value":{{"coefficient":50,"scale":0}}}}]}}}}"#
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report.skipped.iter().any(|s| {
            s.reason == code::STATISTIC_MISMATCH
                && s.metric_id.as_deref() == Some("duration.execution")
        }));
        assert!(report.findings.is_empty());
        assert!(report.observed_stats.is_empty());
    }

    /// 杀 crates/liannu/src/workload.rs:825:21: replace || with && in analyze
    /// 推导收集门：statistic=sample 但 temporality=window 的样本不得混入
    /// observed_stats（&& 变异下该样本被收集被杀）。
    #[test]
    fn window_temporality_samples_are_not_derived() {
        let s = sample_obs(
            "q1",
            &[metric_json(
                "duration.execution",
                100,
                0,
                "ms",
                "sample",
                "window",
            )],
        );
        let raw = format!(r#"{{"dialect":"postgres","observations":[{s}]}}"#);
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(report.observed_stats.is_empty());
        assert_eq!(report.status, WorkloadStatus::Pass);
    }

    /// 杀 crates/liannu/src/workload.rs:880:47: replace || with && in analyze
    /// 派生阈值门：metric 同、unit 异时必须 continue（|| → && 后误进
    /// eval_threshold → UNIT_INCOMPATIBLE + Error 被杀）。
    #[test]
    fn derived_threshold_requires_same_unit() {
        let s = sample_obs(
            "q1",
            &[metric_json(
                "duration.execution",
                100,
                0,
                "ms",
                "sample",
                "single",
            )],
        );
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{s}],
            "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"mean","temporality":"single","unit":"s","op":">","value":{{"coefficient":1,"scale":0}}}}]}}}}"#
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert!(!report
            .skipped
            .iter()
            .any(|s| s.reason == code::UNIT_INCOMPATIBLE));
        assert_eq!(
            report.status,
            WorkloadStatus::Pass,
            "单位不匹配的推导阈值直接跳过"
        );
    }

    /// 杀 crates/liannu/src/workload.rs:886:17: delete match arm "max" in analyze
    /// 派生阈值 max 的取值必须用 stats.max：样本 100/200/300、max>250 → 命中 300
    /// （arm 删除掉进 mean=200 → 不命中被杀）。现有用例只测过 mean。
    #[test]
    fn derived_max_threshold_compares_against_max() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{},{}],
            "policy":{{"thresholds":[{{"metric_id":"duration.execution","statistic":"max","temporality":"single","unit":"ms","op":">","value":{{"coefficient":250,"scale":0}}}}]}}}}"#,
            sample_ms(100),
            sample_ms(200),
            sample_ms(300)
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].statistic, "max");
        assert_eq!(report.findings[0].observed.coefficient, 300);
        assert!(report.findings[0].observed_input);
    }

    /// 杀 crates/liannu/src/workload.rs:943:52: replace == with != in analyze
    /// 排名 best 取最大：同身份 q1 两条样本 100、300 → ranked 值 300
    /// （!= 变异取最小 100；现有排名用例每组只有一条观测故漏）。
    #[test]
    fn ranking_best_picks_largest_of_same_group() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{},{}],
            "policy":{{"ranking":{{"metric_id":"duration.execution","statistic":"sample","unit":"ms","temporality":"single"}}}}}}"#,
            sample_ms(100),
            sample_ms(300)
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        let ranking = report.ranking.expect("ranking requested");
        assert_eq!(ranking.len(), 1);
        assert_eq!(ranking[0].value.coefficient, 300);
    }

    /// 杀 crates/liannu/src/workload.rs:962:25: replace && with || in analyze
    /// 排名回退门：声明口径 statistic=mean + temporality=window 不是「派生+single」
    /// 不得查 observed_stats → METRIC_MISSING、不在 ranked（|| 变异给出 mean 值被杀）。
    #[test]
    fn ranking_fallback_only_for_single_derived_specs() {
        let raw = format!(
            r#"{{"dialect":"postgres","observations":[{}],
            "policy":{{"ranking":{{"metric_id":"duration.execution","statistic":"mean","unit":"ms","temporality":"window"}}}}}}"#,
            sample_ms(100)
        );
        let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
        let report = analyze(&input, &|_, _| None);
        let ranking = report.ranking.expect("ranking requested");
        assert!(ranking.is_empty(), "window 口径不得走推导回退");
        assert!(report.skipped.iter().any(|s| {
            s.reason == code::METRIC_MISSING && s.identity_native_id.as_deref() == Some("q1")
        }));
    }

    /// 杀 crates/liannu/src/workload.rs:971:37: delete match arm "min" in analyze
    /// 杀 crates/liannu/src/workload.rs:972:37: delete match arm "max" in analyze
    /// 排名回退的 min/max arm 各自精确（删除掉进 mean=200 被杀）；sum 一并回归。
    #[test]
    fn ranking_fallback_min_max_sum_arms() {
        for (statistic, expected) in [("min", 100i64), ("max", 300i64), ("sum", 400i64)] {
            let raw = format!(
                r#"{{"dialect":"postgres","observations":[{},{}],
                "policy":{{"ranking":{{"metric_id":"duration.execution","statistic":"{statistic}","unit":"ms","temporality":"single"}}}}}}"#,
                sample_ms(100),
                sample_ms(300)
            );
            let input = parse_input(&raw, &WorkloadOptions::default()).expect("parse");
            let report = analyze(&input, &|_, _| None);
            let ranking = report.ranking.expect("ranking requested");
            assert_eq!(ranking.len(), 1, "{statistic}");
            assert_eq!(
                ranking[0].value.coefficient,
                i128::from(expected),
                "{statistic}"
            );
            assert_eq!(ranking[0].statistic, statistic);
        }
    }
}
