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
fn deny_by_tag_blocks_nested_subquery_predicate_use() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let sql = "SELECT id FROM members WHERE id IN (SELECT id FROM members WHERE ssn = 'secret')";
    let Guarded::Blocked(report) = guard(sql, &policy) else {
        panic!("expected blocked");
    };
    let f = denied(&report);
    assert_eq!(f.code, Code::ColumnDenied);
    assert_eq!(f.params.get("column").and_then(|v| v.as_str()), Some("ssn"));
    assert!(!f.params.contains_key("reason"), "params: {:?}", f.params);
}

#[test]
fn ambiguous_column_reference_fails_closed() {
    let policy = policy_with(vec![deny_tag("pii")]);
    let sql = "SELECT a.id FROM members a JOIN members b ON a.id = b.id WHERE ssn = 'secret'";
    let Guarded::Blocked(report) = guard(sql, &policy) else {
        panic!("expected blocked");
    };
    let f = denied(&report);
    assert_eq!(f.code, Code::ColumnDenied);
    assert_eq!(
        f.params.get("reason").and_then(|v| v.as_str()),
        Some("UNRESOLVED_COLUMN")
    );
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
fn masked_column_in_nested_subquery_predicate_is_denied() {
    let sql = "SELECT id FROM members WHERE id IN (SELECT id FROM members WHERE phone LIKE '138%')";
    let Guarded::Blocked(report) = guard(sql, &mask_policy()) else {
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
fn release_channel_no_star_cte_masks_and_matches_documented_behavior() {
    // 无星号 CTE 主表（评审 2026-12-27 P1-6）：星号展开只由 column_stage 的
    // StarRef 决策，release 直调不再有 MainSource「兜底」强写 star_items——
    // 该兜底曾把无星号形态逼进 UNSUPPORTED_BODY 拒绝（与函数文档「CTE 等主表
    // 形态可用」相悖）。现在无星号 CTE 与普通表一样按列规则脱敏放行。
    let engine = engine();
    let Guarded::Execute { sql, .. } = engine
        .release_with_catalog(
            "WITH t AS (SELECT name, phone FROM members) SELECT phone FROM t",
            &mask_policy(),
            Some(&catalog()),
        )
        .expect("release")
    else {
        panic!("expected execute");
    };
    assert!(
        sql.to_lowercase().contains("left(phone, 3)"),
        "product: {sql}"
    );
    // 外层引用保持列名（指向 CTE 投影里的脱敏别名 phone），这是正确形态。
}

#[test]
fn release_channel_without_column_rules_passes_through() {
    let policy = Policy::new(PolicyDoc::default(), liannu::Dialect::Postgres).expect("policy");
    let Guarded::Execute { sql, params, .. } = engine()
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

// ---- 变异测试补漏（2026-12-20）：限定星号归类与星号展开产物 ----

#[test]
fn qualified_star_on_base_table_name_expands() {
    // 杀 columns.rs 96:9 / 97:13 / 102:29（引擎面交叉验证）：限定星号落在
    // 基表名、无别名 → 原 Main 展开（Execute）；变异落 `_`→Ambiguous → 拒绝。
    // 夹具用 omit：星号 + mask 的组合在行级注入作用域阶段按 UNSUPPORTED_BODY
    // 拒绝（026 管线对星号形态的既有语义），展开产物只能经 omit 通道观察。
    let policy = policy_with(vec![rule(
        ColumnSelectorDoc::TableColumn {
            table: "members".to_string(),
            column: "ssn".to_string(),
        },
        ColumnActionDoc::Omit,
    )]);
    let Guarded::Execute { sql, .. } = guard("SELECT members.* FROM members", &policy) else {
        panic!("expected execute");
    };
    // 展开产物按 quote_ident 引用目录列名
    assert!(sql.contains("\"id\""), "product: {sql}");
    assert!(!sql.contains("ssn"), "product: {sql}");
}

#[test]
fn qualified_star_on_alias_expands() {
    // 杀 columns.rs 101:21（引擎面）：限定星号落在主表别名 m 上（表名不命中）
    // → 原 Main；变异（|| → &&）→ false → Ambiguous → 拒绝。夹具同上用 omit。
    let policy = policy_with(vec![rule(
        ColumnSelectorDoc::TableColumn {
            table: "members".to_string(),
            column: "ssn".to_string(),
        },
        ColumnActionDoc::Omit,
    )]);
    let Guarded::Execute { sql, .. } = guard("SELECT m.* FROM members m", &policy) else {
        panic!("expected execute");
    };
    assert!(sql.contains("\"id\""), "product: {sql}");
    assert!(sql.contains("m.id = :ds_"), "product: {sql}");
}

#[test]
fn star_expansion_output_uses_dialect_quoting() {
    // 杀 columns.rs 419:5（引擎面）：现有星号用例只断言 contains("id") 这类
    // 无引号子串（裸 id 子串在 "id" 里也命中），引用形态没钉死。本条断言
    // 展开投影整列带方言引号 `"id"`——quote_ident 被常量化/丢引号即失败。
    let policy = policy_with(vec![rule(
        ColumnSelectorDoc::TableColumn {
            table: "members".to_string(),
            column: "ssn".to_string(),
        },
        ColumnActionDoc::Omit,
    )]);
    let Guarded::Execute { sql, .. } = guard("SELECT * FROM members", &policy) else {
        panic!("expected execute");
    };
    assert!(
        sql.contains("SELECT \"id\", \"name\", \"phone\""),
        "product: {sql}"
    );
}

#[test]
fn release_cte_star_with_matching_qualifier_expands() {
    // 杀 columns.rs 108:50（guard→false 方向）：限定星号 = CTE 名 → 原 Cte
    // 交引擎按定义体投影展开（放行通道，对照既有
    // release_channel_masks_cte_body_and_allows_outer_use 的裸星号形态）；
    // 变异落 `_`→Ambiguous → CATALOG_REQUIRED 拒绝。
    let Guarded::Execute { sql, .. } = engine()
        .release_with_catalog(
            "WITH c AS (SELECT name, phone FROM members) SELECT c.* FROM c",
            &mask_policy(),
            Some(&catalog()),
        )
        .expect("release")
    else {
        panic!("expected execute");
    };
    assert!(
        sql.to_lowercase().contains("left(phone, 3)"),
        "product: {sql}"
    );
}

#[test]
fn release_cte_star_with_foreign_qualifier_fails_closed() {
    // 杀 columns.rs 108:50（guard→true 方向）：限定星号 ≠ CTE 名 → 原
    // Ambiguous → STAR_UNRESOLVABLE 拒绝；变异误判 Cte 放行。
    // 拿不准项（收口后现场核对）：变异侧 guard 恒真后引擎按 Cte 展开 x.*，
    // 预期放行（Execute）从而被本用例杀死；若引擎对 CTE 展开另有校验同样
    // 拒绝，则本用例杀不动 108:50→true，只能靠第一段 classify_star 直测兜底。
    let Guarded::Blocked(report) = engine()
        .release_with_catalog(
            "WITH c AS (SELECT name, phone FROM members) SELECT x.* FROM c",
            &mask_policy(),
            Some(&catalog()),
        )
        .expect("release")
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

// ═══════════════════════════════════════════════════════════════════

/// 复杂度限额发现的观察面：guard 结果里是否有 COMPLEXITY 限额拦截项。
/// 不依赖 Guarded 变体——限额检查位于注入与作用域检查之前（engine.rs:375，
/// run_rules 提前返回在 :369-373），断言按 code+reason 过滤即可，鲁棒。
fn has_complexity_limit_finding(guarded: Result<Guarded, liannu::GuardError>) -> bool {
    match guarded.expect("guard call") {
        Guarded::Blocked(report) => report.findings.iter().any(|f| {
            f.code == Code::LimitNotEnforced
                && f.params.get("reason").and_then(|v| v.as_str()) == Some("COMPLEXITY")
        }),
        Guarded::Execute { .. } => false,
    }
}

// 杀伤：profile.rs:472:74 replace / with % in complexity_metrics（limit 3 侧）
//       profile.rs:472:74 replace / with * in complexity_metrics（limit 4 侧）
//       profile.rs:485:27 replace / with % in complexity_metrics（limit 3 侧）
//       profile.rs:485:27 replace / with * in complexity_metrics（limit 4 侧）
//       profile.rs:485:9 replace + with * in complexity_metrics（limit 3 侧）
//       profile.rs:485:9 replace + with - in complexity_metrics（limit 3 侧）
//       profile.rs:486:9 replace + with * in complexity_metrics（limit 3 侧，
//         max_in=0 才见差）
// 嵌套两项派生表：深度恰 9（Q1 S2 TF3 Q4 S5 TF6 Q7 S8 TF9，全星号投影无
// Expr）→ nesting=2 → 项 1；derived=2 → score = 1+2+1 = 4。第二份评分公式
// （complexity_metrics，pub(crate)）此前唯一观察面就是 guard 限额；现有限额
// 测试只踩过 joins/subqueries/IN 三项，嵌套深度项裸奔。
// 限额值依赖深度推算，落地时若有出入按实测平移（断言结构不变）。
#[test]
fn complexity_metrics_nesting_terms_feed_limit_gate() {
    let policy_at = |limit: i64| {
        Policy::new(
            PolicyDoc {
                max_complexity: Some(limit),
                ..PolicyDoc::default()
            },
            liannu::Dialect::Postgres,
        )
        .expect("policy")
    };
    let sql = "SELECT * FROM (SELECT * FROM (SELECT * FROM members) AS b) AS a";
    // score 4 > 3：变异（472:74 /→%、485:27 /→%、485:9 +→*/-、486:9 +→*）后
    // score 落 3 或更小、发现消失——present 断言杀
    assert!(has_complexity_limit_finding(engine().guard_with_catalog(
        sql,
        &policy_at(3),
        &filter(),
        None,
    )));
    // score 4 ≤ 4：变异（472:74 /→*、485:27 /→*）后 nesting 项爆大、发现出现
    // ——absent 断言杀
    assert!(!has_complexity_limit_finding(engine().guard_with_catalog(
        sql,
        &policy_at(4),
        &filter(),
        None,
    )));
}

// 杀伤：profile.rs:480:13 replace * with + in complexity_metrics（limit 2 侧，
//         平铺 SQL subqueries=0，+0 与 ×0 才见差）
//       profile.rs:486:9 replace + with - in complexity_metrics（limit 1 侧）
//       profile.rs:486:32 replace / with % in complexity_metrics（limit 1 侧）
//       profile.rs:486:32 replace / with * in complexity_metrics（limit 2 侧）
// 平铺 IN-100：深度恰 5（Q1 S2 TF3 → In 4 → Value 5）→ nesting=0；
// score = 1 + 100/100 = 2。限额值依赖深度推算，落地时若有出入按实测平移。
#[test]
fn complexity_metrics_in_term_feed_limit_gate() {
    let policy_at = |limit: i64| {
        Policy::new(
            PolicyDoc {
                max_complexity: Some(limit),
                ..PolicyDoc::default()
            },
            liannu::Dialect::Postgres,
        )
        .expect("policy")
    };
    let list = (1..=100)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!("SELECT id FROM members WHERE id IN ({list})");
    // score 2 > 1：变异（480:13 *→+、486:9 +→-、486:32 /→%）后 score 落 1 或
    // 0、发现消失——present 断言杀
    assert!(has_complexity_limit_finding(engine().guard_with_catalog(
        &sql,
        &policy_at(1),
        &filter(),
        None,
    )));
    // score 2 ≤ 2：变异（480:13 *→+、486:32 /→*）后 score 4 / 10001、发现出现
    // ——absent 断言杀
    assert!(!has_complexity_limit_finding(engine().guard_with_catalog(
        &sql,
        &policy_at(2),
        &filter(),
        None,
    )));
}

// 杀伤：profile.rs:482:9 replace + with * in complexity_metrics（CTE 交叉项：
//         任何单项为零时 ×0 无差，必须双非零才暴露）
// ctes=1 且 derived=1 → score = 1+1+1 = 3（CTE+派生链深度 6 → nesting 1 →
// 贡献 0）。限额值依赖深度推算，落地时若有出入按实测平移。
#[test]
fn complexity_metrics_cte_times_derived_cross_term() {
    let policy_at = |limit: i64| {
        Policy::new(
            PolicyDoc {
                max_complexity: Some(limit),
                ..PolicyDoc::default()
            },
            liannu::Dialect::Postgres,
        )
        .expect("policy")
    };
    let sql = "WITH c AS (SELECT id FROM members) SELECT * FROM (SELECT id FROM c) AS t";
    // score 3 > 2：变异（482:9 +→*，项变 1）后 score 2、不超限、发现消失
    // ——present 断言杀
    assert!(has_complexity_limit_finding(engine().guard_with_catalog(
        sql,
        &policy_at(2),
        &filter(),
        None,
    )));
}

// ---- 变异测试补漏（2026-12-20）：mask 模板函数与策略禁用函数冲突 ----
// 原案想走产物自检（engine.rs:533/534/535 的合取）杀变异，实测被前置列检查
// 短路：mask 模板所需函数与 forbidden_functions 冲突时，列检查阶段即
// COLUMN_DENIED（reason=MASK_FUNCTION_FORBIDDEN），inject_and_selfcheck 在
// 现行语义下不可达。533/534/535 三条按防御纵深改判 B 类登记（见
// docs/mutation-baseline.md），本测试改钉前置拒绝行为。
#[test]
fn filter_path_denies_mask_function_upfront() {
    let doc = serde_json::from_value(serde_json::json!({
        "use_dialect_defaults": false,
        "forbidden_functions": ["left"],
        "column_rules": [{
            "select": {"kind": "column_pattern", "pattern": "*_phone"},
            "action": {"kind": "mask", "template": {"kind": "keep_edges", "prefix": 3, "suffix": 4}}
        }]
    }))
    .expect("doc json");
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let filter = RowFilter::Eq {
        column: "owner".to_string(),
    };
    let result = engine().guard_with_catalog(
        "SELECT name, phone FROM members",
        &policy,
        &filter,
        Some(&catalog()),
    );
    match result {
        Ok(Guarded::Blocked(report)) => {
            let f = report
                .findings
                .iter()
                .find(|f| f.code == Code::ColumnDenied)
                .expect("COLUMN_DENIED");
            assert_eq!(
                f.params.get("reason").and_then(|v| v.as_str()),
                Some("MASK_FUNCTION_FORBIDDEN")
            );
        }
        Ok(Guarded::Execute { sql, .. }) => {
            panic!("mask function forbidden yet released: {sql}")
        }
        Err(other) => panic!("前置列检查应拦下，而非引擎错误: {other}"),
    }
}

// ---- 变异测试补漏（2026-12-20）：多语句 release 的 mask 列分析 ----
// 原案想走「产物只重写第一条 → same_statements false → 引擎错误」杀
// engine.rs:1188/1189/305，实测被跨语句 mask 列分析短路：第二条语句的 phone
// 在列检查阶段即 COLUMN_DENIED（reason=MASKED_IN_PREDICATE，statement 0），
// 产物自检 tripwire 在现行语义下不可达。三条改判 B 类登记，本测试钉住
// 「多语句 + mask 列跨语句出现 → 拒绝」的现行安全行为。
#[test]
fn release_multi_statement_masked_column_denied() {
    let result = engine().release_with_catalog(
        "SELECT name FROM members; SELECT phone FROM members",
        &mask_policy(),
        Some(&catalog()),
    );
    match result {
        Ok(Guarded::Blocked(report)) => {
            let f = report
                .findings
                .iter()
                .find(|f| f.code == Code::ColumnDenied)
                .expect("COLUMN_DENIED");
            assert_eq!(
                f.params.get("reason").and_then(|v| v.as_str()),
                Some("MASKED_IN_PREDICATE")
            );
        }
        Ok(Guarded::Execute { sql, .. }) => {
            panic!("masked column across statements must not release: {sql}")
        }
        Err(other) => panic!("前置列检查应拦下，而非引擎错误: {other}"),
    }
}

// ---- 杀伤：engine.rs:147:22 replace > with >= in Engine::limit_findings
// 限额边界：评分恰等于上限是合法放行（SELECT id FROM members 评分 = 1，
// `1 > 1` false）；变异 `1 >= 1` → LIMIT_NOT_ENFORCED → Blocked。
#[test]
fn complexity_at_exact_limit_still_executes() {
    let policy = Policy::new(
        PolicyDoc {
            max_complexity: Some(1),
            ..PolicyDoc::default()
        },
        liannu::Dialect::Postgres,
    )
    .expect("policy");
    let Guarded::Execute { sql, .. } = engine()
        .release_with_catalog("SELECT id FROM members", &policy, None)
        .expect("release call")
    else {
        panic!("expected execute at exact complexity limit");
    };
    assert!(sql.contains("SELECT id FROM members"), "product: {sql}");
}

// ---- 变异测试补漏（2026-12-20）：report.rs Code::family 与掩码拒收文案 ----

#[test]
fn guard_report_orders_scope_not_applied_before_limit() {
    // 杀 report.rs:114:9（Code::family → 0）：family 只在 report.rs:591 的
    // sort_by_key((stmt, family)) 出口可观察；check 通道七条静态规则按族序
    // 发射、排序无差，唯一分叉面在 guard：engine.rs:375 先 extend(limit_findings)
    // （LIMIT_NOT_ENFORCED=族 11、statement 0），:383 多语句行级规则路径再 push
    // SCOPE_NOT_APPLIED（族 8、statement 0）——原版排序后 SCOPE_NOT_APPLIED 在前
    // （report.code 取首个），变异按插入序 LIMIT_NOT_ENFORCED 在前。
    // 场景 = 行级规则 + IN 超限 + 多语句同时成立（run_rules 对双语句无发现、
    // 复杂度限额未设时 in_len 取全语句最大 IN 长度，已实测核对）。
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "max_in_values": 2, "row_rules": [{"table": "members", "predicate": {"kind": "compare", "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}}]}"#,
    )
    .expect("policy doc");
    let policy = Policy::new(doc, liannu::Dialect::Postgres).expect("policy");
    let mut bindings = liannu::authorization::SubjectBindings::default();
    bindings.values.insert(
        "user".to_string(),
        liannu::authorization::PredicateValue::Integer(7),
    );
    let Guarded::Blocked(report) = engine()
        .guard_with_principal(
            "SELECT id FROM members WHERE id IN (1, 2, 3, 4); SELECT 2",
            &policy,
            &bindings,
            None,
            None,
        )
        .expect("guard call")
    else {
        panic!("expected blocked");
    };
    assert_eq!(
        report.code,
        Some(Code::ScopeNotApplied),
        "族 8 应排在族 11 前: findings = {:?}",
        report.findings
    );
}

#[test]
fn mask_function_forbidden_message_names_the_masking_path() {
    // 杀 report.rs:333:21（删 render 的 Some("MASK_FUNCTION_FORBIDDEN") 文案臂
    // → 落 `_` 通用文案）。既有测试 strict_mode_without_mask_functions_denies
    // 只断 params.reason，臂删后不可观察；本断言钉 message 与 suggestion 两路
    // 文案（变异为 "denied by the column-level policy" 通用句，不含
    // "masking function"）。
    let doc = PolicyDoc {
        column_rules: vec![ColumnRuleDoc {
            select: ColumnSelectorDoc::ColumnPattern {
                pattern: "*_phone".to_string(),
            },
            action: ColumnActionDoc::Mask {
                template: MaskTemplateDoc::KeepEdges {
                    prefix: 3,
                    suffix: 4,
                },
            },
        }],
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
    assert!(
        f.message.contains("masking function"),
        "message 应指明脱敏函数被禁: {}",
        f.message
    );
    let suggestion = f.suggestion.as_deref().unwrap_or_default();
    assert!(
        suggestion.contains("masking functions"),
        "suggestion 应指向放开脱敏函数或换模板: {suggestion}"
    );
}
