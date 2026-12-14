//! 引擎与策略的并发复用（tasks.md 4.18）：多线程判定与单线程逐字节一致。

#![allow(clippy::disallowed_methods)]

use std::sync::Arc;

use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

const SQLS: &[&str] = &[
    "SELECT * FROM goods WHERE price > 10",
    "SELECT pg_sleep(1) FROM sys_user FOR UPDATE",
    "WITH c AS (DELETE FROM t RETURNING *) SELECT * FROM c",
    "SELECT 1 UNION SELECT 2",
    "DELETE FROM goods",
    "SELECT * FROM (SELECT * INTO tmp FROM t) d",
];

fn inputs() -> Vec<(String, Policy)> {
    let dialect = Dialect::Postgres;
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "reserved_table_prefixes": ["sys_"], "forbidden_functions": ["pg_sleep"]}"#,
    )
    .expect("policy doc");
    let policy = Policy::new(doc, dialect).expect("policy");
    SQLS.iter()
        .map(|s| (s.to_string(), policy.clone()))
        .collect()
}

#[test]
fn multithreaded_judgment_matches_single_thread() {
    let engine =
        Arc::new(Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine"));
    let inputs = inputs();
    let single: Vec<String> = inputs
        .iter()
        .map(|(sql, p)| engine.check(sql, p).to_canonical_json())
        .collect();

    let handles: Vec<_> = (0..8)
        .map(|_| {
            let engine = Arc::clone(&engine);
            let inputs = inputs.clone();
            std::thread::spawn(move || {
                inputs
                    .iter()
                    .map(|(sql, p)| engine.check(sql, p).to_canonical_json())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    for handle in handles {
        let got = handle.join().expect("thread");
        assert_eq!(got, single, "多线程判定与单线程不一致");
    }
}

#[test]
fn policy_is_immutable_across_calls() {
    let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
    let inputs = inputs();
    let first = engine.check(&inputs[1].0, &inputs[1].1).to_canonical_json();
    for _ in 0..10 {
        let got = engine.check(&inputs[1].0, &inputs[1].1).to_canonical_json();
        assert_eq!(got, first);
    }
}
