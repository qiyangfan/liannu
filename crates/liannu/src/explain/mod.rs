//! 查询计划分析（018）：解析调用方提供的数据库计划产物，产生独立的
//! `query-plan-analysis/1` 报告与 `PLAN.*` 发现。
//!
//! 边界（规格红线）：只解析内存中的载荷——不连接数据库、不发出或执行 SQL、
//! 不自动生成 EXPLAIN、不访问文件/网络/环境变量；实测数据标明是调用方提供的
//! 运行后证据。发现不并入静态 `PERF.*` 或安全 findings，不改变任何 verdict。
//!
//! 分层：方言差异全部在各适配器（`adapters`）里；规则（`rules`）只消费规范事实。
//! 每个格式轮廓有静态注册的格式 ID 与已验证版本清单；未知版本/格式返回
//! `ERROR` 与稳定错误码，不回退到其他方言解析器。

mod model;
mod rules;

use serde::{Deserialize, Serialize};

use crate::dialect::Dialect;
use model::{Budget, PlanNode};

/// 计划来源类别。`Dynamic`（动态计划）不是本变更的静态轮廓：输入声明为
/// dynamic 时返回稳定错误，不冒充静态估算计划（018 research）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum PlanSourceKind {
    /// 未声明时按估算处理（静态 EXPLAIN 的常态）。
    #[default]
    Estimated,
    Actual,
    Dynamic,
}

impl PlanSourceKind {
    /// 对外词（与序列化形态一致）。
    pub fn word(self) -> &'static str {
        match self {
            PlanSourceKind::Estimated => "estimated",
            PlanSourceKind::Actual => "actual",
            PlanSourceKind::Dynamic => "dynamic",
        }
    }
}

/// 报告状态三态：PASS=已支持格式未命中规则；BLOCKED=有发现需复核或解析不完整；
/// ERROR=载荷畸形/超限/方言格式版本不匹配（不伪装成无发现的 PASS）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum PlanStatus {
    Pass,
    Blocked,
    Error,
}

impl PlanStatus {
    /// 对外词。
    pub fn word(self) -> &'static str {
        match self {
            PlanStatus::Pass => "PASS",
            PlanStatus::Blocked => "BLOCKED",
            PlanStatus::Error => "ERROR",
        }
    }
}

/// 分析完整度：complete=轮廓认识的全部节点都解析；partial=存在保留的未知节点。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Completeness {
    Complete,
    Partial,
}

/// 稳定输入错误码（跨入口一致；错误说明英文）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PlanErrorCode {
    PlanDialectUnknown,
    PlanFormatUnknown,
    PlanVersionUnsupported,
    PlanPayloadMissing,
    PlanPayloadTooLarge,
    PlanDepthExceeded,
    PlanNodeLimitExceeded,
    PlanInputMalformed,
    PlanSourceUnsupported,
}

/// 输入错误（错误码 + 英文说明）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PlanError {
    pub code: PlanErrorCode,
    pub message: String,
}

/// skipped_rules 条目（停用原因稳定词表）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PlanSkippedRule {
    pub rule: &'static str,
    /// `not_configured`（未配置触发条件）或 `format_not_applicable`（格式无此证据）。
    pub reason: &'static str,
}

pub use rules::PlanFinding;

/// `query-plan-analysis/1` 报告：状态、完整度、发现项、可核实节点事实与
/// 来源边界。不回显原始载荷、SQL 文本、对象名或谓词。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PlanReport {
    pub contract_version: &'static str,
    /// 方言（规范名回显）。
    pub dialect: String,
    /// 格式轮廓 ID（静态注册表登记的标识）。
    pub format_id: String,
    /// 产品/格式版本（来源可省略版本的格式未提供时省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_version: Option<String>,
    /// 来源类别（格式能确定时由适配器覆盖；否则为调用方声明且未验证）。
    pub source_kind: PlanSourceKind,
    /// 来源类别是否由格式本身证明（真=格式确定；假=调用方声明且未验证）。
    pub source_verified: bool,
    pub status: PlanStatus,
    pub completeness: Completeness,
    pub findings: Vec<PlanFinding>,
    /// 可核实的节点事实（脱敏投影；源顺序）。
    pub nodes: Vec<model::PlanNodeFact>,
    pub skipped_rules: Vec<PlanSkippedRule>,
    /// ERROR 时的稳定错误码与英文说明（非 ERROR 时省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PlanError>,
}

