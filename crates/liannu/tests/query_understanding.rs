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

// ── 杀伤：catalog.rs:270:55 replace || with && in Catalog::merge
//          catalog.rs:310:36 delete ! in Catalog::merge（FK 非空守卫取反）
//          catalog.rs:313:36 delete ! in Catalog::merge（tags 非空守卫取反）
// 既有 merge 用例只覆盖「后加入覆盖列」与完整标记，未覆盖空字段分片必须保留
// base 的 tags/FK（守卫取反即整表字段被空分片抹掉），也未覆盖 case_sensitive 取或。
#[test]
fn catalog_merge_preserves_base_fields_and_case_policy() {
    let base = Catalog::from_json(
        r#"{"version": 1, "schemas": [{"name": "public", "complete": true,
            "tables": [{"name": "orders", "complete": true, "tags": ["fact"],
            "columns": [{"name": "id", "nullable": false}],
            "foreign_keys": [{"columns": ["customer_id"], "ref_table": "customers",
            "ref_columns": ["id"], "cardinality": "many_to_one"}]}]}]}"#,
    )
    .expect("base");
    // 同表空字段分片（无 columns/tags/foreign_keys），只带收紧的大小写策略
    let shard = Catalog::from_json(
        r#"{"version": 1, "case_sensitive": true, "schemas": [{"name": "public",
            "complete": true, "tables": [{"name": "orders", "complete": true}]}]}"#,
    )
    .expect("shard");
    let merged = base.merge(shard);
    // case_sensitive 取或：base=false + shard=true → true（&& 则错降为 false）
    assert!(
        merged.case_sensitive,
        "case_sensitive 取或：任一分片为真即为真"
    );
    let orders = &merged.schemas[0].tables[0];
    assert_eq!(
        orders.foreign_keys.len(),
        1,
        "空字段分片不得抹掉 base 的外键"
    );
    assert_eq!(
        orders.tags,
        vec!["fact".to_string()],
        "空字段分片不得抹掉 base 的 tags"
    );
}

// ═══════════════════════════════════════════════════════════════════

// 杀伤：profile.rs:153:9 replace + with - in profile
//       profile.rs:154:9 replace + with * in profile
//       profile.rs:157:32 replace / with % in profile
//       profile.rs:157:9 replace + with - in profile
//       profile.rs:158:25 replace < with <= in profile
//       profile.rs:160:21 replace < with > in profile
//       profile.rs:160:21 replace < with <= in profile
//       profile.rs:309:13 delete match arm TableFactor::Derived{..} in
//         <impl Visitor for MetricsCounter>::pre_visit_table_factor
//       profile.rs:309:72 replace += with *= in …pre_visit_table_factor
//       profile.rs:309:72 replace += with -= in …pre_visit_table_factor
//       profile.rs:281:49 replace += with *= in …pre_visit_query
//       profile.rs:281:49 replace += with -= in …pre_visit_query
// 既有 complexity_score_public_formula 只踩 score=1/3 两点，各项为零时全部
// 躲过；本测试逐项取非零并卡两处档位边界。深度算术按 adapt.rs 四处 enter()
// （Query/Select/TableFactor/Expr 入栈、max 深度）核算：①=6→nesting 1→贡献
// 0；②=3；③=5；④⑤=7→nesting 1→贡献 0，故各子案的评分只由被测项决定。
#[test]
fn complexity_score_terms_and_band_boundaries() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // ① 派生表项：score = 1 + 1 = 2（derived_tables 首次非零）
    let a = e.analyze("SELECT * FROM (SELECT 1) AS t", &p, None);
    assert_eq!(a.profile.metrics.derived_tables, 1);
    assert_eq!(a.profile.complexity_score, 2);
    // ② 集合分支项：score = 1 + 2 = 3（根查询块 SetOperation 记 2）
    let b = e.analyze("SELECT 1 UNION SELECT 2", &p, None);
    assert_eq!(b.profile.metrics.set_operation_branches, 2);
    assert_eq!(b.profile.complexity_score, 3);
    // ③ IN÷100 项：score = 1 + 100/100 = 2（整数除法首次非零；<100 时 ±0 无差）
    let list = (1..=100)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let c = e.analyze(
        &format!("SELECT id FROM orders WHERE id IN ({list})"),
        &p,
        None,
    );
    assert_eq!(c.profile.metrics.max_in_list_length, 100);
    assert_eq!(c.profile.complexity_score, 2);
    // ④ Medium 下边界：score = 1 + 2×2 = 5（两个标量子查询；深度 7 → 贡献 0）
    //    158:25（<→<=）变异落 Low、160:21（<→>）变异落 High，均被本断言杀
    let d = e.analyze("SELECT (SELECT 1), (SELECT 2) FROM orders", &p, None);
    assert_eq!(d.profile.complexity_score, 5);
    assert_eq!(
        d.profile.complexity_band,
        liannu::profile::ComplexityBand::Medium
    );
    // ⑤ High 下边界：score = 1 + 2×7 = 15（七个平行标量子查询，深度不加深）
    //    160:21（<→<=）变异落 Medium，被本断言杀
    let items = std::iter::repeat_n("(SELECT 1)", 7)
        .collect::<Vec<_>>()
        .join(", ");
    let f = e.analyze(&format!("SELECT {items} FROM orders"), &p, None);
    assert_eq!(f.profile.complexity_score, 15);
    assert_eq!(
        f.profile.complexity_band,
        liannu::profile::ComplexityBand::High
    );
}

