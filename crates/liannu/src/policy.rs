//! 策略：构造即校验、与方言默认合并、匹配器（ADR-0004）。
//!
//! 非法的策略拿不到 `Policy` 值（构造即校验）；判定过程不修改策略；
//! 内部把字符串预处理成好比较的形态，判定时不再做大小写转换。

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::authorization::RowPredicate;
use crate::dialect::{allow_key, Dialect, DialectPack, NameCase};
use crate::error::PolicyError;
use crate::model::TableRef as ModelTableRef;
use crate::registry::{FunctionCategory, FunctionMode};

/// 调用方给的原样文档，可序列化（contracts/policy.schema.json 由它生成）。
/// 未知字段拒绝（fail-closed）：拼错的键让整条清单静默失效，安全配置不允许。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PolicyDoc {
    /// 缺省为 true：方言通用默认清单与调用方清单合并生效。
    #[serde(default = "default_true")]
    pub use_dialect_defaults: bool,
    #[serde(default)]
    pub reserved_table_prefixes: Vec<String>,
    #[serde(default)]
    pub reserved_table_names: Vec<String>,
    #[serde(default)]
    pub reserved_schemas: Vec<String>,
    #[serde(default)]
    pub forbidden_functions: Vec<String>,
    /// 缺省（None）＝不校验；空清单＝全部拒绝带 schema 的表引用。
    #[serde(default)]
    pub allowed_schemas: Option<Vec<String>>,
    /// 函数判定模式（002 D3）：缺省 deny（001 语义）；strict 为白名单。
    #[serde(default)]
    pub function_mode: FunctionMode,
    /// 严格模式下是否放行结果不确定的函数（缺省不放行：结果不可复现，对审计不友好）。
    #[serde(default)]
    pub allow_nondeterministic: bool,
    /// 严格模式的显式允许清单：按名（含点号限定名）、按前缀（末尾 `*`）。
    /// 按所在 schema 放行用户自定义函数：`schema.*`。
    #[serde(default)]
    pub allowed_functions: Vec<String>,
    /// 列级规则（006）：按目录标签、列名通配或「表 + 列名」选列，
    /// 动作为拒绝 / 脱敏 / 不返回。缺省为空＝无列级规则（判定入口不受影响）。
    #[serde(default)]
    pub column_rules: Vec<ColumnRuleDoc>,
    /// 行级规则（006/row-injection）：按表声明的谓词，落实到语句里每一处对该表
    /// 的基表引用上（可带 schema、可带末尾 `*` 通配）。缺省为空＝无行级规则，
    /// 放行走「只给过滤条件」的 001 口径。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_rules: Vec<RowRuleDoc>,
    /// 复杂度评分上限（006 任务 4.4）：003 的评分超过上限即拦截，不改写查询。
    /// 缺省 None＝不限。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_complexity: Option<i64>,
    /// 单条语句 IN 列表长度上限（006 任务 4.4，取 003 指标的 max_in_list_length）。
    /// 缺省 None＝不限。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_in_values: Option<i64>,
}

/// 可加锁的策略部分。
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PolicySection {
    Lists,
    FunctionMode,
    ColumnRules,
    Limits,
}

impl PolicyDoc {
    /// 文本入口（CLI/绑定/HTTP 的策略 JSON 由此统一解析）：文档级 JSON 重复键
    /// 拒绝——serde 的 last-wins 会静默用后一份清单覆盖前一份，歧义文档不进判定面
    /// （与外壳/模型输入同口径）。
    pub fn from_json(text: &str) -> Result<PolicyDoc, PolicyError> {
        if let Some(key) = crate::envelope::duplicate_json_key(text) {
            return Err(PolicyError::new(format!(
                "duplicate JSON object key {key:?}"
            )));
        }
        serde_json::from_str(text).map_err(|e| PolicyError::new(e.to_string()))
    }

    /// 纯合并策略层；只合并文档数据，不访问外部状态。
    pub fn merge_layers(
        base: &PolicyDoc,
        overlays: &[PolicyDoc],
        locked: &[PolicySection],
    ) -> Result<PolicyDoc, PolicyError> {
        let mut merged = base.clone();
        for overlay in overlays {
            for section in locked {
                if overlay_changes_section(base, overlay, *section) {
                    return Err(PolicyError::new(format!(
                        "policy section \"{}\" is locked",
                        section.word()
                    )));
                }
            }
            merged.use_dialect_defaults |= overlay.use_dialect_defaults;
            merge_strings(
                &mut merged.reserved_table_prefixes,
                &overlay.reserved_table_prefixes,
            );
            merge_strings(
                &mut merged.reserved_table_names,
                &overlay.reserved_table_names,
            );
            merge_strings(&mut merged.reserved_schemas, &overlay.reserved_schemas);
            merge_strings(
                &mut merged.forbidden_functions,
                &overlay.forbidden_functions,
            );
            merged.allowed_schemas = merge_optional_strings(
                merged.allowed_schemas.take(),
                overlay.allowed_schemas.clone(),
            );
            merged.function_mode =
                stricter_function_mode(merged.function_mode, overlay.function_mode);
            merged.allow_nondeterministic &= overlay.allow_nondeterministic;
            merge_strings(&mut merged.allowed_functions, &overlay.allowed_functions);
            merged.column_rules.extend(overlay.column_rules.clone());
            merged.row_rules.extend(overlay.row_rules.clone());
            merged.max_complexity = min_option(merged.max_complexity, overlay.max_complexity);
            merged.max_in_values = min_option(merged.max_in_values, overlay.max_in_values);
        }
        merged.column_rules.sort_by(|left, right| {
            column_action_rank(&right.action)
                .cmp(&column_action_rank(&left.action))
                .then_with(|| {
                    serde_json::to_vec(left)
                        .expect("column rule serialization cannot fail")
                        .cmp(
                            &serde_json::to_vec(right)
                                .expect("column rule serialization cannot fail"),
                        )
                })
        });
        merged.column_rules.dedup();
        // 行级规则同样排序去重（policy-layering 规格「合并与顺序无关、逐字节
        // 相同」）——纯 extend 会让覆盖层交换次序产生不同字节与不同 digest；
        // 键取谓词线格式字节 + 表选择器文本（RowRuleDoc 无 action 位，无分级）
        merged.row_rules.sort_by(|left, right| {
            serde_json::to_vec(&left.predicate)
                .expect("row predicate serialization cannot fail")
                .cmp(
                    &serde_json::to_vec(&right.predicate)
                        .expect("row predicate serialization cannot fail"),
                )
                .then_with(|| left.table.cmp(&right.table))
        });
        merged.row_rules.dedup_by(|a, b| {
            a.table == b.table
                && serde_json::to_vec(&a.predicate)
                    .expect("row predicate serialization cannot fail")
                    == serde_json::to_vec(&b.predicate)
                        .expect("row predicate serialization cannot fail")
        });
        Ok(merged)
    }
}

impl PolicySection {
    fn word(self) -> &'static str {
        match self {
            PolicySection::Lists => "lists",
            PolicySection::FunctionMode => "function_mode",
            PolicySection::ColumnRules => "column_rules",
            PolicySection::Limits => "limits",
        }
    }
}

fn merge_strings(target: &mut Vec<String>, incoming: &[String]) {
    target.extend(incoming.iter().cloned());
    target.sort();
    target.dedup();
}

fn merge_optional_strings(
    left: Option<Vec<String>>,
    right: Option<Vec<String>>,
) -> Option<Vec<String>> {
    match (left, right) {
        (None, _) | (_, None) => None,
        (Some(mut left), Some(right)) => {
            merge_strings(&mut left, &right);
            Some(left)
        }
    }
}

fn min_option<T: Ord>(left: Option<T>, right: Option<T>) -> Option<T> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (Some(value), None) | (None, Some(value)) => Some(value),
        (None, None) => None,
    }
}

