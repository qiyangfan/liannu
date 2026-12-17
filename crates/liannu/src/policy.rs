//! 策略：构造即校验、与方言默认合并、匹配器（ADR-0004）。
//!
//! 非法的策略拿不到 `Policy` 值（构造即校验）；判定过程不修改策略；
//! 内部把字符串预处理成好比较的形态，判定时不再做大小写转换。

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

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
    function_mode: FunctionMode,
    allow_nondeterministic: bool,
    allowed_functions: Vec<FuncMatcher>,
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
        let pack = dialect.pack();
        let effective = merge_defaults(&doc, pack);
        let allowed_functions = doc
            .allowed_functions
            .iter()
            .map(|s| FuncMatcher::parse(s))
            .collect();
        Ok(Policy {
            effective,
            registry: dialect.registry(),
            function_mode: doc.function_mode,
            allow_nondeterministic: doc.allow_nondeterministic,
            allowed_functions,
        })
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
        }
    }

    /// 禁止函数命中检查（表达式与 FROM 表函数两种位置都用它）。
    /// 拒绝模式（默认）：拦方言默认清单与策略清单里的函数（001 语义）。
    /// 严格模式：只放行登记表里 `pure` 的函数与策略显式允许的；`nondeterministic`
    /// 默认不放行；不在登记表的函数拦（不认识的就拦），建议文本指向策略允许。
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
}