// 杀伤：profile.rs profile() 评分式 joins 加项（+ → -）：analyze 画像面的
// 连接贡献此前只在 guard 通道钉（complexity_counts_joins_metric 钉的是
// complexity_metrics 拷贝），本测试钉 analyze 通道。
#[test]
fn profile_score_counts_join_edges_on_analyze_path() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze("SELECT a FROM t1 JOIN t2 ON t1.id = t2.id", &p, None);
    assert_eq!(a.profile.metrics.joins, 1);
    // score = 1 基础 + 1 连接
    assert_eq!(a.profile.complexity_score, 2);
}

// 杀伤：profile.rs complexity_metrics 评分式的 set_operation_branches 与
//         window_functions 加项（+ → - / *；window 项在修复前恒 0 等价，
//         行为发现 1 的「3 条 B」真身，修复落位后可杀）
// 既有评分钉全在 analyze 画像面；限额通道（limit findings 与 guard 同源消费的
// 就是这个函数）对这两个加项零钉。本测试钉死限额 finding 里的 score 参数值：
// 集合分支 +2（UNION ALL）、窗口 +1、2 层派生表 derived=2、nesting=+1、
// IN 300 = +3：score = 1+2+2+1+1+3 = 10；三个变异分别得 5 / 7 / 9，均被钉死。
#[test]
fn limit_channel_pins_complexity_score_additive_terms() {
    let in_list = (1..=300)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "(SELECT count(*) OVER () FROM (SELECT 1 FROM (SELECT 1 FROM base_table)) AS x \
         WHERE id IN ({in_list})) UNION ALL (SELECT 1)"
    );
    let doc: PolicyDoc =
        serde_json::from_str(r#"{"use_dialect_defaults": false, "max_complexity": 5}"#)
            .expect("policy doc");
    let p = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    // 限额 findings 只在 guard 通道消费（analyze 画像面另有评分钉）
    let liannu::Guarded::Blocked(report) = e
        .guard_with_principal(
            &sql,
            &p,
            &liannu::authorization::SubjectBindings::default(),
            None,
            None,
        )
        .expect("guard call")
    else {
        panic!("score 10 超限 5，必须拦截");
    };
    let f = report
        .findings
        .iter()
        .find(|f| f.code == liannu::Code::LimitNotEnforced)
        .expect("必须有 COMPLEXITY finding");
    assert_eq!(
        f.params.get("score").and_then(|v| v.as_i64()),
        Some(10),
        "评分式加项（集合分支、窗口）任一被变异即失配: {:?}",
        f.params
    );
}

// 杀伤：profile.rs:205:32 delete ! in join_edges_from_models
//       （cartesian: j.has_condition 取反被删——ON 边落 true、CROSS 边落 false，
//        两侧各一条断言夹杀；现有测试对 join_graph 零断言）
// kind 词表与取反语义已按 adapt.rs:1056-1076 核实（inner/cross；has_condition
// = 约束非 None）；逗号连接只进 from_groups，是唯一 cartesian=true 的来源是
// CROSS JOIN。
#[test]
fn join_graph_edges_carry_kind_pairs_and_cartesian_flag() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze(
        "SELECT * FROM orders o JOIN customers c ON o.customer_id = c.id",
        &p,
        None,
    );
    // joins 指标 = 边数（模型侧同步，profile.rs:147）
    assert_eq!(a.profile.metrics.joins, 1);
    let edge = &a.profile.join_graph[0];
    assert_eq!((edge.left.as_str(), edge.right.as_str()), ("o", "c"));
    assert_eq!(edge.kind, "inner");
    assert!(!edge.cartesian, "有 ON 条件的边不是笛卡尔积");
    assert_eq!(
        edge.equijoin_pairs,
        vec![("customer_id".to_string(), "id".to_string())]
    );
    let b = e.analyze("SELECT * FROM orders CROSS JOIN customers", &p, None);
    let edge = &b.profile.join_graph[0];
    assert_eq!(edge.kind, "cross");
    assert!(edge.cartesian, "无条件的 CROSS JOIN 是笛卡尔积");
}

// 杀伤：profile.rs:334:13 delete match arm Expr::Function(f) in
//         <impl Visitor for MetricsCounter>::pre_visit_expr
//       profile.rs:339:45 replace += with *= in …pre_visit_expr
//       profile.rs:339:45 replace += with -= in …pre_visit_expr
//       profile.rs:342:54 replace += with *= in …pre_visit_expr
//       profile.rs:342:54 replace += with -= in …pre_visit_expr
#[test]
fn metrics_function_terms() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze("SELECT count(id), upper(name) FROM orders", &p, None);
    assert_eq!(a.profile.metrics.function_calls, 2);
    assert_eq!(a.profile.metrics.distinct_functions, 2);
    // count 在 AGGREGATES 词表、upper 不在
    assert_eq!(a.profile.metrics.aggregate_functions, 1);
}

