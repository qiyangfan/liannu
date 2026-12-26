//! 判定报告契约：三态、码表、全量问题项与规范序列化（ADR-0002）。
//!
//! 序列化确定性（红线 3）：字段顺序取结构体声明顺序，params 用有序容器，
//! 不含时间、耗时、路径等随调用变化的字段；数值只用整数，没有浮点数。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::to_string;

use crate::dialect::{Dialect, Evidence, Tier};
use crate::resolve::ResolvedSection;

/// 问题的两种级别。由码派生，不单独赋值；错误级只出现在 ERROR 报告里，
/// 拦截级只出现在 BLOCKED 报告里。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// 拦截：判定通道给出了明确的拒绝结论。
    Block,
    /// 错误：引擎无法完成分析（解析失败、超限、超长）。
    Error,
}

/// 三态判定结论。没有问题项为 PASS；存在拦截类问题项为 BLOCKED；
/// 存在错误类问题项为 ERROR；ERROR 优先于 BLOCKED。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum Verdict {
    Pass,
    Blocked,
    Error,
}

impl Verdict {
    /// 对外词（与人读输出共用；与序列化形态一致）。
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::Blocked => "BLOCKED",
            Verdict::Error => "ERROR",
        }
    }
}

/// 问题码表（固定 15 个；同一主版本内已有码不改义，新增码属兼容变更）。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Code {
    // 错误级：引擎无法完成分析。
    ParseError,
    DepthExceeded,
    SqlTooLarge,
    // 拦截级：判定通道给出的明确拒绝。
    EmptyStatement,
    BlockedRoot,
    BlockedInto,
    BlockedNode,
    BlockedLock,
    ForbiddenFunc,
    CrossSchema,
    ReservedTable,
    ScopeNotApplied,
    /// 动态对象名（Snowflake 的 IDENTIFIER）：运行时才确定，静态策略无法证明归属。
    DynamicName,
    /// 列级权限（006）：拒绝动作命中的列、显式引用的不返回列、出现在输出之外
    /// 的脱敏列、脱敏函数被禁——都拦截，结果不含 SQL 文本。
    ColumnDenied,
    /// 执行限额（006）：策略限额（复杂度 / IN 列表长度）超出且不改写查询。
    LimitNotEnforced,
    // 错误级续：引擎拒绝继续。
    /// 列级规则必须配目录（006）：没给目录，或目录对涉及的表不完整——
    /// 看不见列就判断不了权限，不知道不等于没违规。
    CatalogRequired,
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(code_word(*self))
    }
}

