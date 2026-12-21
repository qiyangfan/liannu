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
mod content;
pub mod dialect;
mod engine;
mod error;
/// 查询计划分析（018）：操作名 `explain`，契约 `query-plan-analysis/1`；
/// 只解析调用方提供的计划载荷，不连接数据库、不执行 SQL。
pub mod explain;
pub mod format;
pub use format::doc::FormatOptions;
pub use format::{format_report, format_sql, FormatOutcome, FormatReport, PassthroughReason};
pub mod interpret;
pub mod lineage;
pub mod mapper_report;
mod model;
mod parse;
mod policy;
pub mod profile;
#[cfg(kani)]
mod proofs;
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
pub use engine::{Engine, EngineOptions};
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

/// 契约版本与引擎版本，两个数字独立演进（design.md D3）。
pub const CONTRACT_VERSION: &str = "2.0.0";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
