//! 003 的关键规格场景：名字解析（specs/name-resolution）、目录（specs/catalog）、
//! 语义校验（specs/semantic-validation）、画像（specs/query-profile）、血缘与解释。

#![allow(clippy::disallowed_methods)]

use liannu::catalog::{Catalog, TableLookup};
use liannu::{Analysis, Dialect, Engine, EngineOptions, Policy, PolicyDoc, Verdict};

const CATALOG_JSON: &str = r#"{
  "version": 1,
  "dialect": "postgres",
  "case_sensitive": false,
  "default_schema": "public",
  "schemas": [{
    "name": "public", "complete": true,
    "tables": [{
      "name": "orders", "complete": true, "tags": ["fact"],
      "primary_key": ["id"],
      "columns": [
        {"name": "id", "type": "bigint", "nullable": false},
        {"name": "customer_id", "type": "bigint", "nullable": false,
         "tags": [], "comment": "下单客户"},
        {"name": "amount", "type": "numeric(10,2)", "nullable": true, "tags": ["amount"]}
      ],
      "foreign_keys": [
        {"columns": ["customer_id"], "ref_schema": "public",
         "ref_table": "customers", "ref_columns": ["id"], "cardinality": "many_to_one"}
      ]
    }, {
      "name": "customers", "complete": true,
      "columns": [
        {"name": "id", "type": "bigint", "nullable": false},
        {"name": "name", "type": "text", "nullable": true}
      ]
    }]
  }]
}"#;

fn catalog() -> Catalog {
    Catalog::from_json(CATALOG_JSON).expect("catalog")
}

fn engine(dialect: Dialect) -> Engine {
    Engine::new(dialect, EngineOptions::default()).expect("engine")
}

fn policy(dialect: Dialect) -> Policy {
    Policy::new(PolicyDoc::default(), dialect).expect("policy")
}

/// 023：表类匹配口径 = 方言事实 + 目录策略（更严格者）——find_table 调用方的迁移样板。
fn table_mode(c: &Catalog, dialect: Dialect) -> liannu::dialect::MatchMode {
    dialect
        .pack()
        .identifier_matching
        .with_policy_stricter(c.case_sensitive)
        .table_mode()
}

// ── 目录 ────────────────────────────────────────────────────

#[test]
fn catalog_roundtrip_and_merge() {
    let c = catalog();
    // 序列化往返一致
    let text = liannu::catalog::to_canonical_json(&c);
    let c2 = Catalog::from_json(&text).expect("roundtrip");
    assert_eq!(c, c2);
    // 摘要：同目录同摘要、换目录换摘要
    let d1 = c.digest();
    let d2 = c.digest();
    assert_eq!(d1, d2);
    assert!(d1.starts_with("blake3:"));
    let mut c3 = c.clone();
    c3.schemas[0].tables[0]
        .columns
        .push(liannu::catalog::Column {
            name: "extra".to_string(),
            r#type: None,
            nullable: true,
            tags: Vec::new(),
            comment: None,
        });
    assert_ne!(c3.digest(), d1);
}

#[test]
fn catalog_merge_later_wins_and_completeness() {
    let base = catalog();
    // 分片：public.orders 的部分形态（不完整）→ 合并后仍不完整
    let shard: Catalog = Catalog::from_json(
        r#"{"version": 1, "schemas": [{"name": "public", "complete": false,
            "tables": [{"name": "orders", "complete": false,
            "columns": [{"name": "id", "nullable": false}]}]}]}"#,
    )
    .expect("shard");
    let merged = base.clone().merge(shard);
    // 后加入的覆盖（列只剩 id），完整标记「全部完整才完整」→ false
    let orders = &merged.schemas[0].tables[0];
    assert_eq!(orders.columns.len(), 1);
    assert!(!orders.complete);
    assert!(!merged.schemas[0].complete);
}