impl Code {
    /// 对外词（SCREAMING_SNAKE_CASE，与序列化形态一致；人读输出禁用 Debug 形态）。
    pub fn word(self) -> &'static str {
        code_word(self)
    }

    /// 新增码时编译器强制在这里归类。
    pub fn severity(self) -> Severity {
        match self {
            Code::ParseError | Code::DepthExceeded | Code::SqlTooLarge => Severity::Error,
            Code::CatalogRequired => Severity::Error,
            Code::EmptyStatement
            | Code::BlockedRoot
            | Code::BlockedInto
            | Code::BlockedNode
            | Code::BlockedLock
            | Code::ForbiddenFunc
            | Code::CrossSchema
            | Code::ReservedTable
            | Code::ScopeNotApplied
            | Code::DynamicName
            | Code::ColumnDenied
            | Code::LimitNotEnforced => Severity::Block,
        }
    }

    /// 规则族序号，决定同一语句内问题项的先后：非只读根、SELECT INTO、嵌套写节点、
    /// 行锁子句、禁止函数、保留表、schema 作用域、行级过滤未注入、列级权限、执行限额。
    pub fn family(self) -> u8 {
        match self {
            Code::ParseError
            | Code::DepthExceeded
            | Code::SqlTooLarge
            | Code::EmptyStatement
            | Code::CatalogRequired => 0,
            Code::BlockedRoot => 1,
            Code::BlockedInto => 2,
            Code::BlockedNode => 3,
            Code::BlockedLock => 4,
            Code::ForbiddenFunc => 5,
            Code::ReservedTable => 6,
            Code::CrossSchema => 7,
            Code::ScopeNotApplied => 8,
            Code::DynamicName => 9,
            Code::ColumnDenied => 10,
            Code::LimitNotEnforced => 11,
        }
    }

    /// 供 reason 文本用的「码: 明细」明细。明细取 params 里最自然的主体；
    /// 供程序判断的字段始终是 code 与 params，reason 只进日志与审计。
    fn reason_detail(self, params: &Params) -> Option<String> {
        match self {
            Code::ParseError
            | Code::DepthExceeded
            | Code::SqlTooLarge
            | Code::EmptyStatement
            | Code::BlockedInto => None,
            Code::BlockedRoot
            | Code::BlockedNode
            | Code::BlockedLock
            | Code::ForbiddenFunc
            | Code::CrossSchema
            | Code::ReservedTable
            | Code::ScopeNotApplied
            | Code::DynamicName => {
                for key in ["lock", "function", "schema", "table", "kind", "reason"] {
                    if let Some(ParamValue::Str(s)) = params.get(key) {
                        return Some(s.clone());
                    }
                }
                None
            }
            Code::ColumnDenied => {
                for key in ["column", "reason"] {
                    if let Some(ParamValue::Str(s)) = params.get(key) {
                        return Some(s.clone());
                    }
                }
                None
            }
            Code::LimitNotEnforced => params
                .get("reason")
                .and_then(|v| v.as_str())
                .map(String::from),
            Code::CatalogRequired => params
                .get("reason")
                .and_then(|v| v.as_str())
                .map(String::from),
        }
    }

    /// 英文 message（由 code 与 params 渲染）；suggestion 一并给出。
    pub(crate) fn render(self, params: &Params) -> (String, Option<String>) {
        match self {
            Code::ParseError => {
                let detail = params
                    .get("detail")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!("Failed to parse the input as SQL: {detail}"),
                    Some("Check the statement syntax and the dialect.".to_string()),
                )
            }
            Code::DepthExceeded => {
                let limit = params
                    .get("limit")
                    .and_then(|v| v.as_i64())
                    .unwrap_or_default();
                (
                    format!("Statement nesting exceeds the depth limit of {limit}."),
                    Some("Reduce the nesting depth of the query.".to_string()),
                )
            }
            Code::SqlTooLarge => {
                let limit = params
                    .get("limit")
                    .and_then(|v| v.as_i64())
                    .unwrap_or_default();
                (
                    format!("Input exceeds the maximum length of {limit} bytes."),
                    Some("Split the input or reduce its size.".to_string()),
                )
            }
            Code::EmptyStatement => (
                "The input contains no SQL statements (only whitespace or comments).".to_string(),
                None,
            ),
            Code::BlockedRoot => {
                let kind = params
                    .get("kind")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!(
                        "Only read-only queries are allowed; the statement kind is \"{kind}\"."
                    ),
                    Some("Rewrite the statement as a read-only query.".to_string()),
                )
            }
            Code::BlockedInto => (
                "SELECT INTO is not allowed in a read-only query.".to_string(),
                Some("Remove the INTO clause.".to_string()),
            ),
            Code::BlockedNode => {
                let kind = params
                    .get("kind")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!("A data-modifying statement (kind: {kind}) is nested inside a read-only query."),
                    Some("Run data-modifying statements outside the read-only channel.".to_string()),
                )
            }
            Code::BlockedLock => {
                let lock = params
                    .get("lock")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!(
                        "Row-level locking clause \"{lock}\" is not allowed in a read-only query."
                    ),
                    Some("Remove the locking clause.".to_string()),
                )
            }
            Code::ForbiddenFunc => {
                let function = params
                    .get("function")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let unknown = params
                    .get("unknown")
                    .and_then(|v| v.as_str())
                    .is_some_and(|v| v == "true");
                if unknown {
                    (
                        format!("Function \"{function}\" is not in the function registry and is not allowed in strict mode."),
                        Some(
                            "Allow it explicitly in the policy (by name, by prefix, or by schema: \"allowed_functions\")."
                                .to_string(),
                        ),
                    )
                } else {
                    (
                        format!("Function \"{function}\" is not allowed."),
                        Some(format!("Remove the call to {function}.")),
                    )
                }
            }
            Code::CrossSchema => {
                let schema = params
                    .get("schema")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!("Schema \"{schema}\" is not in the allowed schema list."),
                    Some("Use a schema allowed by the policy or extend the policy.".to_string()),
                )
            }
            Code::ReservedTable => {
                let table = params
                    .get("table")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!("Table \"{table}\" is reserved by the policy."),
                    Some("Use a non-reserved table or adjust the policy.".to_string()),
                )
            }
            Code::DynamicName => {
                let table = params
                    .get("table")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!(
                        "Dynamic object name \"{table}\" cannot be verified against the policy."
                    ),
                    Some(
                        "Use a literal object name; dynamic identifiers are rejected.".to_string(),
                    ),
                )
            }
            Code::ScopeNotApplied => {
                let reason = params
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (format!("The row filter cannot be applied: {reason}."), None)
            }
            Code::ColumnDenied => {
                let column = params
                    .get("column")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let reason = params.get("reason").and_then(|v| v.as_str());
                match reason {
                    Some("MASKED_IN_PREDICATE") => (
                        format!(
                            "Masked column \"{column}\" appears outside the output expression list."
                        ),
                        Some(
                            "Use the masked column only in the output list, or project it through a CTE first."
                                .to_string(),
                        ),
                    ),
                    Some("MASK_FUNCTION_FORBIDDEN") => (
                        format!(
                            "The masking function required for column \"{column}\" is forbidden by the policy; the column cannot be released unmasked."
                        ),
                        Some(
                            "Allow the masking functions in the policy or change the masking template."
                                .to_string(),
                        ),
                    ),
                    _ => (
                        format!("Column \"{column}\" is denied by the column-level policy."),
                        Some(
                            "Remove the reference to this column or adjust the column policy."
                                .to_string(),
                        ),
                    ),
                }
            }
            Code::LimitNotEnforced => {
                let reason = params
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let score = params
                    .get("score")
                    .and_then(|v| v.as_i64())
                    .unwrap_or_default();
                let limit = params
                    .get("limit")
                    .and_then(|v| v.as_i64())
                    .unwrap_or_default();
                (
                    format!("Policy limit exceeded ({reason}): {score} > {limit}."),
                    Some(
                        "Reduce the statement complexity or adjust the policy limits.".to_string(),
                    ),
                )
            }
            Code::CatalogRequired => {
                let reason = params
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                (
                    format!(
                        "Column-level rules require a catalog: {reason}. Without it the engine cannot decide column permissions."
                    ),
                    Some("Provide a catalog that covers the referenced tables with complete columns.".to_string()),
                )
            }
        }
    }
}