fn overlay_changes_section(base: &PolicyDoc, overlay: &PolicyDoc, section: PolicySection) -> bool {
    match section {
        PolicySection::Lists => {
            !base.use_dialect_defaults && overlay.use_dialect_defaults
                || list_adds(
                    &base.reserved_table_prefixes,
                    &overlay.reserved_table_prefixes,
                )
                || list_adds(&base.reserved_table_names, &overlay.reserved_table_names)
                || list_adds(&base.reserved_schemas, &overlay.reserved_schemas)
                || list_adds(&base.forbidden_functions, &overlay.forbidden_functions)
                || list_adds(&base.allowed_functions, &overlay.allowed_functions)
                || matches!((&base.allowed_schemas, &overlay.allowed_schemas),
                    (Some(base), Some(overlay)) if overlay.iter().any(|item| !base.contains(item)))
        }
        PolicySection::FunctionMode => {
            overlay.function_mode == FunctionMode::Strict
                && base.function_mode != FunctionMode::Strict
                || overlay.allow_nondeterministic != base.allow_nondeterministic
                || overlay
                    .allowed_functions
                    .iter()
                    .any(|item| !base.allowed_functions.contains(item))
        }
        PolicySection::ColumnRules => overlay
            .column_rules
            .iter()
            .any(|rule| !base.column_rules.contains(rule)),
        PolicySection::Limits => {
            overlay
                .max_complexity
                .is_some_and(|value| Some(value) != base.max_complexity)
                || overlay
                    .max_in_values
                    .is_some_and(|value| Some(value) != base.max_in_values)
        }
    }
}

fn list_adds(base: &[String], overlay: &[String]) -> bool {
    overlay.iter().any(|item| !base.contains(item))
}

fn stricter_function_mode(left: FunctionMode, right: FunctionMode) -> FunctionMode {
    if left == FunctionMode::Strict || right == FunctionMode::Strict {
        FunctionMode::Strict
    } else {
        FunctionMode::Deny
    }
}

fn column_action_rank(action: &ColumnActionDoc) -> u8 {
    match action {
        ColumnActionDoc::Deny => 3,
        ColumnActionDoc::Omit => 2,
        ColumnActionDoc::Mask { .. } => 1,
    }
}

fn default_true() -> bool {
    true
}

/// 手写 Default：方言默认清单默认开启（design.md D4；bool 的派生 Default 是 false）。
impl Default for PolicyDoc {
    fn default() -> Self {
        Self {
            use_dialect_defaults: true,
            reserved_table_prefixes: Vec::new(),
            reserved_table_names: Vec::new(),
            reserved_schemas: Vec::new(),
            forbidden_functions: Vec::new(),
            allowed_schemas: None,
            function_mode: FunctionMode::Deny,
            allow_nondeterministic: false,
            allowed_functions: Vec::new(),
            column_rules: Vec::new(),
            row_rules: Vec::new(),
            max_complexity: None,
            max_in_values: None,
        }
    }
}

/// 列级规则（006）：选列方式 × 动作。动作是自带 "kind" tag 的嵌套对象
/// （不用 flatten：flatten 与 deny_unknown_fields、内嵌 tag 组合是 serde 的
/// 已知坑，嵌套一层换确定行为）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ColumnRuleDoc {
    /// 选列：目录标签 / 列名通配 / 表 + 列名。
    pub select: ColumnSelectorDoc,
    /// 动作：拒绝 / 脱敏 / 不返回。
    pub action: ColumnActionDoc,
}

/// 行级规则（006/row-injection）：按表声明的谓词。表选择器各段以 `.` 分隔，
/// 段可带末尾 `*` 前缀通配（如 `report_*`、`public.*`）；不带 schema 段的规则
/// 按表名匹配任意限定的引用，带 schema 段的规则对未限定引用只按表名匹配
/// （无法证明不是同一张表时按保护处理——fail-closed）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RowRuleDoc {
    /// 表选择器：`goods`、`public.goods`、`report_*`、`public.*`。
    pub table: String,
    /// 行级谓词（row-predicates 规格：带类型的表达式树）。
    pub predicate: RowPredicate,
}

/// 行级规则的表选择器（构造期解析，匹配期免解析）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablePattern {
    /// 各段：文本与是否前缀通配（末尾 `*`）。
    pub segments: Vec<(String, bool)>,
}

impl TablePattern {
    /// 解析并校验：各段非空、段内只允许标识符字符与末尾 `*`。
    pub fn parse(text: &str) -> Result<TablePattern, PolicyError> {
        let invalid = || {
            PolicyError::new(format!(
                "row rule table \"{text}\" must be dot-separated identifiers with optional trailing `*`"
            ))
        };
        if text.trim().is_empty() {
            return Err(invalid());
        }
        let mut segments = Vec::new();
        for seg in text.split('.') {
            let (base, wildcard) = match seg.strip_suffix('*') {
                Some(base) => (base, true),
                None => (seg, false),
            };
            // 裸 `*` 段是合法形态（整域选择器，如 `public.*`）：匹配任意段。
            let ok = (wildcard && base.is_empty())
                || (!base.is_empty()
                    && base.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    && !base.chars().next().expect("non-empty").is_ascii_digit());
            if !ok {
                return Err(invalid());
            }
            segments.push((base.to_string(), wildcard));
        }
        Ok(TablePattern { segments })
    }

    /// 由模型限定名各段构造精确（无通配）模式——过滤条件折算主表临时规则用。
    pub(crate) fn from_segments(segs: &[crate::model::Ident]) -> TablePattern {
        TablePattern {
            segments: segs.iter().map(|i| (i.text.clone(), false)).collect(),
        }
    }

    /// 与站点限定名匹配：规则段从末段对齐比较（min(规则段数, 引用段数)）；
    /// 引用比规则多出的前段不参与（规则未覆盖的限定层级不放宽保护）；
    /// 规则比引用多出的前段（schema/catalog）不阻断——未限定引用无法证明
    /// 不是受保护表，按保护处理（fail-closed）。
    pub(crate) fn matches(&self, segments: &[crate::model::Ident]) -> bool {
        // 与保留表匹配同口径：两侧 ASCII 小写折叠后比较（引号形态不参与）。
        // 带引号引用与规则文本的大小写漂移也兜住——fail-closed：保护只会
        // 更严，不会因大小写漂移漏保护。
        let site_segs = segments.len();
        let rule_segs = self.segments.len();
        if site_segs == 0 {
            return false;
        }
        for k in 0..rule_segs.min(site_segs) {
            let (rule_text, wildcard) = &self.segments[rule_segs - 1 - k];
            let site = &segments[site_segs - 1 - k];
            let rule_key = rule_text.to_ascii_lowercase();
            let site_key = site.text.to_ascii_lowercase();
            if *wildcard {
                if !site_key.starts_with(&rule_key) {
                    return false;
                }
            } else if rule_key != site_key {
                return false;
            }
        }
        true
    }
}

/// 列级规则的选列方式（006）：按目录标签、列名通配（`*` 恰一个）或「表 + 列名」。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ColumnSelectorDoc {
    /// 目录里带该标签的列（标签按 ASCII 折叠比较）。
    Tag { tag: String },
    /// 列名通配：`*` 为通配符（恰一个，如 `*_phone`）；不含 `*` 时按列名精确匹配。
    ColumnPattern { pattern: String },
    /// 「表 + 列名」：表按目录口径（含策略 case_sensitive）匹配，列按目录列名。
    TableColumn { table: String, column: String },
}

/// 列级规则的动作（006）：拒绝、脱敏（五种模板）、不返回。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ColumnActionDoc {
    /// 拒绝：该列出现在语句任何位置都拦截。
    Deny,
    /// 脱敏：输出表达式里的引用替换成模板生成的脱敏表达式；
    /// 出现在输出之外（谓词、分组、排序等）即拦截（MASKED_IN_PREDICATE）。
    Mask { template: MaskTemplateDoc },
    /// 不返回：星号展开里剔除；显式引用即拦截。
    Omit,
}

