//! 连弩核心库：SQL 判定引擎的解析门、判定规则、行级过滤放行与报告契约。
//!
//! 纯计算、零 IO（project.md 红线 1）：不访问文件、网络、环境变量、时钟与随机数，
//! 不持任何凭证。同一版本、同一输入、同一策略、同一表结构，输出逐字节相同（红线 3）。
//!
//! 对外类型只在门面出现一次（code-design 1）：[`Engine`]、[`Guarded`]、[`Policy`]、
//! [`RowFilter`]、[`Report`]、[`Dialect`] 与三类错误。其余模块一律 `pub(crate)`。

#![forbid(unsafe_code)]

mod adapt;
pub mod dialect;
mod engine;
mod error;
mod model;
mod parse;
mod policy;
mod registry;
mod report;
mod rules;
mod scope;

pub use dialect::{Dialect, Evidence, Tier};
pub use engine::{Engine, EngineOptions};
pub use error::{EngineError, GuardError, InputError, PolicyError};
pub use policy::{Policy, PolicyDoc};
pub use registry::{FunctionCategory, FunctionEntry, FunctionMode, Registry};
pub use report::{
    Code, Finding, Guarded, ParamValue, Params, Position, Report, RowFilter, Severity,
    StatementInfo, TableKind, TableRef, Verdict,
};

/// 契约版本与引擎版本，两个数字独立演进（design.md D3）。
pub const CONTRACT_VERSION: &str = "2.0.0";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