/// 问题项 params：键有序（逐字节稳定）；值只用字符串与整数，没有浮点数。
pub type Params = BTreeMap<String, ParamValue>;

/// params 的取值。整数用于个数与上限；其余一律字符串。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum ParamValue {
    Str(String),
    Int(i64),
}

impl ParamValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ParamValue::Str(s) => Some(s),
            ParamValue::Int(_) => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            ParamValue::Int(i) => Some(*i),
            ParamValue::Str(_) => None,
        }
    }
}

impl From<&str> for ParamValue {
    fn from(value: &str) -> Self {
        ParamValue::Str(value.to_string())
    }
}

impl From<String> for ParamValue {
    fn from(value: String) -> Self {
        ParamValue::Str(value)
    }
}

impl From<i64> for ParamValue {
    fn from(value: i64) -> Self {
        ParamValue::Int(value)
    }
}

impl From<usize> for ParamValue {
    fn from(value: usize) -> Self {
        // usize::MAX as i64 会截断成 -1；饱和到 i64::MAX 保证对外数值可信
        ParamValue::Int(i64::try_from(value).unwrap_or(i64::MAX))
    }
}

impl From<u32> for ParamValue {
    fn from(value: u32) -> Self {
        ParamValue::Int(value as i64)
    }
}