impl PlanReport {
    /// 规范序列化（红线 5 单一来源）：字段顺序=声明顺序；全部入口共用。
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("plan report serialization cannot fail")
    }
}

/// 计划分析输入（显式、版本化的信封）。`payload` 为原始 JSON/XML/行 JSON/
/// 计划文本；`sql` 只供调用方关联与显示指纹，不执行、不回显。
#[derive(Debug, Clone, PartialEq, Deserialize, schemars::JsonSchema)]
pub struct PlanInput {
    /// 已登记方言名（14 种之一；大小写不敏感）。
    pub dialect: String,
    /// 静态注册的格式轮廓 ID（如 `postgres-json`、`mysql-tree`）。
    pub format_id: String,
    /// 产品/格式版本；只有稳定格式轮廓可证明无需版本时才允许省略。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_version: Option<String>,
    /// 来源类别；适配器能从格式确定时由适配器覆盖。
    #[serde(default)]
    pub source_kind: PlanSourceKind,
    /// 原始计划载荷（UTF-8 文本）。
    pub payload: String,
    /// 可选 SQL：仅供关联与显示指纹；不执行、不保证与计划同源、不回显原文。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sql: Option<String>,
}

/// 限额与规则选项（强类型；可收紧或放宽到硬上限内）。默认：限额取硬上限、
/// `PLAN.003` 停用（未配置阈值进 skipped_rules）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlanOptions {
    pub limits: PlanLimits,
    /// `PLAN.003` 的最小估算/实际行数偏差比例（整数倍数；未配置则停用该规则）。
    pub plan003_ratio_min: Option<u64>,
}

/// 硬限额（018 design）：载荷 16 MiB、嵌套深度 256、节点数 100,000。
/// 构造时收敛到 `[0, 硬上限]` 区间。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanLimits {
    pub max_payload_bytes: usize,
    pub max_depth: usize,
    pub max_nodes: usize,
}

pub(crate) const HARD_MAX_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const HARD_MAX_DEPTH: usize = 256;
pub(crate) const HARD_MAX_NODES: usize = 100_000;

impl Default for PlanLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: HARD_MAX_PAYLOAD_BYTES,
            max_depth: HARD_MAX_DEPTH,
            max_nodes: HARD_MAX_NODES,
        }
    }
}

impl PlanLimits {
    /// 收紧或放宽到安全上限内（超出硬上限的值收敛到硬上限）。
    pub fn new(max_payload_bytes: usize, max_depth: usize, max_nodes: usize) -> Self {
        Self {
            max_payload_bytes: max_payload_bytes.min(HARD_MAX_PAYLOAD_BYTES),
            max_depth: max_depth.min(HARD_MAX_DEPTH),
            max_nodes: max_nodes.min(HARD_MAX_NODES),
        }
    }
}

/// 格式轮廓（静态注册表条目；ADR-0009 禁运行时插件——表由仓库代码固定）。
#[derive(Clone, Copy)]
pub(crate) struct FormatProfile {
    pub id: &'static str,
    /// 登记方言的规范名。
    pub dialect: &'static str,
    /// 格式自身能确定的来源类别（能确定时覆盖调用方声明）。
    pub kind_evidence: Option<PlanSourceKind>,
    /// 规则证据能力（缺证据的编号进 skipped_rules）。
    pub capability: rules::RuleCapability,
    /// 已验证版本下限（None=稳定轮廓可证明无需版本）。
    pub version_floor: Option<&'static str>,
    /// 版本字符串是否必填（SQLite 与文本轮廓必须提供）。
    pub version_required: bool,
    pub parse: fn(payload: &str, budget: &mut Budget) -> Result<Vec<PlanNode>, PlanError>,
}

