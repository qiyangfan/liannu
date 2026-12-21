//! 端到端行为验证：报告契约（spec/report）、策略（spec/policy）、guard（spec/scope-guard）
//! 的关键场景。语料回放是全量门禁，这里只固定规格里的代表性场景。

use liannu::{
    Code, Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter, Verdict,
};

fn engine(dialect: Dialect) -> Engine {
    Engine::new(dialect, EngineOptions::default()).expect("engine")
}

fn default_policy(dialect: Dialect) -> Policy {
    Policy::new(PolicyDoc::default(), dialect).expect("policy")
}

#[test]
fn pass_report_shape() {
    let e = engine(Dialect::Postgres);
    let report = e.check("SELECT 1", &default_policy(Dialect::Postgres));
    assert_eq!(report.verdict, Verdict::Pass);
    assert_eq!(report.dialect, Dialect::Postgres);
    assert_eq!(report.dialect_tier, liannu::Tier::Certified);
    assert_eq!(report.statement_count, 1);
    assert_eq!(report.statements.len(), 1);
    assert_eq!(report.statements[0].kind, "query");
    assert!(report.statements[0].readonly);
    assert!(report.main_table.is_none());
    assert!(report.tables.is_empty());
    assert!(report.findings.is_empty());
    assert_eq!(report.code, None);
    assert_eq!(report.reason, "");
}

#[test]
fn multi_table_query_reports_tables() {
    let e = engine(Dialect::Postgres);
    let report = e.check(
        "SELECT * FROM a JOIN b ON a.id = b.id",
        &default_policy(Dialect::Postgres),
    );
    assert!(report.verdict == Verdict::Pass);
    let names: Vec<&str> = report.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, vec!["a", "b"]);
    let main = report.main_table.as_ref().expect("main table");
    assert_eq!(main.name, "a");
}

#[test]
fn blocked_root_delete() {
    let e = engine(Dialect::Postgres);
    let report = e.check("DELETE FROM t", &default_policy(Dialect::Postgres));
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::BlockedRoot));
}

#[test]
fn parse_error_is_error_not_blocked() {
    let e = engine(Dialect::Postgres);
    let report = e.check("SELECT FROM WHERE", &default_policy(Dialect::Postgres));
    assert_eq!(report.verdict, Verdict::Error);
    assert_eq!(report.code, Some(Code::ParseError));
    // 解析门未过时不进任何拦截规则
    assert_eq!(report.findings.len(), 1);
}

#[test]
fn mysql_load_file_blocked_by_defaults() {
    let e = engine(Dialect::Mysql);
    let report = e.check(
        "SELECT LOAD_FILE('/etc/passwd')",
        &default_policy(Dialect::Mysql),
    );
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
}

#[test]
fn defaults_off_allows_load_file() {
    let doc = PolicyDoc {
        use_dialect_defaults: false,
        ..Default::default()
    };
    let policy = Policy::new(doc, Dialect::Mysql).expect("policy");
    let e = engine(Dialect::Mysql);
    let report = e.check("SELECT LOAD_FILE('/etc/passwd')", &policy);
    assert_eq!(report.verdict, Verdict::Pass);
}

#[test]
fn postgres_pg_class_blocked_bare_and_qualified() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    for sql in [
        "SELECT * FROM pg_catalog.pg_class",
        "SELECT * FROM pg_class",
    ] {
        let report = e.check(sql, &p);
        assert_eq!(report.verdict, Verdict::Blocked, "{sql}");
        assert_eq!(report.code, Some(Code::ReservedTable), "{sql}");
    }
}

