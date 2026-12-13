//! 对抗性安全评审探针（临时文件，评审后删除）。第三轮：CTE 作用域错位遮蔽 + guard 自检失败定位。

use liannu::{
    Code, Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter, Verdict,
};

fn eng(dialect: Dialect) -> Engine {
    Engine::new(dialect, EngineOptions::default()).expect("engine")
}

fn pol_default(dialect: Dialect) -> Policy {
    Policy::new(PolicyDoc::default(), dialect).expect("policy")
}

fn pol_kongming(dialect: Dialect) -> Policy {
    let doc = PolicyDoc {
        reserved_table_names: vec!["sys_user".to_string(), "user_memory".to_string()],
        reserved_table_prefixes: vec!["chat_".to_string()],
        reserved_schemas: vec!["rag".to_string()],
        ..PolicyDoc::default()
    };
    Policy::new(doc, dialect).expect("policy")
}

fn probe_with(label: &str, dialect: Dialect, policy: &Policy, sql: &str) {
    let e = eng(dialect);
    let r = e.check(sql, policy);
    let code: Option<String> = r.code.as_ref().map(|c| match c {
        Code::ParseError => "PARSE_ERROR",
        Code::DepthExceeded => "DEPTH_EXCEEDED",
        Code::SqlTooLarge => "SQL_TOO_LARGE",
        Code::EmptyStatement => "EMPTY_STATEMENT",
        Code::BlockedRoot => "BLOCKED_ROOT",
        Code::BlockedInto => "BLOCKED_INTO",
        Code::BlockedNode => "BLOCKED_NODE",
        Code::BlockedLock => "BLOCKED_LOCK",
        Code::ForbiddenFunc => "FORBIDDEN_FUNC",
        Code::CrossSchema => "CROSS_SCHEMA",
        Code::ReservedTable => "RESERVED_TABLE",
        Code::ScopeNotApplied => "SCOPE_NOT_APPLIED",
    }.to_string());
    println!(
        "{:<62} | {:<8} | {:<14} | {}",
        label,
        match r.verdict { Verdict::Pass => "PASS", Verdict::Blocked => "BLOCKED", Verdict::Error => "ERROR" },
        code.unwrap_or_default(),
        r.reason
    );
}

#[test]
fn probe_round3() {
    println!("=== H: CTE 作用域错位遮蔽（保留表豁免是语句级全局？） ===");
    probe_with("H0 对照：裸名 pg_class 直接读（默认策略）", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class");
    probe_with("H1 CTE别名定义在外层EXISTS子查询里，外层引用真表", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class WHERE EXISTS (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H2 同 H1，IN 子查询形态", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class WHERE 1 IN (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H3 同 H1，派生表形态", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class WHERE EXISTS (SELECT * FROM (WITH pg_class AS (SELECT 1) SELECT 1) z)");
    probe_with("H4 kongming策略：裸名 sys_user 直接读（对照应拦）", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "SELECT * FROM sys_user");
    probe_with("H5 kongming策略：CTE别名错位遮蔽 sys_user", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "SELECT * FROM sys_user WHERE EXISTS (WITH sys_user AS (SELECT 1) SELECT 1)");
    probe_with("H6 kongming策略：CTE别名遮蔽 chat_ 前缀表", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "SELECT * FROM chat_history WHERE EXISTS (WITH chat_history AS (SELECT 1) SELECT 1)");
    probe_with("H7 kongming策略：CTE别名错位遮蔽 rag.query_history 裸名形态", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "SELECT * FROM query_history WHERE EXISTS (WITH query_history AS (SELECT 1) SELECT 1)");
    probe_with("H8 对照：同语句内先引用后定义（同一WITH作用域内合法遮蔽，登记放行）", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "WITH sys_user AS (SELECT 1) SELECT * FROM sys_user");
    probe_with("H9 带schema限定的真表不受遮蔽（对照应拦）", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_catalog.pg_class WHERE EXISTS (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H10 H1 变体：主表读真表、遮蔽CTE在 ORDER BY 子查询", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class ORDER BY (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H11 规格场景A：CTE体读真保留表", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "WITH sys_user AS (SELECT * FROM public.sys_user) SELECT * FROM sys_user");
    probe_with("H12 规格场景B：仅CTE别名命中保留名（体不读表）", Dialect::Postgres, &pol_kongming(Dialect::Postgres), "WITH \"SYS_USER\" AS (SELECT 1 AS id) SELECT * FROM \"SYS_USER\"");

    println!("=== F13 定位：EXISTS 在 WHERE 里导致自检失败？ ===");
    guard_probe("F13a WHERE含EXISTS（无关联条件）", "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM other x)");
    guard_probe("F13b WHERE含EXISTS（有独立条件）", "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM other x WHERE x.a = 1)");
    guard_probe("F13c WHERE含IN子查询", "SELECT * FROM orders o WHERE o.id IN (SELECT id FROM other)");
    guard_probe("F13d WHERE含EXISTS+关联（原始F13）", "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM other x WHERE x.o_id = o.id)");
    guard_probe("F13e 对照：普通WHERE", "SELECT * FROM orders o WHERE o.id = 1");
    guard_probe("F13f 对照：JOIN+普通WHERE", "SELECT * FROM orders o JOIN users u ON o.uid = u.id WHERE o.id = 1");
}

fn guard_probe(label: &str, sql: &str) {
    let e = eng(Dialect::Postgres);
    let filter = RowFilter::Eq { column: "tenant_id".to_string() };
    match e.guard(sql, &pol_default(Dialect::Postgres), &filter) {
        Ok(Guarded::Execute { sql, params }) => println!(
            "{:<62} | EXECUTE  | {}  params={:?}",
            label, sql, params
        ),
        Ok(Guarded::Blocked(r)) => println!(
            "{:<62} | BLOCKED  | {}",
            label, r.reason
        ),
        Err(err) => println!("{:<62} | ERR(Guard)| {}", label, err),
    }
}

#[test]
fn probe_round4_span_hypothesis() {
    println!("=== F13 span 根因验证 ===");
    guard_probe("F13g WHERE含子查询但无表引用", "SELECT * FROM orders o WHERE EXISTS (SELECT 1)");
    guard_probe("F13h WHERE普通条件+子查询（表在WHERE内）", "SELECT * FROM orders o WHERE o.id = 1 AND EXISTS (SELECT 1 FROM other x)");
    guard_probe("F13i 子查询表在注入点之前（不后移）", "SELECT o.id FROM orders o WHERE EXISTS (SELECT 1 FROM other x) AND o.id = 1");
    guard_probe("F13j WHERE含标量子查询有FROM", "SELECT * FROM orders o WHERE (SELECT max(id) FROM other) > 0");
}

#[test]
fn probe_round5_cte_scope_more() {
    println!("=== H 补充：遮蔽豁免的其它到达路径 ===");
    probe_with("H13 UNION两分支：分支1读真表，分支2定义同名CTE", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class UNION ALL SELECT * FROM (WITH pg_class AS (SELECT 1) SELECT 1) z");
    probe_with("H14 窗口函数子查询内定义同名CTE", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT count(*) OVER () FROM pg_class WHERE EXISTS (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H15 引用在前、CTE定义在更深的IN里", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class WHERE 1 IN (SELECT 1) AND EXISTS (WITH pg_class AS (SELECT 1) SELECT 1)");
    probe_with("H16 对照：无遮蔽CTE时应拦", Dialect::Postgres, &pol_default(Dialect::Postgres), "SELECT * FROM pg_class WHERE EXISTS (WITH other_name AS (SELECT 1) SELECT 1)");
}
