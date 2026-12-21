//! row-injection 主规格的集成验证（026）：逐表引用注入——连接两侧、表达式子
//! 查询、CTE 体、派生表、集合运算分支；非空侧并 WHERE、可空侧包装派生表；
//! 拒绝面与产物保真。规格场景编号对应 `openspec/specs/row-injection/spec.md`。

use liannu::authorization::{PredicateValue, SubjectBindings};
use liannu::catalog::Catalog;
use liannu::{
    Code, Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter, Verdict,
};

fn engine(dialect: Dialect) -> Engine {
    Engine::new(dialect, EngineOptions::default()).expect("engine")
}

fn bindings() -> SubjectBindings {
    let mut b = SubjectBindings::default();
    b.values
        .insert("user".to_string(), PredicateValue::Integer(7));
    b
}

/// 行级规则「goods / category：create_by 等于主体属性 user」（规格场景口径）。
fn policy_with_rules(tables: &[&str]) -> Policy {
    let rules: Vec<String> = tables
        .iter()
        .map(|t| {
            format!(
                r#"{{"table": "{t}", "predicate": {{"kind": "compare", "column": "create_by", "op": "eq", "value": {{"kind": "subject", "name": "user"}}}}}}"#
        )
        })
        .collect();
    let doc: PolicyDoc = serde_json::from_str(&format!(
        r#"{{"use_dialect_defaults": false, "row_rules": [{}]}}"#,
        rules.join(", ")
    ))
    .expect("policy doc");
    Policy::new(doc, Dialect::Postgres).expect("policy")
}

fn policy_goods() -> Policy {
    policy_with_rules(&["goods"])
}

fn filter_create_by() -> RowFilter {
    RowFilter::Eq {
        column: "create_by".to_string(),
    }
}

fn release(
    e: &Engine,
    policy: &Policy,
    sql: &str,
    filter: Option<&RowFilter>,
) -> Result<String, String> {
    match e.guard_with_principal(sql, policy, &bindings(), filter, None) {
        Ok(Guarded::Execute { sql, .. }) => Ok(sql),
        Ok(Guarded::Blocked(report)) => Err(format!("BLOCKED: {}", report.to_canonical_json())),
        Err(err) => Err(format!("INPUT/ENGINE: {err}")),
    }
}

// ── 1.1/1.2 逐块枚举与注入（Requirement: 每一处受保护的表引用都被过滤）────

#[test]
fn single_table_gets_predicate() {
    // Scenario: 单表查询
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql =
        release(&e, &p, "SELECT * FROM goods", Some(&filter_create_by())).expect("executable");
    assert!(sql.contains("goods.create_by = :ds_0"), "{sql}");
}

#[test]
fn join_both_sides_each_by_its_rule() {
    // Scenario: 连接里的两张表各按各的规则
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["goods", "category"]);
    let sql = release(
        &e,
        &p,
        "SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id",
        None,
    )
    .expect("executable");
    assert!(sql.contains("g.create_by = :ds_0"), "{sql}");
    assert!(sql.contains("c.create_by = :ds_1"), "{sql}");
    assert!(!sql.contains("ds_2"), "{sql}");
}

#[test]
fn exists_subquery_injected_inside_outer_untouched() {
    // Scenario: 子查询里的引用
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains(
            "EXISTS (SELECT 1 FROM goods g WHERE (g.id = o.goods_id) AND g.create_by = :ds_0)"
        ),
        "{sql}"
    );
    // 外层没有新增条件（EXISTS 之前的部分不得出现注入条件）
    let head = sql.split("WHERE EXISTS").next().expect("head");
    assert!(!head.contains("create_by"), "外层不应新增条件: {sql}");
}

#[test]
fn in_subquery_injected() {
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("IN (SELECT id FROM goods WHERE goods.create_by = :ds_0)"),
        "{sql}"
    );
}

#[test]
fn cte_body_injection_outer_unchanged() {
    // Scenario: CTE 体内的引用
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("WITH t AS (SELECT * FROM goods WHERE goods.create_by = :ds_0)"),
        "{sql}"
    );
    assert!(sql.ends_with("SELECT * FROM t"), "外层查询不变: {sql}");
}

#[test]
fn derived_table_injection() {
    // Scenario: 派生表里的引用
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(&e, &p, "SELECT * FROM (SELECT * FROM goods) s", None).expect("executable");
    assert!(
        sql.contains("(SELECT * FROM goods WHERE goods.create_by = :ds_0) s"),
        "{sql}"
    );
}

#[test]
fn set_operation_branches_each_injected_once() {
    // Scenario: 集合运算的每个分支各注入一次
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods UNION SELECT * FROM goods",
        None,
    )
    .expect("executable");
    assert!(sql.contains("ds_0"), "{sql}");
    assert!(sql.contains("ds_1"), "{sql}");
    assert!(!sql.contains("ds_2"), "{sql}");
}

