//! autofix 语料生成（021 任务 4.1）：冻结样例写入 `corpus/autofix/`。
//! 产出后须人工甄别再冻结（与 mapper/plans 语料同一纪律）；
//! 重放侧见 `crates/liannu/tests/autofix_replay.rs`。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

fn main() {
    let cases: &[(&str, &str, &str, bool)] = &[
        (
            "sty013-safe",
            "postgres",
            "SELECT COUNT(1) FROM orders",
            false,
        ),
        (
            "sty013-whitespace",
            "postgres",
            "SELECT\n  COUNT( 1 )\nFROM orders",
            false,
        ),
        (
            "sem005-default-skip",
            "postgres",
            "SELECT DISTINCT a FROM t ORDER BY b",
            false,
        ),
        (
            "sem005-unsafe-applied",
            "postgres",
            "SELECT DISTINCT a FROM t ORDER BY b",
            true,
        ),
        (
            "multi-statement",
            "postgres",
            "SELECT 1; SELECT COUNT(1) FROM orders; SELECT 2",
            false,
        ),
        (
            "string-literal-not-a-fix",
            "postgres",
            "SELECT 'COUNT(1)' FROM orders",
            false,
        ),
        (
            "already-fixed-idempotent",
            "postgres",
            "SELECT COUNT(*) FROM orders",
            false,
        ),
        ("nothing-to-fix", "postgres", "SELECT 1", false),
    ];
    let engine = liannu::Engine::new(liannu::Dialect::Postgres, liannu::EngineOptions::default())
        .expect("engine");
    let policy = liannu::Policy::new(liannu::PolicyDoc::default(), liannu::Dialect::Postgres)
        .expect("policy");
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/autofix");
    std::fs::create_dir_all(dir).expect("mkdir");
    let mut cases_out = String::new();
    let mut expected_out = String::new();
    for (id, dialect, sql, include_unsafe) in cases {
        cases_out.push_str(&format!(
            "{{\"id\":\"{id}\",\"dialect\":\"{dialect}\",\"sql\":{},\"include_unsafe\":{include_unsafe}}}\n",
            serde_json::to_string(sql).expect("sql json"),
        ));
        let outcome = liannu::autofix::apply_fixes(&engine, &policy, sql, *include_unsafe);
        expected_out.push_str(&format!(
            "{{\"id\":\"{id}\",\"expected\":{}}}\n",
            serde_json::to_string(&outcome.to_canonical_json()).expect("expected json"),
        ));
    }
    std::fs::write(format!("{dir}/cases.jsonl"), cases_out).expect("write cases");
    std::fs::write(format!("{dir}/expected.jsonl"), expected_out).expect("write expected");
    println!(
        "wrote {dir}/{{cases,expected}}.jsonl ({} cases)",
        cases.len()
    );
}