#[test]
fn completeness_guards_not_found() {
    let c = catalog();
    let mode = table_mode(&c, Dialect::Postgres);
    // 所在 schema 完整且没有该表 → 可判不存在
    assert!(matches!(
        c.find_table(Some(("public", false)), ("missing_table", false), mode),
        TableLookup::NotFound
    ));
    // schema 不完整 → 不判不存在
    let partial = Catalog::from_json(
        r#"{"version": 1, "schemas": [{"name": "public", "complete": false,
            "tables": []}]}"#,
    )
    .expect("partial");
    assert!(matches!(
        partial.find_table(
            Some(("public", false)),
            ("anything", false),
            table_mode(&partial, Dialect::Postgres)
        ),
        TableLookup::Incomplete
    ));
    // 限定了不存在的 schema → SchemaMissing（目录可能不完整）
    assert!(matches!(
        c.find_table(Some(("other_db", false)), ("t", false), mode),
        TableLookup::SchemaMissing
    ));
}

/// 023：目录匹配感知引号——同一目录，带引号引用按引号轴、未引号按折叠轴。
#[test]
fn find_table_is_quote_aware() {
    let c = foo_catalog(false);
    // PostgreSQL：引号精确——"FOO" ≠ foo、"foo" = foo；未引号 FOO 折叠命中
    let pg = table_mode(&c, Dialect::Postgres);
    assert!(matches!(
        c.find_table(Some(("public", false)), ("FOO", true), pg),
        TableLookup::NotFound
    ));
    assert!(matches!(
        c.find_table(Some(("public", false)), ("foo", true), pg),
        TableLookup::Found(_, _)
    ));
    assert!(matches!(
        c.find_table(Some(("public", false)), ("FOO", false), pg),
        TableLookup::Found(_, _)
    ));
    // SQLite：引号也折叠——"FOO" 命中
    let sl = table_mode(&c, Dialect::Sqlite);
    assert!(matches!(
        c.find_table(Some(("public", false)), ("FOO", true), sl),
        TableLookup::Found(_, _)
    ));
    // Oracle：未引号折大写——emp 对目录 EMP 命中
    let orc = Catalog::from_json(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "EMP", "complete": true,
            "columns": [{"name": "id", "nullable": false}]}]}]}"#,
    )
    .expect("catalog");
    assert!(matches!(
        orc.find_table(None, ("emp", false), table_mode(&orc, Dialect::Oracle)),
        TableLookup::Found(_, _)
    ));
    // 目录策略收紧（case_sensitive=true）：方言事实让位于更严格者
    let cs = foo_catalog(true);
    assert!(matches!(
        cs.find_table(
            Some(("public", false)),
            ("FOO", false),
            table_mode(&cs, Dialect::Postgres)
        ),
        TableLookup::NotFound
    ));
}

#[test]
fn find_table_search_path_obeys_catalog_matching_mode() {
    let c = Catalog::from_json(
        r#"{"version": 1, "case_sensitive": true, "default_schema": "Foo",
            "schemas": [{"name": "foo", "complete": true,
            "tables": [{"name": "t", "complete": true,
            "columns": [{"name": "id", "nullable": false}]}]}]}"#,
    )
    .expect("catalog");
    assert!(matches!(
        c.find_table(None, ("t", false), table_mode(&c, Dialect::Postgres)),
        TableLookup::SchemaMissing
    ));
}

#[test]
fn postgres_catalog_canonical_spelling_is_preserved() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = Catalog::from_json(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "Foo", "complete": true,
            "columns": [{"name": "id", "nullable": false}]}]}]}"#,
    )
    .expect("catalog");

    let quoted = e.analyze(r#"SELECT id FROM public."Foo""#, &p, Some(&c));
    assert!(!sem_rules(&quoted).contains(&"SEM.001"));
    let resolved = quoted.report.resolved.as_ref().expect("resolved");
    assert!(resolved
        .tables
        .iter()
        .any(|table| { table.name == "Foo" && table.catalog.as_deref() == Some("Foo") }));

    let unquoted = e.analyze("SELECT id FROM public.foo", &p, Some(&c));
    assert!(sem_rules(&unquoted).contains(&"SEM.001"));
}

