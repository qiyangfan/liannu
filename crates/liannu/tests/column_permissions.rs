//! 列级权限（006 ADR-0036）与执行限额的规格场景回放：column-permissions /
//! execution-limits / guard-cli 三份主规格的每个场景一条用例（红线 9：先写
//! 失败用例再实现——本文件先于实现入库）。

use liannu::catalog::{Catalog, Column, Schema, Table};
use liannu::{
    Code, ColumnActionDoc, ColumnRuleDoc, ColumnSelectorDoc, Guarded, MaskTemplateDoc, Policy,
    PolicyDoc, RowFilter, Verdict,
};

fn column(name: &str, tags: &[&str]) -> Column {
    Column {
        name: name.to_string(),
        r#type: Some("text".to_string()),
        nullable: true,
        tags: tags.iter().map(|t| t.to_string()).collect(),
        comment: None,
    }
}

/// members(id, name, phone, ssn)：phone/ssn 带 pii 标签的完整目录。
fn members_catalog() -> Catalog {
    Catalog {
        version: 1,
        dialect: Some("postgres".to_string()),
        case_sensitive: false,
        default_schema: None,
        search_path: vec!["public".to_string()],
        schemas: vec![Schema {
            name: "public".to_string(),
            complete: true,
            tables: vec![Table {
                name: "members".to_string(),
                complete: true,
                tags: Vec::new(),
                primary_key: None,
                foreign_keys: Vec::new(),
                columns: vec![
                    column("id", &[]),
                    column("name", &[]),
                    column("phone", &["pii"]),
                    column("ssn", &["pii"]),
                ],
                comment: None,
                indexes: Vec::new(),
                indexes_complete: false,
            }],
        }],
    }
}

fn rule(select: ColumnSelectorDoc, action: ColumnActionDoc) -> ColumnRuleDoc {
    ColumnRuleDoc { select, action }
}

fn deny_tag(tag: &str) -> ColumnRuleDoc {
    rule(
        ColumnSelectorDoc::Tag {
            tag: tag.to_string(),
        },
        ColumnActionDoc::Deny,
    )
}

fn policy_with(rules: Vec<ColumnRuleDoc>) -> Policy {
    let doc = PolicyDoc {
        column_rules: rules,
        ..PolicyDoc::default()
    };
    Policy::new(doc, liannu::Dialect::Postgres).expect("policy")
}

fn catalog() -> Catalog {
    members_catalog()
}

fn engine() -> liannu::Engine {
    liannu::Engine::new(liannu::Dialect::Postgres, liannu::EngineOptions::default())
        .expect("engine")
}

fn filter() -> RowFilter {
    RowFilter::Eq {
        column: "id".to_string(),
    }
}

/// guard + 目录；Result 已解包。
fn guard(sql: &str, policy: &Policy) -> Guarded {
    engine()
        .guard_with_catalog(sql, policy, &filter(), Some(&catalog()))
        .expect("guard call")
}

fn denied(report: &liannu::Report) -> &liannu::Finding {
    report
        .findings
        .iter()
        .find(|f| f.code == Code::ColumnDenied)
        .unwrap_or_else(|| panic!("expected COLUMN_DENIED: {}", report.to_canonical_json()))
}

// ---- 拒绝：这一列不能出现（column-permissions 规格）----

#[test]
fn deny_by_tag_blocks_select() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let Guarded::Blocked(report) = guard("SELECT id, ssn FROM members", &policy) else {
        panic!("expected blocked");
    };
    assert_eq!(report.verdict, Verdict::Blocked);
    assert!(denied(&report).message.contains("ssn"));
}

#[test]
fn deny_by_tag_blocks_predicate_use() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let Guarded::Blocked(report) = guard("SELECT id FROM members WHERE ssn = 'x'", &policy) else {
        panic!("expected blocked");
    };
    assert_eq!(denied(&report).code, Code::ColumnDenied);
}

#[test]
fn deny_by_tag_blocks_star_expansion() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let Guarded::Blocked(report) = guard("SELECT * FROM members", &policy) else {
        panic!("expected blocked");
    };
    let f = denied(&report);
    assert!(f.params.contains_key("column"), "params: {:?}", f.params);
}