/// 位置：行号与列号从 1 起、字节偏移从 0 起；起点含、终点不含。
/// 取不到就不序列化（`skip_serializing_if`），绝不给错位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

impl Span {
    /// 由解析器位置元组 `(起行, 起列, 止行, 止列)` 构造；行列从 1 计，
    /// 字节偏移置 0，由 engine 的 CharMap 统一回填。全仓唯一的解析器
    /// 元组 → Span 换算点。
    pub(crate) fn from_tuple(loc: (u64, u64, u64, u64)) -> Span {
        let (l1, c1, l2, c2) = loc;
        Span {
            start: Position {
                line: l1 as usize,
                column: c1 as usize,
                offset: 0,
            },
            end: Position {
                line: l2 as usize,
                column: c2 as usize,
                offset: 0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

/// 语句信息：序号、类型词表、是否只读。词表见 code-design 2.1
/// （query / set_operation / subquery / insert / update / delete / merge / values / ddl / other）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StatementInfo {
    pub index: usize,
    pub kind: &'static str,
    pub readonly: bool,
}

/// 表引用（报告形态）：schema 缺省时省略；kind 取 base / cte / function。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TableRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub name: String,
    pub kind: TableKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TableKind {
    Base,
    Cte,
    Function,
}

impl Severity {
    /// 对外词（与人读输出共用；与序列化形态一致）。
    pub fn word(self) -> &'static str {
        match self {
            Severity::Block => "block",
            Severity::Error => "error",
        }
    }
}

/// 问题项：码、级别、英文 message、语句序号、params；位置与修正提示尽力提供。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Finding {
    pub code: Code,
    pub severity: Severity,
    pub message: String,
    pub statement: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Span>,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

/// 有可选位置的载体（Finding / SemanticFinding / Advisory / ResolvedColumn /
/// ResolvedTable）。三种问题项契约独立，但位置回填的共性逻辑只有这一份：
/// engine 的 CharMap 回填统一经本 trait 取写 location。
pub(crate) trait Located {
    fn location_mut(&mut self) -> &mut Option<Span>;
}

impl Located for Finding {
    fn location_mut(&mut self) -> &mut Option<Span> {
        &mut self.location
    }
}

impl Finding {
    /// 由码与 params 构造：级别与文案由码派生，三者不可能不一致。
    pub fn new(code: Code, statement: usize, params: Params) -> Self {
        let (message, suggestion) = code.render(&params);
        Self {
            code,
            severity: code.severity(),
            message,
            statement,
            location: None,
            params,
            suggestion,
        }
    }

    pub fn with_location(mut self, location: Span) -> Self {
        self.location = Some(location);
        self
    }
}

/// 判定报告。verdict 与 code 由 findings 派生（`build` 是唯一写入点）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Report {
    pub contract_version: &'static str,
    pub engine_version: &'static str,
    pub dialect: Dialect,
    pub dialect_tier: Tier,
    /// 证据等级（ADR-0010）：A 级有官方裁判做差分，B 级靠对照解析器与官方文档。
    pub dialect_evidence: Evidence,
    pub verdict: Verdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<Code>,
    pub reason: String,
    pub statement_count: usize,
    pub statements: Vec<StatementInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_table: Option<TableRef>,
    pub tables: Vec<TableRef>,
    pub findings: Vec<Finding>,
    /// 归属表（003）：只在调用方请求且解析成功时出现；不带目录时与 001 逐字节相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<ResolvedSection>,
    /// 目录摘要（BLAKE3；给了目录才出现）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog_digest: Option<String>,
}

impl Report {
    /// 唯一的构造入口：按「语句序号、规则族序号」稳定排序后派生 verdict 与 code。
    pub fn build(
        dialect: Dialect,
        tier: Tier,
        evidence: Evidence,
        statements: Vec<StatementInfo>,
        main_table: Option<TableRef>,
        tables: Vec<TableRef>,
        findings: Vec<Finding>,
    ) -> Self {
        Self::build_with_extras(
            dialect, tier, evidence, statements, main_table, tables, findings, None, None,
        )
    }