#[test]
fn catalog_validation_rejects_bad_input() {
    assert!(Catalog::from_json(r#"{"schemas": []}"#).is_err()); // 缺 version
    assert!(Catalog::from_json(r#"{"version": 0, "schemas": []}"#).is_err());
    assert!(Catalog::from_json("{}").is_err());
}

// ── 名字解析 ────────────────────────────────────────────────

#[test]
fn resolved_section_shape_and_sources() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis: Analysis = e.analyze(
        "SELECT o.id, c.name FROM orders o JOIN customers c ON o.customer_id = c.id",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    // 每个列引用都有归属
    assert_eq!(
        resolved.columns.len(),
        4,
        "o.id, c.name, o.customer_id, c.id（投影 2 + ON 两侧 2）"
    );
    for col in &resolved.columns {
        assert_eq!(
            col.status,
            liannu::resolve::ResolveStatus::Resolved,
            "{}",
            col.text
        );
    }
    // 作用域父子
    assert!(resolved.scopes[0].parent.is_none());
}

#[test]
fn unqualified_names_resolve_via_catalog() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT id, amount FROM orders", &p, Some(&catalog()));
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let statuses: Vec<_> = resolved.columns.iter().map(|c| c.status).collect();
    assert_eq!(statuses.len(), 2);
    for c in &resolved.columns {
        assert_eq!(
            c.status,
            liannu::resolve::ResolveStatus::Resolved,
            "{}",
            c.text
        );
        assert_eq!(c.column.as_deref(), Some(c.text.as_str()));
    }
    let _ = statuses;
}

#[test]
fn cte_reference_resolves_through_scope() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "WITH top AS (SELECT id, amount FROM orders) SELECT * FROM top WHERE amount > 10",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    // 外层 WHERE 的 amount 引用 CTE 输出列（根作用域；CTE 体内的 amount
    // 归属 orders——各自正确）
    let amounts: Vec<_> = resolved
        .columns
        .iter()
        .filter(|c| c.text == "amount" && c.scope == 0)
        .collect();
    assert!(!amounts.is_empty(), "外层 WHERE amount 应有归属记录");
    for a in amounts {
        assert_eq!(a.status, liannu::resolve::ResolveStatus::Resolved, "{a:?}");
        // 归属到 CTE `top`（评审发现 C-P1-2：此前 CTE 体来源泄漏进根作用域，
        // 归属错误地落在 orders 上——测试当时只断言 Resolved，掩盖了错路径）
        assert_eq!(a.table.as_deref(), Some("top"), "{a:?}");
    }
}

#[test]
fn nested_cte_bodies_resolve_in_order() {
    // 回归（三次评审缺陷 1 的 resolve 侧）：定义体的注册插到队首——嵌套 WITH
    // 的 x 引用解析为 CTE 而非真表；外层 v 经 a 的输出列归属到 a
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "WITH a AS (WITH x AS (SELECT 1 AS v) SELECT v FROM x), b AS (SELECT 1 AS w) SELECT v FROM a",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let v_refs: Vec<_> = resolved
        .columns
        .iter()
        .filter(|c| c.text == "v" && c.status == liannu::resolve::ResolveStatus::Resolved)
        .collect();
    assert_eq!(v_refs.len(), 2, "内层 v 与外层 v 各一条：{resolved:?}");
    // 内层（先序在前）：归属 CTE x；外层：归属 CTE a
    assert_eq!(v_refs[0].table.as_deref(), Some("x"), "{:?}", v_refs[0]);
    assert_eq!(v_refs[0].source, Some(liannu::resolve::SourceKind::Cte));
    assert_eq!(v_refs[1].table.as_deref(), Some("a"), "{:?}", v_refs[1]);
}

#[test]
fn ambiguous_column_marked() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // id 在 orders 与 customers 都有：SELECT id FROM orders o JOIN customers c ON true → 歧义
    let analysis = e.analyze(
        "SELECT id FROM orders o JOIN customers c ON true",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let ambiguous: Vec<_> = resolved
        .columns
        .iter()
        .filter(|c| c.status == liannu::resolve::ResolveStatus::Ambiguous)
        .collect();
    assert!(!ambiguous.is_empty(), "{:?}", resolved.columns);
}

#[test]
fn catalog_missing_marks_not_guessed() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // 没给目录：归属表不出现（resolved 只在被请求时出现）
    let analysis = e.analyze("SELECT id FROM orders", &p, None);
    assert!(analysis.report.resolved.is_none());
    assert!(analysis.report.catalog_digest.is_none());
}

// ── 安全判定不依赖目录 ──────────────────────────────────────

#[test]
fn safety_verdict_unchanged_with_or_without_catalog() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let sql = "SELECT pg_sleep(1) FROM sys_user FOR UPDATE";
    let without = e.check(sql, &p).to_canonical_json();
    let with = e
        .check_with_catalog(sql, &p, Some(&catalog()))
        .to_canonical_json();
    // verdict 与拦截类问题项逐字节相同；带目录的多了 resolved 与目录摘要
    assert!(without.contains("\"verdict\":\"BLOCKED\""));
    assert!(with.contains("\"verdict\":\"BLOCKED\""));
    assert!(with.contains("\"catalog_digest\""));
    assert!(!without.contains("\"catalog_digest\""));
    assert!(!without.contains("\"resolved\""));
    assert!(with.contains("\"resolved\""));
}

