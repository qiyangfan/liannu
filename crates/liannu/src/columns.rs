//! 列级权限（006 ADR-0036）的检查面：目录强制、列动作判定与改写目标构建。
//!
//! 只消费解析产出（名称解析的归属表）与目录/策略，不认识解析器类型；
//! 语法树改写（脱敏替换、星号展开、谓词注入）在 parse::columns（树消费边界）。
//! 结构纪律：目录不可见时 fail-closed（看不见列就判断不了权限），
//! 决不「查不到就放行」。

use crate::catalog::Catalog;
use crate::dialect::pack::IdentifierMatching;
use crate::dialect::{self, Dialect};
use crate::policy::{ColumnAction, MaskTemplateDoc, Policy};
use crate::report::{Code, Finding, Params};
use crate::resolve::{ResolveStatus, ResolvedSection, SourceKind};

/// 列检查的结论：Blocked=拒绝（报告无 SQL 文本）；Proceed=检查通过并携带改写目标。
pub(crate) enum ColumnCheck {
    Blocked(Vec<Finding>),
    Proceed(ColumnTargets),
}

/// 脱敏替换目标：列引用 span（行1,列1,行2,列2）→（表达式文本, 别名）。
pub(crate) type MaskTarget = ((u64, u64, u64, u64), String, Option<String>);

/// 改写目标：parse::columns 消费的纯数据。
pub(crate) struct ColumnTargets {
    /// 脱敏替换：目标列引用 span（行1,列1,行2,列2）→（表达式文本, 别名）。
    /// 裸列引用（qualifier 缺省）带别名=原列名（输出列名保持不变）；
    /// 表达式内部的引用不带别名（项别名不变）。
    pub masks: Vec<MaskTarget>,
    /// 星号展开：星号项所在 select 的展开列表文本（已按动作剔除与包装）。
    pub star_items: Option<String>,
}

fn finding(code: Code, params: Params) -> Finding {
    Finding::new(code, 0, params)
}

fn column_params(column: &str, table: Option<&str>) -> Params {
    let mut params = Params::new();
    params.insert("column".to_string(), column.into());
    if let Some(table) = table {
        params.insert("table".to_string(), table.into());
    }
    params
}

fn catalog_required(reason: &str, table: Option<&str>) -> Finding {
    let mut params = Params::new();
    params.insert("reason".to_string(), reason.into());
    if let Some(table) = table {
        params.insert("table".to_string(), table.into());
    }
    finding(Code::CatalogRequired, params)
}

/// 目录强制失败（引擎层直接用）：策略含列级规则而没给目录。
pub(crate) fn catalog_required_finding(reason: &str) -> Finding {
    catalog_required(reason, None)
}

/// 星号项的归类：无星号（跳过）、主表（或主表别名）上的星号可展开、
/// CTE 主表的星号由引擎按定义体投影展开、其余展不开。
#[derive(Debug, Clone)]
pub(crate) enum StarRef {
    /// 语句没有星号项：跳过展开逻辑。
    None,
    /// 主表（基表）上的星号：check 按目录列展开。
    Main,
    /// CTE 主表上的星号：引擎按定义体投影克隆展开（内层替换独立生效）。
    Cte(String),
    /// 多星号、或限定在别的别名上——展不开。
    Ambiguous,
}

/// 主表来源类别（星号归类用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MainSourceKind {
    Base,
    Cte,
}

/// 把星号扫描结果归类：零个星号跳过；恰一个且裸星号或限定在主表名/主表别名
/// 上才算可展开（基表→Main、CTE→Cte）；其余展不开。
pub(crate) fn classify_star(
    stars: &[Option<String>],
    main_alias: Option<&str>,
    main: Option<(MainSourceKind, &str)>,
) -> StarRef {
    match stars {
        [] => StarRef::None,
        [None] => match main {
            Some((MainSourceKind::Base, _)) => StarRef::Main,
            Some((MainSourceKind::Cte, name)) => StarRef::Cte((*name).to_string()),
            None => StarRef::Ambiguous,
        },
        [Some(q)] => match main {
            Some((MainSourceKind::Base, name)) => {
                let q_lower = q.to_ascii_lowercase();
                let alias_ok = main_alias.is_some_and(|a| a.eq_ignore_ascii_case(q));
                let table_ok = name.eq_ignore_ascii_case(&q_lower)
                    || q_lower.ends_with(&format!(".{name}").to_ascii_lowercase());
                if alias_ok || table_ok {
                    StarRef::Main
                } else {
                    StarRef::Ambiguous
                }
            }
            Some((MainSourceKind::Cte, name)) if q.eq_ignore_ascii_case(name) => {
                StarRef::Cte((*name).to_string())
            }
            _ => StarRef::Ambiguous,
        },
        _ => StarRef::Ambiguous,
    }
}

