//! 性能包规则（017）：39 个输出编号，全部只读一次解析的审核形态、画像与目录。
//!
//! 边界纪律（performance-risk-audit 规格）：消息只陈述观测到的结构事实与成立条件，
//! 不宣称实测慢、索引必然失效或可安全改写；依赖缺失时逐条写 skipped_rules；
//! 结构归一不了的形态不猜测触发。弱代理指标默认级别不高于 Warning（017 D6）。

use crate::advisory::{
    Advisory, AdvisoryLevel, AdvisoryOptions, PerfThreshold, RuleMetadata, SkippedRule,
    MISSING_COLUMNS, MISSING_INDEXES,
};
use crate::catalog::{Catalog, TableLookup};
use crate::dialect::Dialect;
use crate::model::{
    LiteralValue, Operand, Predicate, PredicateForm, ProjectionKind, SelectShape, StatementModel,
};

/// 单条规则入口（由 run_advisories 按注册表逐条调；启停与目录缺位已在入口筛过）。
/// 规则求值上下文：同一次分析里已备好的输入，规则不再各自解析。
pub(crate) struct PerfContext<'a> {
    pub dialect: Dialect,
    pub statements: &'a [&'a StatementModel],
    /// 目录（依赖目录的规则在 run_advisories 入口已把 None 筛成 skipped）。
    pub catalog: Option<&'a Catalog>,
    /// 表类匹配口径（023 D2：方言事实 + 目录策略合成；目录取表与语义校验同口径）。
    pub table_mode: crate::dialect::pack::MatchMode,
    /// 列类匹配口径（023 D1：BigQuery 等方言列语义与表类分离）。
    pub column_mode: crate::dialect::pack::MatchMode,
    pub options: &'a AdvisoryOptions,
    pub profile: &'a crate::profile::Profile,
}

/// 单条规则入口（由 run_advisories 按注册表逐条调；启停与目录缺位已在入口筛过）。
/// 依赖目录的规则在入口已保证 `catalog` 为 Some。
pub(crate) fn run_perf(
    meta: &RuleMetadata,
    ctx: &super::RuleRunCtx<'_>,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let inner = PerfContext {
        dialect: ctx.dialect,
        statements: ctx.statements,
        catalog: ctx.catalog,
        // 表类口径与语义校验同源（023 D2）：方言事实 + 目录策略取更严格者
        table_mode: ctx
            .dialect
            .pack()
            .identifier_matching
            .with_policy_stricter(ctx.catalog.map(|c| c.case_sensitive).unwrap_or(false))
            .table_mode(),
        // 列类口径与目录 canonical 名比较同源（023 D1）
        column_mode: ctx
            .dialect
            .pack()
            .identifier_matching
            .with_policy_stricter(ctx.catalog.map(|c| c.case_sensitive).unwrap_or(false))
            .column_mode(),
        options: ctx.options,
        profile: ctx.profile,
    };
    run_rule(meta, &inner, out, skipped)
}

fn run_rule(
    meta: &RuleMetadata,
    ctx: &PerfContext,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let level = ctx.options.level_of(meta);
    match meta.id {
        "PERF.001" => rule_001(ctx, level, out),
        "PERF.002" => rule_002(ctx, level, out),
        "PERF.003" => rule_003(ctx, level, out),
        "PERF.004" => rule_004(ctx, level, out),
        "PERF.005" => rule_005(ctx, level, out),
        "PERF.006" => rule_006(ctx, level, out),
        "PERF.008" => rule_008(ctx, level, out, skipped),
        "PERF.009" => rule_009(ctx, level, out),
        "PERF.010" => rule_010(ctx, level, out),
        "PERF.011" => rule_011(ctx, level, out),
        "PERF.012" => rule_012(ctx, level, out),
        "PERF.013" => rule_013(ctx, level, out),
        "PERF.014" => rule_014(ctx, level, out),
        "PERF.015" => rule_015(ctx, level, out),
        "PERF.016" => rule_016(ctx, level, out, skipped),
        "PERF.017" => rule_017(ctx, level, out),
        "PERF.018" => rule_018(ctx, level, out, skipped),
        "PERF.019" => rule_019(ctx, out, skipped),
        "PERF.020" => rule_020(ctx, level, out),
        "PERF.021" => rule_021(ctx, level, out),
        "PERF.022" => rule_022(ctx, level, out),
        "PERF.023" => rule_023(ctx, level, out, skipped),
        "PERF.024" => rule_024(ctx, level, out),
        "PERF.025" => rule_025(ctx, level, out),
        "PERF.026" => rule_026(ctx, level, out),
        "PERF.027" => rule_027(ctx, level, out),
        "PERF.028" => rule_028(ctx, level, out),
        "PERF.029" => rule_029(ctx, level, out),
        "PERF.030" => rule_030(ctx, level, out),
        "PERF.031" => rule_031(ctx, level, out, skipped),
        "PERF.032" => rule_032(ctx, level, out),
        "PERF.033" => rule_033(ctx, level, out, skipped),
        "PERF.034" => rule_034(ctx, level, out),
        "PERF.035" => rule_035(ctx, level, out),
        "PERF.036" => rule_036(ctx, level, out),
        "PERF.037" => rule_037(ctx, level, out),
        "PERF.038" => rule_038(ctx, level, out),
        "PERF.039" => rule_039(ctx, level, out),
        "PERF.040" => rule_040(ctx, level, out),
        _ => {}
    }
}

// ── 通用小工具 ─────────────────────────────────────────────

#[allow(clippy::too_many_arguments)] // 问题项字段逐一传入，分组反而失真
fn push(
    out: &mut Vec<Advisory>,
    level: AdvisoryLevel,
    rule: &'static str,
    statement: usize,
    span: Option<crate::model::SourceSpan>,
    message: String,
    params: crate::report::Params,
    suggestion: Option<String>,
) {
    let location = span.map(crate::report::Span::from_tuple);
    out.push(Advisory {
        rule,
        level,
        message,
        statement,
        location,
        params,
        suggestion,
        fix: None,
    });
}

/// usize 计数 → i64（饱和；params 数值必须可信）。
fn i64_try_from(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// 依赖缺位逐条列明（同一规则同一原因只记一次；报告级清单）。
fn skip_once(skipped: &mut Vec<SkippedRule>, rule: &'static str, missing: &'static str) {
    if !skipped
        .iter()
        .any(|s| s.rule == rule && s.missing == missing)
    {
        skipped.push(SkippedRule { rule, missing });
    }
}

/// WHERE / HAVING / ON / 写语句 WHERE 的统一谓词遍历。
fn each_predicate(statements: &[&StatementModel], mut f: impl FnMut(usize, &Predicate)) {
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            if let Some(shape) = &node.shape {
                for p in shape
                    .where_predicates
                    .iter()
                    .chain(shape.having_predicates.iter())
                {
                    f(i, p);
                }
            }
        }
        for p in &stmt.audit.write_predicates {
            f(i, p);
        }
    }
}

/// 限定词（别名/表名）→ 目录表名。None 限定词只在单表块里归属；
/// 归属不了的形态不猜（设计 D2/D5）。
fn resolve_table<'a>(
    shape: &'a SelectShape,
    qualifier: Option<&str>,
    mode: crate::dialect::pack::MatchMode,
) -> Option<(&'a str, bool)> {
    match qualifier {
        Some(q) => shape
            .from_items
            .iter()
            .find(|item| {
                item.alias
                    .as_ref()
                    .zip(Some(item.alias_quoted))
                    .is_some_and(|(alias, quoted)| {
                        crate::dialect::pack::identifier_matches(alias, quoted, q, false, mode)
                    })
                    || item
                        .table
                        .as_ref()
                        .zip(Some(item.table_quoted))
                        .is_some_and(|(table, quoted)| {
                            crate::dialect::pack::identifier_matches(table, quoted, q, false, mode)
                        })
            })
            .and_then(|item| {
                item.table
                    .as_deref()
                    .map(|table| (table, item.table_quoted))
            }),
        None if shape.from_items.len() == 1 => shape.from_items[0]
            .table
            .as_deref()
            .map(|table| (table, shape.from_items[0].table_quoted)),
        None => None,
    }
}

/// 目录取表；schema 段不参与（模型未保留 schema 归属，搜索路径接管）。
/// 引用侧引号信息模型未保留，按未引号参与匹配（023 口径）。
fn lookup_table(
    catalog: &Catalog,
    name: &str,
    name_quoted: bool,
    mode: crate::dialect::pack::MatchMode,
) -> TableLookup {
    catalog.find_table(None, (name, name_quoted), mode)
}

/// 目录门槛统一入口：查表且列清单完整才返回表事实；否则记一次跳过并返回
/// None（017 D5「把未知当未知」的判定前置，五处规则共用同一道门）。
fn complete_table_gate(
    ctx: &PerfContext,
    catalog: &Catalog,
    table_name: &str,
    table_quoted: bool,
    rule: &'static str,
    skipped: &mut Vec<SkippedRule>,
) -> Option<crate::catalog::Table> {
    match lookup_table(catalog, table_name, table_quoted, ctx.table_mode) {
        TableLookup::Found(_, table) if table.complete => Some(table),
        _ => {
            skip_once(skipped, rule, MISSING_COLUMNS);
            None
        }
    }
}

/// 列类型 → 类型族（未知 None；json 等没有核实比较语义的家族不猜）。
fn type_family(type_text: &str) -> Option<&'static str> {
    let base = type_text
        .trim()
        .to_lowercase()
        .split('(')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    Some(match base.as_str() {
        "int" | "integer" | "bigint" | "smallint" | "tinyint" | "mediumint" | "decimal"
        | "numeric" | "real" | "float" | "double" | "money" | "serial" | "bigserial" => "numeric",
        "char" | "varchar" | "text" | "string" | "clob" | "nchar" | "nvarchar" | "uuid" => "string",
        "date" | "time" | "timestamp" | "timestamptz" | "datetime" | "interval" | "year" => {
            "datetime"
        }
        "bool" | "boolean" => "boolean",
        "bytea" | "blob" | "binary" | "varbinary" | "bit" => "binary",
        _ => return None,
    })
}

fn literal_family(value: &LiteralValue) -> Option<&'static str> {
    match value {
        LiteralValue::Int(_) | LiteralValue::Numeric(_) => Some("numeric"),
        LiteralValue::Str(_) => Some("string"),
        LiteralValue::Bool(_) => Some("boolean"),
        LiteralValue::Date | LiteralValue::Time | LiteralValue::Timestamp => Some("datetime"),
        LiteralValue::Null | LiteralValue::Placeholder | LiteralValue::Other => None,
    }
}

/// 目录表事实（列完整性依赖的统一入口）：表不在目录、表不完整、列类型缺失
/// 都算列信息不完整——把未知当未知，不当作没有（017 D5）。
fn complete_column_type(
    catalog: &Catalog,
    table_mode: crate::dialect::pack::MatchMode,
    column_mode: crate::dialect::pack::MatchMode,
    table_name: &str,
    table_quoted: bool,
    column: &str,
) -> Result<String, &'static str> {
    match lookup_table(catalog, table_name, table_quoted, table_mode) {
        TableLookup::Found(_, table) => {
            if !table.complete {
                return Err(MISSING_COLUMNS);
            }
            match table.columns.iter().find(|c| {
                crate::dialect::pack::identifier_matches(&c.name, true, column, false, column_mode)
            }) {
                Some(col) => col.r#type.clone().ok_or(MISSING_COLUMNS),
                None => Err(MISSING_COLUMNS),
            }
        }
        _ => Err(MISSING_COLUMNS),
    }
}

/// 完整索引清单里有没有「前导列」命中的索引（折叠比较；表达式 key part
/// 不参与匹配——方法与形态未知时不当作可用证据）。
fn leading_index_on(
    table: &crate::catalog::Table,
    column: &str,
    column_mode: crate::dialect::pack::MatchMode,
) -> bool {
    if !table.indexes_complete {
        return true; // 完整性没声明：不当作缺失（调用方先检查 indexes_complete）
    }
    table.indexes.iter().any(|index| {
        index
            .key_parts
            .first()
            .and_then(|p| p.column_name())
            .map(|n| crate::dialect::pack::identifier_matches(n, true, column, false, column_mode))
            .unwrap_or(false)
    })
}

// ── 基础形态（PERF.001–.010）──────────────────────────────

fn rule_001(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for item in &shape.projection {
                if let ProjectionKind::Wildcard { qualifier } = &item.kind {
                    let mut params = crate::report::Params::new();
                    let word = match qualifier {
                        Some(q) => format!("{q}.*"),
                        None => "*".to_string(),
                    };
                    params.insert("projection".to_string(), word.into());
                    push(
                        out,
                        level,
                        "PERF.001",
                        i,
                        item.span,
                        "SELECT * hides the column list; list columns explicitly.".to_string(),
                        params,
                        Some("List the columns you actually need.".to_string()),
                    );
                }
            }
        }
    }
}

fn rule_002(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        // 只看根查询块；读基表的语句才谈「没有行数上限」（常量查询不读行）
        let reads_tables = stmt
            .tables
            .iter()
            .any(|t| t.kind == crate::model::TableKind::Base);
        if let Some(root) = stmt.queries.first() {
            if root.is_root && !root.has_limit && reads_tables {
                let mut params = crate::report::Params::new();
                params.insert(
                    "tables".to_string(),
                    stmt.tables
                        .iter()
                        .filter(|t| t.kind == crate::model::TableKind::Base)
                        .count()
                        .into(),
                );
                push(
                    out,
                    level,
                    "PERF.002",
                    i,
                    None,
                    "Query reads tables with no row limit (no LIMIT, FETCH, or TOP clause)."
                        .to_string(),
                    params,
                    Some(
                        "Review whether a row limit is appropriate; not every unbounded read needs one."
                            .to_string(),
                    ),
                );
            }
        }
    }
}