/// 脱敏模板五种（006）：产物只允许使用方言登记为纯粹的函数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MaskTemplateDoc {
    /// 全部遮盖：定长星号文本。
    RedactAll,
    /// 保留首尾：保留前 prefix 与后 suffix 个字符，中间遮盖。
    KeepEdges { prefix: u32, suffix: u32 },
    /// 固定值：替换为给定文本字面量。
    FixedValue { value: String },
    /// 哈希：方言登记为纯粹的摘要函数。
    Hash,
    /// 邮箱：本地段遮盖、域名保留。
    Email,
}

/// 列级规则的运行时形态：通配符预拆、名字预折叠（KP-05 同法）。
#[derive(Debug, Clone)]
pub(crate) enum ColumnSelector {
    Tag(String),
    /// 列名通配。`*` 恰一个：单侧通配时模式里紧邻 `*` 的下划线是词边界
    /// 标记而非字面量（规格场景 `*_phone` 命中列 `phone`），boundary=true
    /// 表示「字面段之外必须是列名首尾或下划线」。
    ColumnPattern {
        prefix: String,
        suffix: String,
        boundary: bool,
    },
    TableColumn {
        table: String,
        column: String,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum ColumnAction {
    Deny,
    Mask(MaskTemplateDoc),
    Omit,
}

#[derive(Debug, Clone)]
pub(crate) struct ColumnRule {
    pub selector: ColumnSelector,
    pub action: ColumnAction,
}

impl ColumnSelector {
    fn parse(doc: &ColumnSelectorDoc) -> Result<Self, PolicyError> {
        const EMPTY: &str = "column rule selector must not be empty";
        match doc {
            ColumnSelectorDoc::Tag { tag } => {
                if tag.trim().is_empty() {
                    return Err(PolicyError::new(EMPTY.to_string()));
                }
                Ok(ColumnSelector::Tag(tag.to_ascii_lowercase()))
            }
            ColumnSelectorDoc::ColumnPattern { pattern } => {
                if pattern.trim().is_empty() {
                    return Err(PolicyError::new(EMPTY.to_string()));
                }
                let stars = pattern.matches('*').count();
                if stars > 1 {
                    return Err(PolicyError::new(format!(
                        "column pattern \"{pattern}\" contains more than one wildcard"
                    )));
                }
                match pattern.split_once('*') {
                    Some((prefix, suffix)) => {
                        // 紧邻 `*` 的下划线是边界标记：`*_phone` 的字面段是 "phone"，
                        // 且命中时字面段之外必须是列名首尾或下划线。
                        let (prefix, suffix, boundary) =
                            if prefix.is_empty() && suffix.starts_with('_') {
                                (
                                    prefix.to_ascii_lowercase(),
                                    suffix[1..].to_ascii_lowercase(),
                                    true,
                                )
                            } else if suffix.is_empty() && prefix.ends_with('_') {
                                (
                                    prefix[..prefix.len() - 1].to_ascii_lowercase(),
                                    suffix.to_ascii_lowercase(),
                                    true,
                                )
                            } else {
                                (
                                    prefix.to_ascii_lowercase(),
                                    suffix.to_ascii_lowercase(),
                                    false,
                                )
                            };
                        Ok(ColumnSelector::ColumnPattern {
                            prefix,
                            suffix,
                            boundary,
                        })
                    }
                    None => Ok(ColumnSelector::ColumnPattern {
                        prefix: pattern.to_ascii_lowercase(),
                        suffix: String::new(),
                        boundary: false,
                    }),
                }
            }
            ColumnSelectorDoc::TableColumn { table, column } => {
                if table.trim().is_empty() || column.trim().is_empty() {
                    return Err(PolicyError::new(EMPTY.to_string()));
                }
                Ok(ColumnSelector::TableColumn {
                    table: table.to_ascii_lowercase(),
                    column: column.to_ascii_lowercase(),
                })
            }
        }
    }

    /// 通配列名匹配（两侧 ASCII 折叠）。boundary 模式：字面段之外必须是列名
    /// 首尾或下划线（`*_phone` 命中 `phone`、`mobile_phone`，不命中 `iphone`）。
    pub(crate) fn matches_column(&self, column_lower: &str) -> bool {
        match self {
            ColumnSelector::Tag(_) => false,
            ColumnSelector::TableColumn { column, .. } => column == column_lower,
            ColumnSelector::ColumnPattern {
                prefix,
                suffix,
                boundary,
            } => {
                if column_lower.len() < prefix.len() + suffix.len() {
                    return false;
                }
                if !column_lower.starts_with(prefix.as_str())
                    || !column_lower.ends_with(suffix.as_str())
                {
                    return false;
                }
                if !boundary {
                    return true;
                }
                if prefix.is_empty() {
                    // `*X`（X 已剥掉引导下划线）：X 之外是列名开头，或紧跟下划线
                    column_lower.len() == suffix.len()
                        || column_lower
                            .as_bytes()
                            .get(column_lower.len() - suffix.len() - 1)
                            .is_some_and(|b| *b == b'_')
                } else {
                    // `X*`（X 已剥掉尾随下划线）
                    column_lower.len() == prefix.len()
                        || column_lower.as_bytes().get(prefix.len()) == Some(&b'_')
                }
            }
        }
    }
}

/// 函数成员解析后的四种形态（001 design.md D10 的匹配规则 + 002 的 schema.* 放行）。
/// 限定名一律按段锚定比对：方言存在三段以上的限定名（Oracle 的 schema.package.fn、
/// MSSQL 的 linkedserver.db.schema.fn），整串比对会让点号禁令在深路径上失效。
#[derive(Debug, Clone)]
enum FuncMatcher {
    /// 不含点号：与函数名末段比对（折叠小写）。
    Bare(String),
    /// 含点号：按段后缀比对——成员各段与路径末尾同样段数的段逐段相等。
    Qualified(String),
    /// 末尾带 `*`：与末段名的前缀比对（折叠小写）。
    Prefix(String),
    /// `schema.*`：按段锚定——路径段数恰等于成员段数，且前导段逐段相等。
    /// 放行侧从严：`app.*` 放行 app.fn，不放行更深的三段名（评审发现 P1-3）。
    QualifiedPrefix(String),
}

impl FuncMatcher {
    /// 成员侧折叠必须与 allow_key 同法（ASCII，KP-05）：两侧不同法，Unicode
    /// 折叠出的成员（如开尔文 K 折成 k）永远匹配不上查键侧，条目变死条目。
    fn parse(member: &str) -> Self {
        if let Some(stem) = member.strip_suffix('*') {
            if stem.contains('.') {
                FuncMatcher::QualifiedPrefix(stem.to_ascii_lowercase())
            } else {
                FuncMatcher::Prefix(stem.to_ascii_lowercase())
            }
        } else if member.contains('.') {
            FuncMatcher::Qualified(member.to_ascii_lowercase())
        } else {
            FuncMatcher::Bare(member.to_ascii_lowercase())
        }
    }

    fn matches(&self, path: &[crate::model::Ident]) -> bool {
        let joined: Vec<String> = path.iter().map(|i| i.text.to_ascii_lowercase()).collect();
        match self {
            FuncMatcher::Bare(bare) => path
                .last()
                .map(|i| i.text.to_ascii_lowercase() == *bare)
                .unwrap_or(false),
            FuncMatcher::Qualified(full) => {
                let parts: Vec<&str> = full.split('.').collect();
                joined.len() >= parts.len() && joined[joined.len() - parts.len()..] == parts[..]
            }
            FuncMatcher::Prefix(stem) => path
                .last()
                .map(|i| i.text.to_ascii_lowercase().starts_with(stem))
                .unwrap_or(false),
            FuncMatcher::QualifiedPrefix(prefix) => {
                let parts: Vec<&str> = prefix.split('.').collect();
                let anchors = parts.len() - 1; // 末段是尾点产生的空串
                joined.len() == parts.len() && joined[..anchors] == parts[..anchors]
            }
        }
    }

    /// 允许侧匹配（严格模式）：后缀锚定只用于拒绝侧——放行侧按原语义精确
    /// 比对完整限定名，`package.fn` 不放行 `attacker_schema.package.fn`
    ///（二次评审 N6：后缀比对会静默放宽白名单）。
    fn matches_allow(&self, path: &[crate::model::Ident]) -> bool {
        let joined: Vec<String> = path.iter().map(|i| i.text.to_ascii_lowercase()).collect();
        match self {
            FuncMatcher::Qualified(full) => joined.len() >= 2 && joined.join(".") == *full,
            FuncMatcher::QualifiedPrefix(prefix) => {
                let parts: Vec<&str> = prefix.split('.').collect();
                let anchors = parts.len() - 1;
                joined.len() == parts.len() && joined[..anchors] == parts[..anchors]
            }
            other => other.matches(path),
        }
    }
}

/// 已校验、已与方言默认合并的策略。只能经 `Policy::new` 得到。
#[derive(Debug, Clone)]
pub struct Policy {
    effective: Effective,
    registry: &'static crate::registry::Registry,
    digest: String,
    function_mode: FunctionMode,
    allow_nondeterministic: bool,
    allowed_functions: Vec<FuncMatcher>,
    column_rules: Vec<ColumnRule>,
    /// 行级规则（按表声明；谓词已随文档构造校验）。
    row_rules: Vec<RowRule>,
    max_complexity: Option<i64>,
    max_in_values: Option<i64>,
}

/// 已校验的行级规则。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowRule {
    pub pattern: TablePattern,
    pub predicate: RowPredicate,
}

#[derive(Debug, Clone)]
struct Effective {
    reserved_table_prefixes: Vec<String>,
    reserved_table_names: Vec<String>,
    reserved_schemas: Vec<String>,
    forbidden_functions: Vec<FuncMatcher>,
    allowed_schemas: Option<HashSet<String>>,
    name_case: NameCase,
}

impl Policy {
    /// 构造即校验：非法策略返回策略错误，不进入判定。
    pub fn new(doc: PolicyDoc, dialect: Dialect) -> Result<Policy, PolicyError> {
        validate_doc(&doc)?;
        let canonical = serde_json::to_vec(&(dialect.name(), &doc))
            .expect("policy document serialization cannot fail");
        let digest = blake3::hash(&canonical).to_hex().to_string();
        let pack = dialect.pack();
        let effective = merge_defaults(&doc, pack);
        let allowed_functions = doc
            .allowed_functions
            .iter()
            .map(|s| FuncMatcher::parse(s))
            .collect();
        let mut column_rules = Vec::with_capacity(doc.column_rules.len());
        for rule in &doc.column_rules {
            column_rules.push(ColumnRule {
                selector: ColumnSelector::parse(&rule.select)?,
                action: match &rule.action {
                    ColumnActionDoc::Deny => ColumnAction::Deny,
                    ColumnActionDoc::Mask { template } => ColumnAction::Mask(template.clone()),
                    ColumnActionDoc::Omit => ColumnAction::Omit,
                },
            });
        }
        let mut row_rules = Vec::with_capacity(doc.row_rules.len());
        for rule in &doc.row_rules {
            // 谓词构造即校验（row-predicates 规格三个场景的口径）：逐表注入
            // 路径不走 render，构造校验是谓词六项上限的唯一闸门
            rule.predicate.validate()?;
            row_rules.push(RowRule {
                pattern: TablePattern::parse(&rule.table)?,
                predicate: rule.predicate.clone(),
            });
        }
        Ok(Policy {
            effective,
            registry: dialect.registry(),
            digest,
            function_mode: doc.function_mode,
            allow_nondeterministic: doc.allow_nondeterministic,
            allowed_functions,
            column_rules,
            row_rules,
            max_complexity: doc.max_complexity,
            max_in_values: doc.max_in_values,
        })
    }