// 杀伤：profile.rs:357:41 replace += with *= in …pre_visit_expr
//       profile.rs:357:41 replace += with -= in …pre_visit_expr
//       profile.rs:359:13 delete match arm Expr::BinaryOp{op, ..} in …pre_visit_expr
//       profile.rs:361:43 replace += with *= in …pre_visit_expr
//       profile.rs:361:43 replace += with -= in …pre_visit_expr
//       profile.rs:369:13 delete match arm Expr::IsTrue(_) | … | Expr::Like{..}
//         | Expr::SimilarTo{..} in …pre_visit_expr
//       profile.rs:377:41 replace += with *= in …pre_visit_expr
//       profile.rs:377:41 replace += with -= in …pre_visit_expr
// 谓词词表只有 IN / IS* / LIKE / SIMILAR TO（比较/算术二元运算不计）。
#[test]
fn metrics_predicate_or_and_in_terms() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // 谓词 = IN + LIKE + IS NULL = 3；Or 链两个节点；字面量 7/8/9/'a%' = 4
    let b = e.analyze(
        "SELECT id FROM orders WHERE id IN (7, 8, 9) OR name LIKE 'a%' OR note IS NULL",
        &p,
        None,
    );
    assert_eq!(b.profile.metrics.predicates, 3);
    assert_eq!(b.profile.metrics.or_count, 2);
    assert_eq!(b.profile.metrics.max_in_list_length, 3);
    assert_eq!(b.profile.metrics.literals, 4);
}

// 杀伤：profile.rs:368:13 delete match arm Expr::Case{..} in …pre_visit_expr
//       profile.rs:368:58 replace += with *= in …pre_visit_expr
//       profile.rs:368:58 replace += with -= in …pre_visit_expr
#[test]
fn metrics_case_count() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let c = e.analyze(
        "SELECT CASE WHEN amount > 0 THEN 1 ELSE 0 END FROM orders",
        &p,
        None,
    );
    assert_eq!(c.profile.metrics.case_count, 1);
}

// 杀伤：profile.rs pre_visit_statement 写集合循环（contains 取反 → 单写语句
//         write_tables 恒空）
//       write_targets 全分支（删除任一 match arm → 对应形态断言退回空集；
//         平铺 DELETE 走 delete.from、MySQL 多表走 tables、TRUNCATE/DROP 多目标
//         全量收集）
// 历史：write_target 曾读 MySQL 专用 delete.tables（平铺 DELETE 恒空集）且 DDL
// 未映射——「承诺写集合恒漏单」已修复（行为发现 2/3），断言由登记改为钉死。
#[test]
fn write_tables_cover_dml_targets() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // ① INSERT：写 archive、读 orders（读侧顺带钉住）
    let ins = e.analyze("INSERT INTO archive SELECT id FROM orders", &p, None);
    assert_eq!(ins.profile.write_tables, vec!["archive".to_string()]);
    assert_eq!(ins.profile.read_tables, vec!["orders".to_string()]);
    // ② UPDATE
    let upd = e.analyze("UPDATE orders SET amount = 1", &p, None);
    assert_eq!(upd.profile.write_tables, vec!["orders".to_string()]);
    // ③ 平铺 DELETE FROM t：目标在 delete.from（修复前恒空集）
    let del = e.analyze("DELETE FROM orders WHERE id = 1", &p, None);
    assert_eq!(del.profile.write_tables, vec!["orders".to_string()]);
    // ③' MySQL 多表删除形态（tables 字段路径；目标源异名——同名会掩盖
    // tables 臂被删后的回退误杀）
    let em = engine(Dialect::Mysql);
    let pm = policy(Dialect::Mysql);
    let del_m = em.analyze("DELETE orders FROM backup", &pm, None);
    assert_eq!(del_m.profile.write_tables, vec!["orders".to_string()]);
    // ③'' 同名目标去重（contains 取反变异的杀伤：重复写不得重复入列）
    let dup = e.analyze("DELETE FROM orders; DELETE FROM orders", &p, None);
    assert_eq!(dup.profile.write_tables, vec!["orders".to_string()]);
    // ④ TRUNCATE（多目标全量收集）
    let trn = e.analyze("TRUNCATE orders", &p, None);
    assert_eq!(trn.profile.write_tables, vec!["orders".to_string()]);
    let trn2 = e.analyze("TRUNCATE a, b", &p, None);
    assert_eq!(
        trn2.profile.write_tables,
        vec!["a".to_string(), "b".to_string()]
    );
    // ⑤ DDL：CREATE TABLE / DROP TABLE / ALTER TABLE / MERGE INTO（修复前恒空）
    let ctl = e.analyze("CREATE TABLE orders (id INT)", &p, None);
    assert_eq!(ctl.profile.write_tables, vec!["orders".to_string()]);
    let drp = e.analyze("DROP TABLE a, b", &p, None);
    assert_eq!(
        drp.profile.write_tables,
        vec!["a".to_string(), "b".to_string()]
    );
    let alt = e.analyze("ALTER TABLE orders ADD COLUMN c INT", &p, None);
    assert_eq!(alt.profile.write_tables, vec!["orders".to_string()]);
    let mrg = e.analyze(
        "MERGE INTO orders USING src ON orders.id = src.id WHEN MATCHED THEN UPDATE SET amount = 1",
        &p,
        None,
    );
    assert_eq!(mrg.profile.write_tables, vec!["orders".to_string()]);
    // ⑥ DROP 非表对象不进写集合（object_type 过滤——SCHEMA/VIEW/INDEX 的
    // 名字不是「写到的表」）；FOREIGN TABLE 是表类对象，照常收
    let drs = e.analyze("DROP SCHEMA s", &p, None);
    assert_eq!(drs.profile.write_tables, Vec::<String>::new());
    let drv = e.analyze("DROP VIEW v", &p, None);
    assert_eq!(drv.profile.write_tables, Vec::<String>::new());
    let drf = e.analyze("DROP FOREIGN TABLE ft", &p, None);
    assert_eq!(drf.profile.write_tables, vec!["ft".to_string()]);
    // ⑥' MySQL DROP INDEX：names 是索引名不是表
    let dri = em.analyze("DROP INDEX i ON orders", &pm, None);
    assert_eq!(dri.profile.write_tables, Vec::<String>::new());
    // ⑦ DELETE FROM 逗号多目标（MySQL 旧式第二形态）全量收集
    let del2 = em.analyze("DELETE FROM a, b USING c", &pm, None);
    assert_eq!(
        del2.profile.write_tables,
        vec!["a".to_string(), "b".to_string()]
    );
    // ⑦' 表值函数目标不是可静态归属的基表（与读侧 args:None 口径一致）
    let gen = e.analyze("DELETE FROM generate_series(1, 10)", &p, None);
    assert_eq!(gen.profile.write_tables, Vec::<String>::new());
    // ⑧ MySQL 多表 UPDATE：JOIN 链上两表皆可写
    let upd2 = em.analyze("UPDATE a JOIN b SET a.x = 1", &pm, None);
    assert_eq!(
        upd2.profile.write_tables,
        vec!["a".to_string(), "b".to_string()]
    );
    // ⑨ COPY 数据装载（owner 裁决轮补收）：Postgres COPY FROM 目标在
    //   source（TO 导出是读，不进写集合）；Snowflake COPY INTO <table> 是
    //   写、COPY INTO @stage 卸载目标不是表（非表对象不收口径）
    let cpf = e.analyze("COPY orders FROM '/data.csv'", &p, None);
    assert_eq!(cpf.profile.write_tables, vec!["orders".to_string()]);
    let cpt = e.analyze("COPY orders TO '/data.csv'", &p, None);
    assert_eq!(cpt.profile.write_tables, Vec::<String>::new());
    let es = engine(Dialect::Snowflake);
    let ps = policy(Dialect::Snowflake);
    let cpi = es.analyze("COPY INTO orders FROM @stage", &ps, None);
    assert_eq!(cpi.profile.write_tables, vec!["orders".to_string()]);
    let cpl = es.analyze("COPY INTO @stage FROM orders", &ps, None);
    assert_eq!(cpl.profile.write_tables, Vec::<String>::new());
    // ⑩ BigQuery 省略 FROM 的 DELETE：目标落在 WithoutKeyword 形态的 from
    //   （parse_delete 的 BigQuery 分支 tables 恒空），多目标全量收集
    let eb = engine(Dialect::Bigquery);
    let pb = policy(Dialect::Bigquery);
    let dnb = eb.analyze("DELETE a, b WHERE x = 1", &pb, None);
    assert_eq!(
        dnb.profile.write_tables,
        vec!["a".to_string(), "b".to_string()]
    );
}