/// LIKE 前导通配：只有静态字面量、且首个有效字符按方言转义与 ESCAPE 语义
/// 确认为未转义的 % / _ 才触发。字面量首字符前的任何转义约定都不影响
/// 「首字符是通配符」这一事实；首字符是显式转义字符时第二个字符才是有效首字符。
fn rule_003(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    each_predicate(statements, |i, p| {
        if let PredicateForm::Like {
            negated,
            pattern: Some(pattern),
            escape,
            ..
        } = &p.form
        {
            let first = pattern.chars().next();
            let escaped_head = first.map(|c| Some(c) == *escape).unwrap_or(false);
            let leads_wildcard = matches!(first, Some('%') | Some('_'));
            if leads_wildcard && !escaped_head {
                let mut params = crate::report::Params::new();
                params.insert(
                    "operator".to_string(),
                    if *negated { "NOT LIKE" } else { "LIKE" }.into(),
                );
                params.insert("pattern".to_string(), pattern.clone().into());
                push(
                    out,
                    level,
                    "PERF.003",
                    i,
                    p.span,
                    "LIKE pattern starts with a wildcard; prefix-oriented indexes may not apply."
                        .to_string(),
                    params,
                    Some(
                        "Review prefix matching, full-text, or trigram alternatives; other index types may still apply."
                            .to_string(),
                    ),
                );
            }
        }
    });
}

fn rule_004(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    each_predicate(statements, |i, p| {
        if let PredicateForm::Comparison { left, right, .. } = &p.form {
            for operand in [left, right] {
                let (what, column) = match operand {
                    Operand::FunctionOverColumn { function, column } => {
                        (format!("function {function}()"), column.clone())
                    }
                    Operand::ArithmeticOverColumn { operator, column } => {
                        (format!("operation {operator}"), column.clone())
                    }
                    _ => continue,
                };
                let mut params = crate::report::Params::new();
                params.insert("column".to_string(), column.into());
                params.insert("operation".to_string(), what.clone().into());
                push(
                    out,
                    level,
                    "PERF.004",
                    i,
                    p.span,
                    format!(
                        "Predicate applies {what} to the column; a plain index on the column may not match this expression."
                    ),
                    params,
                    Some(
                        "Review expression indexes where supported; do not assume every index is unusable."
                            .to_string(),
                    ),
                );
                break; // 每个谓词一条：两侧都被包裹也只报一次
            }
        }
    });
}

fn rule_005(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    let options = ctx.options;
    let threshold = options.perf_threshold(PerfThreshold::InList);
    each_predicate(statements, |i, p| {
        if let PredicateForm::InList { length, .. } = &p.form {
            if *length as i64 > threshold {
                let mut params = crate::report::Params::new();
                params.insert("items".to_string(), i64_try_from(*length).into());
                params.insert("threshold".to_string(), threshold.into());
                push(
                    out,
                    level,
                    "PERF.005",
                    i,
                    p.span,
                    format!("IN list has {length} elements (threshold {threshold})."),
                    params,
                    Some(
                        "Review parameter batch size; actual cost depends on the engine and plan."
                            .to_string(),
                    ),
                );
            }
        }
    });
}

fn rule_006(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    each_predicate(statements, |i, p| {
        let form = match &p.form {
            PredicateForm::InList { negated: true, .. } => Some("NOT IN"),
            PredicateForm::Like { negated: true, .. } => Some("NOT LIKE"),
            PredicateForm::Comparison { operator, .. } if operator == "<>" || operator == "!=" => {
                Some("<>")
            }
            _ => None,
        };
        if let Some(form) = form {
            let mut params = crate::report::Params::new();
            params.insert("form".to_string(), form.into());
            push(
                out,
                level,
                "PERF.006",
                i,
                p.span,
                format!("Negative predicate ({form}) may limit usable access paths."),
                params,
                Some(
                    "Review selectivity and plan; negative conditions are not always unusable."
                        .to_string(),
                ),
            );
        }
    });
}

fn rule_008(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    each_predicate(statements, |i, p| {
        let PredicateForm::Comparison { left, right, .. } = &p.form else {
            return;
        };
        let (column, literal) = match (left, right) {
            (Operand::Column { table, name }, Operand::Literal(v)) => (table.as_deref(), (name, v)),
            (Operand::Literal(v), Operand::Column { table, name }) => (table.as_deref(), (name, v)),
            _ => return,
        };
        let Some(family) = literal_family(literal.1) else {
            return;
        };
        // 归属：限定词 → FROM 项；无限定词只在单表块归属
        let shape = find_shape(statements, i);
        let Some(shape) = shape else { return };
        let Some(table_name) = resolve_table(shape, column, ctx.table_mode) else {
            return;
        };
        match complete_column_type(
            catalog,
            ctx.table_mode,
            ctx.column_mode,
            table_name.0,
            table_name.1,
            literal.0,
        ) {
            Ok(type_text) => {
                if let Some(column_family) = type_family(&type_text) {
                    if column_family != family {
                        let mut params = crate::report::Params::new();
                        params.insert(
                            "column".to_string(),
                            format!("{}.{}", table_name.0, literal.0).into(),
                        );
                        params.insert("column_type".to_string(), type_text.into());
                        params.insert("column_family".to_string(), column_family.into());
                        params.insert("literal_family".to_string(), family.into());
                        push(
                            out,
                            level,
                            "PERF.008",
                            i,
                            p.span,
                            format!(
                                "Column \"{}.{}\" has type family {column_family}; the comparison uses a {family} literal and the database may apply an implicit conversion.",
                                table_name.0,
                                literal.0
                            ),
                            params,
                            Some(
                                "Verify whether an index can still be used; not every type mismatch disables indexes."
                                    .to_string(),
                            ),
                        );
                    }
                }
            }
            Err(missing) => skip_once(skipped, "PERF.008", missing),
        }
    });
}

/// 找到谓词所在语句的根 SELECT 形态（列归属用根块；嵌套块的谓词按各自块
/// 逐块尝试）。
fn find_shape<'a>(statements: &[&'a StatementModel], index: usize) -> Option<&'a SelectShape> {
    statements
        .get(index)?
        .queries
        .iter()
        .find(|n| n.shape.is_some())
        .and_then(|n| n.shape.as_ref())
}

fn rule_009(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            for item in &node.order_by {
                if let Some(function) = &item.random_function {
                    let mut params = crate::report::Params::new();
                    params.insert("function".to_string(), function.clone().into());
                    push(
                        out,
                        level,
                        "PERF.009",
                        i,
                        None,
                        format!("ORDER BY uses random function {function}(); every candidate row may need a sort key computed."),
                        params,
                        Some("Review whether random sampling can be done differently.".to_string()),
                    );
                }
            }
        }
    }
}

fn rule_010(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    let options = ctx.options;
    let threshold = options.perf_threshold(PerfThreshold::Offset);
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            if node.shape.is_none() {
                continue;
            }
            if let Some(offset) = node.offset {
                if offset > threshold {
                    let mut params = crate::report::Params::new();
                    params.insert("offset".to_string(), offset.into());
                    params.insert("threshold".to_string(), threshold.into());
                    push(
                        out,
                        level,
                        "PERF.010",
                        i,
                        None,
                        format!("OFFSET {offset} skips that many rows before the first returned row (threshold {threshold})."),
                        params,
                        Some(
                            "Review cursor pagination; equivalence is not guaranteed."
                                .to_string(),
                        ),
                    );
                }
            }
        }
    }
}

// ── 结果、谓词与连接形态（PERF.011–.019）─────────────────

fn rule_011(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            if node.shape.is_none() {
                continue;
            }
            if node.has_limit && node.order_by.is_empty() {
                push(
                    out,
                    level,
                    "PERF.011",
                    i,
                    None,
                    "Row limit without ORDER BY; which rows are returned may be nondeterministic."
                        .to_string(),
                    Default::default(),
                    Some("Add a deterministic ORDER BY if the choice of rows matters.".to_string()),
                );
            }
        }
    }
}

fn rule_012(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    // 仅在支持 DML LIMIT 的方言判定（能力位；其他方言解析器不会建成此形态）
    if !ctx.dialect.pack().dml_limit_supported {
        return;
    }
    for (i, stmt) in ctx.statements.iter().enumerate() {
        if stmt.audit.write_limit {
            let mut params = crate::report::Params::new();
            params.insert(
                "statement".to_string(),
                stmt.kind.word().to_string().to_uppercase().into(),
            );
            push(
                out,
                level,
                "PERF.012",
                i,
                None,
                "DML statement with LIMIT; review batching and ordering semantics for the affected rows."
                    .to_string(),
                params,
                Some(
                    "LIMIT on data-modifying statements is dialect-specific; verify which rows are affected."
                        .to_string(),
                ),
            );
        }
    }
}

fn rule_013(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            if shape.from_groups > 1 && !shape.joins.is_empty() {
                let mut params = crate::report::Params::new();
                params.insert(
                    "comma_groups".to_string(),
                    i64_try_from(shape.from_groups).into(),
                );
                params.insert("joins".to_string(), i64_try_from(shape.joins.len()).into());
                push(
                    out,
                    level,
                    "PERF.013",
                    i,
                    None,
                    "FROM mixes comma joins with explicit JOINs; review join intent and readability."
                        .to_string(),
                    params,
                    Some("Check that every cross-referenced pair is joined deliberately.".to_string()),
                );
            }
        }
    }
}

fn rule_014(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for join in &shape.joins {
                if !join.has_condition {
                    let mut params = crate::report::Params::new();
                    params.insert("kind".to_string(), join.kind.clone().into());
                    let target = join
                        .right_alias
                        .clone()
                        .or_else(|| join.right_table.clone())
                        .unwrap_or_default();
                    params.insert("right".to_string(), target.into());
                    push(
                        out,
                        level,
                        "PERF.014",
                        i,
                        join.span,
                        format!(
                            "Join without a condition combines every row of both sides ({} join); verify the combination is intended.",
                            join.kind
                        ),
                        params,
                        Some(
                            "Cross products may be intentional; do not remove them automatically."
                                .to_string(),
                        ),
                    );
                }
            }
        }
    }
}

fn rule_015(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            if node.dedup_set_op && node.set_op == Some("union") {
                let mut params = crate::report::Params::new();
                params.insert("operator".to_string(), "UNION".into());
                push(
                    out,
                    level,
                    "PERF.015",
                    i,
                    None,
                    "UNION deduplicates its result; confirm whether UNION ALL preserves the intended semantics."
                        .to_string(),
                    params,
                    Some("Confirm duplicate-row semantics; do not rewrite automatically.".to_string()),
                );
            }
        }
    }
}

fn rule_016(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    for (i, stmt) in statements.iter().enumerate() {
        let Some(root) = stmt.queries.first() else {
            continue;
        };
        let Some(shape) = &root.shape else {
            continue;
        };
        if !shape.distinct
            || shape.from_items.len() != 1
            || !shape.joins.is_empty()
            || shape.from_groups != 1
            || shape.group_by
            || !shape.having_predicates.is_empty()
        {
            continue;
        }
        // 无聚合：投影里出现聚合或 COUNT(列) 都不算单表简单查询
        if shape.projection.iter().any(|item| {
            matches!(
                item.kind,
                ProjectionKind::Aggregate { .. } | ProjectionKind::CountColumn { .. }
            )
        }) {
            continue;
        }
        let Some((table_name, table_quoted)) = shape.from_items[0]
            .table
            .as_deref()
            .map(|table| (table, shape.from_items[0].table_quoted))
        else {
            continue;
        };
        let Some(found) =
            complete_table_gate(ctx, catalog, table_name, table_quoted, "PERF.016", skipped)
        else {
            continue;
        };
        let Some(pk) = &found.primary_key else {
            // 列清单完整但主键未登记：无法证明唯一性，如实跳过
            skip_once(skipped, "PERF.016", MISSING_COLUMNS);
            continue;
        };
        // 投影列集合（按列类方言事实；限定词必须指向本表别名或表名）
        let from_item = &shape.from_items[0];
        let qualifier_matches_scope = |qualifier: &str| {
            from_item
                .alias
                .as_ref()
                .zip(Some(from_item.alias_quoted))
                .is_some_and(|(alias, quoted)| {
                    crate::dialect::pack::identifier_matches(
                        alias,
                        quoted,
                        qualifier,
                        false,
                        ctx.table_mode,
                    )
                })
                || from_item
                    .table
                    .as_ref()
                    .zip(Some(from_item.table_quoted))
                    .is_some_and(|(table, quoted)| {
                        crate::dialect::pack::identifier_matches(
                            table,
                            quoted,
                            qualifier,
                            false,
                            ctx.table_mode,
                        )
                    })
        };
        let projected: Vec<(&str, bool)> = shape
            .projection
            .iter()
            .filter_map(|item| match &item.kind {
                ProjectionKind::Column {
                    table,
                    name,
                    name_quoted,
                } => {
                    let matches_scope = table
                        .as_ref()
                        .map(|qualifier| qualifier_matches_scope(qualifier))
                        .unwrap_or(true);
                    matches_scope.then_some((name.as_str(), *name_quoted))
                }
                ProjectionKind::Wildcard { .. } => Some(("*", false)),
                _ => None,
            })
            .collect();
        if projected.contains(&("*", false)) {
            continue; // 星号投影看不出列集合：不猜
        }
        let covers_pk = pk.iter().all(|pk_column| {
            projected.iter().any(|(column, quoted)| {
                crate::dialect::pack::identifier_matches(
                    pk_column,
                    true,
                    column,
                    *quoted,
                    ctx.column_mode,
                )
            })
        });
        if !covers_pk {
            continue;
        }
        let mut params = crate::report::Params::new();
        params.insert("table".to_string(), found.name.clone().into());
        params.insert("key".to_string(), pk.join(", ").into());
        push(
            out,
            level,
            "PERF.016",
            i,
            None,
            format!(
                "DISTINCT over a projection that already includes the full primary key ({}) of \"{table_name}\"; the projection is unique per row, so review whether DISTINCT is redundant.",
                pk.join(", ")
            ),
            params,
            Some(
                "Removing DISTINCT changes results if duplicates can still arise; verify before changing."
                    .to_string(),
            ),
        );
    }
}