    /// 生效策略摘要，用于把计划绑定到校验时采用的策略。
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// 是否含列级规则（006）：含则放行通道必须拿到目录（CATALOG_REQUIRED）。
    pub fn has_column_rules(&self) -> bool {
        !self.column_rules.is_empty()
    }

    /// 是否含行级规则（026）：含则放行走逐表注入路径。
    pub fn has_row_rules(&self) -> bool {
        !self.row_rules.is_empty()
    }

    /// 命中站点限定名的行级规则谓词（声明顺序；同一张表的多条规则之间是与）。
    pub(crate) fn row_rules_for(&self, segments: &[crate::model::Ident]) -> Vec<&RowPredicate> {
        self.row_rules
            .iter()
            .filter(|rule| rule.pattern.matches(segments))
            .map(|rule| &rule.predicate)
            .collect()
    }

    /// 复杂度评分上限（None＝不限）。
    pub(crate) fn max_complexity(&self) -> Option<i64> {
        self.max_complexity
    }

    /// IN 列表长度上限（None＝不限）。
    pub(crate) fn max_in_values(&self) -> Option<i64> {
        self.max_in_values
    }

    /// 命中列级规则的动作（表/列名两侧 ASCII 折叠后比较；表名匹配仅在
    /// TableColumn 选择器上生效——通配与标签选择器跨表选列）。
    /// 多条规则命中同一列时取声明顺序的首条。
    pub(crate) fn column_action(
        &self,
        table_lower: Option<&str>,
        column_lower: &str,
        tags_lower: &[String],
    ) -> Option<&ColumnAction> {
        self.column_rules
            .iter()
            .find(|rule| match &rule.selector {
                ColumnSelector::Tag(tag) => tags_lower.iter().any(|t| t == tag),
                ColumnSelector::ColumnPattern { .. } => rule.selector.matches_column(column_lower),
                ColumnSelector::TableColumn { table, .. } => {
                    table_lower.is_some_and(|t| t == table)
                        && rule.selector.matches_column(column_lower)
                }
            })
            .map(|rule| &rule.action)
    }

    /// 方言默认清单的原样文档（供 `policy show-default` 导出）。
    pub fn default_doc(dialect: Dialect) -> PolicyDoc {
        let pack = dialect.pack();
        PolicyDoc {
            use_dialect_defaults: true,
            reserved_table_prefixes: pack
                .defaults
                .reserved_table_prefixes
                .iter()
                .map(|s| s.to_string())
                .collect(),
            reserved_table_names: pack
                .defaults
                .reserved_table_names
                .iter()
                .map(|s| s.to_string())
                .collect(),
            reserved_schemas: pack
                .defaults
                .reserved_schemas
                .iter()
                .map(|s| s.to_string())
                .collect(),
            forbidden_functions: pack
                .defaults
                .forbidden_functions
                .iter()
                .map(|s| s.to_string())
                .collect(),
            allowed_schemas: None,
            function_mode: crate::registry::FunctionMode::Deny,
            allow_nondeterministic: false,
            allowed_functions: Vec::new(),
            column_rules: Vec::new(),
            row_rules: Vec::new(),
            max_complexity: None,
            max_in_values: None,
        }
    }

    /// 禁止函数命中检查（表达式与 FROM 表函数两种位置都用它）。
    /// 拒绝模式（默认）：拦方言默认清单与策略清单里的函数（001 语义）。
    /// 严格模式：只放行登记表里 `pure` 的函数与策略显式允许的；`nondeterministic`
    /// 默认不放行；不在登记表的函数拦（不认识的就拦），建议文本指向策略允许。
    /// 是否禁止指定函数（单段名，信息面用：LSP 悬停提示与判定面共用此口径）。
    /// 内部转调 [`Self::forbid_func`]，把名字包成未加引号的单段标识符。
    pub fn forbids_function(&self, name: &str) -> bool {
        self.forbid_func(&[crate::model::Ident {
            text: name.to_string(),
            quoted: false,
            span: None,
        }])
    }