// ---- 列级规则必须配目录 ----

#[test]
fn column_rules_without_catalog_fail_closed() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let Guarded::Blocked(report) = engine()
        .guard("SELECT * FROM members", &policy, &filter())
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert_eq!(report.verdict, Verdict::Error);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == Code::CatalogRequired),
        "findings: {:?}",
        report.findings
    );
}

#[test]
fn incomplete_table_fails_closed() {
    let mut cat = members_catalog();
    if let Some(schema) = cat.schemas.first_mut() {
        if let Some(table) = schema.tables.first_mut() {
            table.complete = false;
        }
    }
    let policy = policy_with(vec![deny_tag("pii")]);
    let Guarded::Blocked(report) = engine()
        .guard_with_catalog("SELECT * FROM members", &policy, &filter(), Some(&cat))
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == Code::CatalogRequired),
        "findings: {:?}",
        report.findings
    );
}

#[test]
fn no_column_rules_need_no_catalog() {
    let policy = Policy::new(PolicyDoc::default(), liannu::Dialect::Postgres).expect("policy");
    match guard("SELECT * FROM members", &policy) {
        Guarded::Execute { sql, .. } => {
            assert!(sql.contains("FROM"));
        }
        Guarded::Blocked(report) => {
            panic!("expected execute, blocked: {}", report.to_canonical_json());
        }
    }
}

// ---- 列级权限不影响判定入口 ----

#[test]
fn check_channel_ignores_column_rules() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let report = engine().check("SELECT id, ssn FROM members", &policy);
    assert_eq!(report.verdict, Verdict::Pass);
    assert!(!report
        .findings
        .iter()
        .any(|f| f.code == Code::ColumnDenied || f.code == Code::CatalogRequired));
}

// ---- 脱敏：只能出现在输出表达式里 ----

fn mask_policy() -> Policy {
    policy_with(vec![rule(
        ColumnSelectorDoc::ColumnPattern {
            pattern: "*_phone".to_string(),
        },
        ColumnActionDoc::Mask {
            template: MaskTemplateDoc::KeepEdges {
                prefix: 3,
                suffix: 4,
            },
        },
    )])
}

#[test]
fn mask_replaces_output_column_and_keeps_name() {
    let Guarded::Execute { sql, .. } = guard("SELECT name, phone FROM members", &mask_policy())
    else {
        panic!("expected execute");
    };
    // 产物里不再有裸的 phone 引用，脱敏表达式别名为 phone
    assert!(
        sql.to_lowercase().contains("left(phone, 3)"),
        "product: {sql}"
    );
    assert!(sql.to_lowercase().contains("as phone"), "product: {sql}");
}

#[test]
fn mask_replaces_refs_inside_expressions() {
    let Guarded::Execute { sql, .. } = guard(
        "SELECT CONCAT(phone, '#', name) AS label FROM members",
        &mask_policy(),
    ) else {
        panic!("expected execute");
    };
    // phone 的引用被替换成脱敏表达式，name 不变
    assert!(
        sql.to_lowercase().contains("left(phone, 3)"),
        "product: {sql}"
    );
    assert!(sql.to_lowercase().contains("name"), "product: {sql}");
}

#[test]
fn masked_column_in_predicate_is_denied() {
    let Guarded::Blocked(report) = guard(
        "SELECT name FROM members WHERE phone LIKE '138%'",
        &mask_policy(),
    ) else {
        panic!("expected blocked");
    };
    let f = denied(&report);
    assert_eq!(
        f.params.get("reason").and_then(|v| v.as_str()),
        Some("MASKED_IN_PREDICATE")
    );
}