#[test]
fn insert_select_source_enumerated_and_write_still_blocked_at_root() {
    // 增删改里的查询进枚举（row_scope 单测覆盖枚举面）；guard 通道写语句
    // 根被判定拦下（判定不通过的输入不放行，报告与直接判定逐字节相同）。
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let filter = filter_create_by();
    let direct = e.check("INSERT INTO archive SELECT * FROM goods", &p);
    let guarded = e
        .guard_with_principal(
            "INSERT INTO archive SELECT * FROM goods",
            &p,
            &bindings(),
            Some(&filter),
            None,
        )
        .expect("guard call");
    let Guarded::Blocked(report) = guarded else {
        panic!("write root must be blocked");
    };
    assert_eq!(report.verdict, direct.verdict);
    assert_eq!(report.code, direct.code);
}

// ── 1.3 行级规则的表匹配（006-2.1）────────────────────────────

#[test]
fn rule_with_schema_matches_unqualified_reference_fail_closed() {
    // 规则 public.goods 对未限定引用 goods：无法证明不是同一张表 → 保护
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["public.goods"]);
    let sql = release(&e, &p, "SELECT * FROM goods", None).expect("executable");
    assert!(sql.contains("goods.create_by = :ds_0"), "{sql}");
}

#[test]
fn rule_with_schema_matches_same_schema_reference() {
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["public.goods"]);
    let sql = release(&e, &p, "SELECT * FROM public.goods", None).expect("executable");
    assert!(sql.contains("WHERE goods.create_by = :ds_0"), "{sql}");
}

#[test]
fn rule_without_schema_matches_qualified_reference() {
    // 规则 goods 对 public.goods：名字一致即保护（只会更严，安全方向）
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["goods"]);
    let sql = release(&e, &p, "SELECT * FROM public.goods", None).expect("executable");
    assert!(sql.contains("WHERE goods.create_by = :ds_0"), "{sql}");
}

#[test]
fn rule_with_other_schema_does_not_match() {
    // 规则 private.goods 不命中 public.goods（已证明不同 schema）
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["private.goods"]);
    let guarded = e
        .guard_with_principal("SELECT * FROM public.goods", &p, &bindings(), None, None)
        .expect("guard call");
    let Guarded::Execute { sql, .. } = guarded else {
        panic!("unmatched reference passes through");
    };
    assert!(!sql.contains("create_by"), "{sql}");
}

#[test]
fn rule_with_trailing_wildcard_matches_prefix() {
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["report_*"]);
    let sql = release(&e, &p, "SELECT * FROM report_section", None).expect("executable");
    assert!(sql.contains("report_section.create_by = :ds_0"), "{sql}");
    let guarded = e
        .guard_with_principal("SELECT * FROM orders", &p, &bindings(), None, None)
        .expect("guard call");
    let Guarded::Execute { sql, .. } = guarded else {
        panic!("unmatched table passes through");
    };
    assert!(!sql.contains("create_by"), "{sql}");
}

#[test]
fn ambiguous_attribution_does_not_fail_closed() {
    // 026 任务 4.3 口径：目录解析不出结论（schema 不完整）时不得把「拿不准」
    // 当拒绝——IN/EXISTS 子查询照常按名字匹配注入。
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let catalog: Catalog = serde_json::from_str(
        r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","complete":false,"tables":[]}]}"#,
    )
    .expect("catalog");
    for sql in [
        "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
        "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
    ] {
        match e.guard_with_principal(sql, &p, &bindings(), None, Some(&catalog)) {
            Ok(Guarded::Execute { sql: product, .. }) => {
                assert!(product.contains(":ds_0"), "{sql} → {product}");
            }
            Ok(Guarded::Blocked(report)) => {
                panic!(
                    "ambiguous attribution must not fail closed: {sql} → {}",
                    report.to_canonical_json()
                )
            }
            Err(err) => panic!("ambiguous attribution must not fail closed: {sql} → {err}"),
        }
    }
}

// ── 2 非空侧注入（Requirement: 非空侧的引用并进所在查询块的 WHERE）────────

#[test]
fn original_condition_wrapped_in_parens() {
    // Scenario: 原有条件含或
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods WHERE price > 10 OR price < 2",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("WHERE (price > 10 OR price < 2) AND goods.create_by = :ds_0"),
        "{sql}"
    );
}

#[test]
fn kept_side_goes_into_where_nullable_side_unwrapped() {
    // Scenario: 保留侧并进 WHERE
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods g LEFT JOIN orders o ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    assert!(sql.contains("WHERE g.create_by = :ds_0"), "{sql}");
    assert!(!sql.contains("LEFT JOIN (SELECT"), "orders 不被包装: {sql}");
}