// 杀伤：profile.rs pre_visit_expr 的窗口计数行（删除 if f.over.is_some() →
//         window_functions 退回恒 0 死字段）
#[test]
fn window_functions_counted_in_metrics_and_score() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // ① 内联窗口：评分公式承诺「1 基础 + 窗口数」
    let a = e.analyze(
        "SELECT row_number() OVER (ORDER BY id) AS rn FROM t",
        &p,
        None,
    );
    assert_eq!(a.profile.metrics.window_functions, 1);
    assert_eq!(a.profile.complexity_score, 2);
    // ② 命名窗口引用 OVER w 与内联窗口同口径；聚合照常计数
    let b = e.analyze(
        "SELECT sum(x) OVER (), sum(y) OVER w FROM t WINDOW w AS (ORDER BY id)",
        &p,
        None,
    );
    assert_eq!(b.profile.metrics.window_functions, 2);
    assert_eq!(b.profile.metrics.aggregate_functions, 2);
    assert_eq!(b.profile.complexity_score, 3);
    // ③ 非窗口聚合不误计
    let c = e.analyze("SELECT count(*) FROM t", &p, None);
    assert_eq!(c.profile.metrics.window_functions, 0);
    assert_eq!(c.profile.complexity_score, 1);
}

// 杀伤：profile.rs:452:5 replace <impl std::fmt::Display for ComplexityBand>::fmt
//         -> std::fmt::Result with Ok(Default::default())（fmt 不写任何字 →
//         complexity_band 串为空；serde snake_case 形态不走 Display，救不了它）
//       interpret.rs:179:9 replace InterpretationReport::verdict_json -> &'static str
//         with ""／with "xyzzy"（starts_with 钉死 PASS，防中间巧合）
//       interpret.rs:185:5 replace render_markdown -> String with String::new()
//       interpret.rs:194:8 delete ! in render_markdown（清白报告多出 ## findings 节）
//       interpret.rs:208:8 delete ! in render_markdown（无目录 → 无语义项 →
//         清白报告多出 ## semantic 节）
//       interpret.rs:107:56 delete ! in interpret（清白侧：filter(|r| r.is_empty())
//         取反 → reason 变 Some("")；拦截侧由 T5b 夹杀）
// 现有解释测试只查含糊词与 verdict 字段，对所有渲染词零断言。
#[test]
fn interpret_renders_clean_report_exactly() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let a = e.analyze("SELECT id FROM orders", &p, None); // PASS：reason 空串
    let explain = liannu::interpret::interpret(&a);
    // reason 为空必须是 None（不产空 reason 行）——107:56 清白侧
    assert_eq!(explain.reason, None);
    assert_eq!(explain.profile_summary.complexity_score, 1);
    // Display 词（452:5 的唯一消费面之一）
    assert_eq!(explain.profile_summary.complexity_band, "low");
    let text = liannu::interpret::render_text(&explain);
    assert!(text.starts_with("verdict: PASS\n"));
    assert!(!text.contains("reason:"));
    assert!(text.contains("complexity: 1 (low)"));
    let md = liannu::interpret::render_markdown(&explain);
    assert!(md.starts_with("# liannu interpret\n"));
    assert!(md.contains("- verdict: **PASS**"));
    assert!(!md.contains("## findings"), "无发现不得产 findings 节");
    assert!(!md.contains("## semantic"), "无语义项不得产 semantic 节");
}

