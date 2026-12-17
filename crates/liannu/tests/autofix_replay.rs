//! autofix 语料回放（021 任务 4.2）：`corpus/autofix/` 冻结样例重放，
//! 内核输出与 `expected.jsonl` 逐字节一致；cases 由
//! `cargo run -p liannu --example gen_autofix_corpus` 重新生成时必须一致。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::autofix::apply_fixes;
use serde::Deserialize;

#[derive(Deserialize)]
struct FixCase {
    id: String,
    dialect: String,
    sql: String,
    include_unsafe: bool,
}

fn load_cases() -> Vec<FixCase> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/autofix/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/autofix/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/autofix/expected.jsonl");
    let mut map = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path)
        .expect("expected.jsonl")
        .lines()
    {
        if line.trim().is_empty() {
            continue;
        }
        let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
        map.insert(
            row["id"].as_str().expect("id").to_string(),
            row["expected"].as_str().expect("expected").to_string(),
        );
    }
    map
}

fn engine_for(dialect: &str) -> liannu::Engine {
    let d = match dialect {
        "postgres" => liannu::Dialect::Postgres,
        other => panic!("未登记方言 {other}"),
    };
    liannu::Engine::new(d, liannu::EngineOptions::default()).expect("engine")
}

#[test]
fn autofix_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected();
    assert!(!cases.is_empty(), "语料为空");
    for case in &cases {
        let engine = engine_for(&case.dialect);
        let policy =
            liannu::Policy::new(liannu::PolicyDoc::default(), engine.dialect()).expect("policy");
        let outcome = apply_fixes(&engine, &policy, &case.sql, case.include_unsafe);
        let actual = outcome.to_canonical_json();
        let want = expected
            .get(&case.id)
            .unwrap_or_else(|| panic!("{} 缺期望", case.id));
        assert_eq!(&actual, want, "{} 与冻结期望不一致", case.id);
        // 确定性：重复分析逐字节相同。
        let again =
            apply_fixes(&engine, &policy, &case.sql, case.include_unsafe).to_canonical_json();
        assert_eq!(&again, want, "{} 重复分析不一致", case.id);
    }
}