/// 列级规则检查（006）：目录强制 + 显式引用的动作匹配 + 脱敏目标构建。
///
/// 星号展开在语句只有一个星号项、且它落在主表（或主表别名）上时进行；
/// 多星号、限定在别的别名上的星号按「展不开」处理（CATALOG_REQUIRED）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn check(
    policy: &Policy,
    catalog: &Catalog,
    dialect: Dialect,
    section: &ResolvedSection,
    projection: &std::collections::HashSet<(u64, u64, u64, u64)>,
    main_table: Option<(&str, bool)>,
    star: StarRef,
) -> ColumnCheck {
    // ① 涉及的表必须在目录里且列完整（基表）；表函数的输出列不可见，同样 fail-closed。
    let catalog_matching = dialect
        .pack()
        .identifier_matching
        .with_policy_stricter(catalog.case_sensitive);
    let mut blocked: Vec<Finding> = Vec::new();
    let mut involved: Vec<&crate::resolve::ResolvedTable> = Vec::new();
    for table in &section.tables {
        match table.kind {
            SourceKind::Table => involved.push(table),
            SourceKind::Function => {
                blocked.push(catalog_required("UNSUPPORTED_SOURCE", Some(&table.name)))
            }
            // CTE 与派生表的输出列由体侧决定，不单独要求目录完整性
            SourceKind::Cte | SourceKind::Derived | SourceKind::Unrecognized => {}
        }
    }
    let mut tables: Vec<(String, crate::catalog::Table)> = Vec::new();
    for table in &involved {
        let lookup = catalog.find_table(
            None,
            (table.name.as_str(), false),
            catalog_matching.table_mode(),
        );
        match lookup {
            crate::catalog::TableLookup::Found(_, t) if t.complete => {
                tables.push((table.name.clone(), t));
            }
            _ => blocked.push(catalog_required("INCOMPLETE", Some(&table.name))),
        }
    }
    if !blocked.is_empty() {
        return ColumnCheck::Blocked(blocked);
    }

    // ② 显式列引用的动作匹配（目录命中才判；解析不了 fail-closed）。
    //    脱敏目标按位置分类：选择列表内的引用生成替换，之外即拒绝。
    let mut targets = ColumnTargets {
        masks: Vec::new(),
        star_items: None,
    };
    for column in &section.columns {
        if column.status == ResolveStatus::Ambiguous {
            // 无法确定引用来源时，不能证明它未命中受保护列。
            let mut params = column_params(&column.text, column.table.as_deref());
            params.insert("reason".to_string(), "UNRESOLVED_COLUMN".into());
            blocked.push(finding(Code::ColumnDenied, params));
            continue;
        }
        if column.status != ResolveStatus::Resolved {
            // 完整目录中的 NotFound 由语义规则报告为不存在的列。
            continue;
        }
        let Some(source) = &column.source else {
            continue;
        };
        if *source != SourceKind::Table {
            // CTE / 派生表输出列：外层使用不受列级规则限制（穿透语义）。
            continue;
        }
        let (Some(table_name), Some(column_name)) = (&column.table, &column.column) else {
            continue;
        };
        let table_lower = table_name.to_ascii_lowercase();
        let column_lower = column_name.to_ascii_lowercase();
        let tags_lower =
            catalog_column_tags(catalog, catalog_matching, &table_lower, &column_lower);
        match policy.column_action(Some(&table_lower), &column_lower, &tags_lower) {
            Some(ColumnAction::Deny) => blocked.push(finding(
                Code::ColumnDenied,
                column_params(&column.text, Some(table_name)),
            )),
            Some(ColumnAction::Omit) => blocked.push(finding(
                Code::ColumnDenied,
                column_params(&column.text, Some(table_name)),
            )),
            Some(ColumnAction::Mask { .. }) => {
                if let Some(f) =
                    mask_target(policy, dialect, &table_lower, &column_lower, &tags_lower)
                {
                    blocked.push(f);
                    continue;
                }
                // 位置分类（006 规格）：选择列表内的引用改写；之外（谓词/分组/
                // 排序）即拒绝 MASKED_IN_PREDICATE，绝不在谓词里静默遮盖。
                let Some(span) = column.location else {
                    continue;
                };
                let key = to_span_key(span);
                if projection.contains(&key) {
                    if let Some(expr_sql) =
                        mask_expression(dialect, policy, &table_lower, &column_lower, &tags_lower)
                    {
                        let filled = fill_column_ref(expr_sql, &column.text);
                        let alias = Some(column_name.clone());
                        targets.masks.push((key, filled, alias));
                    }
                } else {
                    let mut params = column_params(&column.text, Some(table_name));
                    params.insert("reason".to_string(), "MASKED_IN_PREDICATE".into());
                    blocked.push(finding(Code::ColumnDenied, params));
                }
            }
            None => {}
        }
    }
    if !blocked.is_empty() {
        return ColumnCheck::Blocked(blocked);
    }

    // ③ 星号展开（主表单星号）：按目录列顺序展开，剔除与脱敏在此落位。
    //    CTE 主表的星号由引擎按定义体投影展开（此处分支跳过）。
    match star {
        StarRef::None | StarRef::Cte(_) => {}
        StarRef::Ambiguous => {
            return ColumnCheck::Blocked(vec![catalog_required("STAR_UNRESOLVABLE", None)]);
        }
        StarRef::Main => {
            let Some((name, _quoted)) = main_table else {
                return ColumnCheck::Blocked(vec![catalog_required("STAR_UNRESOLVABLE", None)]);
            };
            let table_lower = name.to_ascii_lowercase();
            let Some((_, table)) = tables.iter().find(|(t, _)| *t == table_lower) else {
                return ColumnCheck::Blocked(vec![catalog_required("INCOMPLETE", Some(name))]);
            };
            let mut items: Vec<String> = Vec::new();
            for column in &table.columns {
                let column_lower = column.name.to_ascii_lowercase();
                let tags_lower: Vec<String> =
                    column.tags.iter().map(|t| t.to_ascii_lowercase()).collect();
                match policy.column_action(Some(&table_lower), &column_lower, &tags_lower) {
                    Some(ColumnAction::Deny) => {
                        return ColumnCheck::Blocked(vec![finding(
                            Code::ColumnDenied,
                            column_params(&column.name, Some(&table.name)),
                        )]);
                    }
                    Some(ColumnAction::Omit) => {}
                    Some(ColumnAction::Mask { .. }) => {
                        if let Some(f) =
                            mask_target(policy, dialect, &table_lower, &column_lower, &tags_lower)
                        {
                            return ColumnCheck::Blocked(vec![f]);
                        }
                        if let Some(expr_sql) = mask_expression(
                            dialect,
                            policy,
                            &table_lower,
                            &column_lower,
                            &tags_lower,
                        ) {
                            items.push(format!(
                                "{expr_sql} AS {}",
                                quote_ident(&column.name, dialect)
                            ));
                        }
                    }
                    None => items.push(quote_ident(&column.name, dialect)),
                }
            }
            targets.star_items = Some(items.join(", "));
        }
    }

    ColumnCheck::Proceed(targets)
}