#[test]
fn cte_release_blocked_by_injection_precondition() {
    // 规格的 CTE 穿透场景与 guard 的行级过滤前置条件未决：CTE 主表不可注入
    // （ADR-0005 fail-closed），放行通道必然 SCOPE_NOT_APPLIED。列级改写与
    // 行级注入的编排（是否需要「无行级过滤的列级放行」入口）待 owner 裁决；
    // 本用例钉住当前语义：拒绝、原因 DERIVED_TABLE（CTE 主表）。
    let Guarded::Blocked(report) = guard(
        "WITH t AS (SELECT name, phone FROM members) SELECT * FROM t WHERE phone LIKE '138%'",
        &mask_policy(),
    ) else {
        panic!("expected blocked");
    };
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == Code::ScopeNotApplied),
        "findings: {:?}",
        report.findings
    );
}

#[test]
fn strict_mode_without_mask_functions_denies() {
    let doc = PolicyDoc {
        column_rules: vec![rule(
            ColumnSelectorDoc::ColumnPattern {
                pattern: "*_phone".to_string(),
            },
            ColumnActionDoc::Mask {
                template: MaskTemplateDoc::KeepEdges {
                    prefix: 3,
                    suffix: 4,
                },
            },
        )],
        function_mode: liannu::FunctionMode::Strict,
        allowed_functions: Vec::new(),
        ..PolicyDoc::default()
    };
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let Guarded::Blocked(report) = guard("SELECT phone FROM members", &policy) else {
        panic!("expected blocked");
    };
    let f = denied(&report);
    assert_eq!(
        f.params.get("reason").and_then(|v| v.as_str()),
        Some("MASK_FUNCTION_FORBIDDEN")
    );
}

// ---- 不返回：星号里剔除、显式引用拒绝 ----

#[test]
fn omit_filters_star_and_denies_explicit() {
    let policy = policy_with(vec![rule(
        ColumnSelectorDoc::TableColumn {
            table: "members".to_string(),
            column: "ssn".to_string(),
        },
        ColumnActionDoc::Omit,
    )]);
    // 星号展开里 ssn 被剔除，产物含 id/name/phone
    let Guarded::Execute { sql, .. } = guard("SELECT * FROM members", &policy) else {
        panic!("expected execute");
    };
    assert!(!sql.contains("ssn"), "product: {sql}");
    assert!(sql.contains("id"), "product: {sql}");
    // 显式引用被拒
    let Guarded::Blocked(report) = guard("SELECT ssn FROM members", &policy) else {
        panic!("expected blocked");
    };
    assert_eq!(denied(&report).code, Code::ColumnDenied);
}

// ---- 执行限额（006 任务 4.4）：复杂度与 IN 列表 ----

#[test]
fn complexity_over_limit_blocks() {
    let doc = PolicyDoc {
        max_complexity: Some(1),
        ..PolicyDoc::default()
    };
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let cat = members_catalog();
    // 评分基线是 1 + 各项：子查询贡献 2 分，评分 3 > 上限 1
    // （joins 指标在 AST 计数器上恒为 0——003 画像缺陷，另行登记）
    let Guarded::Blocked(report) = engine()
        .guard_with_catalog(
            "SELECT id FROM members WHERE id IN (SELECT id FROM members)",
            &policy,
            &filter(),
            Some(&cat),
        )
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert!(
        report.findings.iter().any(|f| {
            f.code == Code::LimitNotEnforced
                && f.params.get("reason").and_then(|v| v.as_str()) == Some("COMPLEXITY")
        }),
        "findings: {:?}",
        report.findings
    );
}

#[test]
fn complexity_counts_joins_metric() {
    // joins 指标从模型连接边落位（003-5.4 缺陷修复）：JOIN 贡献 1 分
    let doc = PolicyDoc {
        max_complexity: Some(1),
        ..PolicyDoc::default()
    };
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let cat = members_catalog();
    let Guarded::Blocked(report) = engine()
        .guard_with_catalog(
            "SELECT m.id FROM members m JOIN members m2 ON m.id = m2.id",
            &policy,
            &filter(),
            Some(&cat),
        )
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert!(
        report.findings.iter().any(|f| {
            f.code == Code::LimitNotEnforced
                && f.params.get("reason").and_then(|v| v.as_str()) == Some("COMPLEXITY")
        }),
        "findings: {:?}",
        report.findings
    );
}