// ── 语义校验 ────────────────────────────────────────────────

#[test]
fn sem001_table_missing_reported_only_when_schema_complete() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT * FROM ghost_table", &p, Some(&catalog()));
    assert!(
        analysis.semantic.iter().any(|s| s.rule == "SEM.001"),
        "{:?}",
        analysis.semantic
    );
    // 目录里 orders 存在 → 不报
    let analysis = e.analyze("SELECT * FROM orders", &p, Some(&catalog()));
    assert!(!analysis.semantic.iter().any(|s| s.rule == "SEM.001"));
}

#[test]
fn sem002_column_missing_reported() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT ghost_col FROM orders", &p, Some(&catalog()));
    assert!(
        analysis.semantic.iter().any(|s| s.rule == "SEM.002"),
        "{:?}",
        analysis.semantic
    );
}

#[test]
fn semantic_findings_never_change_verdict() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT ghost_col FROM ghost_table", &p, Some(&catalog()));
    assert_eq!(analysis.report.verdict, Verdict::Pass);
    assert!(analysis
        .semantic
        .iter()
        .any(|s| s.rule == "SEM.001" || s.rule == "SEM.002"));
}

// ── 画像 ────────────────────────────────────────────────────

#[test]
fn fingerprint_ignores_whitespace_case_and_literals() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze("SELECT id FROM orders WHERE amount > 5", &p, None);
    let b = e.analyze("select   ID\nfrom ORDERS where AMOUNT > 100", &p, None);
    assert_eq!(
        a.profile.fingerprint.hash, b.profile.fingerprint.hash,
        "空白、关键字大小写、字面量取值不改变指纹"
    );
    // 结构不同（加一张表）→ 指纹变
    let c = e.analyze(
        "SELECT id FROM orders, customers WHERE amount > 5",
        &p,
        None,
    );
    assert_ne!(a.profile.fingerprint.hash, c.profile.fingerprint.hash);
    // MySQL 可执行注释参与指纹（版本号被解析器丢弃）
    let e2 = engine(Dialect::Mysql);
    let p2 = policy(Dialect::Mysql);
    let d1 = e2.analyze("SELECT 1 /*! AS n */", &p2, None);
    let d2 = e2.analyze("SELECT 1 /*!50110 AS n */", &p2, None);
    assert_eq!(
        d1.profile.fingerprint.hash, d2.profile.fingerprint.hash,
        "版本号被丢弃：不同版本号的可执行注释指纹相同"
    );
}