#[test]
fn condition_count_equals_matched_reference_count() {
    // 注入条件个数恒等于命中的引用个数
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["goods", "category"]);
    let guarded = e
        .guard_with_principal(
            "SELECT * FROM goods g JOIN category c ON g.category_id = c.id",
            &p,
            &bindings(),
            None,
            None,
        )
        .expect("guard call");
    let Guarded::Execute {
        sql,
        params,
        metadata,
    } = guarded
    else {
        panic!("expected execute");
    };
    assert_eq!(params.len(), 2, "{sql}");
    assert_eq!(metadata.row_conditions, 2);
}

// ── 3 可空侧包装（Requirement: 可空侧的引用包装成派生表）────────────────

#[test]
fn left_join_right_side_wrapped_alias_kept() {
    // Scenario: 左连接的右侧
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT o.id, g.name FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains(
            "LEFT JOIN (SELECT * FROM goods g WHERE g.create_by = :ds_0) g ON o.goods_id = g.id"
        ),
        "{sql}"
    );
    // 外层没有新增条件（WHERE 只出现在包装体内部）
    let outer = sql.split("LEFT JOIN").next().expect("outer part");
    assert!(!outer.contains("WHERE"), "{sql}");
}

#[test]
fn full_join_both_sides_wrapped() {
    // Scenario: 全连接的两侧
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods a FULL JOIN goods b ON a.id = b.id",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("FROM (SELECT * FROM goods a WHERE a.create_by = :ds_0) a FULL JOIN (SELECT * FROM goods b WHERE b.create_by = :ds_1) b ON a.id = b.id"),
        "{sql}"
    );
}

#[test]
fn right_join_left_side_wrapped() {
    // 右连接左侧为可空侧：包装、别名保持
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT g.name, o.id FROM goods g RIGHT JOIN orders o ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains(
            "FROM (SELECT * FROM goods g WHERE g.create_by = :ds_0) g RIGHT JOIN orders o"
        ),
        "{sql}"
    );
}

#[test]
fn semi_join_right_side_wrapped() {
    // SEMI 右侧不进外层作用域：注入落其内部（包装成派生表）
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT o.id FROM orders o LEFT SEMI JOIN goods g ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("LEFT SEMI JOIN (SELECT * FROM goods g WHERE g.create_by = :ds_0) g"),
        "{sql}"
    );
}

#[test]
fn nullable_side_wrapping_preserves_left_join_semantics() {
    // Scenario: 包装不改变左连接语义（结构面：预过滤对拍由 PR-06 harness 承担，
    // judges/pr06_duckdb.py 入库）
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT o.id FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    // 没有匹配货品的订单行仍然在：外层无 WHERE、goods 在派生表内被过滤
    assert!(
        sql.split("LEFT JOIN")
            .next()
            .is_none_or(|head| !head.contains("WHERE")),
        "外层不得新增条件: {sql}"
    );
    assert!(
        sql.contains("(SELECT * FROM goods g WHERE g.create_by = :ds_0) g"),
        "{sql}"
    );
}

// ── 4 拒绝面（Requirement: 仍然拒绝的形态）────────────────────────────

fn blocked_reason(
    e: &Engine,
    policy: &Policy,
    sql: &str,
    dialect_catalog: Option<&Catalog>,
) -> String {
    match e.guard_with_principal(sql, policy, &bindings(), None, dialect_catalog) {
        Ok(Guarded::Execute { sql, .. }) => panic!("expected blocked, got: {sql}"),
        Ok(Guarded::Blocked(report)) => {
            assert_eq!(report.code, Some(Code::ScopeNotApplied));
            report
                .findings
                .last()
                .and_then(|f| f.params.get("reason"))
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .unwrap_or_default()
        }
        Err(err) => panic!("expected blocked report, got error: {err}"),
    }
}

#[test]
fn only_on_nullable_side_rejected_with_unsupported_table_form() {
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let reason = blocked_reason(
        &e,
        &p,
        "SELECT * FROM orders o LEFT JOIN ONLY goods g ON o.goods_id = g.id",
        None,
    );
    assert_eq!(reason, "UNSUPPORTED_TABLE_FORM");
}

#[test]
fn only_on_non_nullable_side_injected() {
    // 非空侧：不需要包装，条件并进 WHERE
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM ONLY goods g JOIN orders o ON o.goods_id = g.id",
        None,
    )
    .expect("executable");
    assert!(sql.contains("g.create_by = :ds_0"), "{sql}");
}

