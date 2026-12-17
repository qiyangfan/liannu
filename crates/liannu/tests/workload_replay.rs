//! 工作负载语料回放（019 任务 5.9 Rust 侧）：`corpus/workload/` 冻结样例
//! 重放，内核输出与 `expected.jsonl` 逐字节一致；其余九入口各自回放同一份。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::workload::{analyze, parse_input, WorkloadOptions};
use serde::Deserialize;

#[derive(Deserialize)]
struct WorkloadCase {
    id: String,
    dialect: String,
    input: String,
}

fn load_cases() -> Vec<WorkloadCase> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/workload/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/workload/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/workload/expected.jsonl");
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

#[test]
fn workload_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(cases.len(), expected.len(), "cases 与 expected 数量不一致");
    for case in &cases {
        let input = parse_input(&case.input, &WorkloadOptions::default())
            .unwrap_or_else(|e| panic!("{}: {e}", case.id));
        let engine = liannu::Engine::new(
            liannu::Dialect::from_name(&case.dialect).expect("dialect"),
            liannu::EngineOptions::default(),
        )
        .expect("engine");
        let report = analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql));
        let actual = report.to_canonical_json();
        assert_eq!(&actual, &expected[&case.id], "{} 不一致", case.id);
        // 确定性：重复分析逐字节相同。
        let again = analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql));
        assert_eq!(
            &again.to_canonical_json(),
            &expected[&case.id],
            "{} 重复不一致",
            case.id
        );
    }
}