fn rule_017(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for item in &shape.projection {
                if let ProjectionKind::CountColumn { argument } = &item.kind {
                    let mut params = crate::report::Params::new();
                    params.insert("argument".to_string(), argument.clone().into());
                    push(
                        out,
                        level,
                        "PERF.017",
                        i,
                        item.span,
                        format!(
                            "COUNT({argument}) ignores NULL values; it may not count all rows."
                        ),
                        params,
                        Some(
                            "Confirm the NULL semantics are intended; do not blindly replace with COUNT(*)."
                                .to_string(),
                        ),
                    );
                }
            }
        }
    }
}

fn rule_018(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    each_predicate(statements, |i, p| {
        let PredicateForm::NullTest {
            target: Some((qualifier, column)),
            ..
        } = &p.form
        else {
            return;
        };
        let Some(shape) = find_shape(statements, i) else {
            return;
        };
        let Some((table_name, table_quoted)) =
            resolve_table(shape, qualifier.as_deref(), ctx.table_mode)
        else {
            return;
        };
        let Some(table) =
            complete_table_gate(ctx, catalog, table_name, table_quoted, "PERF.018", skipped)
        else {
            return;
        };
        if !table.indexes_complete {
            skip_once(skipped, "PERF.018", MISSING_INDEXES);
            return;
        }
        if leading_index_on(&table, column, ctx.column_mode) {
            return;
        }
        let mut params = crate::report::Params::new();
        params.insert("table".to_string(), table.name.clone().into());
        params.insert("column".to_string(), column.to_string().into());
        push(
            out,
            level,
            "PERF.018",
            i,
            p.span,
            format!(
                "IS NULL predicate on \"{table_name}.{column}\" has no index with it as a leading key part in the complete catalog; review whether one is needed."
            ),
            params,
            Some(
                "NULL predicates can use B-tree indexes in some engines; this is not a claim that the predicate is slow."
                    .to_string(),
            ),
        );
    });
}

/// IN/NOT IN 的 NULL 真值语义：永不为真的形态按严重报；正向 IN 里多余的
/// NULL 成员按提示报（advisory-packs 规格的两个场景）。
fn rule_019(ctx: &PerfContext, out: &mut Vec<Advisory>, skipped: &mut Vec<SkippedRule>) {
    let statements = ctx.statements;
    let _ = skipped;
    each_predicate(statements, |i, p| {
        let PredicateForm::InList {
            negated,
            length,
            null_members,
            ..
        } = &p.form
        else {
            return;
        };
        if *null_members == 0 {
            return;
        }
        let never_true = *negated || *null_members == *length;
        let mut params = crate::report::Params::new();
        params.insert(
            "form".to_string(),
            if never_true {
                "never_true"
            } else {
                "null_member"
            }
            .into(),
        );
        params.insert("list".to_string(), i64_try_from(*length).into());
        let (message, level) = if never_true {
            (
                "IN/NOT IN list contains NULL so the condition is never true under three-valued logic."
                    .to_string(),
                AdvisoryLevel::Error,
            )
        } else {
            (
                "IN list contains NULL alongside other values; the NULL member never matches."
                    .to_string(),
                AdvisoryLevel::Hint,
            )
        };
        push(
            out,
            level,
            "PERF.019",
            i,
            p.span,
            message,
            params,
            Some(
                "Check the NULL handling; never-true predicates typically indicate a logic bug."
                    .to_string(),
            ),
        );
    });
}

// ── 子查询、排序与写入形态（PERF.020–.030）───────────────

fn rule_020(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    let options = ctx.options;
    let threshold = options.perf_threshold(PerfThreshold::SubqueryDepth);
    for (i, stmt) in statements.iter().enumerate() {
        let max_depth = stmt
            .queries
            .iter()
            .map(|n| n.block_depth)
            .max()
            .unwrap_or(1);
        if max_depth as i64 > threshold {
            let mut params = crate::report::Params::new();
            params.insert("depth".to_string(), i64_try_from(max_depth).into());
            params.insert("threshold".to_string(), threshold.into());
            push(
                out,
                level,
                "PERF.020",
                i,
                None,
                format!("Subquery nesting depth {max_depth} exceeds threshold {threshold}; depth is a structural proxy, not an execution cost."),
                params,
                Some("Review whether the nesting can be flattened; the optimizer may already rewrite it.".to_string()),
            );
        }
    }
}

fn rule_021(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            if node.in_projection && node.correlated {
                push(
                    out,
                    level,
                    "PERF.021",
                    i,
                    None,
                    "Projection contains a subquery correlated to the outer query; it may be evaluated once per outer row (engines may rewrite it)."
                        .to_string(),
                    Default::default(),
                    Some("Review the execution plan; correlation may or may not cost extra.".to_string()),
                );
            }
        }
    }
}

fn rule_022(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    each_predicate(statements, |i, p| {
        if let PredicateForm::OrEquality { columns } = &p.form {
            let mut params = crate::report::Params::new();
            params.insert("columns".to_string(), columns.join(", ").into());
            push(
                out,
                level,
                "PERF.022",
                i,
                p.span,
                format!(
                    "OR connects equality predicates on multiple columns ({}); planners may need multiple ranges or an index merge.",
                    columns.join(", ")
                ),
                params,
                Some(
                    "Review selectivity and plan; do not split the OR mechanically."
                        .to_string(),
                ),
            );
        }
    });
}

fn rule_023(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    let mut reported: Vec<(String, String)> = Vec::new();
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            // 查询里作为连接列出现的列（目录身份口径）：
            // 外键检查只针对查询中实际作为连接键的列（规格场景：连接键有索引
            // 时不指称缺索引；未被查询触及的外键列不扩大报告面）
            let mut join_columns: Vec<(String, String)> = Vec::new();
            for join in &shape.joins {
                for (left, right) in &join.equijoin {
                    for side in [left, right] {
                        if let Some(qualifier) = side.qualifier.as_deref() {
                            if let Some((table_name, _)) =
                                resolve_table(shape, Some(qualifier), ctx.table_mode)
                            {
                                join_columns.push((table_name.to_string(), side.name.clone()));
                            }
                        }
                    }
                }
            }
            for join in &shape.joins {
                for (left, right) in &join.equijoin {
                    for side in [left, right] {
                        // 无限定词的一侧在多表连接里归属不明：不猜
                        let Some(qualifier) = side.qualifier.as_deref() else {
                            continue;
                        };
                        let Some((table_name, table_quoted)) =
                            resolve_table(shape, Some(qualifier), ctx.table_mode)
                        else {
                            continue;
                        };
                        let Some(table) = complete_table_gate(
                            ctx,
                            catalog,
                            table_name,
                            table_quoted,
                            "PERF.023",
                            skipped,
                        ) else {
                            continue;
                        };
                        if !table.indexes_complete {
                            skip_once(skipped, "PERF.023", MISSING_INDEXES);
                            continue;
                        }
                        if leading_index_on(&table, &side.name, ctx.column_mode) {
                            continue;
                        }
                        let table_display = table.name.clone();
                        let key = (table_display.clone(), side.name.clone());
                        if reported.iter().any(|(reported_table, reported_column)| {
                            crate::dialect::pack::identifier_matches(
                                reported_table,
                                true,
                                &key.0,
                                true,
                                ctx.table_mode,
                            ) && crate::dialect::pack::identifier_matches(
                                reported_column,
                                true,
                                &key.1,
                                false,
                                ctx.column_mode,
                            )
                        }) {
                            continue;
                        }
                        reported.push(key);
                        let mut params = crate::report::Params::new();
                        params.insert("table".to_string(), table_display.clone().into());
                        params.insert("column".to_string(), side.name.clone().into());
                        push(
                            out,
                            level,
                            "PERF.023",
                            i,
                            join.span,
                            format!(
                                "Join column \"{}.{}\" has no index with it as a leading key part in the complete catalog.",
                                table_display, side.name
                            ),
                            params,
                            Some(
                                "Review whether an index helps this join; the optimizer may still choose another plan."
                                    .to_string(),
                            ),
                        );
                    }
                }
            }
            // 外键列：目录声明的外键列没有前导索引时提示（仅涉及查询中的表）
            for item in &shape.from_items {
                let Some((table_name, table_quoted)) = item
                    .table
                    .as_deref()
                    .map(|table| (table, item.table_quoted))
                else {
                    continue;
                };
                let table = match lookup_table(catalog, table_name, table_quoted, ctx.table_mode) {
                    TableLookup::Found(_, table) => table,
                    _ => continue,
                };
                if !table.complete || !table.indexes_complete {
                    continue;
                }
                for fk in &table.foreign_keys {
                    for column in &fk.columns {
                        if leading_index_on(&table, column, ctx.column_mode) {
                            continue;
                        }
                        // 只报查询中作为连接列出现的外键列
                        if !join_columns.iter().any(|(table, joined_column)| {
                            crate::dialect::pack::identifier_matches(
                                table,
                                true,
                                table_name,
                                true,
                                ctx.table_mode,
                            ) && crate::dialect::pack::identifier_matches(
                                joined_column,
                                true,
                                column,
                                false,
                                ctx.column_mode,
                            )
                        }) {
                            continue;
                        }
                        let key = (table.name.clone(), column.clone());
                        if reported.iter().any(|(reported_table, reported_column)| {
                            crate::dialect::pack::identifier_matches(
                                reported_table,
                                true,
                                &key.0,
                                true,
                                ctx.table_mode,
                            ) && crate::dialect::pack::identifier_matches(
                                reported_column,
                                true,
                                &key.1,
                                false,
                                ctx.column_mode,
                            )
                        }) {
                            continue;
                        }
                        reported.push(key.clone());
                        let mut params = crate::report::Params::new();
                        params.insert("table".to_string(), key.0.clone().into());
                        params.insert("column".to_string(), column.clone().into());
                        push(
                            out,
                            level,
                            "PERF.023",
                            i,
                            None,
                            format!(
                                "Foreign key column \"{}.{}\" has no index with it as a leading key part in the complete catalog.",
                                key.0, column
                            ),
                            params,
                            Some(
                                "Review whether an index on the foreign key helps joins and cascading operations."
                                    .to_string(),
                            ),
                        );
                    }
                }
            }
        }
    }
}

fn rule_024(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for (aggregate, text) in &shape.having_conjuncts {
                if *aggregate {
                    continue;
                }
                let mut params = crate::report::Params::new();
                params.insert("condition".to_string(), text.clone().into());
                push(
                    out,
                    level,
                    "PERF.024",
                    i,
                    None,
                    format!(
                        "HAVING branch without aggregates (\"{text}\"); it may be movable to WHERE, but grouping semantics must be verified first."
                    ),
                    params,
                    Some(
                        "Only conditions on grouping keys move equivalently; verify before restructuring."
                            .to_string(),
                    ),
                );
            }
        }
    }
}

fn rule_025(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for window in &shape.windows {
                if window.partitioned {
                    continue;
                }
                let mut params = crate::report::Params::new();
                params.insert("function".to_string(), window.function.clone().into());
                push(
                    out,
                    level,
                    "PERF.025",
                    i,
                    None,
                    format!(
                        "Window function {}() has no PARTITION BY; it may process the whole row set as one partition.",
                        window.function
                    ),
                    params,
                    Some(
                        "A global window may be exactly what you need; review the intended scope."
                            .to_string(),
                    ),
                );
            }
        }
    }
}

/// 可证明恒真的字面量比较（整数与字符串精确比较；NULL 或未知值不猜）。
fn provable_comparison(operator: &str, left: &Operand, right: &Operand) -> Option<bool> {
    let Operand::Literal(a) = left else {
        return None;
    };
    let Operand::Literal(b) = right else {
        return None;
    };
    match (a, b) {
        (LiteralValue::Int(x), LiteralValue::Int(y)) => match operator {
            "=" => Some(x == y),
            "<>" | "!=" => Some(x != y),
            "<" => Some(x < y),
            ">" => Some(x > y),
            "<=" => Some(x <= y),
            ">=" => Some(x >= y),
            _ => None,
        },
        (LiteralValue::Str(x), LiteralValue::Str(y)) => match operator {
            "=" => Some(x == y),
            "<>" | "!=" => Some(x != y),
            _ => None,
        },
        (LiteralValue::Bool(x), LiteralValue::Bool(y)) => match operator {
            "=" => Some(x == y),
            "<>" | "!=" => Some(x != y),
            _ => None,
        },
        _ => None,
    }
}