    /// 带可选扩展段的构造（resolved 与目录摘要由 analyze 入口提供）。
    #[allow(clippy::too_many_arguments)]
    pub fn build_with_extras(
        dialect: Dialect,
        tier: Tier,
        evidence: Evidence,
        statements: Vec<StatementInfo>,
        main_table: Option<TableRef>,
        tables: Vec<TableRef>,
        mut findings: Vec<Finding>,
        resolved: Option<ResolvedSection>,
        catalog_digest: Option<String>,
    ) -> Self {
        let mut indexed: Vec<(usize, u8, Finding)> = findings
            .drain(..)
            .map(|f| (f.statement, f.code.family(), f))
            .collect();
        indexed.sort_by_key(|(stmt, family, _)| (*stmt, *family));
        // 稳定排序后同一位置按插入序；恢复为 Finding 列表。
        let findings: Vec<Finding> = indexed.into_iter().map(|(_, _, f)| f).collect();

        let (verdict, code, reason) = match findings.first() {
            None => (Verdict::Pass, None, String::new()),
            Some(first) => {
                let verdict = match first.severity {
                    Severity::Error => Verdict::Error,
                    Severity::Block => Verdict::Blocked,
                };
                let detail = first.code.reason_detail(&first.params);
                let reason = match detail {
                    Some(d) => format!("{}: {}", code_word(first.code), d),
                    None => code_word(first.code).to_string(),
                };
                (verdict, Some(first.code), reason)
            }
        };

        Self {
            contract_version: crate::CONTRACT_VERSION,
            engine_version: crate::ENGINE_VERSION,
            dialect,
            dialect_tier: tier,
            dialect_evidence: evidence,
            verdict,
            code,
            reason,
            statement_count: statements.len(),
            statements,
            main_table,
            tables,
            findings,
            resolved,
            catalog_digest,
        }
    }

    /// 规范序列化：紧凑、无多余空白、键顺序固定（结构体声明顺序）。
    /// 同一版本、同一输入、同一策略输出逐字节相同（红线 3）。
    pub fn to_canonical_json(&self) -> String {
        to_string(self).expect("report serialization cannot fail")
    }
}

fn code_word(code: Code) -> &'static str {
    match code {
        Code::ParseError => "PARSE_ERROR",
        Code::DepthExceeded => "DEPTH_EXCEEDED",
        Code::SqlTooLarge => "SQL_TOO_LARGE",
        Code::EmptyStatement => "EMPTY_STATEMENT",
        Code::BlockedRoot => "BLOCKED_ROOT",
        Code::BlockedInto => "BLOCKED_INTO",
        Code::BlockedNode => "BLOCKED_NODE",
        Code::BlockedLock => "BLOCKED_LOCK",
        Code::ForbiddenFunc => "FORBIDDEN_FUNC",
        Code::CrossSchema => "CROSS_SCHEMA",
        Code::ReservedTable => "RESERVED_TABLE",
        Code::ScopeNotApplied => "SCOPE_NOT_APPLIED",
        Code::DynamicName => "DYNAMIC_NAME",
        Code::ColumnDenied => "COLUMN_DENIED",
        Code::LimitNotEnforced => "LIMIT_NOT_ENFORCED",
        Code::CatalogRequired => "CATALOG_REQUIRED",
    }
}

/// 带行级过滤放行的结果：只有两个变体（ADR-0005）。
/// `Execute` 里的 SQL 一定带着注入的谓词；「没过滤却拿到可执行 SQL」在类型上不存在。
/// 变体尺寸差是契约面取舍：Execute 携带计划元数据（plan/1 契约字段平铺公开），
/// 装箱会改遍所有绑定面的解构形态，按值返回的拷贝代价可忽略。
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, schemars::JsonSchema)]
pub enum Guarded {
    /// 可执行：产物 SQL 与参数名列表（谓词已注入，参数从 ds_0 起编号）。
    Execute {
        sql: String,
        params: Vec<String>,
        metadata: PlanMetadata,
    },
    /// 拒绝：判定报告（可含 SCOPE_NOT_APPLIED），不含任何 SQL 文本。
    Blocked(Box<Report>),
}