#[test]
fn pivot_on_nullable_side_rejected_and_inner_injected_on_kept_side() {
    // PIVOT/UNPIVOT（Snowflake 方言解析）：可空侧拒绝；保留侧注入落其内部
    let e = engine(Dialect::Snowflake);
    let p = policy_goods();
    let reason = blocked_reason(
        &e,
        &p,
        "SELECT * FROM orders o LEFT JOIN goods PIVOT(sum(amount) FOR month IN ('JAN', 'FEB')) m ON o.id = m.id",
        None,
    );
    assert_eq!(reason, "UNSUPPORTED_TABLE_FORM");
}

#[test]
fn pivot_on_kept_side_injects_inside() {
    // 保留侧：注入落在 PIVOT 内部的基表因子上（列形态不变，语义保持）
    let e = engine(Dialect::Snowflake);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods PIVOT(sum(amount) FOR month IN ('JAN', 'FEB')) m",
        None,
    )
    .expect("executable");
    assert!(
        sql.contains("FROM (SELECT * FROM goods WHERE goods.create_by = :ds_0) goods PIVOT"),
        "{sql}"
    );
}

#[test]
fn unpivot_registered_in_dialect_data_and_rejected_on_nullable_side() {
    let e = engine(Dialect::Snowflake);
    let p = policy_goods();
    let reason = blocked_reason(
        &e,
        &p,
        "SELECT * FROM orders o LEFT JOIN goods UNPIVOT(value FOR name IN (jan, feb)) u ON o.id = u.id",
        None,
    );
    assert_eq!(reason, "UNSUPPORTED_TABLE_FORM");
}

#[test]
fn expression_position_in_table_reference_rejected_when_matched() {
    // sqlite `x IN t`：表达式位置的表引用——没有可注入位，命中规则即拒绝
    let e = engine(Dialect::Sqlite);
    let p = policy_goods();
    let reason = blocked_reason(&e, &p, "SELECT * FROM orders WHERE goods_id IN goods", None);
    assert_eq!(reason, "UNSUPPORTED_TABLE_FORM");
}

#[test]
fn view_without_rule_rejected() {
    // Scenario: 没有规则的视图被拒
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let catalog: Catalog = serde_json::from_str(
        r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"v_goods","tags":["view"],"columns":[{"name":"id"}]}]}]}"#,
    )
    .expect("catalog");
    let reason = blocked_reason(&e, &p, "SELECT * FROM v_goods", Some(&catalog));
    assert_eq!(reason, "VIEW_WITHOUT_RULE");
}

#[test]
fn view_with_rule_is_injectable() {
    // 目录标视图但有对应规则：按规则注入放行
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["v_goods"]);
    let catalog: Catalog = serde_json::from_str(
        r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"v_goods","tags":["view"],"columns":[{"name":"id"}]}]}]}"#,
    )
    .expect("catalog");
    match e.guard_with_principal(
        "SELECT * FROM v_goods",
        &p,
        &bindings(),
        None,
        Some(&catalog),
    ) {
        Ok(Guarded::Execute { sql, .. }) => {
            assert!(sql.contains("v_goods.create_by = :ds_0"), "{sql}");
        }
        Ok(Guarded::Blocked(report)) => {
            panic!("view with rule passes: {}", report.to_canonical_json())
        }
        Err(err) => panic!("view with rule passes: {err}"),
    }
}

#[test]
fn guard_without_filter_masks_columns_when_row_rules_present_elsewhere() {
    // 评审发现（2026-12-21）：行规则 + 列规则并存、查询只触及「有列规则无
    // 行规则」的表且不带过滤时，空注入计划分支曾直接返回原文——脱敏静默
    // 失效而 metadata.masked_columns 仍承诺 >0（fail-open）。修复后产物必须
    // 来自列改写副本。
    let doc: PolicyDoc = serde_json::from_str(
        r#"{
        "use_dialect_defaults": false,
        "row_rules": [{"table": "members", "predicate": {"kind": "compare",
            "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}}],
        "column_rules": [{"select": {"kind": "column_pattern", "pattern": "*_phone"},
            "action": {"kind": "mask", "template": {"kind": "keep_edges", "prefix": 3, "suffix": 4}}}]
    }"#,
    )
    .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let catalog: Catalog = serde_json::from_str(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "customers", "complete": true,
            "columns": [
              {"name": "id", "nullable": false},
              {"name": "phone", "nullable": true, "tags": ["pii"]}
            ]}]}]}"#,
    )
    .expect("catalog");
    let e = engine(Dialect::Postgres);
    let Guarded::Execute { sql, metadata, .. } = e
        .guard_with_principal(
            "SELECT phone FROM customers",
            &p,
            &bindings(),
            None,
            Some(&catalog),
        )
        .expect("guard call")
    else {
        panic!("expected execute");
    };
    assert_eq!(metadata.masked_columns, 1);
    assert_ne!(
        sql, "SELECT phone FROM customers",
        "产物不得为未脱敏原文: {sql}"
    );
}