#[test]
fn complexity_score_public_formula() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // 单表无连接：score = 1
    let a = e.analyze("SELECT id FROM orders", &p, None);
    assert_eq!(a.profile.complexity_score, 1);
    assert_eq!(
        a.profile.complexity_band,
        liannu::profile::ComplexityBand::Low
    );
    // 1 子查询：score = 1 + 2×1 = 3（低）
    let b = e.analyze(
        "SELECT id FROM orders WHERE customer_id IN (SELECT id FROM customers)",
        &p,
        None,
    );
    assert_eq!(b.profile.complexity_score, 3);
    assert_eq!(
        b.profile.complexity_band,
        liannu::profile::ComplexityBand::Low
    );
}

#[test]
fn analysis_entry_points_serialize_identically_for_all_pipeline_paths() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = catalog();
    let options = liannu::advisory::AdvisoryOptions::default();
    let cases = [
        ("SELECT id FROM orders", None),
        ("SELECT ghost_col FROM orders", Some(&c)),
        ("SELECT FROM", Some(&c)),
    ];

    for (sql, catalog) in cases {
        let direct = e.analyze(sql, &p, catalog);
        let unified = e.analyze_with_options(sql, &p, catalog, &options);
        assert_eq!(
            direct.to_canonical_json(),
            unified.to_canonical_json(),
            "serialized analysis differs for {sql}"
        );
    }
}

#[test]
fn profile_depth_uses_parsed_models_across_dialects() {
    let sql = "SELECT * FROM (SELECT * FROM (SELECT 1) AS inner_query) AS outer_query";
    for dialect in [
        Dialect::Postgres,
        Dialect::Mysql,
        Dialect::Sqlite,
        Dialect::Duckdb,
    ] {
        let e = engine(dialect);
        let p = policy(dialect);
        let analysis = e.analyze(sql, &p, None);
        assert_eq!(
            analysis.profile.metrics.nesting_depth, 2,
            "unexpected nesting depth for {dialect:?}"
        );
    }
}

#[test]
fn profile_independent_of_catalog_and_policy() {
    let e = engine(Dialect::Postgres);
    let p1 = policy(Dialect::Postgres);
    let p2 = Policy::new(
        PolicyDoc {
            forbidden_functions: vec!["acme_*".to_string()],
            ..Default::default()
        },
        Dialect::Postgres,
    )
    .expect("policy");
    let a = e.analyze("SELECT id FROM orders", &p1, Some(&catalog()));
    let b = e.analyze("SELECT id FROM orders", &p2, None);
    assert_eq!(a.profile.fingerprint.hash, b.profile.fingerprint.hash);
    assert_eq!(a.profile.metrics.tables, b.profile.metrics.tables);
}

#[test]
fn max_in_list_length_metric() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let sql = "SELECT id FROM orders WHERE id IN (1, 2, 3, 4, 5, 6, 7)";
    let a = e.analyze(sql, &p, None);
    assert_eq!(a.profile.metrics.max_in_list_length, 7);
}

// ── 血缘 ────────────────────────────────────────────────────

#[test]
fn lineage_direct_passthrough_edges() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT id, amount FROM orders", &p, Some(&catalog()));
    let edges = &analysis.lineage.edges;
    assert_eq!(edges.len(), 2);
    assert_eq!(edges[0].target, "id");
    assert_eq!(edges[0].source_table.as_deref(), Some("orders"));
    assert_eq!(edges[0].source_column.as_deref(), Some("id"));
    assert_eq!(edges[0].relation, liannu::lineage::EdgeRelation::Direct);
}

#[test]
fn lineage_unknown_without_catalog_is_stated_not_guessed() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT id, amount FROM orders", &p, None);
    // 目录不在：星号没展开的场景才标 unknown；直通列仍带表名。
    // 这里 SELECT 直通列在无目录时同样有表来源（语法树信息），不是 unknown。
    assert!(!analysis.lineage.edges.is_empty());
    assert!(analysis.lineage.mermaid.starts_with("flowchart LR"));
    // OpenLineage facet 形态带 _producer
    let facet = analysis.lineage.openlineage.as_ref().expect("facet");
    assert_eq!(facet["_producer"], "liannu");
}