/// 分析入口：校验信封 → 查注册表 → 版本门控 → 适配器解析 → 规则 → 报告。
pub fn explain(input: &PlanInput, options: &PlanOptions) -> PlanReport {
    let base = |status: PlanStatus, error: Option<PlanError>| PlanReport {
        contract_version: "query-plan-analysis/1",
        dialect: input.dialect.trim().to_lowercase(),
        format_id: input.format_id.clone(),
        product_version: input
            .product_version
            .clone()
            .filter(|v| !v.trim().is_empty()),
        source_kind: input.source_kind,
        source_verified: false,
        status,
        completeness: Completeness::Partial,
        findings: Vec::new(),
        nodes: Vec::new(),
        skipped_rules: Vec::new(),
        error,
    };
    let dialect = match Dialect::from_name(&input.dialect) {
        Some(d) => d,
        None => {
            return base(
                PlanStatus::Error,
                Some(PlanError {
                    code: PlanErrorCode::PlanDialectUnknown,
                    message: format!(
                        "unknown dialect \"{}\"; the registered set is covered by liannu dialects",
                        input.dialect
                    ),
                }),
            );
        }
    };
    let Some(profile) = lookup_profile(dialect.name(), &input.format_id) else {
        return base(
            PlanStatus::Error,
            Some(PlanError {
                code: PlanErrorCode::PlanFormatUnknown,
                message: format!(
                    "format \"{}\" is not registered for dialect \"{}\"",
                    input.format_id,
                    dialect.name()
                ),
            }),
        );
    };
    if input.payload.trim().is_empty() {
        return base(
            PlanStatus::Error,
            Some(PlanError {
                code: PlanErrorCode::PlanPayloadMissing,
                message: "no plan payload was provided; liannu analyzes caller-supplied \
                          plans only and never connects to a database"
                    .to_string(),
            }),
        );
    }
    if input.payload.len() > options.limits.max_payload_bytes {
        return base(
            PlanStatus::Error,
            Some(PlanError {
                code: PlanErrorCode::PlanPayloadTooLarge,
                message: format!(
                    "plan payload exceeds the configured byte limit ({})",
                    options.limits.max_payload_bytes
                ),
            }),
        );
    }
    if input.source_kind == PlanSourceKind::Dynamic {
        return base(
            PlanStatus::Error,
            Some(PlanError {
                code: PlanErrorCode::PlanSourceUnsupported,
                message: "dynamic plan sources are outside the static plan profiles; \
                          declare the source kind as estimated or actual with a static format"
                    .to_string(),
            }),
        );
    }
    if let Err(message) = check_version(input.product_version.as_deref(), profile) {
        return base(
            PlanStatus::Error,
            Some(PlanError {
                code: PlanErrorCode::PlanVersionUnsupported,
                message,
            }),
        );
    }
    let mut budget = Budget::new(options.limits.max_nodes, options.limits.max_depth);
    let nodes = match (profile.parse)(&input.payload, &mut budget) {
        Ok(nodes) => nodes,
        Err(mut e) => {
            // 适配器错误保持稳定错误码（畸形/深度/节点超限）。
            e.message = format!(
                "plan payload does not match the declared format: {}",
                e.message
            );
            return base(PlanStatus::Error, Some(e));
        }
    };
    let capability = profile.capability;
    let findings = rules::evaluate(&rules::RuleContext {
        nodes: &nodes,
        plan003_ratio_min: options.plan003_ratio_min,
    });
    // skipped_rules：固定顺序（PLAN.002–.005），稳定词表。
    let mut skipped = Vec::new();
    if !capability.candidate_selected_pairs {
        skipped.push(PlanSkippedRule {
            rule: "PLAN.002",
            reason: "format_not_applicable",
        });
    }
    if options.plan003_ratio_min.is_none() {
        skipped.push(PlanSkippedRule {
            rule: "PLAN.003",
            reason: "not_configured",
        });
    } else if !capability.paired_estimated_actual {
        skipped.push(PlanSkippedRule {
            rule: "PLAN.003",
            reason: "format_not_applicable",
        });
    }
    if !capability.explicit_spill {
        skipped.push(PlanSkippedRule {
            rule: "PLAN.004",
            reason: "format_not_applicable",
        });
    }
    if !capability.optimizer_hints {
        skipped.push(PlanSkippedRule {
            rule: "PLAN.005",
            reason: "format_not_applicable",
        });
    }
    let unknown = nodes.iter().any(|n| n.unknown);
    let completeness = if unknown {
        Completeness::Partial
    } else {
        Completeness::Complete
    };
    let status = if findings.is_empty() && !unknown {
        PlanStatus::Pass
    } else {
        PlanStatus::Blocked
    };
    let kind = profile.kind_evidence.unwrap_or(input.source_kind);
    PlanReport {
        contract_version: "query-plan-analysis/1",
        dialect: dialect.name().to_string(),
        format_id: profile.id.to_string(),
        product_version: input
            .product_version
            .clone()
            .filter(|v| !v.trim().is_empty()),
        source_kind: kind,
        source_verified: profile.kind_evidence.is_some(),
        status,
        completeness,
        findings,
        nodes: nodes.iter().map(|n| n.to_report_fact()).collect(),
        skipped_rules: skipped,
        error: None,
    }
}

