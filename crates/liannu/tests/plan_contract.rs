use liannu::{Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter};
use serde_json::Value;

#[test]
fn guard_emits_complete_stable_plan_v1() {
    let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
    let policy = Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy");
    let guarded = engine
        .guard(
            "SELECT * FROM goods",
            &policy,
            &RowFilter::Eq {
                column: "tenant_id".to_string(),
            },
        )
        .expect("guard");
    let Guarded::Execute { .. } = guarded else {
        panic!("expected executable plan");
    };
    let first = guarded.to_canonical_json();
    let second = engine
        .guard(
            "SELECT * FROM goods",
            &policy,
            &RowFilter::Eq {
                column: "tenant_id".to_string(),
            },
        )
        .expect("guard")
        .to_canonical_json();
    assert_eq!(first, second);

    let plan: Value = serde_json::from_str(&first).expect("plan JSON");
    let field_order = [
        "plan_version",
        "sql",
        "params",
        "pre",
        "post",
        "max_rows",
        "timeout_ms",
        "row_limit_by",
        "timeout_by",
        "read_only_by",
        "injected",
        "sql_digest",
        "policy_digest",
    ];
    let positions = field_order.map(|field| first.find(&format!("\"{field}\":")).unwrap());
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(plan["plan_version"], "plan/1");
    let sql = plan["sql"].as_str().expect("sql");
    assert_eq!(
        plan["sql_digest"],
        blake3::hash(sql.as_bytes()).to_hex().as_str()
    );
    assert_eq!(plan["injected"]["row_conditions"], 1);
    // 64 = blake3 hex 编码长度（128 位摘要 × 2）
    assert_eq!(plan["policy_digest"].as_str().expect("digest").len(), 64);
}

#[test]
fn plan_digests_track_sql_and_effective_policy() {
    let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
    let guard = |max_complexity| {
        let doc = PolicyDoc {
            max_complexity,
            ..PolicyDoc::default()
        };
        let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
        engine
            .guard(
                "SELECT * FROM goods",
                &policy,
                &RowFilter::Eq {
                    column: "tenant_id".to_string(),
                },
            )
            .expect("guard")
            .to_canonical_json()
    };
    let first: Value = serde_json::from_str(&guard(Some(10))).expect("plan");
    let second: Value = serde_json::from_str(&guard(Some(20))).expect("plan");
    assert_ne!(first["policy_digest"], second["policy_digest"]);
    assert_eq!(first["sql_digest"], second["sql_digest"]);
}