#[test]
fn multi_statement_rejected_in_policy_path() {
    // 拦截/放行成对性注记：MULTI_STATEMENT 在 guard 通道按设计无放行侧
    // （guard 恒拒多语句）；放行侧语义由 analyze 通道的多语句作用域测试
    // （tests/query_understanding.rs）承载，非红线缺口。
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let reason = blocked_reason(&e, &p, "SELECT 1; SELECT * FROM goods", None);
    assert_eq!(reason, "MULTI_STATEMENT");
}

#[test]
fn unprotected_tables_untouched_and_table_function_passes() {
    // Requirement: 不受保护的表不动 + Scenario: 表函数不再是拒绝理由
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    for sql in [
        "SELECT * FROM orders",
        "SELECT * FROM generate_series(1, 3) g",
    ] {
        let sql = release(&e, &p, sql, None).expect("executable");
        assert!(!sql.contains("create_by"), "{sql}");
    }
}

#[test]
fn values_root_blocked_identical_to_direct_check() {
    // Scenario: VALUES 根语句不含注入条件——VALUES 不是只读语句，判定先行
    // 拦下（BLOCKED_ROOT 与直接判定逐字节相同）；「按策略放行不含注入条件」
    // 的场景以不触_firewall 的等价形态（无表引用的查询）在
    // unprotected_tables_untouched_and_table_function_passes 覆盖。
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let filter = filter_create_by();
    let direct = e.check("VALUES (1), (2)", &p);
    let guarded = e
        .guard_with_principal("VALUES (1), (2)", &p, &bindings(), Some(&filter), None)
        .expect("guard call");
    let Guarded::Blocked(report) = guarded else {
        panic!("values root blocked by the firewall");
    };
    assert_eq!(report.verdict, direct.verdict);
    assert_eq!(report.code, direct.code);
}

// ── 5 产物保真（Requirement: 产物复核）──────────────────────────────

#[test]
fn identifier_quote_follows_dialect_and_reference() {
    // Requirement: 限定名保留引号形态（006-2.10：postgres 与 mysql 各一条）
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(&e, &p, "SELECT * FROM \"Goods\"", None).expect("executable");
    assert!(sql.contains("\"Goods\".create_by = :ds_0"), "{sql}");

    let e = engine(Dialect::Mysql);
    let p = Policy::new(
        serde_json::from_str::<PolicyDoc>(
            r#"{"use_dialect_defaults": false, "row_rules": [{"table": "Goods", "predicate": {"kind": "compare", "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}}]}"#,
        )
        .expect("doc"),
        Dialect::Mysql,
    )
    .expect("policy");
    let sql = release(&e, &p, "SELECT * FROM `Goods`", None).expect("executable");
    assert!(sql.contains("`Goods`.create_by = :ds_0"), "{sql}");
}

#[test]
fn literals_preserved_verbatim() {
    // Scenario: 字面量逐个保留
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods WHERE note = 'it''s' AND price = 0.50 AND id = $1",
        None,
    )
    .expect("executable");
    assert!(sql.contains("'it''s'"), "{sql}");
    assert!(sql.contains("0.50"), "{sql}");
    assert!(sql.contains("$1"), "{sql}");
    assert!(sql.contains("goods.create_by = :ds_0"), "{sql}");
}

#[test]
fn repeated_release_byte_stable_and_not_stacking() {
    // Requirement: 重复放行互不叠加且逐字节稳定
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let first = release(&e, &p, "SELECT * FROM goods", None).expect("first");
    let second = release(&e, &p, "SELECT * FROM goods", None).expect("second");
    assert_eq!(first, second);
    assert_eq!(first.matches(":ds_").count(), 1, "只注入一遍: {first}");
}

#[test]
fn missing_subject_binding_is_input_error_without_sql() {
    // Requirement: 主体属性在放行时绑定（row-predicates）
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let empty = SubjectBindings::default();
    match e.guard_with_principal("SELECT * FROM goods", &p, &empty, None, None) {
        Ok(Guarded::Execute { sql, .. }) => panic!("missing binding must not produce SQL: {sql}"),
        Ok(Guarded::Blocked(report)) => {
            panic!(
                "missing binding is an input error, not a block: {}",
                report.to_canonical_json()
            )
        }
        Err(err) => {
            let text = format!("{err}");
            assert!(
                text.contains("user"),
                "error names the missing attribute: {text}"
            );
        }
    }
}

// ── 5.3 闭环样例：解析 → 改树 → 重绘 → 再解析 → 复核（每方言十条）────────