fn catalog_column_tags(
    catalog: &Catalog,
    mode: IdentifierMatching,
    table_lower: &str,
    column_lower: &str,
) -> Vec<String> {
    let crate::catalog::TableLookup::Found(_, table) =
        catalog.find_table(None, (table_lower, false), mode.table_mode())
    else {
        return Vec::new();
    };
    table
        .columns
        .iter()
        .find(|c| c.name.to_ascii_lowercase() == column_lower)
        .map(|c| c.tags.iter().map(|t| t.to_ascii_lowercase()).collect())
        .unwrap_or_default()
}

/// 脱敏目标的可行性与权限预检：形态缺失、函数未登记为纯粹、函数被策略禁止
/// 都在改写之前拦下（fail-closed），绝不在改写后才靠产物自检报引擎错误。
fn mask_target(
    policy: &Policy,
    dialect: Dialect,
    table_lower: &str,
    column_lower: &str,
    tags_lower: &[String],
) -> Option<Finding> {
    let template = policy_mask_template(policy, table_lower, column_lower, tags_lower)?;
    let kind = match template {
        MaskTemplateDoc::RedactAll => dialect::MaskTemplateKind::RedactAll,
        MaskTemplateDoc::KeepEdges { .. } => dialect::MaskTemplateKind::KeepEdges,
        MaskTemplateDoc::FixedValue { .. } => dialect::MaskTemplateKind::FixedValue,
        MaskTemplateDoc::Hash => dialect::MaskTemplateKind::Hash,
        MaskTemplateDoc::Email => dialect::MaskTemplateKind::Email,
    };
    let Some(form) = dialect::mask_form(dialect, kind) else {
        let mut params = Params::new();
        params.insert("reason".to_string(), "MASK_UNSUPPORTED".into());
        return Some(finding(Code::ColumnDenied, params));
    };
    for name in form.functions {
        // 形态函数必须是该方言登记为纯粹的函数（006 规格要求）。
        if dialect.registry().category_of(name) != Some(crate::registry::FunctionCategory::Pure) {
            let mut params = Params::new();
            params.insert("reason".to_string(), "MASK_UNSUPPORTED".into());
            params.insert("column".to_string(), column_lower.into());
            return Some(finding(Code::ColumnDenied, params));
        }
        // 策略禁止（默认模式命中禁清单 / 严格模式未在允许清单）→ MASK_FUNCTION_FORBIDDEN。
        if !policy.mask_function_allowed(name) {
            let mut params = Params::new();
            params.insert("reason".to_string(), "MASK_FUNCTION_FORBIDDEN".into());
            params.insert("column".to_string(), column_lower.into());
            return Some(finding(Code::ColumnDenied, params));
        }
    }
    None
}