/// 版本门控：必填缺失、非数字形态或低于已验证下限都返回英文错误说明。
fn check_version(version: Option<&str>, profile: &FormatProfile) -> Result<(), String> {
    let version = match version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v,
        None => {
            return if profile.version_required {
                Err(format!(
                    "format \"{}\" requires a product version; the version gates the verified \
                     parsing profile",
                    profile.id
                ))
            } else {
                Ok(())
            };
        }
    };
    let Some((major, _rest)) = version.split_once('.') else {
        // 单段整数（如 "12"）也接受：当作 major.0。
        return match version.parse::<u64>() {
            Ok(major) => check_floor(profile, major, 0),
            Err(_) => Err(format!(
                "product version \"{version}\" is not a recognized numeric version"
            )),
        };
    };
    let major: u64 = major.parse().map_err(|_| {
        format!("product version \"{version}\" is not a recognized numeric version")
    })?;
    let rest = version.split_once('.').expect("checked above").1;
    let minor: u64 = rest.split('.').next().unwrap_or("0").parse().map_err(|_| {
        format!("product version \"{version}\" is not a recognized numeric version")
    })?;
    check_floor(profile, major, minor)
}

fn check_floor(profile: &FormatProfile, major: u64, minor: u64) -> Result<(), String> {
    let Some(floor) = profile.version_floor else {
        return Ok(());
    };
    let (f_major, f_rest) = floor.split_once('.').expect("floor versions carry a minor");
    let f_major: u64 = f_major.parse().expect("floor major is numeric");
    let f_minor: u64 = f_rest
        .split('.')
        .next()
        .unwrap_or("0")
        .parse()
        .expect("floor minor is numeric");
    if (major, minor) < (f_major, f_minor) {
        return Err(format!(
            "product version {major}.{minor} is below the verified floor {floor} for format \"{}\"; \
             the format may differ and is not guessed",
            profile.id
        ));
    }
    Ok(())
}

/// 注册表查询：格式 ID 与方言一一绑定，禁止自动嗅探换解析器。
fn lookup_profile(dialect_name: &str, format_id: &str) -> Option<&'static FormatProfile> {
    crate::explain::adapters::PROFILES
        .iter()
        .find(|p| p.dialect == dialect_name && p.id == format_id)
}