fn closure_samples(dialect: Dialect) -> Vec<&'static str> {
    match dialect {
        Dialect::Postgres => vec![
            "SELECT * FROM goods",
            "SELECT * FROM goods WHERE price > 10",
            "SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id",
            "SELECT o.id FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
            "SELECT * FROM goods a FULL JOIN goods b ON a.id = b.id",
            "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
            "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
            "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
            "SELECT * FROM (SELECT * FROM goods) s",
            "SELECT * FROM goods UNION SELECT * FROM goods",
        ],
        Dialect::Mysql => vec![
            "SELECT * FROM goods",
            "SELECT * FROM `Goods` WHERE price > 10",
            "SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id",
            "SELECT o.id FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
            "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
            "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
            "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
            "SELECT * FROM (SELECT * FROM goods) s",
            "SELECT * FROM goods WHERE note = 'it\\'s'",
            "SELECT o.id FROM orders o, goods g WHERE o.goods_id = g.id",
        ],
        Dialect::Sqlite => vec![
            "SELECT * FROM goods",
            "SELECT * FROM goods WHERE price > 10",
            "SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id",
            "SELECT o.id FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
            "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
            "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
            "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
            "SELECT * FROM (SELECT * FROM goods) s",
            "SELECT * FROM goods UNION ALL SELECT * FROM goods",
            "SELECT o.id FROM orders o, goods g WHERE o.goods_id = g.id",
        ],
        _ => Vec::new(),
    }
}

#[test]
fn closure_roundtrip_samples_three_dialects() {
    // 006 任务 6.4 闭环原型（不进产品代码，测试即原型）：解析 → 改树 → 重绘
    // → 再解析 → 复核（再判定 PASS + 表引用集合一致）；重绘稳定比例记录在案。
    let mut stable = 0usize;
    let mut total = 0usize;
    for dialect in [Dialect::Postgres, Dialect::Mysql, Dialect::Sqlite] {
        let e = engine(dialect);
        let p = policy_goods();
        for sql in closure_samples(dialect) {
            total += 1;
            let first = match e.guard_with_principal(sql, &p, &bindings(), None, None) {
                Ok(Guarded::Execute { sql, .. }) => sql,
                Ok(Guarded::Blocked(report)) => {
                    panic!(
                        "closure sample must release: {sql} → {}",
                        report.to_canonical_json()
                    )
                }
                Err(err) => panic!("closure sample must release: {sql} → {err}"),
            };
            // 再解析复核：产物自检已在引擎内做过一次；这里再验一次 verdict
            // 与注入条件存在性，并验证二次放行逐字节稳定（重绘稳定）。
            let second = release(&e, &p, sql, None).expect("stable");
            assert_eq!(first, second, "重绘不稳定: {sql}");
            stable += 1;
            assert!(first.contains(":ds_0"), "{sql} → {first}");
            let recheck = e.check(&first, &p);
            assert_eq!(recheck.verdict, Verdict::Pass, "{sql} → {first}");
        }
    }
    // 重绘稳定比例记录在案（本轮实测 30/30 = 100%）
    assert_eq!(stable, total, "closure samples all stable");
}

// ── 评审回归：行级规则旁路面（2026-12-19 评审循环闭环）──────────────────

#[test]
fn table_shorthand_union_branch_injected() {
    // 集合体位置的 TABLE 简写（等价 SELECT * FROM t）不得旁路行级规则：
    // 简写分支包装成带 WHERE 的 SELECT，两个分支各注入一处条件
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(&e, &p, "SELECT * FROM goods UNION TABLE goods", None).expect("executable");
    assert_eq!(
        sql.matches("create_by = :ds_").count(),
        2,
        "两个分支各一处: {sql}"
    );
    assert!(
        sql.contains("(SELECT * FROM goods WHERE goods.create_by = :ds_1)"),
        "简写分支被包装: {sql}"
    );
}

#[test]
fn filter_still_applies_when_site_has_no_row_rule() {
    // 过滤条件折算的临时规则不依赖站点命中策略规则：主表无规则时过滤照注
    // （评审缺陷：原先 matched 为空就整体跳过，过滤被静默丢弃）
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql =
        release(&e, &p, "SELECT * FROM orders", Some(&filter_create_by())).expect("executable");
    assert!(sql.contains("orders.create_by = :ds_0"), "{sql}");
}

#[test]
fn valueless_predicate_still_injects() {
    // IsNull 等无值谓词不产占位符，注入照常发生（命中与否看计划项数而不是
    // 占位符数——评审缺陷：原先 params 为空即整段放行原文）
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": true}}]}"#,
    )
    .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    let sql = release(&e, &p, "SELECT * FROM goods", None).expect("executable");
    assert!(sql.contains("goods.deleted_at IS NOT NULL"), "{sql}");
}

