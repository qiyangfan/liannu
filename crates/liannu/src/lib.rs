//! 连弩核心库：SQL 判定引擎的解析门、判定规则、行级过滤放行与报告契约。
//!
//! 纯计算、零 IO（project.md 红线 1）：不访问文件、网络、环境变量、时钟与随机数，
//! 不持任何凭证。同一版本、同一输入、同一策略、同一表结构，输出逐字节相同（红线 3）。
//!
//! 对外类型只在门面出现一次（code-design 1）：[`Engine`]、[`Guarded`]、[`Policy`]、
//! [`RowFilter`]、[`Report`]、[`Dialect`] 与三类错误；schema/语义/血缘/画像/审核/
//! 目录等能力面模块随 [`Analysis`] 一并公开（ADR-0072 口径修订），其余内部模块
//! 一律 `pub(crate)`。

#![forbid(unsafe_code)]

mod adapt;
pub mod advisory;
pub mod authorization;
pub mod autofix;
pub mod catalog;
/// 列级权限（006）：检查面与改写目标构建；mod 私有，能力经 guard 通道对外。
mod columns;
pub mod config;
mod content;
pub mod dialect;
mod engine;
/// 多模型证据外壳（031）：非 SQL 模型报告唯一共享层；字段白名单即
/// ADR-0087 增补清单，负载整体挂载，模型专属解析与规则在各自模型模块。
pub mod envelope;
mod error;
/// 查询计划分析（018）：操作名 `explain`，契约 `query-plan-analysis/1`；
/// 只解析调用方提供的计划载荷，不连接数据库、不执行 SQL。
pub mod explain;
pub mod format;
mod lint;
pub use format::doc::FormatOptions;
pub use format::{format_report, format_sql, FormatOutcome, FormatReport, PassthroughReason};
/// Elasticsearch Query DSL 静态分析（033）：search body → 结构风险报告；
/// 字段面冻结 9.6，cost 类发现 can/may 级措辞。
pub mod es;
pub mod interpret;
pub mod lineage;
pub mod mapper_report;
/// Memcached 命令静态分析（043）：文本与 meta 协议命令 → 结构风险报告；模型负载
/// 自带 memcached-analysis/1 标识。
pub mod memcached;
/// Milvus 向量检索静态分析（035）：RESTful v2 请求（camelCase 字段面）+
/// 表达式词法；向量首产品契约（Qdrant/Weaviate/Chroma 各自独立裁决）。
pub mod milvus;
mod model;
/// MongoDB 请求静态分析（032）：wire 命令文档 → 结构风险报告；模型负载
/// 自带 mongodb-analysis/1 标识，经 031 外壳承载。
pub mod mongo;
mod parse;
mod policy;
pub mod profile;
#[cfg(kani)]
mod proofs;
/// Redis 命令静态分析（034）：命令登记表（官方元数据生成物）+ 规则；
/// 负载自带 redis-analysis/1 标识。
pub mod redis;
mod registry;
mod report;
pub mod resolve;
mod rules;
mod scope;
pub mod semantic;
pub mod workload;

pub use authorization::{
    CompareOp, PredicateValue, RowPredicate, SubjectBindings, MAX_IN_LIST_LENGTH,
    MAX_PREDICATE_DEPTH, MAX_PREDICATE_NODES,
};
pub use dialect::{dialects_json, Dialect, Evidence, Tier};
pub use engine::{engine_table, Engine, EngineOptions};
pub use envelope::{
    build as build_envelope, duplicate_json_key, parse_envelope, EnvelopeBuild, EnvelopeError,
    EvidenceCategory, ModelAnalysisInput, ModelAnalysisRequest, ModelEnvelope, ModelKind,
    SamplingCompleteness, TimeWindow, TimeWindowUnit, CONTRACT_VERSION as MODEL_ENVELOPE_VERSION,
};
pub use error::{EngineError, GuardError, InputError, PolicyError};
pub use mapper_report::{
    MapperCode, MapperFileReport, MapperFinding, MapperReport, MapperStatement,
    MapperStatementKind, SkeletonFinding, SkeletonResult,
};
pub use parse::parser_for;
pub use policy::{
    default_policy_json, ColumnActionDoc, ColumnRuleDoc, ColumnSelectorDoc, DefaultPolicyDoc,
    MaskTemplateDoc, Policy, PolicyDoc, PolicySection,
};
pub use registry::{FunctionCategory, FunctionEntry, FunctionMode, Registry};
pub use report::{
    parse_filter, Code, ExecutePlan, Finding, Guarded, InjectedCounts, ParamValue, Params,
    PlanMetadata, Position, Report, RowFilter, Severity, Span, StatementInfo, TableKind, TableRef,
    Verdict,
};

/// 统一分析结果（003）：判定报告 + 语义问题 + 血缘 + 画像；一次解析。
#[derive(Debug, Clone, serde::Serialize, schemars::JsonSchema)]
pub struct Analysis {
    pub report: Report,
    pub semantic: Vec<crate::semantic::SemanticFinding>,
    pub advisory: crate::advisory::AdvisoryReport,
    pub lineage: crate::lineage::LineageOutput,
    pub profile: crate::profile::Profile,
}

impl Analysis {
    /// 规范序列化（红线 5 单一来源）：字段顺序=声明顺序；命令行与 HTTP 边车
    /// 共用此实现，不再各自经 `serde_json::Value` 中转（中转会按键字母序重排，
    /// 违反「逐字节一致」契约——评审发现 E-P1-7/P2-10）。
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("analysis serialization cannot fail")
    }
}

/// JS 绑定（wasm/node）错误对象的稳定码词表（评审 2026-12-27 B-4）：
/// 曾经三绑定各自手写字符串字面量、无任何守卫，文档还宣称「五类、与 C ABI
/// 对应」与实现脱节。单点定义 + 绑定引用 + 集合断言测试。
pub const ERROR_CODE_INPUT: &str = "input";
pub const ERROR_CODE_POLICY: &str = "policy";
pub const ERROR_CODE_INTERNAL: &str = "internal";

/// 契约版本与引擎版本，两个数字独立演进（design.md D3）。
/// 3.0.0：移除弃用字段 `dialect_tier`（002 弃用政策，保留期已过——2026-12-27 评审 B-1）。
pub const CONTRACT_VERSION: &str = "3.0.0";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