fn rule_026(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    each_predicate(statements, |i, p| {
        let value = match &p.form {
            PredicateForm::BoolLiteral(v) => Some(*v),
            PredicateForm::Comparison {
                operator,
                left,
                right,
            } => provable_comparison(operator, left, right),
            _ => None,
        };
        let Some(value) = value else { return };
        let mut params = crate::report::Params::new();
        params.insert(
            "value".to_string(),
            if value { "always_true" } else { "always_false" }.into(),
        );
        push(
            out,
            level,
            "PERF.026",
            i,
            p.span,
            if value {
                "Condition is provably always true from its literals."
                    .to_string()
            } else {
                "Condition is provably always false from its literals."
                    .to_string()
            },
            params,
            Some(
                "Always-false conditions return nothing; always-true conditions are redundant. Verify intent."
                    .to_string(),
            ),
        );
    });
}

fn rule_027(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        let Some(insert) = &stmt.audit.insert else {
            continue;
        };
        if insert.has_column_list {
            continue;
        }
        let mut params = crate::report::Params::new();
        params.insert(
            "table".to_string(),
            insert.table.clone().unwrap_or_default().into(),
        );
        push(
            out,
            level,
            "PERF.027",
            i,
            None,
            "INSERT without an explicit column list; schema evolution may change positional binding."
                .to_string(),
            params,
            Some("List the target columns explicitly.".to_string()),
        );
    }
}

fn rule_028(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        if let Some(form) = stmt.audit.upsert_form {
            let mut params = crate::report::Params::new();
            params.insert("form".to_string(), form.into());
            push(
                out,
                level,
                "PERF.028",
                i,
                None,
                format!(
                    "Dialect-specific upsert syntax ({form}); review lock and conflict-check behavior for the target table."
                ),
                params,
                Some(
                    "Conflict handling costs and locks differ per engine; verify the chosen semantics."
                        .to_string(),
                ),
            );
        }
    }
}

fn rule_029(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        let Some(root) = stmt.queries.first() else {
            continue;
        };
        if root.shape.is_none() {
            continue;
        }
        if root.is_root && !root.has_limit && !root.order_by.is_empty() {
            let mut params = crate::report::Params::new();
            params.insert(
                "order_items".to_string(),
                i64_try_from(root.order_by.len()).into(),
            );
            push(
                out,
                level,
                "PERF.029",
                i,
                None,
                "Query sorts all rows with no row limit; the full sort may be unavoidable if every row is required."
                    .to_string(),
                params,
                Some(
                    "Review whether a limit is appropriate; do not add one mechanically."
                        .to_string(),
                ),
            );
        }
    }
}

fn rule_030(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            if shape.distinct && !node.order_by.is_empty() {
                push(
                    out,
                    level,
                    "PERF.030",
                    i,
                    None,
                    "DISTINCT combined with ORDER BY may require both deduplication and sorting."
                        .to_string(),
                    Default::default(),
                    Some("Review the plan; the engine may reuse one sort for both.".to_string()),
                );
            }
        }
    }
}

// ── 目录、复杂度与写操作（PERF.031–.040）─────────────────

fn rule_031(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            for join in &shape.joins {
                for (left, right) in &join.equijoin {
                    let (Some(lq), Some(rq)) =
                        (left.qualifier.as_deref(), right.qualifier.as_deref())
                    else {
                        continue;
                    };
                    let (Some(lt), Some(rt)) = (
                        resolve_table(shape, Some(lq), ctx.table_mode),
                        resolve_table(shape, Some(rq), ctx.table_mode),
                    ) else {
                        continue;
                    };
                    let ltype = complete_column_type(
                        catalog,
                        ctx.table_mode,
                        ctx.column_mode,
                        lt.0,
                        lt.1,
                        &left.name,
                    );
                    let rtype = complete_column_type(
                        catalog,
                        ctx.table_mode,
                        ctx.column_mode,
                        rt.0,
                        rt.1,
                        &right.name,
                    );
                    let (Ok(ltype), Ok(rtype)) = (ltype, rtype) else {
                        skip_once(skipped, "PERF.031", MISSING_COLUMNS);
                        continue;
                    };
                    let (Some(lfam), Some(rfam)) = (type_family(&ltype), type_family(&rtype))
                    else {
                        continue; // 类型族未知：不猜
                    };
                    if lfam == rfam {
                        continue;
                    }
                    let mut params = crate::report::Params::new();
                    params.insert("left".to_string(), format!("{}.{}", lt.0, left.name).into());
                    params.insert("left_family".to_string(), lfam.into());
                    params.insert(
                        "right".to_string(),
                        format!("{}.{}", rt.0, right.name).into(),
                    );
                    params.insert("right_family".to_string(), rfam.into());
                    push(
                        out,
                        level,
                        "PERF.031",
                        i,
                        join.span,
                        format!(
                            "Join sides \"{}.{}\" ({lfam}) and \"{}.{}\" ({rfam}) have different type families.",
                            lt.0,
                            left.name,
                            rt.0,
                            right.name
                        ),
                        params,
                        Some(
                            "Type mismatches across joins may prevent index use; verify with the engine."
                                .to_string(),
                        ),
                    );
                }
            }
        }
    }
}

fn rule_032(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let threshold = ctx.options.perf_threshold(PerfThreshold::ComplexityScore);
    if ctx.profile.complexity_score > threshold {
        let mut params = crate::report::Params::new();
        params.insert("score".to_string(), ctx.profile.complexity_score.into());
        params.insert("threshold".to_string(), threshold.into());
        push(
            out,
            level,
            "PERF.032",
            0,
            None,
            format!(
                "Complexity score {} exceeds threshold {threshold}; the score is a fixed structural proxy, not a cost model.",
                ctx.profile.complexity_score
            ),
            params,
            Some("Review the query structure; the score does not predict runtime.".to_string()),
        );
    }
}

fn rule_033(
    ctx: &PerfContext,
    level: AdvisoryLevel,
    out: &mut Vec<Advisory>,
    skipped: &mut Vec<SkippedRule>,
) {
    let statements = ctx.statements;
    let catalog = ctx.catalog.expect("catalog gate checked");
    for (i, stmt) in statements.iter().enumerate() {
        let Some(root) = stmt.queries.first() else {
            continue;
        };
        let Some(shape) = &root.shape else { continue };
        if !root.is_root || !root.has_limit || root.order_by.is_empty() {
            continue;
        }
        // 分页排序键唯一性只在单表根块上判定；多表不做单表键推断
        if shape.from_items.len() != 1 {
            continue;
        }
        let Some((table_name, table_quoted)) = shape.from_items[0]
            .table
            .as_deref()
            .map(|table| (table, shape.from_items[0].table_quoted))
        else {
            continue;
        };
        let Some(table) =
            complete_table_gate(ctx, catalog, table_name, table_quoted, "PERF.033", skipped)
        else {
            continue;
        };
        // 排序键：全部为简单列才可判；表达式键不猜
        let mut keys: Vec<String> = Vec::new();
        for item in &root.order_by {
            match &item.column {
                Some(c) => keys.push(c.to_lowercase()),
                None => return,
            }
        }
        let unique_proof = proven_unique(&table, &keys, ctx.column_mode);
        match unique_proof {
            Ok(true) => continue,
            Ok(false) => {}
            Err(missing) => {
                skip_once(skipped, "PERF.033", missing);
                continue;
            }
        }
        let mut params = crate::report::Params::new();
        params.insert("table".to_string(), table.name.clone().into());
        params.insert("sort_keys".to_string(), keys.join(", ").into());
        push(
            out,
            level,
            "PERF.033",
            i,
            None,
            format!(
                "Pagination sort keys ({}) are not provably unique from the catalog; page contents may shift between reads.",
                keys.join(", ")
            ),
            params,
            Some(
                "Add a unique tiebreaker to the sort for stable pagination; verify semantics first."
                    .to_string(),
            ),
        );
    }
}

/// 目录能否证明排序键集合唯一：主键覆盖，或（索引清单完整时）全非空唯一
/// 索引覆盖。证明不了时区分「缺列信息」与「缺索引清单」。
fn proven_unique(
    table: &crate::catalog::Table,
    keys: &[String],
    column_mode: crate::dialect::pack::MatchMode,
) -> Result<bool, &'static str> {
    if let Some(pk) = &table.primary_key {
        if keys.iter().all(|key| {
            pk.iter().any(|column| {
                crate::dialect::pack::identifier_matches(column, true, key, false, column_mode)
            })
        }) {
            return Ok(true);
        }
    }
    if !table.indexes_complete {
        // 主键没覆盖且索引清单不完整：唯一性证明缺输入
        return Err(MISSING_INDEXES);
    }
    for index in &table.indexes {
        if !index.unique {
            continue;
        }
        let mut all_non_null = true;
        let mut parts: Vec<String> = Vec::with_capacity(index.key_parts.len());
        for part in &index.key_parts {
            match part {
                crate::catalog::IndexKeyPart::Column { name, .. } => {
                    parts.push(name.clone());
                    match table.columns.iter().find(|c| {
                        crate::dialect::pack::identifier_matches(
                            &c.name,
                            true,
                            name,
                            true,
                            column_mode,
                        )
                    }) {
                        Some(col) if col.nullable => all_non_null = false,
                        Some(_) => {}
                        None => all_non_null = false, // 列缺失：不能证明非空
                    }
                }
                crate::catalog::IndexKeyPart::Expression { .. } => {
                    all_non_null = false;
                }
            }
        }
        if all_non_null
            && keys.iter().all(|key| {
                parts.iter().any(|column| {
                    crate::dialect::pack::identifier_matches(column, true, key, false, column_mode)
                })
            })
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn rule_034(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            let Some(shape) = &node.shape else { continue };
            // 裸列引用或星号在场时无法证明「列只在连接里用」：保守放行
            if shape.unqualified_refs > 0
                || shape
                    .projection
                    .iter()
                    .any(|item| matches!(item.kind, ProjectionKind::Wildcard { .. }))
            {
                continue;
            }
            for item in &shape.from_items {
                let Some(name) = item.alias.as_ref().or(item.table.as_ref()) else {
                    continue;
                };
                let folded = name.to_lowercase();
                if shape.qualifiers_outside_joins.contains(&folded) {
                    continue;
                }
                let mut params = crate::report::Params::new();
                params.insert(
                    "table".to_string(),
                    item.table.clone().unwrap_or_default().into(),
                );
                params.insert("alias".to_string(), name.clone().into());
                push(
                    out,
                    level,
                    "PERF.034",
                    i,
                    None,
                    format!(
                        "Table \"{name}\" is referenced only in join conditions; removing it would change row multiplicity, so verify before restructuring."
                    ),
                    params,
                    Some(
                        "Do not remove the join automatically; it may filter or duplicate rows."
                            .to_string(),
                    ),
                );
            }
        }
    }
}

fn rule_035(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        for node in &stmt.queries {
            for lock in &node.locks {
                let mut params = crate::report::Params::new();
                params.insert("lock".to_string(), lock.text().into());
                push(
                    out,
                    level,
                    "PERF.035",
                    i,
                    None,
                    format!(
                        "Row lock clause ({}) holds locks on the read rows; a concurrency hint, not a slow-query verdict.",
                        lock.text()
                    ),
                    params,
                    Some("Review whether readers should block writers here.".to_string()),
                );
            }
        }
    }
}

fn rule_036(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    let options = ctx.options;
    let threshold = options.perf_threshold(PerfThreshold::InsertRows);
    for (i, stmt) in statements.iter().enumerate() {
        let Some(insert) = &stmt.audit.insert else {
            continue;
        };
        let Some(rows) = insert.values_rows else {
            continue;
        };
        if rows as i64 > threshold {
            let mut params = crate::report::Params::new();
            params.insert("rows".to_string(), i64_try_from(rows).into());
            params.insert("threshold".to_string(), threshold.into());
            push(
                out,
                level,
                "PERF.036",
                i,
                None,
                format!("Multi-row INSERT has {rows} rows (threshold {threshold})."),
                params,
                Some(
                    "Batch size interacts with transaction and driver limits; review the target engine's constraints."
                        .to_string(),
                ),
            );
        }
    }
}

fn rule_037(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        // 非根查询块的规范文本分组；出现 ≥2 次的形态各报一条
        let mut seen: Vec<(&str, usize)> = Vec::new();
        for node in &stmt.queries {
            if node.is_root || node.canonical.is_empty() {
                continue;
            }
            match seen.iter_mut().find(|(c, _)| *c == node.canonical) {
                Some((_, count)) => *count += 1,
                None => seen.push((&node.canonical, 1)),
            }
        }
        for (_canonical, count) in seen {
            if count < 2 {
                continue;
            }
            let mut params = crate::report::Params::new();
            params.insert("count".to_string(), i64_try_from(count).into());
            push(
                out,
                level,
                "PERF.037",
                i,
                None,
                format!(
                    "An identical subquery appears {count} times; the engine may or may not share the work."
                ),
                params,
                Some("Review the plan; identical subqueries are candidates for CTEs.".to_string()),
            );
        }
    }
}