mod adapters;

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- plan_report：三态、格式错误与未配置 PLAN.003 阈值（018 任务 1.3） ----------

    fn pg_plan() -> String {
        // 最小合法 PostgreSQL JSON 估算计划（Seq Scan，BLOCKED 用例素材）。
        r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"t","Plan Rows":100,"Total Cost":10.0}}]"#
            .to_string()
    }

    fn input(dialect: &str, format: &str, payload: String) -> PlanInput {
        PlanInput {
            dialect: dialect.to_string(),
            format_id: format.to_string(),
            product_version: Some("16.4".to_string()),
            source_kind: PlanSourceKind::Estimated,
            payload,
            sql: None,
        }
    }

    #[test]
    fn plan_report_pass_blocked_error_three_states() {
        let options = PlanOptions::default();
        // PASS：合法计划、无发现、完整解析（索引访问不是扫描发现）。
        let index_plan = r#"[{"Plan":{"Node Type":"Index Only Scan","Plan Rows":1,"Total Cost":0.3,"Plans":[]}}]"#.to_string();
        let report = explain(&input("postgres", "postgres-json", index_plan), &options);
        assert_eq!(report.status, PlanStatus::Pass);
        assert_eq!(report.completeness, Completeness::Complete);
        assert_eq!(report.contract_version, "query-plan-analysis/1");
        assert_eq!(report.dialect, "postgres");
        assert_eq!(report.source_kind, PlanSourceKind::Estimated);
        assert!(
            !report.source_verified,
            "PG 估算/实测由载荷字段证明，声明未验证时按调用方"
        );
        // BLOCKED：命中 PLAN.001（全表扫描）。
        let report = explain(&input("mysql", "mysql-json-v1", r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"ALL","possible_keys":[],"key":null,"rows":5}}}"#.to_string()), &options);
        assert_eq!(report.status, PlanStatus::Blocked);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].rule, "PLAN.001");
        assert_eq!(report.completeness, Completeness::Complete);
        // ERROR：损坏载荷给稳定错误码，不输出伪 PASS。
        let report = explain(
            &input("postgres", "postgres-json", "{oops".to_string()),
            &options,
        );
        assert_eq!(report.status, PlanStatus::Error);
        assert!(report.nodes.is_empty());
        let err = report.error.as_ref().expect("error present");
        assert_eq!(err.code, PlanErrorCode::PlanInputMalformed);
    }

    #[test]
    fn plan_report_stable_input_error_codes() {
        let options = PlanOptions::default();
        // 未登记方言。
        let report = explain(&input("db2", "postgres-json", pg_plan()), &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanDialectUnknown
        );
        // 格式与方言不匹配（不许按方言猜测换解析器）。
        let report = explain(&input("postgres", "mysql-tree", pg_plan()), &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanFormatUnknown
        );
        // 未登记格式 ID。
        let report = explain(&input("postgres", "postgres-json2", pg_plan()), &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanFormatUnknown
        );
        // 只有 SQL 没有载荷：ERROR，不连数据库、不自动生成计划。
        let mut inp = input("postgres", "postgres-json", String::new());
        inp.sql = Some("SELECT 1".to_string());
        let report = explain(&inp, &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanPayloadMissing
        );
        assert!(report.nodes.is_empty());
        // 载荷超限（收紧限额生效）。
        let tight = PlanOptions {
            limits: PlanLimits::new(16, 256, 100_000),
            plan003_ratio_min: None,
        };
        let report = explain(&input("postgres", "postgres-json", "x".repeat(64)), &tight);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanPayloadTooLarge
        );
        let options = PlanOptions::default();
        // 动态来源不属于静态轮廓。
        let mut inp = input(
            "teradata",
            "teradata-explain-text",
            "1) First, we do an all-AMPs RETRIEVE step.".to_string(),
        );
        inp.source_kind = PlanSourceKind::Dynamic;
        let report = explain(&inp, &PlanOptions::default());
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanSourceUnsupported
        );
        // 未知版本（低于已验证下限）。
        let mut inp = input(
            "mysql",
            "mysql-json-v1",
            r#"{"query_block":{"table":{"access_type":"ALL","rows":1}}}"#.to_string(),
        );
        inp.product_version = Some("5.6".to_string());
        let report = explain(&inp, &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanVersionUnsupported
        );
        // 必填版本缺失（SQLite 文本轮廓）。
        let mut inp = input(
            "sqlite",
            "sqlite-eqp-rows",
            r#"[{"id":4,"parent":0,"detail":"SCAN t"}]"#.to_string(),
        );
        inp.product_version = None;
        let report = explain(&inp, &options);
        assert_eq!(
            report.error.as_ref().expect("err").code,
            PlanErrorCode::PlanVersionUnsupported
        );
    }

    #[test]
    fn plan_report_unconfigured_plan003_threshold_is_skipped() {
        // 计划含同节点 estimated/actual，但未配置阈值：不产生 PLAN.003，
        // 并在 skipped_rules 说明未配置。
        let payload = r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0,"Actual Rows":200,"Actual Loops":1}}]"#.to_string();
        let report = explain(
            &input("postgres", "postgres-json", payload),
            &PlanOptions::default(),
        );
        assert!(!report.findings.iter().any(|f| f.rule == "PLAN.003"));
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PLAN.003" && s.reason == "not_configured"));
        // 配置阈值后命中。
        let options = PlanOptions {
            plan003_ratio_min: Some(10),
            ..PlanOptions::default()
        };
        let payload = r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0,"Actual Rows":200,"Actual Loops":1}}]"#.to_string();
        let report = explain(&input("postgres", "postgres-json", payload), &options);
        assert!(report.findings.iter().any(|f| f.rule == "PLAN.003"));
    }

    #[test]
    fn plan_report_source_kind_verified_by_format() {
        let options = PlanOptions::default();
        // BigQuery 作业计划：格式自身能确定是运行后证据 → actual 且 verified。
        let payload =
            r#"{"stages":[{"id":1,"recordsRead":10,"steps":[{"kind":"READ","substeps":[]}]}]}"#
                .to_string();
        let report = explain(
            &input("bigquery", "bigquery-jobs-queryplan", payload),
            &options,
        );
        assert_eq!(report.source_kind, PlanSourceKind::Actual);
        assert!(report.source_verified);
        // 调用方声明 actual 但格式无 actual 标记（估算形态）：声明未验证。
        let report = explain(&input("postgres", "postgres-json", pg_plan()), &options);
        assert!(!report.source_verified);
    }

    #[test]
    fn plan_report_limits_clamped_within_hard_caps() {
        // 限额收敛到硬上限内：放宽请求不越过 16 MiB / 256 / 100000。
        let loose = PlanLimits::new(usize::MAX, 9999, 10_000_000);
        assert_eq!(loose.max_payload_bytes, HARD_MAX_PAYLOAD_BYTES);
        assert_eq!(loose.max_depth, HARD_MAX_DEPTH);
        assert_eq!(loose.max_nodes, HARD_MAX_NODES);
        // 收紧生效。
        let tight = PlanLimits::new(64, 4, 8);
        assert_eq!(
            (tight.max_payload_bytes, tight.max_depth, tight.max_nodes),
            (64, 4, 8)
        );
    }

    #[test]
    fn plan_report_json_has_no_raw_payload_or_sql() {
        // 报告不回显载荷与 SQL 文本（关联用 sql 也不回显原文）。
        let mut inp = input(
            "postgres",
            "postgres-json",
            r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"secret_table","Plan Rows":1,"Total Cost":1.0}}]"#.to_string(),
        );
        inp.sql = Some("SELECT * FROM secret_table".to_string());
        let report = explain(&inp, &PlanOptions::default());
        let text = report.to_canonical_json();
        assert!(!text.contains("secret_table"), "{text}");
        assert!(!text.contains("SELECT"), "{text}");
        // 同一输入重复分析逐字节相同。
        let again = explain(&inp, &PlanOptions::default());
        assert_eq!(text, again.to_canonical_json());
    }

    #[test]
    fn plan_report_exit_code_mapping_documented_by_status_words() {
        // CLI 退出码映射的状态词：PASS/BLOCKED/ERROR（与 cli spec 场景共用词表）。
        assert_eq!(PlanStatus::Pass.word(), "PASS");
        assert_eq!(PlanStatus::Blocked.word(), "BLOCKED");
        assert_eq!(PlanStatus::Error.word(), "ERROR");
    }

    #[test]
    fn plan_report_hard_payload_cap_is_16mib() {
        // 杀: explain/mod.rs:178:53 replace * with +
        // HARD_MAX_PAYLOAD_BYTES 是对外承诺的 16 MiB 硬上限（018 design）；
        // 既有 clamp 测试断言「限额==常量自身」，对常量表达式的运算变异是同义反复，
        // 必须按字面量钉死。
        assert_eq!(HARD_MAX_PAYLOAD_BYTES, 16_777_216, "硬上限 16 MiB");
    }

    #[test]
    fn plan_report_source_kind_word_mapping_documented() {
        // 杀: explain/mod.rs:36:9 replace PlanSourceKind::word -> &'static str with "xyzzy"
        // word() 是公开门面 API（报告序列化走 serde rename_all，不经过它，
        // 内部无调用点）；与既有 PlanStatus::word 的词表测试镜像成对。
        assert_eq!(PlanSourceKind::Estimated.word(), "estimated");
        assert_eq!(PlanSourceKind::Actual.word(), "actual");
        assert_eq!(PlanSourceKind::Dynamic.word(), "dynamic");
    }
}