// 杀伤：interpret.rs:14:9 replace crate::report::Severity::severity_word ->
//         &'static str with ""／with "xyzzy"（[- [block] ] 断言 + 直接词表断言）
//       interpret.rs:107:56 delete ! in interpret（拦截侧：reason 变 None）
// 现有解释测试对所有渲染词零断言。
#[test]
fn interpret_renders_finding_and_error_words() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // 级别词全表直钉（severity_word 是文字输出唯一来源）
    assert_eq!(liannu::Severity::Block.severity_word(), "block");
    assert_eq!(liannu::Severity::Error.severity_word(), "error");
    // 拦截级：ForbiddenFunc（缺省策略下 pg_sleep 单发现，engine_e2e 先例）
    let blocked = e.analyze("SELECT pg_sleep(1)", &p, None);
    let explain = liannu::interpret::interpret(&blocked);
    // 107:56 拦截侧：取反后 reason 丢失
    assert!(
        explain
            .reason
            .as_deref()
            .unwrap_or("")
            .starts_with("FORBIDDEN_FUNC"),
        "reason: {:?}",
        explain.reason
    );
    let text = liannu::interpret::render_text(&explain);
    assert!(text.contains("verdict: BLOCKED"));
    assert!(text.contains("- [block] FORBIDDEN_FUNC"));
    assert!(text.contains("reason: FORBIDDEN_FUNC"));
    let md = liannu::interpret::render_markdown(&explain);
    assert!(md.contains("## findings"));
    assert!(md.contains("FORBIDDEN_FUNC"));
    // 错误级：解析失败 → PARSE_ERROR
    let errored = e.analyze("SELECT FROM", &p, None);
    let text = liannu::interpret::render_text(&liannu::interpret::interpret(&errored));
    assert!(text.contains("verdict: ERROR"));
    assert!(text.contains("- [error] PARSE_ERROR"));
    // 语义节正例（ghost 列带目录 → SEM.002）
    let sem = e.analyze("SELECT ghost_col FROM orders", &p, Some(&catalog()));
    let md = liannu::interpret::render_markdown(&liannu::interpret::interpret(&sem));
    assert!(md.contains("## semantic"));
    assert!(md.contains("SEM.002"));
}

// ═══════════════════════════════════════════════════════════════════

// ---- 杀伤：resolve.rs:1027:35 replace == with != 与 1027:58 replace && with || in
//          <impl Visitor for ScopeBuilder<'a>>::post_visit_table_factor
// 既有路径只测单来源派生表；派生表回填扫描（rev 找「Derived 且 scope 空」）一旦
// 错把 scope 回填到同层真表，派生表来源 scope 永远空置 → d.v 落 CatalogMissing。
#[test]
fn derived_table_scope_backfill_targets_derived_entry() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT d.v, o.id FROM (SELECT 1 AS v) d JOIN orders o ON true",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    // d.v：限定名命中派生表别名 d → 经子作用域输出列归属（table = 别名 d）
    let v = resolved
        .columns
        .iter()
        .find(|c| c.qualifier.as_deref() == Some("d"))
        .expect("d.v recorded");
    assert_eq!(v.status, liannu::resolve::ResolveStatus::Resolved, "{v:?}");
    assert_eq!(v.table.as_deref(), Some("d"), "{v:?}");
    // o.id：真表别名照常归属（变异版走目录路径不受影响，防止假绿）
    let id = resolved
        .columns
        .iter()
        .find(|c| c.qualifier.as_deref() == Some("o"))
        .expect("o.id recorded");
    assert_eq!(
        id.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{id:?}"
    );
    assert_eq!(id.table.as_deref(), Some("o"), "{id:?}");
}

// ---- 杀伤：resolve.rs:1063:55 replace >= with < 与 1064:39 replace - with / in
//          <impl Visitor for ScopeBuilder<'a>>::pre_visit_expr
// 限定段引号轴必须取「倒数第二段（表别名）」的引号形态。`>=`→`<` 让 2 段限定名
// 恒走 else（引号轴恒 false）、`-`→`/` 错取末段（列）的引号——PG 上 "D"→折叠
// "d" ≠ 引号定义 "D" → NotFound。正向小写对照保证测试本身不恒红。
#[test]
fn qualifier_quote_axis_exact_for_postgres() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    // 引号定义的派生表别名：限定段按原文精确，"D" 必须命中 "D"
    let analysis = e.analyze(
        r#"SELECT "D".id FROM (SELECT 1 AS id) AS "D""#,
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let id = resolved
        .columns
        .iter()
        .find(|c| c.text == "id")
        .expect("quoted-D id recorded");
    assert_eq!(
        id.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{id:?}"
    );
    assert_eq!(id.table.as_deref(), Some("D"), "{id:?}");
    // 镜像：同拼写小写引号两侧，正确版同样 Resolved（对照不恒红）
    let analysis = e.analyze(
        r#"SELECT "d".id FROM (SELECT 1 AS id) AS "d""#,
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let id = resolved
        .columns
        .iter()
        .find(|c| c.text == "id")
        .expect("quoted-d id recorded");
    assert_eq!(
        id.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{id:?}"
    );
}

// ---- 杀伤：resolve.rs:319:13 delete match arm TableFactor::TableFunction{expr,
//          alias, ..} in ScopeBuilder<'a>::classify_table_factor
// TABLE(expr) 无方言门（sqlparser 0.64）：归类 Function 来源、别名 tf 参与
// 限定名匹配；列归属走「目录缺失：说不清」（不猜）。删臂落 `_` 兜底臂：
// Unrecognized 且无别名 → 限定名 tf 查无来源 → NotFound。
// 现场核对：TABLE(get_data()) 的可解析性 + catalog_missing 结果的 source/table
// 恒 None（报告断言 source==Some(Function) 与现源码不符，草案已收窄）。
#[test]
fn table_function_reference_reports_catalog_missing() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT tf.x FROM TABLE(get_data()) AS tf",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let x = resolved
        .columns
        .iter()
        .find(|c| c.text == "x" && c.qualifier.as_deref() == Some("tf"))
        .expect("tf.x recorded");
    assert_eq!(
        x.status,
        liannu::resolve::ResolveStatus::CatalogMissing,
        "{x:?}"
    );
}

