//! 外壳语料回放（031 任务 2.2）：`corpus/envelope/` 冻结样例重放。
//! valid 样例：解析 → 规范序列化与冻结期望逐字节一致（重复解析两次）；
//! reject 样例：解析必须拒绝且稳定错误码与冻结期望一致。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::envelope::parse_envelope;
use serde::Deserialize;

#[derive(Deserialize)]
struct EnvelopeCase {
    id: String,
    kind: String,
    raw: String,
}

fn load_cases() -> Vec<EnvelopeCase> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/envelope/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/envelope/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/envelope/expected.jsonl");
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
fn envelope_corpus_replays_byte_identical() {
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
        match case.kind.as_str() {
            "valid" => {
                let parsed =
                    parse_envelope(&case.raw).unwrap_or_else(|e| panic!("{}: {e}", case.id));
                if let Some(findings) = parsed.payload().get("findings").and_then(|v| v.as_array())
                {
                    assert_eq!(
                        parsed.verdict() == liannu::Verdict::Blocked,
                        !findings.is_empty(),
                        "{} verdict 与 findings 不一致",
                        case.id
                    );
                }
                let actual = parsed.to_canonical_json();
                assert_eq!(&actual, &expected[&case.id], "{} 不一致", case.id);
                // 确定性：重复解析序列化逐字节相同。
                let again = parse_envelope(&case.raw).expect("reparse");
                assert_eq!(&again.to_canonical_json(), &expected[&case.id]);
            }
            "reject" => {
                let err = parse_envelope(&case.raw)
                    .err()
                    .unwrap_or_else(|| panic!("{}: expected rejection", case.id));
                assert_eq!(err.code, expected[&case.id], "{} 错误码不一致", case.id);
            }
            other => panic!("{}: unknown case kind {other}", case.id),
        }
    }
}