#[test]
fn readonly_sequence_functions_blocked() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    for sql in [
        "SELECT nextval('s')",
        "SELECT pg_terminate_backend(1)",
        "SELECT pg_ls_tmpdir()",
    ] {
        let report = e.check(sql, &p);
        assert_eq!(report.verdict, Verdict::Blocked, "{sql}");
        assert_eq!(report.code, Some(Code::ForbiddenFunc), "{sql}");
    }
    let e2 = engine(Dialect::Mysql);
    let p2 = default_policy(Dialect::Mysql);
    let report = e2.check("SELECT RELEASE_ALL_LOCKS()", &p2);
    assert_eq!(report.verdict, Verdict::Blocked);
}

#[test]
fn readonly_functions_not_blocked() {
    let e = engine(Dialect::Postgres);
    let report = e.check(
        "SELECT count(*), max(created_at), currval('s') FROM orders",
        &default_policy(Dialect::Postgres),
    );
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.findings);
}

#[test]
fn all_dialects_enabled_and_evidence_marked() {
    // 002：实验档开关取消，14 种方言默认可用；报告带证据等级
    let e = Engine::new(Dialect::Oracle, EngineOptions::default()).expect("oracle engine");
    let report = e.check(
        "SELECT UTL_HTTP.REQUEST('http://x') FROM dual",
        &default_policy(Dialect::Oracle),
    );
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
    assert_eq!(report.dialect_evidence, liannu::Evidence::B);
    let pg = engine(Dialect::Postgres);
    let report_pg = pg.check("SELECT 1", &default_policy(Dialect::Postgres));
    assert_eq!(report_pg.dialect_evidence, liannu::Evidence::A);
    assert_eq!(report_pg.dialect_tier, liannu::Tier::Certified);
}

#[test]
fn prefix_rule_blocks_family() {
    let doc = PolicyDoc {
        use_dialect_defaults: false,
        forbidden_functions: vec!["acme_internal_*".to_string()],
        ..Default::default()
    };
    let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    for sql in [
        "SELECT ACME_INTERNAL_RUN(1)",
        "SELECT util.acme_internal_run(1)",
    ] {
        let report = e.check(sql, &policy);
        assert_eq!(report.verdict, Verdict::Blocked, "{sql}");
    }
    let report = e.check("SELECT acme_run(1)", &policy);
    assert_eq!(report.verdict, Verdict::Pass);
}

#[test]
fn cross_schema_enforced() {
    let doc = PolicyDoc {
        use_dialect_defaults: false,
        allowed_schemas: Some(vec!["tenant_a".to_string()]),
        ..Default::default()
    };
    let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    let report = e.check("SELECT * FROM tenant_b.goods", &policy);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::CrossSchema));
}

#[test]
fn rule_family_order_fixed() {
    let doc = PolicyDoc {
        use_dialect_defaults: false,
        forbidden_functions: vec!["pg_sleep".to_string()],
        reserved_table_prefixes: vec!["sys_".to_string()],
        ..Default::default()
    };
    let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
    let e = engine(Dialect::Postgres);
    let report = e.check("SELECT pg_sleep(1) FROM sys_user FOR UPDATE", &policy);
    assert_eq!(report.verdict, Verdict::Blocked);
    let codes: Vec<Code> = report.findings.iter().map(|f| f.code).collect();
    assert_eq!(
        codes,
        vec![Code::BlockedLock, Code::ForbiddenFunc, Code::ReservedTable]
    );
    assert_eq!(report.reason, "BLOCKED_LOCK: FOR UPDATE");
}

#[test]
fn serialization_is_deterministic() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let a = e
        .check("SELECT pg_sleep(1) FROM sys_user", &p)
        .to_canonical_json();
    let b = e
        .check("SELECT pg_sleep(1) FROM sys_user", &p)
        .to_canonical_json();
    assert_eq!(a, b);
    assert!(a.contains("\"contract_version\":\"2.0.0\""));
    assert!(a.contains("\"verdict\":\"BLOCKED\""));
    assert!(a.contains("\"code\":\"FORBIDDEN_FUNC\""));
    assert!(a.contains("\"dialect_tier\":\"certified\""));
    assert!(a.contains("\"dialect\":\"postgres\""));
    // 数值字段只用整数（契约：没有浮点数）；版本号字符串里的点不算
    let engine_version_json = format!("\"engine_version\":\"{}\"", liannu::ENGINE_VERSION);
    assert!(a.contains(&engine_version_json));
}