// ---- 杀伤：resolve.rs:369:35 replace - with + in ScopeBuilder<'a>::table_source
// `parts.len() - 2` 错成 `+` → schema 局部变量恒 None → 带 schema 段的引用也参与
// CTE 匹配（`public.x` 被当 CTE）。正确版：schema 限定 → 非 CTE、目录查无 → Table
// （SEM.001 另行报告，不影响归属表 kind）。
#[test]
fn schema_qualified_reference_never_matches_cte() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "WITH x AS (SELECT 1 AS v) SELECT * FROM public.x",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let x = resolved
        .tables
        .iter()
        .find(|t| t.name == "x")
        .expect("x reference recorded");
    assert_eq!(x.kind, liannu::resolve::SourceKind::Table, "{x:?}");
    assert_eq!(x.schema.as_deref(), Some("public"), "{x:?}");
}

// ---- 杀伤：resolve.rs:432:9 replace ScopeBuilder<'a>::cte_scope_of -> Option<usize>
//          with Some(1)
// 同名/多 CTE 时定义体作用域按「最近定义 + 祖先链」取；Some(1) 把一切 CTE 引用
// 错挂第一个 CTE（a）体 → b 的输出列 [w] 查不到 → NotFound。
#[test]
fn cte_scope_follows_latest_matching_definition() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "WITH a AS (SELECT 1 AS v), b AS (SELECT 2 AS w) SELECT w FROM b",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let w = resolved
        .columns
        .iter()
        .find(|c| c.text == "w")
        .expect("w recorded");
    assert_eq!(w.status, liannu::resolve::ResolveStatus::Resolved, "{w:?}");
    assert_eq!(w.table.as_deref(), Some("b"), "{w:?}");
}

// ---- 杀伤：resolve.rs:525:9 replace ScopeBuilder<'a>::expand_wildcard with ()
// 星号展开是派生表输出列的唯一来源：体置空后外层引用查无 id → NotFound。
#[test]
fn star_expansion_inherits_derived_outputs() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT id FROM (SELECT * FROM orders) d",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let id = resolved
        .columns
        .iter()
        .find(|c| c.text == "id")
        .expect("id recorded");
    assert_eq!(
        id.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{id:?}"
    );
}

// ---- 杀伤：resolve.rs:644:34 replace > with < in ScopeBuilder<'a>::resolve_one
// 同一限定名命中多个来源（两个别名都是 o）必须报 Ambiguous；变异取 first →
// Resolved。同一事实进语义通道（SEM.003）。
#[test]
fn duplicate_qualifier_reported_ambiguous() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT o.id FROM orders o JOIN customers o ON true",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let id = resolved
        .columns
        .iter()
        .find(|c| c.qualifier.as_deref() == Some("o"))
        .expect("o.id recorded");
    assert_eq!(
        id.status,
        liannu::resolve::ResolveStatus::Ambiguous,
        "{id:?}"
    );
    assert!(
        sem_rules(&analysis).contains(&"SEM.003"),
        "{:?}",
        analysis.semantic
    );
}

// ---- 杀伤：resolve.rs:652:23 replace += with -= in ScopeBuilder<'a>::resolve_one
// 相关引用的向上深度：内层 o.customer_id 在派生表子作用域里本层只有 customers，
// 上跳一层命中 orders o → depth 1。`+=`→`-=` 在首次上跳时 0−1 下溢（debug 直接
// panic；depth 数值断言兜底 release 口径）。
// 作用域层级：根 0 → IN 子查询 1 → 派生表 2；派生表内的 o.customer_id 先查
// 本层 customers，再上跳子查询层与根层，depth=2。
#[test]
fn correlated_reference_reports_upward_depth() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT o.id FROM orders o WHERE o.id IN (SELECT c FROM (SELECT o.customer_id AS c FROM customers) d)",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    assert_eq!(resolved.columns.len(), 4, "{:?}", resolved.columns);
    for col in &resolved.columns {
        assert_eq!(
            col.status,
            liannu::resolve::ResolveStatus::Resolved,
            "{}",
            col.text
        );
    }
    // 内层 o.customer_id（scope 2 = 派生表体）：上跳子查询层与根层 → depth 2
    let inner = resolved
        .columns
        .iter()
        .find(|c| c.text == "customer_id")
        .expect("inner o.customer_id recorded");
    assert_eq!(inner.scope, 2, "{inner:?}");
    assert_eq!(inner.depth, 2, "{inner:?}");
    assert_eq!(inner.table.as_deref(), Some("o"), "{inner:?}");
    // 外层 o.id：本层命中，depth 0
    let outer = resolved
        .columns
        .iter()
        .find(|c| c.text == "id" && c.qualifier.as_deref() == Some("o"))
        .expect("outer o.id recorded");
    assert_eq!(outer.depth, 0, "{outer:?}");
}