#[test]
fn constant_values_go_through_placeholders_not_literals() {
    // 值一律走绑定参数（row-predicates 规格）：十进制/布尔/空不内联进产物
    // 文本，带过滤条件的完整自检（字面量清单 + 占位符增量）不得报引擎错误
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [
            {"table": "goods", "predicate": {"kind": "compare", "column": "price", "op": "gt", "value": {"kind": "decimal", "text": "9.90"}}},
            {"table": "category", "predicate": {"kind": "compare", "column": "active", "op": "eq", "value": {"kind": "boolean", "value": true}}}
        ]}"#,
    )
    .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods g JOIN category c ON g.category_id = c.id",
        Some(&filter_create_by()),
    )
    .expect("executable");
    assert!(sql.contains("g.price > :ds_0"), "{sql}");
    assert!(sql.contains("c.active = :ds_2"), "{sql}");
    assert!(!sql.contains("9.90"), "十进制值不得内联: {sql}");
    assert!(!sql.contains("= true"), "布尔值不得内联: {sql}");
}

#[test]
fn user_ds_placeholders_are_not_reused() {
    // 用户自带的 :ds_0 与注入编号不撞名（撞名会让两处条件绑到同一个值）：
    // 注入从用户最大序号 +1 起编
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let sql = release(&e, &p, "SELECT * FROM goods WHERE x = :ds_0", None).expect("executable");
    assert!(sql.contains("goods.create_by = :ds_1"), "{sql}");
    assert_eq!(
        sql.matches(":ds_0").count(),
        1,
        "用户的 ds_0 原样保留: {sql}"
    );
}

#[test]
fn cte_or_function_main_table_with_filter_rejected() {
    // 主表形态与 why_not_filter 同口径：CTE/表函数名引用不是基表，过滤
    // 条件注在其输出列上会被调用方的投影别名架空——MAIN_TABLE_NOT_FOUND
    let e = engine(Dialect::Postgres);
    let p = policy_goods();
    let err = release(
        &e,
        &p,
        "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
        Some(&filter_create_by()),
    )
    .expect_err("CTE 主表带过滤必须拒绝");
    assert!(err.contains("MAIN_TABLE_NOT_FOUND"), "{err}");
    let err = release(
        &e,
        &p,
        "SELECT * FROM generate_series(1, 3) g",
        Some(&filter_create_by()),
    )
    .expect_err("表函数主表带过滤必须拒绝");
    assert!(err.contains("MAIN_TABLE_NOT_FOUND"), "{err}");
}

#[test]
fn subject_boolean_binding_goes_through_placeholder() {
    // 绑定值与常量同口径走绑定参数（二轮评审：Boolean/Null/Decimal 内联会被
    // 字面量清单自检判死，该类规则整通道不可用）
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "compare", "column": "active", "op": "eq", "value": {"kind": "subject", "name": "flag"}}}]}"#,
    )
    .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let mut b = SubjectBindings::default();
    b.values
        .insert("flag".to_string(), PredicateValue::Boolean(true));
    let e = engine(Dialect::Postgres);
    match e.guard_with_principal("SELECT * FROM goods", &p, &b, None, None) {
        Ok(Guarded::Execute { sql, params, .. }) => {
            assert!(sql.contains("goods.active = :ds_0"), "{sql}");
            assert!(!sql.contains("true"), "布尔绑定值不得内联: {sql}");
            assert_eq!(params, vec!["ds_0"]);
        }
        Ok(Guarded::Blocked(report)) => panic!("blocked: {}", report.to_canonical_json()),
        Err(err) => panic!("error: {err}"),
    }
}

#[test]
fn table_shorthand_with_other_branch_table_injected() {
    // 二轮评审：简写补记的登记位次不得破坏表集合比较（异名分支 + 简写）
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["b"]);
    let sql = release(&e, &p, "SELECT * FROM a UNION TABLE b", None).expect("executable");
    assert!(
        sql.contains("(SELECT * FROM b WHERE b.create_by = :ds_0)"),
        "{sql}"
    );
}

#[test]
fn table_shorthand_of_cte_name_injected() {
    // 二轮评审：简写引用 CTE 名时的 kind 分类时机（宿主 WITH 别名在 pending
    // 队列，先于定义体消费）不得与产物侧 TableFactor 钩子错位
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["t"]);
    let sql = release(&e, &p, "WITH t AS (SELECT * FROM goods) TABLE t", None).expect("executable");
    assert!(
        sql.contains("(SELECT * FROM t WHERE t.create_by = :ds_0)"),
        "{sql}"
    );
}

#[test]
fn filter_path_avoids_user_ds_placeholders() {
    // 001 旧路径（无行级规则策略 + 过滤条件）与逐表路径同一撞名避让口径：
    // 用户自带 :ds_0 时注入从 ds_1 起编，用户占位符原样保留
    let doc: PolicyDoc = serde_json::from_str(r#"{"use_dialect_defaults": false}"#).expect("doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    let sql = release(
        &e,
        &p,
        "SELECT * FROM goods WHERE x = :ds_0",
        Some(&filter_create_by()),
    )
    .expect("executable");
    assert!(sql.contains("goods.create_by = :ds_1"), "{sql}");
    assert_eq!(sql.matches(":ds_0").count(), 1, "用户占位符原样保留: {sql}");
}