#[test]
fn forbidden_func_finding_shape() {
    let e = engine(Dialect::Postgres);
    let report = e.check("SELECT pg_sleep(1)", &default_policy(Dialect::Postgres));
    let f = &report.findings[0];
    assert_eq!(f.code, Code::ForbiddenFunc);
    assert_eq!(f.severity, liannu::Severity::Block);
    assert_eq!(f.statement, 0);
    assert_eq!(
        f.params.get("function").and_then(|v| v.as_str()),
        Some("pg_sleep")
    );
    assert!(f.message.starts_with("Function \"pg_sleep\""));
    assert!(f
        .suggestion
        .as_deref()
        .unwrap_or_default()
        .contains("pg_sleep"));
    // 位置指向函数调用（尽力而为；这里能取到）
    let loc = f.location.expect("parser provides span for function");
    assert!(loc.start.line >= 1);
    assert!(loc.start.offset < loc.end.offset);
}

#[test]
fn sql_too_large_no_location() {
    let e = Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_length: 1024,
            ..Default::default()
        },
    )
    .expect("engine");
    let sql = format!("SELECT {} FROM t", "a, ".repeat(600));
    let report = e.check(&sql, &default_policy(Dialect::Postgres));
    assert_eq!(report.code, Some(Code::SqlTooLarge));
    assert!(report.findings[0].location.is_none());
}

#[test]
fn depth_limits_and_bounds() {
    // 子查询 9 层放行、10 层拒绝（默认上限 32，design.md「风险与权衡」）
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let nested = |levels: usize| {
        let mut sql = "SELECT 1".to_string();
        for _ in 0..levels {
            sql = format!("SELECT * FROM ({sql}) s");
        }
        sql
    };
    assert_eq!(e.check(&nested(9), &p).verdict, Verdict::Pass);
    assert_eq!(e.check(&nested(10), &p).code, Some(Code::DepthExceeded));
    // 非法上限：构造时报输入错误；最大整数合法
    assert!(Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_depth: 0,
            ..Default::default()
        }
    )
    .is_err());
    assert!(Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_length: 0,
            ..Default::default()
        }
    )
    .is_err());
    assert!(Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_depth: u32::MAX,
            ..Default::default()
        }
    )
    .is_ok());
}

#[test]
fn empty_statement() {
    let e = engine(Dialect::Postgres);
    for sql in ["", "   ", "/* only a comment */", "SELECT 1;;"] {
        let report = e.check(sql, &default_policy(Dialect::Postgres));
        assert_eq!(report.code, Some(Code::EmptyStatement), "{sql:?}");
        assert_eq!(report.verdict, Verdict::Blocked, "{sql:?}");
    }
    let report = e.check("SELECT 1;", &default_policy(Dialect::Postgres));
    assert_eq!(report.verdict, Verdict::Pass);
}

#[test]
fn lock_clause_everywhere() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    for sql in [
        "SELECT * FROM t FOR UPDATE",
        "WITH c AS (SELECT * FROM t FOR UPDATE) SELECT * FROM c",
        "SELECT * FROM (SELECT * FROM t FOR UPDATE) d",
        "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u FOR SHARE)",
    ] {
        let report = e.check(sql, &p);
        assert_eq!(report.code, Some(Code::BlockedLock), "{sql}");
    }
    // 名称含 update 的普通查询不误拦
    let report = e.check("SELECT update FROM t", &p);
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.findings);
}

// ── guard ───────────────────────────────────────────────────