#[test]
fn expression_subquery_gets_independent_scope() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "SELECT id FROM orders WHERE customer_id IN (SELECT id FROM customers WHERE id = orders.customer_id)",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    assert_eq!(resolved.scopes.len(), 2, "{:?}", resolved.scopes);
    assert_eq!(resolved.scopes[1].parent, Some(0));
    assert_eq!(
        resolved.scopes[1].origin,
        Some(liannu::resolve::ScopeOrigin::Subquery)
    );
    for col in &resolved.columns {
        assert_eq!(
            col.status,
            liannu::resolve::ResolveStatus::Resolved,
            "{col:?}"
        );
    }
    assert_eq!(resolved.columns.len(), 5, "{:?}", resolved.columns);
    let outer_id = resolved
        .columns
        .iter()
        .find(|c| c.text == "id" && c.scope == 0)
        .expect("outer id");
    assert_eq!(outer_id.table.as_deref(), Some("orders"));
    let inner_id = resolved
        .columns
        .iter()
        .find(|c| c.text == "id" && c.scope == 1)
        .expect("inner id");
    assert_eq!(inner_id.table.as_deref(), Some("customers"));
    let correlated = resolved
        .columns
        .iter()
        .find(|c| c.text == "customer_id" && c.scope == 1)
        .expect("correlated orders.customer_id");
    assert_eq!(correlated.table.as_deref(), Some("orders"));
    assert_eq!(correlated.depth, 1, "{correlated:?}");
    let outer_lhs = resolved
        .columns
        .iter()
        .find(|c| c.text == "customer_id" && c.scope == 0)
        .expect("outer customer_id");
    assert_eq!(outer_lhs.depth, 0, "{outer_lhs:?}");
}

// ---- 杀伤：resolve.rs:883:5 replace render_expr_brief -> String with "xyzzy".into()
//          与 resolve.rs:883:5 replace render_expr_brief -> String with String::new()
// 未命名表达式列的输出名走解析器 Display 渲染（`1 + 1` → "1 + 1"），经派生表
// 输出列继承参与外层引用匹配；两变异的命名（"xyzzy"/""）都不匹配 → NotFound。
#[test]
fn unnamed_expression_output_name_uses_display() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        r#"SELECT "1 + 1" FROM (SELECT 1 + 1 FROM orders) d"#,
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    assert_eq!(resolved.columns.len(), 1, "{:?}", resolved.columns);
    let one = &resolved.columns[0];
    assert_eq!(one.text, "1 + 1", "{one:?}");
    assert_eq!(
        one.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{one:?}"
    );
}

// ---- 杀伤：resolve.rs:316:13 delete match arm TableFactor::NestedJoin{..} in
//          ScopeBuilder<'a>::classify_table_factor
// 嵌套连接本身不产生来源（成员由遍历逐个归类）：星号展开里没有 "*" 占位列，
// 外层引号星号引用 "*" NotFound。删臂落 `_` 兜底：嵌套连接多记一个 Unrecognized
// 来源 → 展开多出 "*" 输出列，经派生表继承被 "*" 命中 → Resolved。
// （报告标注：观测路径较绕、依赖继承链，评审若判不值可改登 C。）
#[test]
fn nested_join_records_no_phantom_source() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        r#"SELECT "*" FROM (SELECT * FROM (orders o JOIN customers c ON true)) d"#,
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let star = resolved
        .columns
        .iter()
        .find(|c| c.text == "*")
        .expect("\"*\" reference recorded");
    assert_eq!(
        star.status,
        liannu::resolve::ResolveStatus::NotFound,
        "{star:?}"
    );
}

// ---- 杀伤：resolve.rs:386:38 replace - with + in ScopeBuilder<'a>::table_source
// （报告漏起草的第 14 条，ALL-missed.txt 在案）`parts.len() - 2` 错成 `+` 只影响
// 目录查找的 schema_ref（L384-390，与 L369 的 CTE 判定是两处独立代码）→
// schema_ref 恒 None → 按搜索路径命中 public.t。目录里两个同名表分属
// public/private：正确版按限定段命中 private.t（含 secret）→ Resolved；
// 变异版命中 public.t（只有 id）→ NotFound。
#[test]
fn qualified_schema_segment_drives_catalog_lookup() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let cat = Catalog::from_json(
        r#"{"version": 1, "default_schema": "public",
            "schemas": [
              {"name": "public", "complete": true,
               "tables": [{"name": "t", "complete": true,
                           "columns": [{"name": "id", "nullable": false}]}]},
              {"name": "private", "complete": true,
               "tables": [{"name": "t", "complete": true,
                           "columns": [{"name": "id", "nullable": false},
                                       {"name": "secret", "nullable": true}]}]}
            ]}"#,
    )
    .expect("catalog");
    let analysis = e.analyze("SELECT secret FROM private.t", &p, Some(&cat));
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    let secret = resolved
        .columns
        .iter()
        .find(|c| c.text == "secret")
        .expect("secret recorded");
    assert_eq!(
        secret.status,
        liannu::resolve::ResolveStatus::Resolved,
        "{secret:?}"
    );
    assert_eq!(secret.table.as_deref(), Some("t"), "{secret:?}");
}