fn policy_mask_template<'a>(
    policy: &'a Policy,
    table_lower: &str,
    column_lower: &str,
    tags_lower: &'a [String],
) -> Option<&'a MaskTemplateDoc> {
    match policy.column_action(Some(table_lower), column_lower, tags_lower)? {
        ColumnAction::Mask(template) => Some(template),
        _ => None,
    }
}

/// 生成脱敏表达式文本：KeepEdges 填 {p}/{s}、FixedValue 填转义后的 {value}；
/// {col} 统一由 fill_column_ref 用原引用文本填入。
fn mask_expression(
    dialect: Dialect,
    policy: &Policy,
    table_lower: &str,
    column_lower: &str,
    tags_lower: &[String],
) -> Option<String> {
    let template = policy_mask_template(policy, table_lower, column_lower, tags_lower)?;
    let (kind, filled) = match template {
        MaskTemplateDoc::RedactAll => (dialect::MaskTemplateKind::RedactAll, None),
        MaskTemplateDoc::KeepEdges { prefix, suffix } => (
            dialect::MaskTemplateKind::KeepEdges,
            Some(
                dialect::mask_form(dialect, dialect::MaskTemplateKind::KeepEdges)?
                    .sql
                    .to_string()
                    .replace("{p}", &prefix.to_string())
                    .replace("{s}", &suffix.to_string()),
            ),
        ),
        MaskTemplateDoc::FixedValue { value } => (
            dialect::MaskTemplateKind::FixedValue,
            Some(
                dialect::mask_form(dialect, dialect::MaskTemplateKind::FixedValue)?
                    .sql
                    .to_string()
                    .replace("{value}", &value.replace('\'', "''")),
            ),
        ),
        MaskTemplateDoc::Hash => (dialect::MaskTemplateKind::Hash, None),
        MaskTemplateDoc::Email => (dialect::MaskTemplateKind::Email, None),
    };
    let form = dialect::mask_form(dialect, kind)?;
    Some(filled.unwrap_or_else(|| form.sql.to_string()))
}

/// 把模板里的 {col} 换成原列引用文本（原文大小写；脱敏表达式作用于同一列）。
fn fill_column_ref(form_filled: String, text: &str) -> String {
    form_filled.replace("{col}", text)
}

fn to_span_key(span: crate::report::Span) -> (u64, u64, u64, u64) {
    (
        span.start.line as u64,
        span.start.column as u64,
        span.end.line as u64,
        span.end.column as u64,
    )
}