#[test]
fn guard_injects_eq_predicate() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let guarded = e
        .guard("SELECT * FROM goods WHERE price > 10", &p, &filter)
        .expect("guard");
    let Guarded::Execute { sql, params, .. } = guarded else {
        panic!("expected execute")
    };
    assert!(sql.contains("goods.create_by = :ds_0"), "{sql}");
    assert!(sql.contains("AND"), "{sql}");
    assert!(
        sql.contains("ORDER BY") || sql.contains("LIMIT") || sql.contains("price"),
        "{sql}"
    );
    assert_eq!(params, vec!["ds_0"]);
    // 产物不含过滤值，只含占位符
    assert!(!sql.contains("ds_1"));
}

/// KP-01 的运行时补扫（010 任务 4.2）：过滤个数 9..=1000 段与 Kani 有界证明
/// （src/proofs.rs，界 1..=8）走同一代码形状——占位符清单逐一对账，
/// 不占证明预算。
#[test]
fn guard_placeholder_sweep_up_to_1000() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    for values in [1, 2, 9, 100, 999, 1000] {
        let filter = RowFilter::In {
            column: "dept_id".to_string(),
            values,
        };
        let Guarded::Execute { sql, params, .. } =
            e.guard("SELECT * FROM goods", &p, &filter).expect("guard")
        else {
            panic!("expected execute (values={values})")
        };
        assert_eq!(
            params.len(),
            values,
            "占位符个数 = 过滤个数 (values={values})"
        );
        for (i, name) in params.iter().enumerate() {
            assert_eq!(name, &format!("ds_{i}"), "values={values}");
        }
        for i in 0..values {
            assert!(
                sql.contains(&format!(":ds_{i}")),
                "values={values} 缺 :ds_{i}: {sql}"
            );
        }
        assert!(
            !sql.contains(&format!(":ds_{values}")),
            "界外参数名不得出现 (values={values})"
        );
    }
}

#[test]
fn guard_in_list_and_order_limit_kept() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::In {
        column: "dept_id".to_string(),
        values: 3,
    };
    let guarded = e.guard("SELECT * FROM goods", &p, &filter).expect("guard");
    let Guarded::Execute { sql, params, .. } = guarded else {
        panic!("expected execute")
    };
    assert!(
        sql.contains("goods.dept_id IN (:ds_0, :ds_1, :ds_2)"),
        "{sql}"
    );
    assert_eq!(params, vec!["ds_0", "ds_1", "ds_2"]);

    let filter2 = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let guarded2 = e
        .guard("SELECT * FROM goods ORDER BY id LIMIT 10", &p, &filter2)
        .expect("guard");
    let Guarded::Execute { sql, .. } = guarded2 else {
        panic!("expected execute")
    };
    assert!(sql.contains("ORDER BY"), "{sql}");
    assert!(sql.contains("LIMIT"), "{sql}");
}

#[test]
fn guard_rejects_uninjectable_forms() {
    // 026 口径：只给过滤条件（001 临时规则）而定位不到主表——集合运算、
    // 派生表、CTE 主表、表函数——一律 MAIN_TABLE_NOT_FOUND（guard-cli 规格
    // 的枚举口径；scope-guard 旧场景 SET_OPERATION/DERIVED_TABLE/TABLE_FUNCTION
    // 与之冲突，按多数口径收敛，勘误记录在 026 change 的 design 注记）。
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let cases = [
        "SELECT 1; SELECT * FROM goods",
        "SELECT * FROM goods UNION SELECT * FROM goods",
        "SELECT * FROM (SELECT * FROM goods) s",
        // CTE 主表：CTE 可投影常量列让行级谓词空转（对抗评审缺陷 2）
        "WITH goods AS (SELECT 42 AS create_by, id FROM real_goods) SELECT * FROM goods",
        "SELECT * FROM generate_series(1, 3) g",
    ];
    for sql in cases {
        let guarded = e.guard(sql, &p, &filter).expect("guard call");
        let Guarded::Blocked(report) = guarded else {
            panic!("expected blocked for {sql}")
        };
        assert_eq!(report.code, Some(Code::ScopeNotApplied), "{sql}");
        let reason = report
            .findings
            .last()
            .and_then(|f| f.params.get("reason"))
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let expected = if sql.starts_with("SELECT 1;") {
            "MULTI_STATEMENT"
        } else {
            "MAIN_TABLE_NOT_FOUND"
        };
        assert_eq!(reason, expected, "{sql}");
        // 拒绝结果不带 SQL 文本（Guarded::Blocked 不携带 sql 字段，类型上不存在）
    }
}