#[test]
fn lineage_diff_reports_changes() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let before = e.analyze("SELECT id FROM orders", &p, Some(&catalog()));
    let after = e.analyze("SELECT id, amount FROM orders", &p, Some(&catalog()));
    let diff = liannu::lineage::diff(&before.lineage, &after.lineage);
    assert!(diff
        .columns_changed
        .iter()
        .any(|c| c.column == "amount" && c.status == "added"));
}

// ── 解释报告 ────────────────────────────────────────────────

#[test]
fn explain_no_hedging_words() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT ghost_col FROM orders", &p, Some(&catalog()));
    // 018 迁移：语义解释经 interpret（契约 interpretation/1）。
    let explain = liannu::interpret::interpret(&analysis);
    let text = liannu::interpret::render_text(&explain);
    // 含糊词门禁：不出现「可能」「大概」「maybe」「possibly」
    for word in ["可能", "大概", "maybe", "possibly", "perhaps"] {
        assert!(!text.contains(word), "含糊词 {word} 出现在解释里");
    }
    // 说不清的地方写「未解析」
    assert!(text.contains("unresolved"));
}

#[test]
fn explain_json_semantic_never_changes_verdict() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT ghost_col FROM orders", &p, Some(&catalog()));
    let explain = liannu::interpret::interpret(&analysis);
    assert_eq!(explain.verdict, Verdict::Pass);
    assert_eq!(explain.code, None);
    assert!(!explain.semantic.is_empty());
}

// ── 023 红测：三条已知分歧各一条（先红，实现后转绿；分歧证据见变更 research.md） ──

/// 只有 `foo` 的目录。023 对抗用例的公共底座。
fn foo_catalog(case_sensitive: bool) -> Catalog {
    Catalog::from_json(&format!(
        r#"{{"version": 1, "default_schema": "public", "case_sensitive": {case_sensitive},
            "schemas": [{{"name": "public", "complete": true,
            "tables": [{{"name": "foo", "complete": true,
            "columns": [{{"name": "id", "nullable": false}}]}}]}}]}}"#
    ))
    .expect("catalog")
}

fn sem_rules(a: &Analysis) -> Vec<&'static str> {
    a.semantic.iter().map(|f| f.rule).collect()
}

/// 分歧①：resolve 与 profile 在「带引号 CTE 定义 + 大小写不同引用」上打架。
/// PG 语义：`WITH "Foo" AS … SELECT * FROM foo` 里 `foo` 不是 CTE（引号精确）——
/// 画像必须与血缘同口径把它计为读表；现行为 is_cte 无视引号一律折叠，
/// `foo` 被当 CTE、read_tables 为空（红）。
#[test]
fn profile_and_resolve_agree_on_quoted_cte_postgres() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = foo_catalog(false);
    let a = e.analyze(
        r#"WITH "Foo" AS (SELECT 1 AS x) SELECT * FROM foo"#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|t| t.name == "foo")
        .expect("foo reference recorded");
    assert_ne!(
        foo.kind,
        liannu::resolve::SourceKind::Cte,
        "resolve: 引号精确，foo 不归 CTE"
    );
    assert!(
        a.profile.read_tables.contains(&"foo".to_string()),
        "profile: 与血缘同口径，foo 计入读集合；got {:?}",
        a.profile.read_tables
    );
}

/// 分歧②：catalog 的表匹配丢弃引号信息一律折叠——PG 上 `SELECT * FROM "FOO"`
/// 误判目录表存在（真实 PG 报 relation does not exist）。语义校验必须给出
/// SEM.001（带引号精确比对、不匹配 foo）。
#[test]
fn quoted_table_reference_misses_catalog_for_postgres() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze(r#"SELECT * FROM "FOO""#, &p, Some(&foo_catalog(false)));
    assert!(
        sem_rules(&a).contains(&"SEM.001"),
        "带引号引用应精确比对判表不存在；got {:?}",
        a.semantic
            .iter()
            .map(|f| (&f.rule, &f.message))
            .collect::<Vec<_>>()
    );
    // 同口径镜像：未引号 `FOO` 仍按折叠命中目录（行为不变面）
    let a = e.analyze("SELECT * FROM FOO", &p, Some(&foo_catalog(false)));
    assert!(
        !sem_rules(&a).contains(&"SEM.001"),
        "未引号折叠命中不应误报；got {:?}",
        a.semantic
            .iter()
            .map(|f| (&f.rule, &f.message))
            .collect::<Vec<_>>()
    );
}