/// 目录列名的引用文本：按方言标识符引用符包引号（canonical 名原样保留）。
fn quote_ident(name: &str, dialect: Dialect) -> String {
    let quote = dialect.pack().ident_quote;
    format!("{quote}{name}{quote}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;

    #[test]
    fn classify_star_qualified_on_base_table_name_is_main() {
        // 杀 columns.rs 96:9（delete `[Some(q)]` 整臂 → 落 `_`→Ambiguous）、
        // 97:13（delete Base 臂 → Base 形态落 `_`→Ambiguous）、
        // 102:29（表名相等 `||` 前缀匹配 → `&&`：无别名时 alias_ok=false，
        // 合取后恒 false → Ambiguous）。
        // 输入（TRIAGE 口径「表名相等 + 无 schema 前缀 + 无别名」）：限定星号
        // 恰落在基表名上、无别名——alias_ok=false、table_ok=true，原版 Main。
        let stars = [Some("members".to_string())];
        let star = classify_star(&stars, None, Some((MainSourceKind::Base, "members")));
        assert!(matches!(star, StarRef::Main), "{star:?}");
    }

    #[test]
    fn classify_star_qualified_on_main_alias_is_main() {
        // 杀 columns.rs 101:21：`alias_ok || table_ok` → `&&`（别名命中、
        // 表名不命中：alias_ok=true、table_ok=false，析取真、合取假）。
        // 输入（TRIAGE 草案 `SELECT g.* FROM goods g` 的归类面）：别名 m
        // 命中、基表名 members 不等于 m。
        let stars = [Some("m".to_string())];
        let star = classify_star(&stars, Some("m"), Some((MainSourceKind::Base, "members")));
        assert!(matches!(star, StarRef::Main), "{star:?}");
    }

    #[test]
    fn classify_star_cte_qualifier_gate_is_exact() {
        // 杀 columns.rs 108:50 两个方向：CTE 臂 guard
        // `q.eq_ignore_ascii_case(name)` → true / → false。
        // 同名（q=c）：原版 Cte("c")；变异 guard→false 落 `_`→Ambiguous。
        let same = [Some("c".to_string())];
        let star = classify_star(&same, None, Some((MainSourceKind::Cte, "c")));
        assert!(matches!(star, StarRef::Cte(ref n) if n == "c"), "{star:?}");
        // 异名（q=x）：原版 Ambiguous（CTE 星号只认 CTE 名）；变异 guard→true
        // 误展开成 Cte。
        let other = [Some("x".to_string())];
        let star = classify_star(&other, None, Some((MainSourceKind::Cte, "c")));
        assert!(matches!(star, StarRef::Ambiguous), "{star:?}");
    }

    #[test]
    fn classify_star_bare_and_absent_shapes_stay() {
        // 回归防护（非变异靶向）：与 96/97 的删臂变异交叉——删臂后 `[None]`
        // 与 `[]` 形态仍须各自成立（裸星号按主表类别、无星号跳过、
        // 无主表的裸星号展不开）。
        let none = [None];
        assert!(matches!(
            classify_star(&none, None, Some((MainSourceKind::Base, "members"))),
            StarRef::Main
        ));
        assert!(matches!(
            classify_star(&none, None, Some((MainSourceKind::Cte, "c"))),
            StarRef::Cte(_)
        ));
        assert!(matches!(
            classify_star(&none, None, None),
            StarRef::Ambiguous
        ));
        assert!(matches!(classify_star(&[], None, None), StarRef::None));
    }

    #[test]
    fn quote_ident_wraps_with_dialect_quote() {
        // 杀 columns.rs 419:5：quote_ident 常量化（TRIAGE：字符串常量 "xyzzy"）
        // 或丢引号类变异。引用符按方言包配置取（Postgres 双引号、MySQL 反引号），
        // 任何常量替换 / 单一引号硬编码都被两条方言断言抓；canonical 名原样
        // 保留（不做大小写归一）。
        // 注：419:5 的具体算子（对 `let quote = dialect.pack().ident_quote;`
        // 的变异形态）离线无法复核；若实为 format 串常量化，既有
        // omit_filters_star_and_denies_explicit 的 contains("id") 理论上也应抓——
        // 收口后按 mutants.json 核对。本条 + 引擎面
        // star_expansion_output_uses_dialect_quoting 双向钉死引用形态。
        assert_eq!(quote_ident("name", Dialect::Postgres), r#""name""#);
        assert_eq!(quote_ident("name", Dialect::Mysql), "`name`");
        assert_eq!(quote_ident("Name", Dialect::Postgres), r#""Name""#);
    }
}