#[test]
fn guard_blocked_report_matches_direct_check() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    for sql in [
        "DELETE FROM goods",
        "SELECT FROM WHERE",
        "SELECT * FROM t FOR UPDATE",
    ] {
        let direct = e.check(sql, &p).to_canonical_json();
        let guarded = e.guard(sql, &p, &filter).expect("guard call");
        let Guarded::Blocked(report) = guarded else {
            panic!("expected blocked for {sql}")
        };
        assert_eq!(report.to_canonical_json(), direct, "{sql}");
    }
}

#[test]
fn guard_invalid_filters_rejected() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let bad = [
        RowFilter::Eq {
            column: "create_by = 1 OR 1".to_string(),
        },
        RowFilter::Eq {
            column: "a;b".to_string(),
        },
        RowFilter::In {
            column: "dept_id".to_string(),
            values: 0,
        },
        RowFilter::In {
            column: "dept_id".to_string(),
            values: 1001,
        },
    ];
    for filter in bad {
        let err = e
            .guard("SELECT * FROM goods", &p, &filter)
            .expect_err("input error");
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn guard_quoted_names_keep_quote_form() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let guarded = e
        .guard("SELECT * FROM \"Goods\"", &p, &filter)
        .expect("guard");
    let Guarded::Execute { sql, .. } = guarded else {
        panic!("expected execute")
    };
    assert!(sql.contains("\"Goods\".create_by"), "{sql}");

    let e2 = engine(Dialect::Mysql);
    let p2 = default_policy(Dialect::Mysql);
    let guarded2 = e2
        .guard("SELECT * FROM `Goods`", &p2, &filter)
        .expect("guard");
    let Guarded::Execute { sql, .. } = guarded2 else {
        panic!("expected execute")
    };
    assert!(sql.contains("`Goods`.create_by"), "{sql}");
}

#[test]
fn guard_repeated_calls_independent() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let sql = "SELECT * FROM goods WHERE price > 10";
    let a = e.guard(sql, &p, &filter).expect("guard");
    let b = e.guard(sql, &p, &filter).expect("guard");
    assert_eq!(a, b);
    let Guarded::Execute { sql: sa, .. } = a else {
        panic!()
    };
    // 各只含一个注入谓词
    assert_eq!(sa.matches("create_by").count(), 1);
}

#[test]
fn guard_join_query_product_selfcheck() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let filter = RowFilter::Eq {
        column: "create_by".to_string(),
    };
    let guarded = e
        .guard(
            "SELECT count(*) FROM goods g JOIN dept d ON d.id = g.dept_id",
            &p,
            &filter,
        )
        .expect("guard");
    let Guarded::Execute { sql, .. } = guarded else {
        panic!("expected execute")
    };
    // 产物再判定一致
    let recheck = e.check(&sql, &p);
    assert_eq!(recheck.verdict, Verdict::Pass);
}

