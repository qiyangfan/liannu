//! Memcached 冻结语料回放：所有报告与期望 JSON 逐字节一致。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::memcached::{analyze, parse_input, MemcachedDeclaration, MemcachedOptions};
use serde::Deserialize;

#[derive(Deserialize)]
struct MemcachedCase {
    id: String,
    product: String,
    declared_version: String,
    raw: String,
}

fn load_cases() -> Vec<MemcachedCase> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/memcached/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/memcached/cases.jsonl")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("case JSON"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/memcached/expected.jsonl");
    let mut expected = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path)
        .expect("corpus/memcached/expected.jsonl")
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        let row: serde_json::Value = serde_json::from_str(line).expect("expected JSON");
        let id = row["id"].as_str().expect("expected id").to_string();
        let value = row["expected"]
            .as_str()
            .expect("expected report")
            .to_string();
        assert!(
            expected.insert(id.clone(), value).is_none(),
            "duplicate id: {id}"
        );
    }
    expected
}

#[test]
fn memcached_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(
        cases.len(),
        expected.len(),
        "cases and expected count differ"
    );
    let ids: std::collections::BTreeSet<&str> = cases.iter().map(|case| case.id.as_str()).collect();
    assert_eq!(ids.len(), cases.len(), "cases contain duplicate ids");
    assert_eq!(
        ids,
        expected.keys().map(String::as_str).collect(),
        "cases and expected ids differ"
    );

    for case in cases {
        let input = parse_input(
            &case.raw,
            MemcachedDeclaration {
                product: case.product,
                declared_version: case.declared_version,
            },
            &MemcachedOptions::default(),
        )
        .expect("corpus declaration");
        let report = analyze(&input);
        assert_eq!(
            report.to_canonical_json(),
            expected[&case.id],
            "{} differs",
            case.id
        );
        assert_eq!(
            analyze(&input).to_canonical_json(),
            expected[&case.id],
            "{} is nondeterministic",
            case.id
        );
    }
}
