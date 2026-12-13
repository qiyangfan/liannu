//! 连弩核心库：SQL 判定引擎的解析门、判定规则、行级过滤放行与报告契约。
//!
//! 纯计算、零 IO（project.md 红线 1）：不访问文件、网络、环境变量、时钟与随机数，
//! 不持任何凭证。同一版本、同一输入、同一策略、同一表结构，输出逐字节相同（红线 3）。
//!
//! 对外类型只在门面出现一次（code-design 1）：[`Engine`]、[`Guarded`]、[`Policy`]、
//! [`RowFilter`]、[`Report`]、[`Dialect`] 与三类错误。其余模块一律 `pub(crate)`。

#![forbid(unsafe_code)]

mod adapt;
pub mod advisory;
pub mod authorization;
pub mod catalog;
pub mod dialect;
mod engine;
mod error;
pub mod explain;
pub mod format;
pub use format::doc::FormatOptions;
pub use format::{format_sql, FormatOutcome};
pub mod lineage;
mod model;
mod parse;
mod policy;
pub mod profile;
mod registry;
mod report;
pub mod resolve;
mod rules;
mod scope;
pub mod semantic;

pub use authorization::{
    CompareOp, PredicateValue, RowPredicate, SubjectBindings, MAX_IN_LIST_LENGTH,
    MAX_PREDICATE_DEPTH, MAX_PREDICATE_NODES,
};
pub use dialect::{Dialect, Evidence, Tier};
pub use engine::{Engine, EngineOptions};
pub use error::{EngineError, GuardError, InputError, PolicyError};
pub use policy::{Policy, PolicyDoc};
pub use registry::{FunctionCategory, FunctionEntry, FunctionMode, Registry};
pub use report::{
    Code, Finding, Guarded, ParamValue, Params, Position, Report, RowFilter, Severity,
    StatementInfo, TableKind, TableRef, Verdict,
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

/// 契约版本与引擎版本，两个数字独立演进（design.md D3）。
pub const CONTRACT_VERSION: &str = "2.0.0";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