// ═════════════════════════════════════════════════════════════════════════════

// ---- 变异测试补漏（2026-12-20）：guard_with_principal 的 mask 函数预检 ----
// 原案想走逐表注入产物自检（engine.rs:732/733 合取）杀变异，实测被前置列检查
// 短路：mask 模板所需函数与 forbidden_functions 冲突时列检查阶段即
// COLUMN_DENIED（reason=MASK_FUNCTION_FORBIDDEN），inject_per_table 的自检在
// 现行语义下不可达。732/733 改判 B 类登记（见 docs/mutation-baseline.md），
// 本测试改钉 principal 通道的前置拒绝行为。
#[test]
fn per_table_mask_function_denied_upfront() {
    let doc: PolicyDoc = serde_json::from_str(
        r#"{
        "use_dialect_defaults": false,
        "forbidden_functions": ["left"],
        "row_rules": [{"table": "members", "predicate": {"kind": "compare",
            "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}}],
        "column_rules": [{"select": {"kind": "column_pattern", "pattern": "*_phone"},
            "action": {"kind": "mask", "template": {"kind": "keep_edges", "prefix": 3, "suffix": 4}}}]
    }"#,
    )
    .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let catalog: Catalog = serde_json::from_str(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "members", "complete": true,
            "columns": [
              {"name": "id", "nullable": false},
              {"name": "name", "nullable": true},
              {"name": "phone", "nullable": true, "tags": ["pii"]},
              {"name": "ssn", "nullable": true, "tags": ["pii"]}
            ]}]}]}"#,
    )
    .expect("catalog");
    let filter = RowFilter::Eq {
        column: "owner".to_string(),
    };
    let e = engine(Dialect::Postgres);
    match e.guard_with_principal(
        "SELECT name, phone FROM members",
        &p,
        &bindings(),
        Some(&filter),
        Some(&catalog),
    ) {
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

// ---- 杀伤：engine.rs:701:39 replace + with * in Engine::inject_per_table
// 注入参数编号：行级规则先吃掉 ds_0，过滤分支从「用户序号偏移 + 已产参数个数」
// 续编 → ds_1。变异错乘（0 * 1 = 0）→ 过滤参数也叫 ds_0，params 重复、产物两处
// :ds_0（两个条件绑到同一个值）。现有 params 断言只有单参数 ds_0 场景，故漏。
#[test]
fn filter_params_number_after_rule_params() {
    let e = engine(Dialect::Postgres);
    let p = policy_with_rules(&["members"]);
    let filter = RowFilter::Eq {
        column: "id".to_string(),
    };
    match e.guard_with_principal(
        "SELECT id FROM members",
        &p,
        &bindings(),
        Some(&filter),
        None,
    ) {
        Ok(Guarded::Execute { sql, params, .. }) => {
            assert_eq!(params, vec!["ds_0", "ds_1"], "{sql}");
            assert!(sql.contains("members.create_by = :ds_0"), "{sql}");
            assert!(sql.contains("members.id = :ds_1"), "{sql}");
        }
        Ok(Guarded::Blocked(report)) => {
            panic!("blocked: {}", report.to_canonical_json())
        }
        Err(err) => panic!("error: {err}"),
    }
}

/// 无行级规则策略：过滤条件折算成主表上的临时行级规则（006 口径），
/// 走 guard_with_principal → inject_and_selfcheck 的主通道。
fn policy_no_row_rules() -> Policy {
    let doc: PolicyDoc =
        serde_json::from_str(r#"{"use_dialect_defaults": false, "row_rules": []}"#)
            .expect("policy doc");
    Policy::new(doc, Dialect::Postgres).expect("policy")
}

/// 杀 render.rs:14:5（main_table_alias -> Option<PIdent> with None）。
/// 主表带别名 g 时注入限定名必须取别名（engine.rs:469 唯一消费点 →
/// scope::plan 的 alias 入参）；变异回落主表名 → 产物是作用域内不存在的
/// goods.create_by，而产物自检只重解析+重判定（语法合法即放行），拦不住。
/// 现有用例全用无别名主表（SELECT * FROM goods/orders/members），本条补别名面。
#[test]
fn filter_path_injects_with_main_table_alias() {
    let e = engine(Dialect::Postgres);
    let p = policy_no_row_rules();
    let sql =
        release(&e, &p, "SELECT * FROM goods g", Some(&filter_create_by())).expect("executable");
    assert!(sql.contains("g.create_by = :ds_0"), "{sql}");
    assert!(!sql.contains("goods.create_by"), "{sql}");
}