fn rule_038(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    let options = ctx.options;
    let threshold = options.perf_threshold(PerfThreshold::BaseTables);
    for (i, stmt) in statements.iter().enumerate() {
        // 只统计模型中的基表（CTE 引用与表函数不算），按折叠名去重
        let mut names: Vec<String> = Vec::new();
        for t in &stmt.tables {
            if t.kind != crate::model::TableKind::Base || t.name.text.is_empty() {
                continue;
            }
            let folded = t.name.text.to_lowercase();
            if !names.contains(&folded) {
                names.push(folded);
            }
        }
        if names.len() as i64 > threshold {
            let mut params = crate::report::Params::new();
            params.insert("tables".to_string(), i64_try_from(names.len()).into());
            params.insert("threshold".to_string(), threshold.into());
            push(
                out,
                level,
                "PERF.038",
                i,
                None,
                format!(
                    "Query references {} base tables (threshold {threshold}); a structural signal only.",
                    names.len()
                ),
                params,
                Some("Review the query structure; table count is not an execution cost.".to_string()),
            );
        }
    }
}

fn rule_039(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        let Some(root) = stmt.queries.first() else {
            continue;
        };
        let Some(shape) = &root.shape else { continue };
        if root.is_root && !shape.from_items.is_empty() && !shape.has_where {
            push(
                out,
                level,
                "PERF.039",
                i,
                None,
                "Outermost SELECT reads tables without WHERE; reporting structure only — a full read may be intended."
                    .to_string(),
                Default::default(),
                Some(
                    "Verify the unfiltered read is intended; this is not a full-table-scan verdict."
                        .to_string(),
                ),
            );
        }
    }
}

fn rule_040(ctx: &PerfContext, level: AdvisoryLevel, out: &mut Vec<Advisory>) {
    let statements = ctx.statements;
    for (i, stmt) in statements.iter().enumerate() {
        let is_write = matches!(
            stmt.kind,
            crate::model::StmtKind::Update | crate::model::StmtKind::Delete
        );
        if is_write && stmt.audit.write_predicates.is_empty() {
            let mut params = crate::report::Params::new();
            params.insert(
                "statement".to_string(),
                stmt.kind.word().to_string().to_uppercase().into(),
            );
            push(
                out,
                level,
                "PERF.040",
                i,
                None,
                format!(
                    "{} without WHERE; verify the target set (joins or dialect clauses may still bound it).",
                    stmt.kind.word().to_string().to_uppercase()
                ),
                params,
                Some("Confirm the unbounded write is intended.".to_string()),
            );
        }
    }
}