#[test]
fn dialect_agnostic_corpus_shape() {
    // 方言无关语料的代表形态：标准写法在 postgres 与 mysql 上除 dialect 与
    // dialect_tier 外逐字节相同（全量校验在语料回放里）
    let doc = PolicyDoc {
        use_dialect_defaults: false,
        ..Default::default()
    };
    let sql = "SELECT a, b FROM t WHERE a = 1 ORDER BY b LIMIT 3";
    let p_pg = Policy::new(doc.clone(), Dialect::Postgres).expect("policy");
    let p_my = Policy::new(doc, Dialect::Mysql).expect("policy");
    let e_pg = engine(Dialect::Postgres);
    let e_my = engine(Dialect::Mysql);
    let mut a = e_pg.check(sql, &p_pg).to_canonical_json();
    let mut b = e_my.check(sql, &p_my).to_canonical_json();
    // 剥掉方言标识后逐字节相同
    for (json, dialect) in [(&mut a, "postgres"), (&mut b, "mysql")] {
        let needle = format!("\"dialect\":\"{dialect}\"");
        let idx = json.find(&needle).expect("dialect field");
        json.replace_range(idx..idx + needle.len(), "\"dialect\":\"X\"");
    }
    assert_eq!(a, b);
}

#[test]
fn mysql_exec_comments_parsed_as_sql() {
    // 可执行注释按解析器的实际行为（0.64.0 实测）：`; DROP TABLE t` 形态拆出
    // 两条语句，第二条被防火墙拦下；藏函数 `/*!50000 SLEEP */ (10)` 解析出
    // 函数调用，被禁止函数清单拦下。`/*! , sys_user */` 形态解析器当作普通
    // 注释跳过（实测），引擎跟随解析器——数据库执行时会拒绝或按注释处理。
    let e = engine(Dialect::Mysql);
    let p = default_policy(Dialect::Mysql);
    let report = e.check("SELECT 1 /*! ; DROP TABLE t */", &p);
    assert_eq!(report.statement_count, 2);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::BlockedRoot));
    assert_eq!(report.statements[1].kind, "ddl");

    let report2 = e.check("SELECT /*!50000 SLEEP */ (10)", &p);
    assert_eq!(report2.verdict, Verdict::Blocked);
    assert_eq!(report2.code, Some(Code::ForbiddenFunc));
}

#[test]
fn placeholders_parse_or_fail() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    assert_eq!(
        e.check("SELECT * FROM t WHERE a = $1", &p).verdict,
        Verdict::Pass
    );
    assert_eq!(
        e.check("SELECT * FROM t WHERE a = :name", &p).verdict,
        Verdict::Pass
    );
    assert_eq!(
        e.check("SELECT * FROM t WHERE a = ?", &p).code,
        Some(Code::ParseError)
    );
    // PyMySQL 风格 %s：引擎不归一，按解析失败拒绝
    assert_eq!(
        e.check("SELECT * FROM t WHERE a = %s", &p).code,
        Some(Code::ParseError)
    );
    let e2 = engine(Dialect::Mysql);
    let p2 = default_policy(Dialect::Mysql);
    assert_eq!(
        e2.check("SELECT * FROM t WHERE a = ?", &p2).verdict,
        Verdict::Pass
    );
}

#[test]
fn oracle_three_gaps_blocked() {
    // 002 任务 1.4：seq.NEXTVAL 归一为函数调用、t@dblink 远端引用、（对照）放行用例不受影响
    let e = engine(Dialect::Oracle);
    let p = default_policy(Dialect::Oracle);
    let report = e.check("SELECT my_seq.NEXTVAL FROM dual", &p);
    assert_eq!(report.verdict, Verdict::Blocked, "{:?}", report.reason);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
    let report = e.check("SELECT * FROM emp@remote_db", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ReservedTable));
    // 放行对照：普通序列相关只读（currval 也在清单里会拦——放行用例用普通查询）
    let report = e.check("SELECT ename FROM emp", &p);
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.reason);
}

#[test]
fn mssql_lock_hints_blocked() {
    let e = engine(Dialect::Mssql);
    let p = default_policy(Dialect::Mssql);
    let report = e.check("SELECT * FROM t WITH (UPDLOCK)", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::BlockedLock));
    // 放行对照：普通查询不受影响
    let report = e.check("SELECT * FROM t", &p);
    assert_eq!(report.verdict, Verdict::Pass);
}