    pub(crate) fn forbid_func(&self, path: &[crate::model::Ident]) -> bool {
        let listed = self
            .effective
            .forbidden_functions
            .iter()
            .any(|m| m.matches(path));
        match self.function_mode {
            FunctionMode::Deny => listed,
            FunctionMode::Strict => {
                // 显式允许优先（按名 / 按前缀 / 按 schema.*；放行侧精确比对，
                // 二次评审 N6）
                if self.allowed_functions.iter().any(|m| m.matches_allow(path)) {
                    return false;
                }
                let last = match path.last() {
                    Some(i) => i,
                    None => return true,
                };
                let category = self.registry.category_of(&last.text);
                match category {
                    Some(FunctionCategory::Pure) => false,
                    Some(FunctionCategory::Nondeterministic) => !self.allow_nondeterministic,
                    _ => true,
                }
            }
        }
    }

    /// 脱敏函数的放行判定（006）：引擎注入的调用比用户 SQL 更严——
    /// 默认模式按禁清单；严格模式必须在允许清单里（策略没写过的函数
    /// 不该由引擎偷偷调用，spec 的 MASK_FUNCTION_FORBIDDEN 场景即此口径）。
    pub(crate) fn mask_function_allowed(&self, name: &str) -> bool {
        let idents = [crate::model::Ident {
            text: name.to_string(),
            quoted: false,
            span: None,
        }];
        match self.function_mode {
            FunctionMode::Deny => !self
                .effective
                .forbidden_functions
                .iter()
                .any(|m| m.matches(&idents)),
            FunctionMode::Strict => self
                .allowed_functions
                .iter()
                .any(|m| m.matches_allow(&idents)),
        }
    }

    /// 严格模式下被拦的函数是否「不在登记表」（建议文本据此给出允许做法）。
    pub(crate) fn is_unknown_function(&self, path: &[crate::model::Ident]) -> bool {
        self.function_mode == FunctionMode::Strict
            && path
                .last()
                .map(|i| self.registry.category_of(&i.text).is_none())
                .unwrap_or(false)
    }

    /// 保留表检查：末段精确名、保留前缀、保留 schema。
    /// 返回命中的表名文本（params 用，保留原样大小写）。
    pub(crate) fn hit_reserved_table(&self, table: &ModelTableRef) -> Option<String> {
        let folded_name = table.name.text.to_ascii_lowercase();
        if self
            .effective
            .reserved_table_names
            .iter()
            .any(|n| n.to_ascii_lowercase() == folded_name)
        {
            return Some(table.name.text.clone());
        }
        if self
            .effective
            .reserved_table_prefixes
            .iter()
            .any(|p| folded_name.starts_with(&p.to_ascii_lowercase()))
        {
            return Some(table.name.text.clone());
        }
        if let Some(schema) = &table.schema {
            let folded_schema = schema.text.to_ascii_lowercase();
            if self
                .effective
                .reserved_schemas
                .iter()
                .any(|s| s.to_ascii_lowercase() == folded_schema)
            {
                // 保留 schema 命中：params 用全限定名
                return Some(match &table.schema {
                    Some(s) => format!("{}.{}", s.text, table.name.text),
                    None => table.name.text.clone(),
                });
            }
        }
        None
    }

    /// schema 作用域检查：未配置不校验；空清单拒绝全部限定名。
    /// 允许清单从严（design.md D5）：三段式名的 catalog 段与 schema 段都必须在
    /// 清单里——未授权的限定段（如经外部数据库网关的 catalog）一律拒绝。
    /// 返回被拒的限定段文本（原样大小写，catalog 段优先）。
    pub(crate) fn cross_schema(&self, table: &ModelTableRef) -> Option<String> {
        let allowed = self.effective.allowed_schemas.as_ref()?;
        for qual in [table.catalog.as_ref(), table.schema.as_ref()]
            .into_iter()
            .flatten()
        {
            let key = allow_key(self.effective.name_case, &qual.text, qual.quoted);
            if !allowed.contains(&key) {
                return Some(qual.text.clone());
            }
        }
        None
    }
}

fn validate_doc(doc: &PolicyDoc) -> Result<(), PolicyError> {
    let check = |list: &[String], what: &'static str| -> Result<(), PolicyError> {
        for member in list {
            if member.trim().is_empty() {
                return Err(PolicyError::new(format!(
                    "policy {what} contains an empty member"
                )));
            }
        }
        let set: HashSet<&String> = list.iter().collect();
        if set.len() != list.len() {
            return Err(PolicyError::new(format!(
                "policy {what} contains duplicate members"
            )));
        }
        Ok(())
    };
    check(&doc.reserved_table_prefixes, "reserved_table_prefixes")?;
    check(&doc.reserved_table_names, "reserved_table_names")?;
    check(&doc.reserved_schemas, "reserved_schemas")?;
    check(&doc.forbidden_functions, "forbidden_functions")?;
    if let Some(schemas) = &doc.allowed_schemas {
        check(schemas, "allowed_schemas")?;
    }
    // 星号位置：只允许出现在末尾，且前缀非空；拒绝侧与允许侧同一口径——
    // allowed_functions 里的 "*" 会把严格白名单整体架空（评审发现 P2-5）。
    for (what, member) in doc
        .forbidden_functions
        .iter()
        .map(|m| ("function", m))
        .chain(doc.allowed_functions.iter().map(|m| ("function", m)))
    {
        let stars = member.matches('*').count();
        if stars > 1 {
            return Err(PolicyError::new(format!(
                "{what} \"{member}\" contains more than one wildcard"
            )));
        }
        if stars == 1 && !member.ends_with('*') {
            return Err(PolicyError::new(format!(
                "{what} \"{member}\" has a wildcard outside the trailing position"
            )));
        }
        if member == "*" {
            return Err(PolicyError::new(format!(
                "allowed or forbidden {what} prefix must not be empty"
            )));
        }
    }
    // 列级规则与执行限额（006）：上限必须为正（0 与负数没有意义，按输入错误拒）；
    // 脱敏模板的 KeepEdges 前后缀至少一位（全 0 等于不脱敏，放行未遮盖的列）。
    for (what, value) in [
        ("max_complexity", doc.max_complexity),
        ("max_in_values", doc.max_in_values),
    ] {
        if let Some(v) = value {
            if v <= 0 {
                return Err(PolicyError::new(format!(
                    "policy {what} must be a positive integer, got {v}"
                )));
            }
        }
    }
    for rule in &doc.column_rules {
        if let ColumnActionDoc::Mask {
            template: MaskTemplateDoc::KeepEdges { prefix, suffix },
        } = &rule.action
        {
            if prefix + suffix == 0 {
                return Err(PolicyError::new(
                    "masking template keep_edges must keep at least one character",
                ));
            }
        }
    }
    Ok(())
}

/// 方言默认清单与策略清单的合并（design.md D4）。
fn merge_defaults(doc: &PolicyDoc, pack: &DialectPack) -> Effective {
    let mut reserved_table_prefixes: Vec<String> = Vec::new();
    let mut reserved_table_names: Vec<String> = Vec::new();
    let mut reserved_schemas: Vec<String> = Vec::new();
    let mut forbidden_functions: Vec<FuncMatcher> = Vec::new();
    if doc.use_dialect_defaults {
        reserved_table_prefixes.extend(
            pack.defaults
                .reserved_table_prefixes
                .iter()
                .map(|s| s.to_string()),
        );
        reserved_table_names.extend(
            pack.defaults
                .reserved_table_names
                .iter()
                .map(|s| s.to_string()),
        );
        reserved_schemas.extend(pack.defaults.reserved_schemas.iter().map(|s| s.to_string()));
        forbidden_functions.extend(
            pack.defaults
                .forbidden_functions
                .iter()
                .map(|s| FuncMatcher::parse(s)),
        );
    }
    reserved_table_prefixes.extend(doc.reserved_table_prefixes.iter().cloned());
    reserved_table_names.extend(doc.reserved_table_names.iter().cloned());
    reserved_schemas.extend(doc.reserved_schemas.iter().cloned());
    forbidden_functions.extend(
        doc.forbidden_functions
            .iter()
            .map(|s| FuncMatcher::parse(s)),
    );
    let allowed_schemas = doc
        .allowed_schemas
        .as_ref()
        .map(|schemas| schemas.iter().cloned().collect::<HashSet<String>>());
    Effective {
        reserved_table_prefixes,
        reserved_table_names,
        reserved_schemas,
        forbidden_functions,
        allowed_schemas,
        name_case: pack.name_case,
    }
}