// ---- 杀伤（一测杀 9）：engine.rs:1088:27 replace > with < / replace > with ==、
//          1090:33 replace += with *= / -=、1092:33 replace += with *= / -=、
//          1096:34 replace += with *= / -=、1102:24 replace += with *=，
//          全部 in Engine::resolve_stage
// 跨语句作用域偏移全家：三语句各带一个 CTE（每句恰 2 个作用域），全局作用域
// 序号必须连续 [0..5]，列引用的 scope 跟随语句偏移 [0,2,4]。
//   `<`/`==`/1102`*=`（scope_base 恒 0）→ 序号重叠 [0,1,0,1,0,1]；
//   `*=` 三条 → stmt2 0*2=0、1*2=2，stmt3 0*4=0、1*4=4，parent 0*4=0，均偏离期望；
//   `-=` 三条 → 0−2 下溢 panic（debug；scope/parent 数值断言兜底 release）。
#[test]
fn multi_statement_scopes_are_offset_contiguously() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze(
        "WITH a AS (SELECT 1 AS v) SELECT v FROM a; \
         WITH b AS (SELECT 2 AS w) SELECT w FROM b; \
         WITH c AS (SELECT 3 AS u) SELECT u FROM c",
        &p,
        Some(&catalog()),
    );
    let resolved = analysis.report.resolved.as_ref().expect("resolved");
    assert_eq!(resolved.scopes.len(), 6, "{:?}", resolved.scopes);
    let indexes: Vec<usize> = resolved.scopes.iter().map(|s| s.index).collect();
    assert_eq!(indexes, vec![0, 1, 2, 3, 4, 5], "{:?}", resolved.scopes);
    // 每句的 CTE 体作用域父指针必须落在本句根作用域上（偏移后的全局序号）
    assert_eq!(resolved.scopes[3].parent, Some(2), "{:?}", resolved.scopes);
    assert_eq!(resolved.scopes[5].parent, Some(4), "{:?}", resolved.scopes);
    // 三个外层列引用的所属作用域随语句偏移 [0,2,4]
    let scope_of = |text: &str| -> usize {
        resolved
            .columns
            .iter()
            .find(|c| c.text == text)
            .unwrap_or_else(|| panic!("{text} reference recorded"))
            .scope
    };
    assert_eq!(resolved.columns.len(), 3, "{:?}", resolved.columns);
    assert_eq!(scope_of("v"), 0, "{:?}", resolved.columns);
    assert_eq!(scope_of("w"), 2, "{:?}", resolved.columns);
    assert_eq!(scope_of("u"), 4, "{:?}", resolved.columns);
}

// ---- 杀伤：engine.rs:1320:40 replace >= with < in expr_name
// 限定直通列的血缘来源取 AST 限定段（别名 o）。变异把 `parts.len() >= 2` 错成
// `<` → 限定段恒 None → 本测在无目录口径下跑（回填循环只对 report.resolved
// 生效；带目录时回填会用 resolved.table 顶回同值 "o"，杀不动——与报告落点的
// 差异，见文件头注 3）→ 边退化 Unknown，被 Direct + Some("o") 断言杀。
#[test]
fn lineage_qualified_source_keeps_ast_qualifier() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT o.id FROM orders o", &p, None);
    let edges = &analysis.lineage.edges;
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(edges[0].target, "id");
    assert_eq!(
        edges[0].source_table.as_deref(),
        Some("o"),
        "{:?}",
        edges[0]
    );
    assert_eq!(edges[0].source_column.as_deref(), Some("id"));
    assert_eq!(edges[0].relation, liannu::lineage::EdgeRelation::Direct);
}

// ---- 杀伤：engine.rs:1321:40 replace - with / in expr_name
// 多段限定名取倒数第二段：`len - 2` 与 `len / 2` 仅在 5 段以上错位
// （5/2=2 取到 c，正确取 d；2/3/4 段两版同值，现有测试覆盖不到）。
#[test]
fn lineage_multi_part_qualifier_takes_penultimate() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT a.b.c.d.e FROM t", &p, None);
    let edges = &analysis.lineage.edges;
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(edges[0].target, "e");
    assert_eq!(
        edges[0].source_table.as_deref(),
        Some("d"),
        "{:?}",
        edges[0]
    );
    assert_eq!(edges[0].source_column.as_deref(), Some("e"));
    assert_eq!(edges[0].relation, liannu::lineage::EdgeRelation::Direct);
}

// ---- 杀伤：engine.rs:923:25 delete match arm
//          sqlparser::ast::SelectItem::ExprWithAlias{expr, alias} in Engine::lineage_stage
// 别名列：目标名 = 别名 x，来源沿表达式回填到 orders.id（需目录；无目录时正确版
// 边也是 Unknown，见文件头注 4）。删臂落 `_` 兜底 → 输出列记成 "*" 且丢来源。
#[test]
fn lineage_alias_projection_keeps_source() {
    let e = engine(Dialect::Postgres);
    let p = policy(Dialect::Postgres);
    let analysis = e.analyze("SELECT id AS x FROM orders", &p, Some(&catalog()));
    let edges = &analysis.lineage.edges;
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert_eq!(edges[0].target, "x", "{:?}", edges[0]);
    assert_eq!(edges[0].relation, liannu::lineage::EdgeRelation::Direct);
    assert_eq!(edges[0].source_table.as_deref(), Some("orders"));
    assert_eq!(edges[0].source_column.as_deref(), Some("id"));
}