/// 分歧③：SQLite 连引号也折叠——`WITH foo AS … SELECT * FROM "FOO"` 里
/// `"FOO"` 应归到 CTE `foo`；现行为带引号即精确 → 漏匹配（红）。
#[test]
fn quoted_cte_reference_folds_for_sqlite() {
    let e = engine(Dialect::Sqlite);
    let p = policy(Dialect::Sqlite);
    let a = e.analyze(
        r#"WITH foo AS (SELECT 1 AS x) SELECT * FROM "FOO""#,
        &p,
        Some(&foo_catalog(false)),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|t| t.name == "FOO")
        .expect("FOO reference recorded");
    assert_eq!(
        foo.kind,
        liannu::resolve::SourceKind::Cte,
        "SQLite 引号也折叠，FOO 归 CTE foo"
    );
    assert!(
        a.profile.read_tables.is_empty(),
        "CTE 引用不计入读集合；got {:?}",
        a.profile.read_tables
    );
}

#[test]
fn catalog_case_sensitivity_does_not_change_cte_resolution_or_profile() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let insensitive = e.analyze(
        "WITH foo AS (SELECT 1 AS id) SELECT id FROM FOO",
        &p,
        Some(&foo_catalog(false)),
    );
    let resolved = insensitive.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|table| table.name == "FOO")
        .expect("FOO reference recorded");
    assert_eq!(foo.kind, liannu::resolve::SourceKind::Cte);
    assert!(insensitive.profile.read_tables.is_empty());

    let sensitive = e.analyze(
        "WITH foo AS (SELECT 1 AS id) SELECT id FROM FOO",
        &p,
        Some(&foo_catalog(true)),
    );
    let resolved = sensitive.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|table| table.name == "FOO")
        .expect("FOO reference recorded");
    assert_eq!(foo.kind, liannu::resolve::SourceKind::Cte);
    assert_eq!(
        sensitive.profile.read_tables,
        insensitive.profile.read_tables
    );
}

#[test]
fn postgres_unquoted_definition_matches_canonical_quoted_reference() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze(
        r#"WITH FOO AS (SELECT 1 AS id) SELECT id FROM "foo""#,
        &p,
        Some(&foo_catalog(false)),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|table| table.name == "foo")
        .expect("foo reference recorded");
    assert_eq!(foo.kind, liannu::resolve::SourceKind::Cte);
    assert!(
        a.profile.read_tables.is_empty(),
        "{:?}",
        a.profile.read_tables
    );
}