#[test]
fn in_list_over_limit_blocks() {
    let doc = PolicyDoc {
        max_in_values: Some(2),
        ..PolicyDoc::default()
    };
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let cat = members_catalog();
    let Guarded::Blocked(report) = engine()
        .guard_with_catalog(
            "SELECT id FROM members WHERE id IN (1, 2, 3, 4)",
            &policy,
            &filter(),
            Some(&cat),
        )
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert!(
        report.findings.iter().any(|f| {
            f.code == Code::LimitNotEnforced
                && f.params.get("reason").and_then(|v| v.as_str()) == Some("IN_LIST")
        }),
        "findings: {:?}",
        report.findings
    );
}

// ---- 脱敏形态的登记表纯度（静态双保险：mask_form × 登记表）----

#[test]
fn every_mask_form_function_is_registered_pure() {
    use liannu::dialect::{mask_form, MaskTemplateKind};
    let dialects = [
        liannu::Dialect::Postgres,
        liannu::Dialect::Mysql,
        liannu::Dialect::Sqlite,
        liannu::Dialect::Duckdb,
        liannu::Dialect::Clickhouse,
        liannu::Dialect::Oracle,
        liannu::Dialect::Mssql,
        liannu::Dialect::Snowflake,
        liannu::Dialect::Bigquery,
        liannu::Dialect::Hive,
        liannu::Dialect::Spark,
        liannu::Dialect::Databricks,
        liannu::Dialect::Teradata,
        liannu::Dialect::Redshift,
    ];
    let kinds = [
        MaskTemplateKind::RedactAll,
        MaskTemplateKind::KeepEdges,
        MaskTemplateKind::FixedValue,
        MaskTemplateKind::Hash,
        MaskTemplateKind::Email,
    ];
    for dialect in dialects {
        for kind in kinds {
            let Some(form) = mask_form(dialect, kind) else {
                continue; // 方言未登记该形态 = fail-closed，不参与纯度断言
            };
            for name in form.functions {
                assert_eq!(
                    dialect.registry().category_of(name),
                    Some(liannu::FunctionCategory::Pure),
                    "{:?} {kind:?} 的脱敏函数 {name} 未登记为纯粹",
                    dialect.name()
                );
            }
        }
    }
}

// ---- 列级放行入口（无行级过滤）：CTE 等形态按规格原意放行 ----

#[test]
fn release_channel_masks_cte_body_and_allows_outer_use() {
    let engine = engine();
    let Guarded::Execute { sql, .. } = engine
        .release_with_catalog(
            "WITH t AS (SELECT name, phone FROM members) SELECT * FROM t WHERE phone LIKE '138%'",
            &mask_policy(),
            Some(&catalog()),
        )
        .expect("release")
    else {
        panic!("expected execute");
    };
    // CTE 体内的 phone 被替换成脱敏表达式；外层的条件保持不变
    assert!(
        sql.to_lowercase().contains("left(phone, 3)"),
        "product: {sql}"
    );
    assert!(sql.to_lowercase().contains("like"), "product: {sql}");
}

#[test]
fn release_channel_without_column_rules_passes_through() {
    let policy = Policy::new(PolicyDoc::default(), liannu::Dialect::Postgres).expect("policy");
    let Guarded::Execute { sql, params } = engine()
        .release_with_catalog("SELECT id FROM members", &policy, Some(&catalog()))
        .expect("release")
    else {
        panic!("expected execute");
    };
    assert_eq!(params.len(), 0);
    assert!(sql.contains("SELECT id FROM members"));
}

// ---- 定位不到主表（006 任务 6.3）----

#[test]
fn guard_without_locatable_main_table_reports_main_table_not_found() {
    let policy = Policy::new(PolicyDoc::default(), liannu::Dialect::Postgres).expect("policy");
    // 无 FROM：定位不到主表
    let Guarded::Blocked(report) = engine()
        .guard("SELECT 1", &policy, &filter())
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert!(
        report.findings.iter().any(|f| {
            f.code == Code::ScopeNotApplied
                && f.params.get("reason").and_then(|v| v.as_str()) == Some("MAIN_TABLE_NOT_FOUND")
        }),
        "findings: {:?}",
        report.findings
    );
}