/// `plan/1` 附加元数据；当前 guard 路径没有请求 SQL 限额或事务包裹。
#[derive(Debug, Clone, PartialEq, Eq, schemars::JsonSchema)]
pub struct PlanMetadata {
    pub pre: Vec<String>,
    pub post: Vec<String>,
    pub max_rows: Option<u64>,
    pub timeout_ms: Option<u64>,
    pub row_limit_by: Option<String>,
    pub timeout_by: Option<String>,
    pub read_only_by: Option<String>,
    pub row_conditions: u32,
    pub masked_columns: u32,
    pub omitted_columns: u32,
    pub policy_digest: String,
}

/// 执行计划的规范 JSON 形态（字段顺序=声明顺序；红线 5 单一来源）。
/// 公开给契约生成器：guard 的 JS 类型 = 本类型与 Report 的联合（见 contracts/guard.schema.json）。
#[derive(serde::Serialize, schemars::JsonSchema)]
pub struct ExecutePlan {
    pub plan_version: &'static str,
    pub sql: String,
    pub params: Vec<String>,
    pub pre: Vec<String>,
    pub post: Vec<String>,
    pub max_rows: Option<u64>,
    pub timeout_ms: Option<u64>,
    pub row_limit_by: Option<String>,
    pub timeout_by: Option<String>,
    pub read_only_by: Option<String>,
    pub injected: InjectedCounts,
    pub sql_digest: String,
    pub policy_digest: String,
}

/// 注入统计，字段顺序固定为 plan/1 的规范顺序。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
pub struct InjectedCounts {
    pub row_conditions: u32,
    pub masked_columns: u32,
    pub omitted_columns: u32,
}

impl Guarded {
    /// 产物规范序列化：Execute=执行计划 JSON，Blocked=判定报告 JSON。
    /// 命令行与 Python 门面共用此实现，不再各自手拼 JSON。
    pub fn to_canonical_json(&self) -> String {
        match self {
            Guarded::Execute {
                sql,
                params,
                metadata,
            } => {
                let sql_digest = blake3::hash(sql.as_bytes()).to_hex().to_string();
                serde_json::to_string(&ExecutePlan {
                    plan_version: "plan/1",
                    sql: sql.clone(),
                    params: params.clone(),
                    pre: metadata.pre.clone(),
                    post: metadata.post.clone(),
                    max_rows: metadata.max_rows,
                    timeout_ms: metadata.timeout_ms,
                    row_limit_by: metadata.row_limit_by.clone(),
                    timeout_by: metadata.timeout_by.clone(),
                    read_only_by: metadata.read_only_by.clone(),
                    injected: InjectedCounts {
                        row_conditions: metadata.row_conditions,
                        masked_columns: metadata.masked_columns,
                        omitted_columns: metadata.omitted_columns,
                    },
                    sql_digest,
                    policy_digest: metadata.policy_digest.clone(),
                })
                .expect("execute plan serialization cannot fail")
            }
            Guarded::Blocked(report) => report.to_canonical_json(),
        }
    }
}

/// 行级过滤条件：列名、比较方式与值的个数。**参数里没有值本身**——引擎只需要
/// 列名、比较方式与个数；值由调用方按返回的参数名自己绑定（design.md D6）。
/// 非法过滤参数在 `guard` 入口报输入错误，不产出任何 SQL 文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowFilter {
    /// 恰好 1 个值。
    Eq { column: String },
    /// 1 到 1000 个值。
    In { column: String, values: usize },
}

impl RowFilter {
    pub fn column(&self) -> &str {
        match self {
            RowFilter::Eq { column } => column,
            RowFilter::In { column, .. } => column,
        }
    }