/// 方言默认清单的规范 JSON（命令行 `policy show-default --json`、Python 门面与
/// JS 绑定共用）。单一来源上移自 liannu-cli。
pub fn default_policy_json(dialect: crate::dialect::Dialect) -> String {
    let doc = Policy::default_doc(dialect);
    let wrapped = DefaultPolicyDoc {
        dialect: dialect.name().to_string(),
        tier: dialect.pack().tier.name().to_string(),
        registry_version: dialect.registry().version,
        policy: &doc,
    };
    serde_json::to_string(&wrapped).expect("default policy serialization cannot fail")
}

/// 默认清单导出的信封（契约类型：JS 绑定的 defaultPolicy 返回值，带 schema）。
#[derive(serde::Serialize, schemars::JsonSchema)]
pub struct DefaultPolicyDoc<'a> {
    pub dialect: String,
    pub tier: String,
    pub registry_version: &'static str,
    pub policy: &'a PolicyDoc,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Ident, TableKind};

    fn policy(doc: PolicyDoc, dialect: Dialect) -> Policy {
        Policy::new(doc, dialect).expect("valid policy")
    }

    fn ident(text: &str) -> Ident {
        Ident {
            text: text.to_string(),
            quoted: false,
            span: None,
        }
    }

    fn table(schema: Option<&str>, name: &str) -> ModelTableRef {
        ModelTableRef {
            catalog: None,
            schema: schema.map(ident),
            name: ident(name),
            kind: TableKind::Base,
            remote: false,
            dynamic_name: false,
        }
    }

    #[test]
    fn empty_and_duplicate_members_rejected() {
        let doc = PolicyDoc {
            reserved_table_prefixes: vec!["  ".to_string()],
            ..Default::default()
        };
        assert!(Policy::new(doc, Dialect::Postgres).is_err());
        let doc = PolicyDoc {
            forbidden_functions: vec!["a".to_string(), "a".to_string()],
            ..Default::default()
        };
        assert!(Policy::new(doc, Dialect::Postgres).is_err());
    }

    #[test]
    fn illegal_star_positions_rejected() {
        for member in ["pg_*_dir", "*", "pg_ls_**"] {
            let doc = PolicyDoc {
                forbidden_functions: vec![member.to_string()],
                ..Default::default()
            };
            assert!(Policy::new(doc, Dialect::Postgres).is_err(), "{member}");
        }
    }

    #[test]
    fn dialect_defaults_merged_and_switchable() {
        let doc = PolicyDoc::default();
        let p = policy(doc.clone(), Dialect::Mysql);
        // 默认开启：load_file 被默认清单拦下
        assert!(p.forbid_func(&[ident("LOAD_FILE")]));
        // 关闭后不拦
        let doc_off = PolicyDoc {
            use_dialect_defaults: false,
            ..Default::default()
        };
        let p_off = policy(doc_off, Dialect::Mysql);
        assert!(!p_off.forbid_func(&[ident("LOAD_FILE")]));
    }

    #[test]
    fn func_matcher_forms() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec![
                "pg_sleep".to_string(),
                "acme_internal_*".to_string(),
                "utl_http.request".to_string(),
            ],
            ..Default::default()
        };
        let p = policy(doc, Dialect::Postgres);
        // Bare：末段比对
        assert!(p.forbid_func(&[ident("pg_sleep")]));
        assert!(p.forbid_func(&[ident("util"), ident("PG_SLEEP")]));
        // 带点号的成员按完整限定名比对，不误拦同名未限定函数
        assert!(!p.forbid_func(&[ident("request")]));
        assert!(p.forbid_func(&[ident("utl_http"), ident("request")]));
        // 前缀：拦整族，不误拦仅开头相似的更短名字
        assert!(p.forbid_func(&[ident("acme_internal_run")]));
        assert!(p.forbid_func(&[ident("util"), ident("ACME_INTERNAL_RUN")]));
        assert!(!p.forbid_func(&[ident("acme_run")]));
    }

    #[test]
    fn reserved_table_checks() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_prefixes: vec!["sys_".to_string()],
            reserved_table_names: vec!["alembic_version".to_string()],
            reserved_schemas: vec!["rag".to_string()],
            ..Default::default()
        };
        let p = policy(doc, Dialect::Postgres);
        assert_eq!(
            p.hit_reserved_table(&table(None, "sys_user")),
            Some("sys_user".to_string())
        );
        assert_eq!(
            p.hit_reserved_table(&table(None, "alembic_version")),
            Some("alembic_version".to_string())
        );
        assert_eq!(
            p.hit_reserved_table(&table(Some("rag"), "query_history")),
            Some("rag.query_history".to_string())
        );
        assert_eq!(p.hit_reserved_table(&table(None, "orders")), None);
        // 清单本身不被折叠：策略成员 "SYS_" 折叠后比对输入
        let doc2 = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_prefixes: vec!["SYS_".to_string()],
            ..Default::default()
        };
        let p2 = policy(doc2, Dialect::Postgres);
        assert_eq!(
            p2.hit_reserved_table(&table(None, "sys_user")),
            Some("sys_user".to_string())
        );
    }

    #[test]
    fn cross_schema_checks() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec!["tenant_a".to_string()]),
            ..Default::default()
        };
        let p = policy(doc, Dialect::Postgres);
        assert_eq!(p.cross_schema(&table(Some("tenant_a"), "goods")), None);
        assert_eq!(
            p.cross_schema(&table(Some("tenant_b"), "goods")),
            Some("tenant_b".to_string())
        );
        // 未加引号的输入侧折叠小写（PostgreSQL 语义）
        assert_eq!(p.cross_schema(&table(Some("TENANT_A"), "goods")), None);
        // 加引号的按原文比对
        let mut quoted = table(Some("tenant_a"), "goods");
        quoted.schema.as_mut().expect("has schema").quoted = true;
        quoted.schema.as_mut().expect("has schema").text = "TENANT_A".to_string();
        assert_eq!(p.cross_schema(&quoted), Some("TENANT_A".to_string()));
        // 空清单拒绝全部限定名
        let doc_empty = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec![]),
            ..Default::default()
        };
        let p_empty = policy(doc_empty, Dialect::Postgres);
        assert!(p_empty.cross_schema(&table(Some("public"), "t")).is_some());
        // 未配置不校验
        let doc_none = PolicyDoc::default();
        let p_none = policy(doc_none, Dialect::Postgres);
        assert_eq!(p_none.cross_schema(&table(Some("anything"), "t")), None);
    }

    #[test]
    fn mysql_allow_list_never_folds() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec!["tenant_a".to_string()]),
            ..Default::default()
        };
        let p = policy(doc, Dialect::Mysql);
        // MySQL 一律按原文比对
        assert_eq!(p.cross_schema(&table(Some("tenant_a"), "goods")), None);
        assert_eq!(
            p.cross_schema(&table(Some("TENANT_A"), "goods")),
            Some("TENANT_A".to_string())
        );
    }

    #[test]
    fn default_doc_exportable() {
        let doc = Policy::default_doc(Dialect::Postgres);
        assert!(doc
            .forbidden_functions
            .iter()
            .any(|f| f == "pg_sleep" || f == "pg_ls_*"));
        assert!(doc.reserved_schemas.contains(&"pg_catalog".to_string()));
        assert!(doc.reserved_table_prefixes.contains(&"pg_".to_string()));
        assert!(doc.allowed_schemas.is_none());
    }

    #[test]
    fn table_pattern_accepts_bare_wildcard_segment() {
        // `public.*` 整域形态（文档与 schema 声明的选择器口径）：裸 `*` 段
        // 匹配任意段；未限定引用按保护处理（与既有 fail-closed 口径一致）
        let pattern = TablePattern::parse("public.*").expect("schema-wide pattern");
        let site = |segs: &[&str]| -> Vec<crate::model::Ident> {
            segs.iter()
                .map(|s| crate::model::Ident {
                    text: s.to_string(),
                    quoted: false,
                    span: None,
                })
                .collect()
        };
        assert!(pattern.matches(&site(&["public", "goods"])));
        assert!(pattern.matches(&site(&["public", "orders"])));
        assert!(pattern.matches(&site(&["goods"])), "未限定引用按保护处理");
        assert!(!pattern.matches(&site(&["other", "goods"])));
        assert!(TablePattern::parse("*").is_ok());
        assert!(TablePattern::parse("a..b").is_err());
        assert!(TablePattern::parse("a**").is_err());
    }

    #[test]
    fn row_rule_predicate_validated_at_construction() {
        // row-predicates 规格的构造即失败口径（评审缺陷：逐表注入不走
        // render，构造校验是谓词上限的唯一闸门）
        let invalid = [
            // 空的与
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "and", "children": []}}]}"#,
            // 列名夹带非标识符
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "compare", "column": "a;b", "op": "eq", "value": {"kind": "integer", "value": 1}}}]}"#,
            // 非法十进制文本
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "compare", "column": "price", "op": "gt", "value": {"kind": "decimal", "text": "1--2"}}}]}"#,
        ];
        for text in invalid {
            let doc: PolicyDoc = serde_json::from_str(text).expect("doc json");
            let error = Policy::new(doc, Dialect::Postgres).expect_err("invalid predicate");
            assert!(!error.message.is_empty());
        }
    }

    // ---- 新增 helper（簇 8/9 共用）----
    fn pat(pattern: &str) -> ColumnSelector {
        ColumnSelector::parse(&ColumnSelectorDoc::ColumnPattern {
            pattern: pattern.to_string(),
        })
        .expect("valid column pattern")
    }

    fn m(pattern: &str, column: &str) -> bool {
        pat(pattern).matches_column(column)
    }

    // ---- 簇 8：ColumnSelector::parse（6 条）----

    // 杀 crates/liannu/src/policy.rs:464:26: replace > with < in ColumnSelector::parse
    //   （星号数量恰一：零星号被拒 / 双星号放行两侧夹杀；既有测试只有单星号两态一致）
    // 杀 crates/liannu/src/policy.rs:474:50: replace && with || in ColumnSelector::parse
    //   （非空前缀+后缀带下划线误判为边界形态，"mob_xphone" 被误命中）
    // 杀 crates/liannu/src/policy.rs:480:57: replace && with || in ColumnSelector::parse
    //   （后缀空+前缀不带下划线误入剥枝，前缀被砍成 "a"；m("ab*","abx") 与
    //     !m("ab*","a_x") 双向夹杀。非等价论证见 TRIAGE2-policy.md。）
    // 杀 crates/liannu/src/policy.rs:482:59: replace - with + in ColumnSelector::parse
    //   （prefix[..len+1] 越界：构造 "phone_*" 即 panic）
    // 杀 crates/liannu/src/policy.rs:482:59: replace - with / in ColumnSelector::parse
    //   （不剥尾下划线，前缀变 "phone_"，"phone_number" 的边界字节 byte[6]='n'
    //     不再是 '_'，m 为假；"phone" 行也杀）
    // 杀 crates/liannu/src/policy.rs:507:44: replace || with && in ColumnSelector::parse
    //   （TableColumn 空段：变异后只拦双空，两个单空场景各杀一侧）
    #[test]
    fn column_selector_parse_rules() {
        let parse = |pattern: &str| {
            ColumnSelector::parse(&ColumnSelectorDoc::ColumnPattern {
                pattern: pattern.to_string(),
            })
        };
        // 星号数量恰一：零星号=精确列名，两个星号必拒
        assert!(parse("*_phone").is_ok());
        assert!(parse("phone").is_ok());
        assert!(parse("a*b*c").is_err());
        // 边界下划线只在单侧通配时剥除：非空前缀+后缀带下划线不是边界形态
        assert!(m("mob*_phone", "mob_phone"));
        assert!(!m("mob*_phone", "mob_xphone"));
        // 后缀空+前缀不带下划线：不得误入剥枝
        assert!(m("ab*", "abx"));
        assert!(!m("ab*", "a_x"));
        // 前缀尾下划线剥除+边界
        assert!(m("phone_*", "phone_number"));
        assert!(m("phone_*", "phone"));
        // TableColumn 空段必拒
        let doc = |table: &str, column: &str| PolicyDoc {
            column_rules: vec![ColumnRuleDoc {
                select: ColumnSelectorDoc::TableColumn {
                    table: table.to_string(),
                    column: column.to_string(),
                },
                action: ColumnActionDoc::Deny,
            }],
            ..PolicyDoc::default()
        };
        assert!(Policy::new(doc("", "ssn"), Dialect::Postgres).is_err());
        assert!(Policy::new(doc("members", ""), Dialect::Postgres).is_err());
    }

    // ---- 簇 9：matches_column 匹配矩阵（9 条）----

    // 杀 crates/liannu/src/policy.rs:529:39: replace < with > in matches_column
    //   （长度下限反向：长列被提前拒；*_phone vs mobile_phone 杀）
    // 杀 crates/liannu/src/policy.rs:529:54: replace + with * in matches_column
    //   （ab*b→2*1=2 放过前后缀重叠的伪命中 "ab"；p=2,s=1 时 p*s < p+s 暴露差异，非等价）
    // 杀 crates/liannu/src/policy.rs:533:21: replace || with && in matches_column
    //   （只匹配一侧的列不再提前拒、落到 !boundary 直达 true；
    //     杀伤行 telephone：后缀命中、前缀失配、boundary=false。
    //     报告草案的 "mobx" 在 529 长度下限提前返回，触不到本行，已修正。）
    // 杀 crates/liannu/src/policy.rs:545:53: replace - with + in matches_column
    //   （len+suffix.len()-1 越界 .get→None：*_phone 永不命中长列）
    // 杀 crates/liannu/src/policy.rs:545:68: replace - with / in matches_column
    //   （索引指到字面段首字节而非其前一字节：byte[7]='p' ≠ '_'）
    // 杀 crates/liannu/src/policy.rs:546:49: replace == with != in matches_column
    //   （边界字节判断反向：iphone 误命中 / mobile_phone 漏，两行夹杀）
    // 杀 crates/liannu/src/policy.rs:549:40: replace == with != in matches_column
    //   （整列恰为字面段（phone_* vs phone）漏判）
    // 杀 crates/liannu/src/policy.rs:550:25: replace || with && in matches_column
    //   （前缀侧边界分支恒假：len==prefix.len 与 byte[prefix.len()]=='_' 不可同时成立）
    // 杀 crates/liannu/src/policy.rs:550:70: replace == with != in matches_column
    //   （边界字节判断反向：phone_number 漏 / phonex_number 误，两行夹杀）
    #[test]
    fn column_pattern_matching_matrix() {
        // (pattern, column, 期望)——全部经 ColumnSelector::parse 后调 matches_column
        let cases = [
            // *_phone：字面段 "phone"、boundary=true（引导下划线剥除）
            ("*_phone", "mobile_phone", true), // 529:39 / 545:53 / 545:68 / 546:49
            ("*_phone", "iphone", false),      // 546:49 另一向（边界字节 'i' 非 _）
            ("*_phone", "phone", true),        // 对照：整列=字面段
            ("*_phone", "phones", false),      // 对照：后缘贴合但无下划线边界
            // phone_*：剥尾下划线，字面段 "phone"、boundary=true
            ("phone_*", "phone", true),          // 549:40
            ("phone_*", "phone_number", true),   // 550:25 / 550:70
            ("phone_*", "phonex_number", false), // 550:70 另一向（byte[5]='x'）
            ("phone_*", "iphone_number", false), // 对照：前缀不匹配
            // mob*phone：无边界形态（boundary=false）
            ("mob*phone", "mobilephone", true), // 对照
            ("mob*phone", "telephone", false),  // 533:21（单侧失配，变异后误命中）
            ("mob*phone", "mobx", false),       // 对照：长度下限提前拒
            // ab*b：前后缀重叠的伪命中
            ("ab*b", "ab", false), // 529:54
        ];
        for (pattern, column, expected) in cases {
            assert_eq!(
                m(pattern, column),
                expected,
                "pattern {pattern:?} vs column {column:?}"
            );
        }
    }

    // ---- 簇 10：FuncMatcher 段锚定（4 条）----
    // 现有 func_matcher_forms 只测 Deny 侧 Bare/Qualified/Prefix；
    // schema.*（QualifiedPrefix）与放行侧 Qualified 精确比对（评审 N6）零覆盖。

    // 杀 crates/liannu/src/policy.rs:608:30: replace == with != in FuncMatcher::matches
    //   （恰两段漏判 / 更深三段误判，前两条夹杀）
    // 杀 crates/liannu/src/policy.rs:608:66: replace == with != in FuncMatcher::matches
    //   （前导段比对反向：["app","fn"] 漏判、["appx","fn"] 误判）
    // 杀 crates/liannu/src/policy.rs:619:63: replace && with || in FuncMatcher::matches_allow
    //   （len>=2 || join==full：任意 ≥2 段路径被放行，第二条断言杀）
    // 杀 crates/liannu/src/policy.rs:619:83: replace == with != in FuncMatcher::matches_allow
    //   （精确比对反向：放行变拦截，第一条断言杀）
    #[test]
    fn func_matcher_qualified_anchoring() {
        // 拒绝侧 schema.*（QualifiedPrefix）：段数恰等 + 前导段逐段相等
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec!["app.*".to_string()],
            ..PolicyDoc::default()
        };
        let p = policy(doc, Dialect::Postgres);
        assert!(p.forbid_func(&[ident("app"), ident("fn")]));
        // 更深的三段名不放行（P1-3 从严口径）
        assert!(!p.forbid_func(&[ident("app"), ident("sub"), ident("fn")]));
        assert!(!p.forbid_func(&[ident("appx"), ident("fn")]));
        // 放行侧 Qualified 精确比对（N6）：后缀锚定只用于拒绝侧
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            function_mode: FunctionMode::Strict,
            allowed_functions: vec!["pkg.mystery_fn".to_string()],
            ..PolicyDoc::default()
        };
        let p2 = policy(doc, Dialect::Postgres);
        assert!(!p2.forbid_func(&[ident("pkg"), ident("mystery_fn")]));
        // 前段不同=不放行（变异 || 后任意两段路径被放行，此断言杀 619:63）
        assert!(p2.forbid_func(&[ident("other"), ident("mystery_fn")]));
        // 单段路径不放行
        assert!(p2.forbid_func(&[ident("mystery_fn")]));
    }

    // ---- 簇 11：访问器、开关与导出（7 条，拆 4 个测试）----

    // 杀 crates/liannu/src/policy.rs:724:9: replace Policy::has_row_rules -> bool with true
    //   （全仓此前无任何测试调用 has_row_rules，变异恒真不可见）
    // 杀 crates/liannu/src/policy.rs:743:9: replace Policy::max_in_values -> Option<i64> with Some(0)
    // 杀 crates/liannu/src/policy.rs:743:9: replace Policy::max_in_values -> Option<i64> with Some(1)
    //   （None 断言即杀两个 Some 常量变异）
    #[test]
    fn row_rule_flag_and_in_list_cap_accessors() {
        assert!(!policy(PolicyDoc::default(), Dialect::Postgres).has_row_rules());
        let with_rules: PolicyDoc = serde_json::from_str(
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": false}}]}"#,
        )
        .expect("doc json");
        assert!(policy(with_rules, Dialect::Postgres).has_row_rules());
        assert_eq!(
            policy(PolicyDoc::default(), Dialect::Postgres).max_in_values(),
            None
        );
        let capped = PolicyDoc {
            max_in_values: Some(3),
            ..PolicyDoc::default()
        };
        assert_eq!(policy(capped, Dialect::Postgres).max_in_values(), Some(3));
    }

    /// 文本入口的重复键拒绝：后一份空 row_rules 会静默吞掉前一份清单。
    #[test]
    fn from_json_rejects_duplicate_object_keys_and_parses_valid_docs() {
        let doc = PolicyDoc::from_json(
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": false}}]}"#,
        )
        .expect("valid policy json");
        assert!(doc.row_rules.iter().any(|rule| rule.table == "goods"));

        let err = PolicyDoc::from_json(
            r#"{"row_rules": [{"table": "goods", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": false}}], "row_rules": []}"#,
        )
        .expect_err("duplicate key rejected");
        assert!(err.message.contains("duplicate JSON object key"), "{err:?}");
    }

    // 杀 crates/liannu/src/policy.rs:833:21: delete match arm Some(FunctionCategory::Nondeterministic) in Policy::forbid_func
    //   （删除臂后落 `_ => true`：allow_nondeterministic=true 的 Strict 策略会把
    //     random 拦下。全仓此前无 allow_nondeterministic=true 的测试。）
    #[test]
    fn strict_mode_allow_nondeterministic_toggle() {
        // registry_pg.rs:5262 登记 random = Nondeterministic
        let permissive = PolicyDoc {
            use_dialect_defaults: false,
            function_mode: FunctionMode::Strict,
            allow_nondeterministic: true,
            ..PolicyDoc::default()
        };
        assert!(!policy(permissive, Dialect::Postgres).forbid_func(&[ident("random")]));
        let tight = PolicyDoc {
            use_dialect_defaults: false,
            function_mode: FunctionMode::Strict,
            ..PolicyDoc::default()
        };
        assert!(policy(tight, Dialect::Postgres).forbid_func(&[ident("random")]));
    }

    // 杀 crates/liannu/src/policy.rs:996:23: replace + with * in validate_doc
    //   （prefix+suffix==0 变乘后把单侧 0 误拒（0*4=0）；keep_edges 的单侧 0 放行与
    //     全 0 拒绝在 tests/ 此前均无覆盖（column_permissions 只用 {3,4}））
    #[test]
    fn keep_edges_single_sided_zero_edges_accepted() {
        let doc = |prefix: u32, suffix: u32| PolicyDoc {
            column_rules: vec![ColumnRuleDoc {
                select: ColumnSelectorDoc::Tag {
                    tag: "pii".to_string(),
                },
                action: ColumnActionDoc::Mask {
                    template: MaskTemplateDoc::KeepEdges { prefix, suffix },
                },
            }],
            ..PolicyDoc::default()
        };
        // 单侧为 0 合法（至少保留一位）
        assert!(Policy::new(doc(0, 4), Dialect::Postgres).is_ok());
        assert!(Policy::new(doc(2, 0), Dialect::Postgres).is_ok());
        // 全 0 必拒（既有语义，顺带补盖）
        assert!(Policy::new(doc(0, 0), Dialect::Postgres).is_err());
    }

    // 杀 crates/liannu/src/policy.rs:1058:5: replace default_policy_json -> String with "xyzzy".into()
    // 杀 crates/liannu/src/policy.rs:1058:5: replace default_policy_json -> String with String::new()
    //   （两个变异体都产不出合法 JSON，from_str 的 expect 即杀。
    //     此前 cli/python/wasm/node 四个门面都转发它但没有一个断言内容，
    //     核心库内补一条是最小修法。）
    #[test]
    fn default_policy_json_is_parseable_document() {
        let value: serde_json::Value =
            serde_json::from_str(&default_policy_json(Dialect::Postgres))
                .expect("default policy must be valid json");
        assert_eq!(value["dialect"], "postgres");
        assert_eq!(
            value["policy"]["use_dialect_defaults"],
            serde_json::json!(true)
        );
        assert!(value["tier"].is_string());
        assert!(value["registry_version"].is_string());
        assert!(!value["policy"]["forbidden_functions"]
            .as_array()
            .expect("forbidden_functions is an array")
            .is_empty());
    }
}
