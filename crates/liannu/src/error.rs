//! 错误模型：两条通道（code-design.md 3.5）。
//!
//! SQL 文本能引起的一切结果都走判定通道（进 [`crate::Report`]）；只有调用方传错参数
//! 才走调用通道（`Result::Err`）。

use std::fmt;

/// 调用方给错参数：方言未登记、上限非法、过滤列名或值数量非法等。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputError {
    pub message: String,
}

impl InputError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for InputError {}

/// 策略文档非法：构造 [`crate::Policy`] 时返回，非法策略拿不到值（构造即校验）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyError {
    pub message: String,
}

impl PolicyError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for PolicyError {}

/// 引擎自身不变量被破坏（如产物自检失败）：不产出 SQL 文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    pub message: String,
}

impl EngineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for EngineError {}

/// `guard` 的调用通道错误：两种来源都按 code-design 3.5 的错误模型区分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardError {
    /// 调用方给错参数（过滤列名或值数量非法）。
    Input(InputError),
    /// 引擎自身不变量被破坏（产物自检失败）。
    Engine(EngineError),
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GuardError::Input(e) => write!(f, "{e}"),
            GuardError::Engine(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for GuardError {}