// ── 测试（017 §4：每码三条命中、两条放行；阈值边界、方言适用、目录完整性、
//    嵌套与词面干扰）─────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::advisory::AdvisoryReport;
    use crate::engine::{Engine, EngineOptions};
    use crate::policy::Policy;

    fn analyze_sql(dialect: Dialect, sql: &str) -> AdvisoryReport {
        analyze_opts(dialect, sql, None, &AdvisoryOptions::default()).advisory
    }

    fn analyze_opts(
        dialect: Dialect,
        sql: &str,
        catalog: Option<&Catalog>,
        options: &AdvisoryOptions,
    ) -> crate::Analysis {
        let engine = Engine::new(dialect, EngineOptions::default()).expect("engine");
        let policy = Policy::new(Default::default(), dialect).expect("policy");
        engine.analyze_with_options(sql, &policy, catalog, options)
    }

    fn catalog_from(text: &str) -> Catalog {
        Catalog::from_json(text).expect("catalog")
    }

    fn codes_of(report: &AdvisoryReport) -> Vec<&'static str> {
        report.advisories.iter().map(|a| a.rule).collect()
    }

    fn count_rule(report: &AdvisoryReport, rule: &str) -> usize {
        report.advisories.iter().filter(|a| a.rule == rule).count()
    }

    fn hits(cases: &[&str], rule: &str) {
        for sql in cases {
            let report = analyze_sql(Dialect::Postgres, sql);
            assert!(
                count_rule(&report, rule) >= 1,
                "{rule} 未命中：{sql}（实际 {:?}）",
                codes_of(&report)
            );
        }
    }

    fn passes(cases: &[&str], rule: &str) {
        for sql in cases {
            let report = analyze_sql(Dialect::Postgres, sql);
            assert_eq!(
                count_rule(&report, rule),
                0,
                "{rule} 误报：{sql}（实际 {:?}）",
                codes_of(&report)
            );
        }
    }

    /// v2.0.0 兼容：SELECT 星号 → PERF.001，且不影响安全结论（规格场景）。
    #[test]
    fn star_project_warns_without_verdict_change() {
        let analysis = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders",
            None,
            &AdvisoryOptions::default(),
        );
        assert!(count_rule(&analysis.advisory, "PERF.001") >= 1);
        assert_eq!(analysis.report.verdict, crate::report::Verdict::Pass);
        assert!(analysis.report.findings.is_empty());
    }

    #[test]
    fn perf_001_star_projection() {
        hits(
            &[
                "SELECT * FROM t",
                "SELECT t.*, u.id FROM t JOIN u ON t.a = u.a",
                "SELECT *, 1 FROM t",
            ],
            "PERF.001",
        );
        passes(&["SELECT id FROM t", "SELECT count(*) FROM t"], "PERF.001");
        // 位置指向投影星号；params 带投影词
        let report = analyze_sql(Dialect::Postgres, "SELECT * FROM users");
        let first = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.001")
            .expect("PERF.001");
        let span = first.location.expect("location points at the wildcard");
        assert_eq!((span.start.line, span.start.column), (1, 8));
        assert_eq!(span.start.offset, 7);
    }

    #[test]
    fn perf_002_no_row_limit_per_root_block() {
        hits(
            &[
                "SELECT id FROM t",
                "SELECT id FROM t OFFSET 100 ROWS",
                "SELECT a FROM t UNION SELECT a FROM u",
            ],
            "PERF.002",
        );
        passes(
            &[
                "SELECT id FROM t LIMIT 10",
                "SELECT 1",
                "SELECT id FROM t OFFSET 0 ROWS FETCH FIRST 5 ROWS ONLY",
            ],
            "PERF.002",
        );
        // 注释与字符串里的 limit 词不再干扰（旧子串实现会放行）
        let report = analyze_sql(Dialect::Postgres, "SELECT id FROM t -- limit hint\n");
        assert!(count_rule(&report, "PERF.002") == 1);
    }

    #[test]
    fn perf_003_leading_wildcard_static_only() {
        hits(
            &[
                "SELECT name FROM users WHERE name LIKE '%zh'",
                "SELECT name FROM users WHERE name LIKE '_zh'",
                "SELECT id FROM t WHERE (a LIKE '%z' OR b = 1)",
            ],
            "PERF.003",
        );
        passes(
            &[
                "SELECT name FROM users WHERE name LIKE 'zh%'",
                "SELECT name FROM users WHERE name LIKE 'x%zh' ESCAPE 'x'",
            ],
            "PERF.003",
        );
        // 动态模式不猜测（MySQL 占位符）
        let report = analyze_sql(Dialect::Mysql, "SELECT name FROM users WHERE name LIKE ?");
        assert_eq!(count_rule(&report, "PERF.003"), 0);
    }

    #[test]
    fn perf_004_function_or_operation_on_predicate_column() {
        hits(
            &[
                "SELECT id FROM t WHERE lower(name) = 'x'",
                "SELECT id FROM t WHERE id + 1 = 5",
                "SELECT id FROM t WHERE price * 2 = 10",
            ],
            "PERF.004",
        );
        passes(
            &[
                "SELECT id FROM t WHERE name = 'x'",
                "SELECT id FROM t WHERE a = b",
            ],
            "PERF.004",
        );
    }

    #[test]
    fn perf_005_in_list_threshold() {
        let list = |n: usize| {
            let items: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
            format!("SELECT id FROM t WHERE id IN ({})", items.join(", "))
        };
        let report = analyze_sql(Dialect::Postgres, &list(101));
        assert!(count_rule(&report, "PERF.005") >= 1, "101 个元素越默认阈值");
        assert!(count_rule(&report, "PERF.005") >= 1, "150 个元素越默认阈值");
        let report = analyze_sql(Dialect::Postgres, &list(150));
        assert!(count_rule(&report, "PERF.005") >= 1);
        // 等于阈值放行（严格大于）
        passes(&[&list(100), &list(5)], "PERF.005");
        // 阈值覆盖后放行
        let mut options = AdvisoryOptions::default();
        options.perf_thresholds.insert(PerfThreshold::InList, 200);
        let report = analyze_opts(Dialect::Postgres, &list(150), None, &options).advisory;
        assert_eq!(count_rule(&report, "PERF.005"), 0, "阈值 200 时 150 不触发");
    }

    #[test]
    fn perf_006_negative_predicates() {
        hits(
            &[
                "SELECT id FROM t WHERE a NOT IN (1, 2)",
                "SELECT id FROM t WHERE a NOT LIKE 'x%'",
                "SELECT id FROM t WHERE a <> 5",
            ],
            "PERF.006",
        );
        passes(
            &[
                "SELECT id FROM t WHERE a = 5",
                "SELECT id FROM t WHERE a < 5",
            ],
            "PERF.006",
        );
    }

    fn perf_catalog() -> Catalog {
        catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "complete": true,
                    "tables": [
                        {
                            "name": "t",
                            "complete": true,
                            "columns": [
                                {"name": "id", "type": "integer", "nullable": false},
                                {"name": "name", "type": "varchar(50)"},
                                {"name": "price", "type": "numeric"}
                            ]
                        },
                        {
                            "name": "orders",
                            "complete": true,
                            "primary_key": ["id"],
                            "columns": [
                                {"name": "id", "type": "integer", "nullable": false},
                                {"name": "customer_id", "type": "integer"},
                                {"name": "created", "type": "timestamp"}
                            ],
                            "indexes_complete": true,
                            "indexes": [
                                {"name": "orders_pk", "unique": true,
                                 "key_parts": [{"kind": "column", "name": "id"}]}
                            ],
                            "foreign_keys": [{
                                "columns": ["customer_id"],
                                "ref_table": "users",
                                "ref_columns": ["id"]
                            }]
                        },
                        {
                            "name": "users",
                            "complete": true,
                            "columns": [
                                {"name": "id", "type": "integer", "nullable": false}
                            ],
                            "indexes_complete": true,
                            "indexes": [
                                {"name": "users_pk", "unique": true,
                                 "key_parts": [{"kind": "column", "name": "id"}]}
                            ]
                        },
                        {
                            "name": "a",
                            "complete": true,
                            "columns": [
                                {"name": "x", "type": "integer"},
                                {"name": "x2", "type": "date"},
                                {"name": "j", "type": "json"}
                            ]
                        },
                        {
                            "name": "b",
                            "complete": true,
                            "columns": [
                                {"name": "y", "type": "text"},
                                {"name": "y2", "type": "integer"}
                            ]
                        }
                    ]
                }]
            }"#,
        )
    }

    #[test]
    fn perf_008_type_family_mismatch_needs_catalog() {
        let catalog = perf_catalog();
        let sql_cases = [
            "SELECT * FROM t WHERE id = 'x'",
            "SELECT * FROM t WHERE name = 5",
            "SELECT * FROM t WHERE price = TRUE",
        ];
        for sql in sql_cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.008") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        // 同类型族不触发
        for sql in [
            "SELECT * FROM t WHERE id = 5",
            "SELECT * FROM t WHERE name = 'a'",
        ] {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert_eq!(count_rule(&report, "PERF.008"), 0, "{sql}");
        }
        // 目录缺失：不判 .008，逐条列 skipped（requires_catalog 由入口把关）
        let report = analyze_sql(Dialect::Postgres, "SELECT * FROM t WHERE id = 'x'");
        assert_eq!(count_rule(&report, "PERF.008"), 0);
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PERF.008" && s.missing == "catalog"));
    }

    /// 023：性能规则不得在语义解析判「列不存在」后，仍用私有折叠匹配读列类型。
    #[test]
    fn perf_008_column_lookup_uses_dialect_identifier_matching() {
        let catalog = crate::catalog::build_from_ddl("CREATE TABLE Foo (ID String)", "clickhouse")
            .expect("catalog built");
        let report = analyze_opts(
            Dialect::Clickhouse,
            "SELECT * FROM Foo WHERE id = 1",
            Some(&catalog),
            &AdvisoryOptions::default(),
        );
        assert_eq!(count_rule(&report.advisory, "PERF.008"), 0);
        assert!(report
            .advisory
            .skipped_rules
            .iter()
            .any(|skip| skip.rule == "PERF.008" && skip.missing == MISSING_COLUMNS));
    }

    #[test]
    fn perf_009_random_ordering() {
        hits(
            &[
                "SELECT id FROM t ORDER BY random()",
                "SELECT id FROM t ORDER BY random(), id",
                "SELECT id FROM t ORDER BY rand()",
            ],
            "PERF.009",
        );
        passes(
            &[
                "SELECT id FROM t ORDER BY id",
                "SELECT id FROM t ORDER BY created DESC",
            ],
            "PERF.009",
        );
    }

    #[test]
    fn perf_010_offset_threshold() {
        hits(
            &[
                "SELECT id FROM t ORDER BY id LIMIT 10 OFFSET 20000",
                "SELECT id FROM t ORDER BY id LIMIT 10 OFFSET 10001",
                "SELECT id FROM t LIMIT 10 OFFSET 99999",
            ],
            "PERF.010",
        );
        // 等于阈值放行（规格场景）
        passes(
            &[
                "SELECT id FROM t ORDER BY id LIMIT 10 OFFSET 10000",
                "SELECT id FROM t ORDER BY id LIMIT 10 OFFSET 10",
            ],
            "PERF.010",
        );
        // 覆盖阈值（规格场景：5001 对阈值 5000）
        let mut options = AdvisoryOptions::default();
        options.perf_thresholds.insert(PerfThreshold::Offset, 5000);
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT id FROM t LIMIT 10 OFFSET 5001",
            None,
            &options,
        )
        .advisory;
        let advisory = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.010")
            .expect("PERF.010");
        assert_eq!(
            advisory.params.get("offset").and_then(|v| v.as_i64()),
            Some(5001)
        );
        assert_eq!(
            advisory.params.get("threshold").and_then(|v| v.as_i64()),
            Some(5000)
        );
    }

    #[test]
    fn perf_011_limit_without_order_by() {
        hits(
            &[
                "SELECT id FROM t LIMIT 10",
                "SELECT id FROM t LIMIT 10 OFFSET 5",
                "SELECT id FROM t FETCH FIRST 3 ROWS ONLY",
            ],
            "PERF.011",
        );
        passes(
            &["SELECT id FROM t ORDER BY id LIMIT 10", "SELECT id FROM t"],
            "PERF.011",
        );
    }

    #[test]
    fn perf_012_dml_limit_dialect_gated() {
        let mysql_cases = [
            "DELETE FROM t LIMIT 5",
            "UPDATE t SET a = 1 LIMIT 5",
            "UPDATE t SET a = 1 WHERE b = 2 LIMIT 5",
        ];
        for sql in mysql_cases {
            let report = analyze_sql(Dialect::Mysql, sql);
            assert!(
                count_rule(&report, "PERF.012") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        // 不适用方言不触发（postgres 不解析该形态 → 无 PERF.012）
        for sql in mysql_cases {
            let report = analyze_sql(Dialect::Postgres, sql);
            assert_eq!(count_rule(&report, "PERF.012"), 0, "{sql}");
        }
        // 无 LIMIT 不触发
        passes(&["DELETE FROM t", "UPDATE t SET a = 1"], "PERF.012");
    }

    #[test]
    fn perf_013_mixed_join_styles() {
        hits(
            &[
                "SELECT * FROM a, b JOIN c ON c.x = b.x",
                "SELECT * FROM a, b, c JOIN d ON d.z = c.z",
                "SELECT * FROM a, b INNER JOIN c ON c.y = a.y",
            ],
            "PERF.013",
        );
        passes(
            &[
                "SELECT * FROM a, b WHERE a.x = b.x",
                "SELECT * FROM a JOIN b ON a.x = b.x",
            ],
            "PERF.013",
        );
    }

    #[test]
    fn perf_014_join_without_condition() {
        hits(
            &[
                "SELECT a.id FROM a CROSS JOIN b",
                "SELECT a.id FROM a JOIN b",
                "SELECT a.id FROM a LEFT JOIN b",
            ],
            "PERF.014",
        );
        passes(
            &[
                "SELECT a.id FROM a JOIN b ON a.x = b.x",
                "SELECT a.id FROM a JOIN b USING (x)",
            ],
            "PERF.014",
        );
    }

    #[test]
    fn perf_015_dedup_union() {
        hits(
            &[
                "SELECT a FROM t UNION SELECT a FROM u",
                "SELECT a FROM t UNION DISTINCT SELECT a FROM u",
                "SELECT a FROM t UNION SELECT a FROM u UNION SELECT a FROM v",
            ],
            "PERF.015",
        );
        passes(
            &[
                "SELECT a FROM t UNION ALL SELECT a FROM u",
                "SELECT a FROM t UNION ALL SELECT a FROM u UNION ALL SELECT a FROM v",
            ],
            "PERF.015",
        );
    }

    #[test]
    fn perf_016_redundant_distinct_single_table_only() {
        let catalog = perf_catalog();
        let cases = [
            "SELECT DISTINCT id FROM orders",
            "SELECT DISTINCT o.id FROM orders o",
            "SELECT DISTINCT id, created FROM orders",
        ];
        for sql in cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.016") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        // 规格场景：多表连接不用单表唯一键推断；键未覆盖不触发
        let passes_cases = [
            "SELECT DISTINCT u.id FROM users u JOIN orders o ON o.customer_id = u.id",
            "SELECT DISTINCT customer_id FROM orders",
        ];
        for sql in passes_cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert_eq!(count_rule(&report, "PERF.016"), 0, "{sql}");
        }
    }

    #[test]
    fn perf_017_count_column_null_semantics() {
        hits(
            &[
                "SELECT count(name) FROM t",
                "SELECT count(t.name) FROM t",
                "SELECT count(price + 1) FROM t",
            ],
            "PERF.017",
        );
        passes(
            &[
                "SELECT count(*) FROM t",
                "SELECT count(DISTINCT name) FROM t",
            ],
            "PERF.017",
        );
    }

    #[test]
    fn perf_018_is_null_index_from_complete_catalog() {
        let catalog = perf_catalog();
        let hits_cases = [
            "SELECT * FROM orders WHERE customer_id IS NULL",
            "SELECT * FROM orders WHERE customer_id IS NOT NULL",
        ];
        for sql in hits_cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(count_rule(&report, "PERF.018") >= 1, "{sql}");
        }
        // 规格场景：目录列出索引 → 不产生「IS NULL 不能用索引」的断言
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders WHERE id IS NULL",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.018"), 0);
        // 索引清单不完整：逐条跳过，不把未知当没有
        let incomplete = catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "tables": [{
                        "name": "t",
                        "complete": true,
                        "columns": [{"name": "a", "type": "integer"}]
                    }]
                }]
            }"#,
        );
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a IS NULL",
            Some(&incomplete),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.018"), 0);
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PERF.018" && s.missing == "indexes_complete"));
    }

    #[test]
    fn perf_019_in_with_null_three_valued_levels() {
        // 永不为真的两种形态按严重报（规格场景）
        let report = analyze_sql(Dialect::Postgres, "SELECT * FROM t WHERE id IN (NULL)");
        let a = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.019")
            .expect("IN (NULL)");
        assert_eq!(a.level, AdvisoryLevel::Error);
        assert_eq!(
            a.params.get("form").and_then(|v| v.as_str()),
            Some("never_true")
        );
        let report = analyze_sql(
            Dialect::Postgres,
            "SELECT * FROM t WHERE a NOT IN (1, NULL)",
        );
        let a = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.019")
            .expect("NOT IN (1, NULL)");
        assert_eq!(a.level, AdvisoryLevel::Error);
        // 正向 IN 多余 NULL 按提示报（规格场景：不得声称恒不为真）
        let report = analyze_sql(Dialect::Postgres, "SELECT * FROM t WHERE a IN (1, NULL)");
        let a = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.019")
            .expect("IN (1, NULL)");
        assert_eq!(a.level, AdvisoryLevel::Hint);
        assert!(!a.message.contains("never true"));
        // 放行：无 NULL 字面量
        passes(
            &[
                "SELECT * FROM t WHERE a IN (1, 2)",
                "SELECT * FROM t WHERE a NOT IN (1, 2)",
            ],
            "PERF.019",
        );
    }

    #[test]
    fn perf_020_subquery_depth_threshold() {
        hits(
            &[
                "SELECT (SELECT (SELECT (SELECT 1)))",
                "SELECT (SELECT (SELECT (SELECT (SELECT 1))))",
                "SELECT 1 WHERE EXISTS (SELECT 1 WHERE EXISTS (SELECT 1 WHERE EXISTS (SELECT 1)))",
            ],
            "PERF.020",
        );
        passes(
            &["SELECT (SELECT (SELECT 1))", "SELECT (SELECT 1)"],
            "PERF.020",
        );
    }

    #[test]
    fn perf_021_correlated_subquery_in_projection() {
        hits(
            &[
                "SELECT (SELECT count(*) FROM u WHERE u.t = o.t) FROM o",
                "SELECT (SELECT 1 FROM v WHERE v.a = t.b) FROM t",
                "SELECT (SELECT max(x) FROM m WHERE m.k = w.k) FROM w",
                r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "Foo".id = inner_t.id) FROM t AS "Foo""#,
            ],
            "PERF.021",
        );
        passes(
            &[
                "SELECT (SELECT 1 FROM v) FROM t",
                "SELECT 1 FROM t WHERE EXISTS (SELECT 1 FROM v WHERE v.a = t.b)",
                r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "foo".id = inner_t.id) FROM t AS "Foo""#,
            ],
            "PERF.021",
        );
        let sqlite = analyze_sql(
            Dialect::Sqlite,
            r#"SELECT (SELECT 1 FROM u AS inner_t WHERE "foo".id = inner_t.id) FROM t AS "Foo""#,
        );
        assert_eq!(count_rule(&sqlite, "PERF.021"), 1);
    }

    #[test]
    fn perf_022_or_of_multi_column_equality() {
        hits(
            &[
                "SELECT id FROM t WHERE a = 1 OR b = 2",
                "SELECT id FROM t WHERE a = 1 OR b = 2 OR c = 3",
                "SELECT id FROM t WHERE (a = 1 OR b = 2) AND c = 3",
            ],
            "PERF.022",
        );
        passes(
            &[
                "SELECT id FROM t WHERE a = 1 OR a = 2",
                "SELECT id FROM t WHERE a < 1 OR b < 2",
            ],
            "PERF.022",
        );
    }

    #[test]
    fn perf_023_join_key_index_needs_complete_catalog() {
        let catalog = perf_catalog();
        // 规格场景：完整目录确认没有连接键索引 → 命中（orders.customer_id 无前导索引）
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders o JOIN users u ON o.customer_id = u.id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert!(
            count_rule(&report, "PERF.023") >= 1,
            "{:?}",
            codes_of(&report)
        );
        // 规格场景：完整目录列出连接键索引 → 不指称缺索引
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders o JOIN users u ON o.id = u.id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.023"), 0);
        // 目录未声明索引完整性 → skipped 列明 indexes_complete
        let incomplete = catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "tables": [
                        {"name": "orders", "complete": true,
                         "columns": [{"name": "id", "type": "integer"}]},
                        {"name": "users", "complete": true,
                         "columns": [{"name": "id", "type": "integer"}]}
                    ]
                }]
            }"#,
        );
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders o JOIN users u ON o.id = u.id",
            Some(&incomplete),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.023"), 0);
        assert!(report
            .skipped_rules
            .iter()
            .any(|s| s.rule == "PERF.023" && s.missing == "indexes_complete"));
    }

    #[test]
    fn perf_024_having_non_aggregate_branch() {
        hits(
            &[
                "SELECT dept, count(*) FROM emp GROUP BY dept HAVING dept = 'x' AND count(*) > 1",
                "SELECT dept, count(*) FROM emp GROUP BY dept HAVING dept = 'x'",
                "SELECT dept, count(*) FROM emp GROUP BY dept HAVING dept = 'x' AND name = 'y'",
            ],
            "PERF.024",
        );
        passes(
            &[
                "SELECT dept, count(*) FROM emp GROUP BY dept HAVING count(*) > 1",
                "SELECT dept FROM emp WHERE dept = 'x' GROUP BY dept HAVING count(*) > 1",
            ],
            "PERF.024",
        );
    }

    #[test]
    fn perf_025_window_without_partition() {
        hits(
            &[
                "SELECT sum(x) OVER () FROM t",
                "SELECT row_number() OVER (ORDER BY id) FROM t",
                "SELECT avg(v) OVER (ORDER BY d) FROM t",
            ],
            "PERF.025",
        );
        passes(
            &[
                "SELECT sum(x) OVER (PARTITION BY d) FROM t",
                "SELECT sum(x) OVER w FROM t WINDOW w AS (PARTITION BY d)",
            ],
            "PERF.025",
        );
    }

    #[test]
    fn perf_026_provable_constant_conditions() {
        hits(
            &[
                "SELECT id FROM t WHERE 1 = 1",
                "SELECT id FROM t WHERE 1 = 0",
                "SELECT id FROM t WHERE TRUE",
            ],
            "PERF.026",
        );
        passes(
            &[
                "SELECT id FROM t WHERE a = 1",
                "SELECT id FROM t WHERE 1 = a",
            ],
            "PERF.026",
        );
    }

    #[test]
    fn perf_027_insert_without_column_list() {
        hits(
            &[
                "INSERT INTO t VALUES (1)",
                "INSERT INTO t VALUES (1), (2)",
                "INSERT INTO t SELECT * FROM u",
            ],
            "PERF.027",
        );
        passes(
            &[
                "INSERT INTO t (a) VALUES (1)",
                "INSERT INTO t (a, b) SELECT a, b FROM u",
            ],
            "PERF.027",
        );
    }

    #[test]
    fn perf_028_dialect_upsert_forms() {
        for (dialect, sql) in [
            (
                Dialect::Mysql,
                "INSERT INTO t (a) VALUES (1) ON DUPLICATE KEY UPDATE a = 1",
            ),
            (
                Dialect::Postgres,
                "INSERT INTO t (a) VALUES (1) ON CONFLICT DO NOTHING",
            ),
            (Dialect::Mysql, "REPLACE INTO t (a) VALUES (1)"),
            // 杀 adapt.rs:839:9（write_audit 缺 Statement::Merge 臂）：缺臂后
            // MERGE 根的 upsert_form 为 None，PERF.028 对 MERGE 失明
            (
                Dialect::Postgres,
                "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a",
            ),
        ] {
            let report = analyze_sql(dialect, sql);
            assert!(
                count_rule(&report, "PERF.028") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        passes(
            &[
                "INSERT INTO t (a) VALUES (1)",
                "INSERT INTO t (a) VALUES (1), (2)",
            ],
            "PERF.028",
        );
    }

    #[test]
    fn perf_029_unbounded_sort() {
        hits(
            &[
                "SELECT id FROM t ORDER BY id",
                "SELECT id FROM t ORDER BY id, name",
                "SELECT id FROM t WHERE x = 1 ORDER BY created",
            ],
            "PERF.029",
        );
        passes(
            &[
                "SELECT id FROM t ORDER BY id LIMIT 5",
                "SELECT id FROM t LIMIT 5",
            ],
            "PERF.029",
        );
    }

    #[test]
    fn perf_030_distinct_with_order_by() {
        hits(
            &[
                "SELECT DISTINCT dept FROM emp ORDER BY dept",
                "SELECT DISTINCT dept FROM emp ORDER BY dept LIMIT 3",
                "SELECT * FROM (SELECT DISTINCT a FROM t ORDER BY a) d",
            ],
            "PERF.030",
        );
        passes(
            &[
                "SELECT DISTINCT dept FROM emp",
                "SELECT dept FROM emp ORDER BY dept",
            ],
            "PERF.030",
        );
    }

    #[test]
    fn perf_031_join_type_family_mismatch() {
        let catalog = perf_catalog();
        let hits_cases = [
            "SELECT * FROM a JOIN b ON a.x = b.y",
            "SELECT * FROM a JOIN b ON a.x2 = b.y2",
            "SELECT * FROM a LEFT JOIN b ON a.x = b.y",
        ];
        for sql in hits_cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.031") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        passes(
            &[
                "SELECT * FROM a JOIN b ON a.x = b.y2",
                "SELECT * FROM a JOIN b ON a.j = b.y",
            ],
            "PERF.031",
        );
    }

    #[test]
    fn perf_032_complexity_score_threshold() {
        // 复杂查询（7 层嵌套子查询：分数 = 1 + 2×6 + 深度÷2 ≈ 19 > 15）
        let mut sql = "SELECT ".to_string();
        for _ in 0..6 {
            sql.push_str("(SELECT ");
        }
        sql.push('1');
        for _ in 0..6 {
            sql.push(')');
        }
        let report = analyze_sql(Dialect::Postgres, &sql);
        assert!(
            count_rule(&report, "PERF.032") >= 1,
            "{:?}",
            codes_of(&report)
        );
        // 简单查询与阈值上调后不触发
        passes(&["SELECT id FROM t WHERE x = 1"], "PERF.032");
        let mut options = AdvisoryOptions::default();
        options
            .perf_thresholds
            .insert(PerfThreshold::ComplexityScore, 1000);
        let report = analyze_opts(Dialect::Postgres, &sql, None, &options).advisory;
        assert_eq!(count_rule(&report, "PERF.032"), 0);
    }

    #[test]
    fn perf_033_pagination_sort_key_uniqueness() {
        let catalog = perf_catalog();
        let hits_cases = [
            "SELECT id FROM orders WHERE customer_id = 1 ORDER BY created LIMIT 10",
            "SELECT id FROM orders ORDER BY created LIMIT 10 OFFSET 5",
        ];
        for sql in hits_cases {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.033") >= 1,
                "{sql}（{:?}）",
                codes_of(&report)
            );
        }
        // 主键覆盖排序键：可证明唯一 → 放行
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT id FROM orders ORDER BY id LIMIT 10",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.033"), 0);
    }

    #[test]
    fn perf_034_joined_table_used_only_in_join() {
        hits(
            &[
                "SELECT o.id FROM orders o JOIN users u ON o.uid = u.id",
                "SELECT count(*) FROM a JOIN b ON a.x = b.x",
                "SELECT a.id FROM a JOIN b ON a.x = b.x JOIN c ON b.y = c.y",
            ],
            "PERF.034",
        );
        passes(
            &[
                "SELECT a.x, b.name FROM a JOIN b ON a.x = b.x",
                "SELECT * FROM a JOIN b ON a.x = b.x",
            ],
            "PERF.034",
        );
    }

    #[test]
    fn perf_035_row_lock_clauses() {
        hits(
            &["SELECT id FROM t FOR UPDATE", "SELECT id FROM t FOR SHARE"],
            "PERF.035",
        );
        // SQL Server 的锁提示走方言包事实（pack.lock_hints）
        let report = analyze_sql(Dialect::Mssql, "SELECT * FROM t WITH (UPDLOCK)");
        assert!(
            count_rule(&report, "PERF.035") >= 1,
            "{:?}",
            codes_of(&report)
        );
        passes(
            &["SELECT id FROM t", "SELECT id FROM t WHERE x = 1"],
            "PERF.035",
        );
    }

    #[test]
    fn perf_036_multirow_insert_threshold() {
        let values = |n: usize| {
            let rows: Vec<String> = (1..=n).map(|i| format!("({i})")).collect();
            format!("INSERT INTO t (a) VALUES {}", rows.join(", "))
        };
        let report = analyze_sql(Dialect::Postgres, &values(1001));
        assert!(count_rule(&report, "PERF.036") >= 1);
        let report = analyze_sql(Dialect::Postgres, &values(2000));
        assert!(count_rule(&report, "PERF.036") >= 1);
        // 等于阈值放行
        passes(&[&values(1000), &values(10)], "PERF.036");
    }

    #[test]
    fn perf_037_duplicate_subqueries() {
        hits(
            &[
                "SELECT (SELECT 1 FROM a), (SELECT 1 FROM a) FROM b",
                "SELECT (SELECT 1 FROM a), (SELECT 1 FROM a), (SELECT 1 FROM a) FROM b",
                "SELECT id FROM t WHERE x = (SELECT max(y) FROM u) AND z = (SELECT max(y) FROM u)",
            ],
            "PERF.037",
        );
        passes(
            &[
                "SELECT (SELECT 1 FROM a), (SELECT 2 FROM b) FROM c",
                "SELECT (SELECT 1 FROM a) FROM b",
            ],
            "PERF.037",
        );
    }

    #[test]
    fn perf_038_base_table_count_threshold() {
        let many: Vec<String> = (0..11).map(|i| format!("t{i}")).collect();
        let sql = format!("SELECT * FROM {} WHERE 1 = 1", many.join(", "));
        let report = analyze_sql(Dialect::Postgres, &sql);
        assert!(count_rule(&report, "PERF.038") >= 1);
        // 等于阈值放行
        let ten: Vec<String> = (0..10).map(|i| format!("t{i}")).collect();
        let sql = format!("SELECT * FROM {} WHERE 1 = 1", ten.join(", "));
        let report = analyze_sql(Dialect::Postgres, &sql);
        assert_eq!(count_rule(&report, "PERF.038"), 0);
        passes(
            &["SELECT * FROM a, b WHERE 1 = 1", "SELECT * FROM a"],
            "PERF.038",
        );
    }

    #[test]
    fn perf_039_outermost_select_without_where() {
        hits(
            &[
                "SELECT id FROM users",
                "SELECT DISTINCT a FROM t",
                "WITH c AS (SELECT 1) SELECT * FROM c",
            ],
            "PERF.039",
        );
        passes(
            &["SELECT id FROM users WHERE id > 0", "SELECT 1"],
            "PERF.039",
        );
    }

    #[test]
    fn perf_040_write_without_where() {
        hits(
            &[
                "UPDATE users SET active = 0",
                "DELETE FROM users",
                "DELETE FROM users RETURNING id",
            ],
            "PERF.040",
        );
        passes(
            &[
                "UPDATE users SET active = 0 WHERE id = 1",
                "DELETE FROM users WHERE id = 1",
            ],
            "PERF.040",
        );
        // 规格场景：编号兼容——不把这些语义错报为 PERF.001/.002
        let report = analyze_sql(Dialect::Postgres, "UPDATE users SET active = 0");
        let codes = codes_of(&report);
        assert!(codes.contains(&"PERF.040"));
        assert!(!codes.contains(&"PERF.002"));
    }

    /// 墨斗规则映射：编号相似但语义不同的规则不互相替代（advisory-packs 场景）。
    #[test]
    fn compat_no_where_forms_map_to_new_codes() {
        let report = analyze_sql(Dialect::Postgres, "SELECT id FROM users");
        let codes = codes_of(&report);
        assert!(codes.contains(&"PERF.039"));
        assert!(
            !codes.contains(&"PERF.001"),
            "SELECT 无 WHERE 不得报为星号规则"
        );
        let report = analyze_sql(
            Dialect::Postgres,
            "SELECT name FROM users WHERE name LIKE '%x' AND lower(email) = 'x'",
        );
        let codes = codes_of(&report);
        assert!(codes.contains(&"PERF.003") && codes.contains(&"PERF.004"));
    }

    /// 目录/审核选项不变时输出逐字节稳定；排序为语句 → 规则 → 位置。
    #[test]
    fn deterministic_order_and_bytes() {
        let sql = "SELECT * FROM t WHERE a LIKE '%x' AND id IN (1, NULL)";
        let a = analyze_sql(Dialect::Postgres, sql);
        let b = analyze_sql(Dialect::Postgres, sql);
        let text_a = serde_json::to_string(&a).expect("serialize");
        let text_b = serde_json::to_string(&b).expect("serialize");
        assert_eq!(text_a, text_b);
        let rules: Vec<&'static str> = a.advisories.iter().map(|x| x.rule).collect();
        let mut sorted = rules.clone();
        sorted.sort();
        assert_eq!(rules, sorted, "同语句内规则编号升序：{rules:?}");
    }

    /// 多行与 UTF-8 输入的位置换算（017 任务 3.2）。
    #[test]
    fn location_survives_multibyte_and_newlines() {
        let sql = "-- 中文注释\nSELECT name FROM users WHERE name LIKE '%x'";
        let report = analyze_sql(Dialect::Postgres, sql);
        let advisory = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.003")
            .expect("PERF.003");
        let span = advisory.location.expect("可信位置");
        assert_eq!(span.start.line, 2);
        // 「name LIKE」目标列的字符位置换算为字节偏移（注释里的多字节字符已被计入）
        let expected = sql.find("name LIKE").expect("anchor");
        assert_eq!(span.start.offset, expected);
    }

    /// 取不到可信位置时省略，不伪造偏移 0。
    #[test]
    fn missing_location_is_omitted() {
        let report = analyze_sql(Dialect::Postgres, "SELECT id FROM t WHERE 1 = 0");
        let advisory = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.026")
            .expect("PERF.026");
        // 谓词 span 可取时带位置；这里验证序列化里没有假 0 位置
        if let Some(span) = advisory.location {
            assert!(span.start.offset > 0);
        }
        let report = analyze_sql(Dialect::Postgres, "SELECT id FROM t LIMIT 10");
        let advisory = report
            .advisories
            .iter()
            .find(|a| a.rule == "PERF.011")
            .expect("PERF.011");
        assert_eq!(
            advisory.location, None,
            "块级规则未定位到具体结构时不给假位置"
        );
    }

    /// 阈值枚举的序列化契约：未知键与负数被拒绝（017 D4）。
    #[test]
    fn threshold_deserialization_rejects_unknown_and_negative() {
        let ok: AdvisoryOptions =
            serde_json::from_str(r#"{"perf_thresholds": {"PERF.005": 200}}"#).expect("ok");
        assert_eq!(ok.perf_threshold(PerfThreshold::InList), 200);
        assert!(
            serde_json::from_str::<AdvisoryOptions>(r#"{"perf_thresholds": {"PERF.007": 200}}"#)
                .is_err(),
            "未知编号不可表达"
        );
        assert!(
            serde_json::from_str::<AdvisoryOptions>(r#"{"perf_thresholds": {"PERF.005": -1}}"#)
                .is_err(),
            "负数被拒绝"
        );
    }

    /// 注册表契约：217 条、编号唯一、PERF 输出编号 39 个（017 §1）。
    #[test]
    fn registry_counts_match_contract() {
        let rules = crate::advisory::builtin_rules();
        assert_eq!(rules.len(), 217, "总内置规则数");
        let mut ids: Vec<&str> = rules.iter().map(|r| r.id).collect();
        ids.sort();
        let unique = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), unique, "编号唯一");
        let perf: Vec<&str> = rules
            .iter()
            .filter(|r| r.pack == crate::advisory::RulePack::Perf)
            .map(|r| r.id)
            .collect();
        assert_eq!(perf.len(), 39, "PERF 输出编号数");
        assert!(!perf.contains(&"PERF.007"), ".007 已并入 .004");
        for code in [
            "PERF.001", "PERF.002", "PERF.003", "PERF.004", "PERF.039", "PERF.040",
        ] {
            assert!(perf.contains(&code), "{code} 在注册表");
        }
    }

    /// 弱性能代理的默认级别不高于 Warning（017 D6）。
    #[test]
    fn weak_proxies_not_above_warning() {
        let rules = crate::advisory::builtin_rules();
        for id in [
            "PERF.005", "PERF.006", "PERF.015", "PERF.020", "PERF.021", "PERF.022", "PERF.025",
            "PERF.029", "PERF.032", "PERF.036", "PERF.037", "PERF.038",
        ] {
            let meta = rules.iter().find(|r| r.id == id).expect(id);
            assert!(
                meta.default_level != AdvisoryLevel::Error,
                "{id} 默认级别不得高于 Warning"
            );
        }
    }

    // ── 变异测试补漏（夜批 2026-12-20）───────────────────────────────
    // B 类等价变异（793:13 / 794:13 from_items 防御守卫、1937:29 canonical
    // 非空防御守卫）登记于 docs/mutation-baseline.md，不写测试。

    /// PERF.033 唯一性证明专用目录：orders 主键 id；created 非空且带非唯一
    /// 索引；customer_id 唯一索引（可空性由参数切换，构造两态 fixture）。
    fn orders_unique_catalog(customer_id_nullable: bool) -> Catalog {
        catalog_from(&format!(
            r#"{{
                "version": 1,
                "default_schema": "public",
                "schemas": [{{
                    "name": "public",
                    "complete": true,
                    "tables": [{{
                        "name": "orders",
                        "complete": true,
                        "primary_key": ["id"],
                        "columns": [
                            {{"name": "id", "type": "integer", "nullable": false}},
                            {{"name": "customer_id", "type": "integer", "nullable": {customer_id_nullable}}},
                            {{"name": "created", "type": "timestamp", "nullable": false}}
                        ],
                        "indexes_complete": true,
                        "indexes": [
                            {{"name": "orders_pk", "unique": true,
                             "key_parts": [{{"kind": "column", "name": "id"}}]}},
                            {{"name": "orders_created_idx", "unique": false,
                             "key_parts": [{{"kind": "column", "name": "created"}}]}},
                            {{"name": "orders_customer_idx", "unique": true,
                             "key_parts": [{{"kind": "column", "name": "customer_id"}}]}}
                        ]
                    }}]
                }}]
            }}"#
        ))
    }

    /// type_family bool 臂专用目录：同一张表同时给 "bool" 与 "boolean" 两种
    /// 类型拼写，整臂删除与任一拼写相关的变异都杀得死。
    fn boolean_family_catalog() -> Catalog {
        catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "complete": true,
                    "tables": [{
                        "name": "tf",
                        "complete": true,
                        "columns": [
                            {"name": "id", "type": "integer", "nullable": false},
                            {"name": "flag_b", "type": "bool", "nullable": false},
                            {"name": "flag_bool", "type": "boolean", "nullable": false}
                        ]
                    }]
                }]
            }"#,
        )
    }

    /// skip_once 场景目录：ghost 表不在目录（columns_complete 原因）；
    /// orders/users 声明完整但不带 indexes_complete（缺省假 → indexes_complete
    /// 原因在同一次分析里多次触发、只许登记一次）。
    fn ghost_join_catalog() -> Catalog {
        catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "complete": true,
                    "tables": [
                        {"name": "orders", "complete": true, "columns": [
                            {"name": "id", "type": "integer", "nullable": false},
                            {"name": "customer_id", "type": "integer"}
                        ]},
                        {"name": "users", "complete": true, "columns": [
                            {"name": "id", "type": "integer", "nullable": false}
                        ]}
                    ]
                }]
            }"#,
        )
    }

    /// rule_023 去重场景目录：orders 两条外键（customer_id/region_id）都没有
    /// 前导索引；users/regions 主键在 id（连接另一侧有前导索引，不计入）。
    fn double_fk_catalog() -> Catalog {
        catalog_from(
            r#"{
                "version": 1,
                "default_schema": "public",
                "schemas": [{
                    "name": "public",
                    "complete": true,
                    "tables": [
                        {
                            "name": "orders",
                            "complete": true,
                            "primary_key": ["id"],
                            "columns": [
                                {"name": "id", "type": "integer", "nullable": false},
                                {"name": "customer_id", "type": "integer"},
                                {"name": "region_id", "type": "integer"}
                            ],
                            "indexes_complete": true,
                            "indexes": [
                                {"name": "orders_pk", "unique": true,
                                 "key_parts": [{"kind": "column", "name": "id"}]}
                            ],
                            "foreign_keys": [
                                {"columns": ["customer_id"], "ref_table": "users", "ref_columns": ["id"]},
                                {"columns": ["region_id"], "ref_table": "regions", "ref_columns": ["id"]}
                            ]
                        },
                        {
                            "name": "users",
                            "complete": true,
                            "primary_key": ["id"],
                            "columns": [{"name": "id", "type": "integer", "nullable": false}],
                            "indexes_complete": true,
                            "indexes": [
                                {"name": "users_pk", "unique": true,
                                 "key_parts": [{"kind": "column", "name": "id"}]}
                            ]
                        },
                        {
                            "name": "regions",
                            "complete": true,
                            "primary_key": ["id"],
                            "columns": [{"name": "id", "type": "integer", "nullable": false}],
                            "indexes_complete": true,
                            "indexes": [
                                {"name": "regions_pk", "unique": true,
                                 "key_parts": [{"kind": "column", "name": "id"}]}
                            ]
                        }
                    ]
                }]
            }"#,
        )
    }

    /// 杀 16 条 provable_comparison 变异体：现有 perf_026 只断言命中数 ≥1，
    /// 方向翻转型变异（==→!= 等）命中数不变故存活；本测试逐条断言
    /// params.value 的 always_true / always_false 方向（每个算子一真一假两极）。
    #[test]
    fn perf_026_comparison_operator_truth_matrix() {
        let truth = [
            // 整数算子：每个算子一真一假两极
            ("SELECT id FROM t WHERE 1 < 2", "always_true"),
            ("SELECT id FROM t WHERE 2 < 1", "always_false"),
            ("SELECT id FROM t WHERE 2 > 1", "always_true"),
            ("SELECT id FROM t WHERE 1 > 1", "always_false"),
            ("SELECT id FROM t WHERE 1 <= 1", "always_true"),
            ("SELECT id FROM t WHERE 2 <= 1", "always_false"),
            ("SELECT id FROM t WHERE 1 >= 1", "always_true"),
            ("SELECT id FROM t WHERE 2 >= 3", "always_false"),
            ("SELECT id FROM t WHERE 1 <> 2", "always_true"),
            ("SELECT id FROM t WHERE 1 <> 1", "always_false"),
            ("SELECT id FROM t WHERE 1 = 1", "always_true"),
            ("SELECT id FROM t WHERE 1 = 2", "always_false"),
            // 字符串：只有 = 与 <>
            ("SELECT id FROM t WHERE 'a' = 'a'", "always_true"),
            ("SELECT id FROM t WHERE 'a' = 'b'", "always_false"),
            ("SELECT id FROM t WHERE 'a' <> 'b'", "always_true"),
            ("SELECT id FROM t WHERE 'a' <> 'a'", "always_false"),
            // 布尔：只有 = 与 <>
            ("SELECT id FROM t WHERE TRUE = TRUE", "always_true"),
            ("SELECT id FROM t WHERE TRUE = FALSE", "always_false"),
            ("SELECT id FROM t WHERE TRUE <> FALSE", "always_true"),
            ("SELECT id FROM t WHERE TRUE <> TRUE", "always_false"),
        ];
        for (sql, expected) in truth {
            let report = analyze_sql(Dialect::Postgres, sql);
            let advisory = report
                .advisories
                .iter()
                .find(|a| a.rule == "PERF.026")
                .unwrap_or_else(|| panic!("{sql} 未命中 PERF.026（实际 {:?}）", codes_of(&report)));
            assert_eq!(
                advisory.params.get("value").and_then(|v| v.as_str()),
                Some(expected),
                "{sql} 方向断言失败"
            );
        }
    }

    /// 杀 3 条 proven_unique 变异体：① 1785:12 删 `!`（非唯一索引被误证唯一）；
    /// ② 1803:38 guard→true（非空列被判可空 → 证明失效误报）；③ 1803:38
    /// guard→false（可空列被判非空 → 误证唯一不报）。
    #[test]
    fn perf_033_proven_unique_index_matrix() {
        // ① 非唯一索引不构成唯一证明
        let catalog = orders_unique_catalog(true);
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT id FROM orders ORDER BY created LIMIT 10",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert!(
            count_rule(&report, "PERF.033") >= 1,
            "非唯一索引排序键应报 PERF.033（实际 {:?}）",
            codes_of(&report)
        );

        // ② 全列非空的唯一索引覆盖排序键 → 可证明唯一，放行
        let catalog = orders_unique_catalog(false);
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT id FROM orders ORDER BY customer_id LIMIT 10",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(
            count_rule(&report, "PERF.033"),
            0,
            "非空唯一索引应证明唯一（实际 {:?}）",
            codes_of(&report)
        );

        // ③ 可空列的唯一索引证明不了唯一 → 报
        let catalog = orders_unique_catalog(true);
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT id FROM orders ORDER BY customer_id LIMIT 10",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert!(
            count_rule(&report, "PERF.033") >= 1,
            "可空唯一索引证明不了唯一（实际 {:?}）",
            codes_of(&report)
        );
    }

    /// 杀 131:46 skip_once 去重 `==`→`!=`：同一次分析里同一规则同一原因恰登记
    /// 一次；不同原因各自登记。
    #[test]
    fn perf_023_skip_once_lists_each_missing_reason_once() {
        let catalog = ghost_join_catalog();
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM ghost g JOIN orders o ON g.id = o.id JOIN users u ON u.id = o.id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        let p23: Vec<_> = report
            .skipped_rules
            .iter()
            .filter(|s| s.rule == "PERF.023")
            .collect();
        assert_eq!(
            p23.len(),
            2,
            "PERF.023 的 skipped 恰两条（实际 {:?}）",
            report.skipped_rules
        );
        assert_eq!(
            p23.iter().filter(|s| s.missing == MISSING_COLUMNS).count(),
            1,
            "columns_complete 原因恰一次"
        );
        assert_eq!(
            p23.iter().filter(|s| s.missing == MISSING_INDEXES).count(),
            1,
            "indexes_complete 原因恰一次（重复即 skip_once 去重失效）"
        );
    }

    /// 杀 508:13 字面量在左臂删除：`WHERE 5 = name` 归不了列 → 不报 PERF.008；
    /// 现有 perf_008 全是列在左。同族放行对照：`5 = id` 不报。
    #[test]
    fn perf_008_literal_on_left_side_hits_too() {
        let catalog = perf_catalog();
        for sql in [
            "SELECT * FROM t WHERE 5 = name",
            "SELECT * FROM t WHERE 'x' = id",
        ] {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.008") >= 1,
                "{sql}（实际 {:?}）",
                codes_of(&report)
            );
        }
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM t WHERE 5 = id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(count_rule(&report, "PERF.008"), 0, "同族不报");
    }

    /// 杀 224:9 type_family bool 臂删除：现有 perf_008 用 `price = TRUE`（bool
    /// 字面量对 numeric 列），不经过该臂。两种类型拼写都覆盖；`= TRUE` 同族放行。
    #[test]
    fn perf_008_boolean_column_family_branch() {
        let catalog = boolean_family_catalog();
        for sql in [
            "SELECT * FROM tf WHERE flag_b = 1",
            "SELECT * FROM tf WHERE flag_bool = 1",
        ] {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert!(
                count_rule(&report, "PERF.008") >= 1,
                "{sql} 应判类型族不匹配（实际 {:?}）",
                codes_of(&report)
            );
        }
        for sql in [
            "SELECT * FROM tf WHERE flag_b = TRUE",
            "SELECT * FROM tf WHERE flag_bool = TRUE",
        ] {
            let report = analyze_opts(
                Dialect::Postgres,
                sql,
                Some(&catalog),
                &AdvisoryOptions::default(),
            )
            .advisory;
            assert_eq!(count_rule(&report, "PERF.008"), 0, "{sql} 同族不报");
        }
    }

    /// 杀 795:13 `|| shape.group_by` → `&&`：GROUP BY 门户失效，DISTINCT +
    /// GROUP BY 进入单表唯一键推断 → 误报 PERF.016。
    #[test]
    fn perf_016_distinct_with_group_by_never_inferred() {
        let catalog = perf_catalog();
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT DISTINCT id FROM orders GROUP BY id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(
            count_rule(&report, "PERF.016"),
            0,
            "GROUP BY 不得参与单表唯一性推断（实际 {:?}）",
            codes_of(&report)
        );
    }

    /// 杀 877:17 星号臂删除：`DISTINCT *, id` 的星号不进投影集合 → 只剩 id
    /// 覆盖主键 → 误报。注意 `SELECT DISTINCT *` 杀不死它（空投影 covers_pk
    /// 恒假与正确行为同向）。
    #[test]
    fn perf_016_wildcard_projection_blocks_inference() {
        let catalog = perf_catalog();
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT DISTINCT *, id FROM orders",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(
            count_rule(&report, "PERF.016"),
            0,
            "星号在场看不出列集合，不得推断（实际 {:?}）",
            codes_of(&report)
        );
    }

    /// 杀（待单点验证）1299:31 FK 分支去重 `&&`→`||`：两条无前导索引外键各报
    /// 一次共 2 条；同列以连接列身份报过后，外键身份不重复报。若该变异体在本
    /// 测试下存活（FK 分支与连接分支共享 resolve_table/leading_index_on 门，
    /// `||` 只会多跳过已报过的键），改判 B 等价登记，不硬凑场景。
    #[test]
    fn perf_023_fk_and_join_identity_reported_once() {
        let catalog = double_fk_catalog();
        let report = analyze_opts(
            Dialect::Postgres,
            "SELECT * FROM orders o JOIN users u ON o.customer_id = u.id \
             JOIN regions r ON o.region_id = r.id",
            Some(&catalog),
            &AdvisoryOptions::default(),
        )
        .advisory;
        assert_eq!(
            count_rule(&report, "PERF.023"),
            2,
            "两条无前导索引外键各报一次（实际 {:?}）",
            codes_of(&report)
        );
        let fk_dupes = report
            .advisories
            .iter()
            .filter(|a| a.rule == "PERF.023" && a.message.contains("Foreign key column"))
            .count();
        assert_eq!(fk_dupes, 0, "外键身份不得与连接列身份重复报");
    }
}
