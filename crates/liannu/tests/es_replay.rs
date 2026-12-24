//! Elasticsearch 语料回放（033 任务 2.2）：`corpus/es/` 冻结样例重放，
//! 内核输出与 `expected.jsonl` 逐字节一致；重复分析逐字节相同。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::es::{analyze, parse_input, EsDeclaration, EsOptions};
use serde::Deserialize;

#[derive(Deserialize)]
struct EsCase {
    id: String,
    product: String,
    declared_version: String,
    #[serde(default)]
    targets: Vec<String>,
    raw: String,
}

fn load_cases() -> Vec<EsCase> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/es/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/es/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/es/expected.jsonl");
    let mut map = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path)
        .expect("expected.jsonl")
        .lines()
    {
        if line.trim().is_empty() {
            continue;
        }
        let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
        let id = row["id"].as_str().expect("id").to_string();
        let expected = row["expected"].as_str().expect("expected").to_string();
        assert!(
            map.insert(id.clone(), expected).is_none(),
            "duplicate expected id: {id}"
        );
    }
    map
}

#[test]
fn es_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(cases.len(), expected.len(), "cases 与 expected 数量不一致");
    let case_ids: std::collections::BTreeSet<&str> =
        cases.iter().map(|case| case.id.as_str()).collect();
    assert_eq!(case_ids.len(), cases.len(), "cases 含重复 ID");
    let expected_ids: std::collections::BTreeSet<&str> =
        expected.keys().map(String::as_str).collect();
    assert_eq!(case_ids, expected_ids, "cases 与 expected ID 集合不一致");
    for case in &cases {
        let input = parse_input(
            &case.raw,
            EsDeclaration {
                product: case.product.clone(),
                declared_version: case.declared_version.clone(),
            },
            case.targets.clone(),
            &EsOptions::default(),
        )
        .expect("corpus declaration");
        let report = analyze(&input);
        let actual = report.to_canonical_json();
        assert_eq!(&actual, &expected[&case.id], "{} 不一致", case.id);
        let again = analyze(&input);
        assert_eq!(
            &again.to_canonical_json(),
            &expected[&case.id],
            "{} 重复不一致",
            case.id
        );
    }
}