    /// 合法标识符：ASCII 字母或下划线起头，后跟字母、数字或下划线。
    /// 列名是唯一一处由外部提供、拼进 SQL 的文本，构造从宽、放行从严。
    pub fn validate(&self) -> Result<(), crate::error::InputError> {
        let column = self.column();
        let valid = !column.is_empty()
            && column
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !column.chars().next().expect("non-empty").is_ascii_digit();
        if !valid {
            return Err(crate::error::InputError::new(format!(
                "invalid row filter column \"{column}\": must be a plain identifier"
            )));
        }
        let count_ok = match self {
            RowFilter::Eq { .. } => true,
            RowFilter::In { values, .. } => (1..=1000).contains(values),
        };
        if !count_ok {
            return Err(crate::error::InputError::new(
                "row filter \"in\" requires 1 to 1000 values",
            ));
        }
        Ok(())
    }
}

/// 行级过滤条件文本解析（`列名:eq` 或 `列名:in:个数`）。单一来源上移自
/// liannu-cli：命令行、Python 门面与 JS 绑定共用同一解析，不再各写一遍。
pub fn parse_filter(text: &str) -> Result<RowFilter, String> {
    let parts: Vec<&str> = text.split(':').collect();
    match parts.as_slice() {
        [column, "eq"] => Ok(RowFilter::Eq {
            column: (*column).to_string(),
        }),
        [column, "in", count] => {
            let count: usize = count
                .parse()
                .map_err(|_| format!("invalid filter \"{text}\": value count must be a number"))?;
            Ok(RowFilter::In {
                column: (*column).to_string(),
                values: count,
            })
        }
        _ => Err(format!(
            "invalid filter \"{text}\": expected column:eq or column:in:count"
        )),
    }
}

// 变异补漏（夜批 2026-12-20）：word 词表与行级过滤语法此前零直测。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_words_match_serialized_form() {
        // 杀 report.rs:38:9 两个变体（Verdict::word → "" / "xyzzy"）：
        // 逐变体精确断言 + 「人读词 = 契约词」不变量（UPPERCASE 序列化形态）。
        assert_eq!(Verdict::Pass.word(), "PASS");
        assert_eq!(Verdict::Blocked.word(), "BLOCKED");
        assert_eq!(Verdict::Error.word(), "ERROR");
        for v in [Verdict::Pass, Verdict::Blocked, Verdict::Error] {
            assert_eq!(
                serde_json::to_value(v).expect("verdict serializes"),
                serde_json::Value::String(v.word().to_string()),
                "Verdict 对外词必须与 UPPERCASE 序列化形态一致"
            );
        }
    }

    #[test]
    fn severity_words_match_serialized_form() {
        // 杀 report.rs:489:9 两个变体（Severity::word → "" / "xyzzy"）：
        // 同簇同型，lowercase 序列化一致性一并钉死。
        assert_eq!(Severity::Block.word(), "block");
        assert_eq!(Severity::Error.word(), "error");
        for v in [Severity::Block, Severity::Error] {
            assert_eq!(
                serde_json::to_value(v).expect("severity serializes"),
                serde_json::Value::String(v.word().to_string()),
                "Severity 对外词必须与 lowercase 序列化形态一致"
            );
        }
    }

    #[test]
    fn parse_filter_parses_eq_form() {
        // 杀 report.rs:806:9（删 `[column, "eq"]` 臂 → "col:eq" 落 `_` 报 Err）。
        // parse_filter 是五语言入口共用的行级过滤语法，此前全仓无直测。
        assert_eq!(
            parse_filter("dept_id:eq"),
            Ok(RowFilter::Eq {
                column: "dept_id".to_string()
            })
        );
    }

    #[test]
    fn parse_filter_parses_in_form_and_rejects_malformed() {
        // 杀 report.rs:809:9（删 `[column, "in", count]` 臂）。负例钉住契约：
        // 段数不对、个数非数字、eq 带第三段都报 Err。
        assert_eq!(
            parse_filter("dept_id:in:5"),
            Ok(RowFilter::In {
                column: "dept_id".to_string(),
                values: 5
            })
        );
        assert!(parse_filter("dept_id").is_err());
        assert!(parse_filter("dept_id:in:x").is_err());
        assert!(parse_filter("dept_id:eq:2").is_err());
    }
}