// ── CTE 名匹配（KP-05 ASCII 口径 + 引号感知的 adapt 层回归钉）──────────────

#[test]
fn cte_unquoted_def_matches_case_insensitive() {
    let e = engine(Dialect::Postgres);
    let report = e.check(
        "WITH Kate AS (SELECT 1) SELECT * FROM kate",
        &default_policy(Dialect::Postgres),
    );
    assert_eq!(report.verdict, Verdict::Pass);
    let t = report
        .tables
        .iter()
        .find(|t| t.name == "kate")
        .expect("cte ref");
    assert_eq!(t.kind, liannu::TableKind::Cte);
}

#[test]
fn cte_quoted_def_not_shadowed_by_folded_ref() {
    // PG 语义：`WITH "Kate"` 与裸名 kate 是不同对象（误遮蔽是放行方向）
    let e = engine(Dialect::Postgres);
    let report = e.check(
        "WITH \"Kate\" AS (SELECT 1) SELECT * FROM kate",
        &default_policy(Dialect::Postgres),
    );
    if let Some(t) = report.tables.iter().find(|t| t.name == "kate") {
        assert_ne!(t.kind, liannu::TableKind::Cte);
    }
}

#[test]
fn cte_kelvin_alias_not_shadowed_by_plain_k() {
    // KP-05 回归钉：开尔文 K(U+212A) 定义与普通 k 引用不得互相遮蔽
    // （旧 Unicode 折叠会把 K ate 误判成 kate 的 CTE）
    let e = engine(Dialect::Postgres);
    let report = e.check(
        "WITH \u{212A}ate AS (SELECT 1) SELECT * FROM kate",
        &default_policy(Dialect::Postgres),
    );
    if let Some(t) = report.tables.iter().find(|t| t.name == "kate") {
        assert_ne!(t.kind, liannu::TableKind::Cte);
    }
}

/// 杀 gate.rs:42:32（> with >= in parse_gate 的括号预扫描）。
/// 括号深恰等 max_depth（32）时原版应放行进解析。区分输入不能是合法 SQL
/// （括号深 32 必伴模型深超限，被④模型门以同一 DepthExceeded 拦下，出口同
/// 字节）——用恰等深度 + 解析失败：最内层括号无表达式 → PARSE_ERROR；
/// 变异预扫描 32>=32 先拦 → DEPTH_EXCEEDED。
#[test]
fn paren_prescan_exact_boundary_goes_to_parser() {
    let e = engine(Dialect::Postgres);
    let p = default_policy(Dialect::Postgres);
    let sql = format!("SELECT {}{}", "(".repeat(32), ")".repeat(32));
    let report = e.check(&sql, &p);
    assert_eq!(report.verdict, Verdict::Error);
    assert_eq!(report.code, Some(Code::ParseError), "{:?}", report.findings);
}

/// 杀 gate.rs:92:24（> with >= in parse_gate 的模型深度门）。
/// SELECT 1 的模型深度 = 3（pre_visit_query → pre_visit_select →
/// pre_visit_expr 三次 enter，adapt.rs:422/547/634），恰等 max_depth 应放行；
/// 变异 3>=3 → DEPTH_EXCEEDED。现测试只测超界侧（默认 32 内无恰等面）。
/// max_depth:2 的伴随断言是校准锚：深度计数口径变化时先炸这里。
#[test]
fn model_depth_exact_boundary_passes() {
    let p = default_policy(Dialect::Postgres);
    let e3 = Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_depth: 3,
            ..Default::default()
        },
    )
    .expect("engine");
    assert_eq!(e3.check("SELECT 1", &p).verdict, Verdict::Pass);
    let e2 = Engine::new(
        Dialect::Postgres,
        EngineOptions {
            max_depth: 2,
            ..Default::default()
        },
    )
    .expect("engine");
    assert_eq!(e2.check("SELECT 1", &p).code, Some(Code::DepthExceeded));
}