/// 023 评审补充：列类匹配的定义侧引号——CTE/派生表输出列带引号定义（`AS "X"`）
/// 时按引号轴执行方言事实。PG 真实语义：`x` 折叠后不等于实际列名 `"X"`（原文保留
/// 大写）→ 报 column 不存在；引用侧带引号按原文精确比对。
#[test]
fn quoted_output_column_is_exact_for_postgres() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = foo_catalog(false);
    // ① 未引号引用 x 撞带引号定义 "X"：折叠不得命中（真实 PG 报 column 不存在）
    let a = e.analyze(
        r#"WITH t AS (SELECT 1 AS "X") SELECT x FROM t"#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let x = resolved
        .columns
        .iter()
        .find(|col| col.text == "x")
        .expect("x reference recorded");
    assert_eq!(
        x.status,
        liannu::resolve::ResolveStatus::NotFound,
        "带引号定义列不得被未引号引用折叠命中"
    );
    // ② 同字面带引号引用精确命中带引号定义列
    let a = e.analyze(
        r#"WITH t AS (SELECT 1 AS "X") SELECT "X" FROM t"#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let xr = resolved
        .columns
        .iter()
        .find(|col| col.text == "X")
        .expect("quoted X reference recorded");
    assert_eq!(
        xr.status,
        liannu::resolve::ResolveStatus::Resolved,
        "同字面引号引用命中带引号定义列"
    );
    // ③ 未引号定义 + 同字面引号引用：引号轴精确、同字面命中（真实 PG 同判）
    let a = e.analyze(
        r#"WITH t AS (SELECT 1 AS x) SELECT "x" FROM t"#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let xq = resolved
        .columns
        .iter()
        .find(|col| col.text == "x")
        .expect("quoted x reference recorded");
    assert_eq!(
        xq.status,
        liannu::resolve::ResolveStatus::Resolved,
        "未引号定义列可被同字面引号引用命中"
    );
}

/// 023 评审追加（逐侧归一键模型，红测先行）：每个名字先按自身引号形态归一再
/// 精确比较。PG 真实语义三钉——①带引号定义 × 未引号同拼写引用不命中（未引号
/// 先折叠：`FOO`→`foo` ≠ `"FOO"`，真实 PG 报 relation 不存在）；②未引号定义
/// × 带引号同折叠拼写命中（定义名折叠存储：`Foo`→`foo` = `"foo"`）；③目录
/// canonical 名按原文参与比较：表 `"FOO"` 对未引号 `FOO` 不命中（SEM.001）。
#[test]
fn per_side_normalization_for_postgres() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = foo_catalog(false);
    // ① 带引号 CTE 定义 "FOO" × 未引号引用 FOO：不归 CTE，落目录表 foo
    let a = e.analyze(
        r#"WITH "FOO" AS (SELECT 1 AS x) SELECT x FROM FOO"#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|t| t.name == "FOO")
        .expect("FOO reference recorded");
    assert_ne!(
        foo.kind,
        liannu::resolve::SourceKind::Cte,
        "未引号引用先折叠，不得命中带引号定义 \"FOO\""
    );
    assert!(
        a.profile.read_tables.contains(&"FOO".to_string()),
        "画像与血缘同口径：FOO 计入读集合；got {:?}",
        a.profile.read_tables
    );
    // ② 未引号 CTE 定义 Foo × 带引号引用 "foo"：折叠后同拼写，命中 CTE
    let a = e.analyze(
        r#"WITH Foo AS (SELECT 1 AS x) SELECT "foo" FROM "foo""#,
        &p,
        Some(&c),
    );
    let resolved = a.report.resolved.as_ref().expect("resolved");
    let foo = resolved
        .tables
        .iter()
        .find(|t| t.name == "foo")
        .expect("quoted foo reference recorded");
    assert_eq!(
        foo.kind,
        liannu::resolve::SourceKind::Cte,
        "未引号定义名折叠存储，同拼写带引号引用命中 CTE"
    );
    // ③ 目录 canonical 名按原文：表 "FOO" 对未引号 FOO 不命中（真实 PG 同报错）
    let cat_upper = Catalog::from_json(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "FOO", "complete": true,
            "columns": [{"name": "id", "nullable": false}]}]}]}"#,
    )
    .expect("catalog");
    let a = e.analyze("SELECT * FROM FOO", &p, Some(&cat_upper));
    assert!(
        sem_rules(&a).contains(&"SEM.001"),
        "目录 canonical 名按原文参与比较：未引号 FOO 折叠后 ≠ FOO，应判表不存在；got {:?}",
        a.semantic
            .iter()
            .map(|f| (&f.rule, &f.message))
            .collect::<Vec<_>>()
    );
    // 镜像：带引号 "FOO" 引用按原文精确命中目录表 FOO
    let a = e.analyze(r#"SELECT * FROM "FOO""#, &p, Some(&cat_upper));
    assert!(
        !sem_rules(&a).contains(&"SEM.001"),
        "带引号同拼写引用命中 canonical 表名，不应误报"
    );
}
