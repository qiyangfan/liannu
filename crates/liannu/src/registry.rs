//! 内置函数登记表与严格模式（002 D3，ADR-0011）。
//!
//! 类别三种：`pure`（同样输入同样结果）、`nondeterministic`（结果不确定但不改状态）、
//! `side_effecting`（改状态、读写文件、访问网络、改变会话）。PostgreSQL 的登记表由
//! 官方目录文件生成（生成器入库，登记表是生成产物）；其余方言按官方文档整理入库，
//! B 级方言标 `docs_only`。

use serde::{Deserialize, Serialize};

/// 函数类别三种（002 D3）。派生序即严格序：Pure < Nondeterministic < SideEffecting。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum FunctionCategory {
    /// 纯粹：同样输入同样结果，不改任何状态。
    Pure,
    /// 结果不确定但不改状态（`random`、`now`——按波动性 `s` 归类）。
    Nondeterministic,
    /// 改状态、读写文件、访问网络、改变会话。
    SideEffecting,
}

/// 登记表条目：函数名（末段，折叠小写）、类别、来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FunctionEntry {
    /// 末段名，折叠小写。
    pub name: &'static str,
    pub category: FunctionCategory,
    /// 来源（生成器标注：`pg_proc.dat@<提交号>` 或 `docs:<官方文档页>`）。
    pub source: &'static str,
}

/// 每种方言一份的登记表（静态数据，编译期穷尽登记）。
#[derive(Debug)]
pub struct Registry {
    /// 登记表版本号（随数据更新递增）。
    pub version: &'static str,
    pub entries: &'static [FunctionEntry],
}

impl Registry {
    /// 按末段名查类别。同名多登记（重载跨类别，如 `age`/`generate_series`）
    /// 取最严格——类别不依赖生成器输出顺序（评审发现 P2-8）。
    pub fn category_of(&self, name: &str) -> Option<FunctionCategory> {
        let folded = name.to_ascii_lowercase();
        self.entries
            .iter()
            .filter(|e| e.name == folded)
            .map(|e| e.category)
            .max()
    }
}

/// 函数判定模式（策略选项 `function_mode`；默认拒绝模式，沿用 001 语义）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum FunctionMode {
    /// 拒绝模式：拦登记为 `side_effecting` 的函数与策略清单里的函数。
    #[default]
    Deny,
    /// 严格模式（白名单）：只放行 `pure` 函数；`nondeterministic` 由策略开关决定
    /// （默认不放行）；调用方在策略里明确允许的函数放行（按名、按前缀）。
    Strict,
}
