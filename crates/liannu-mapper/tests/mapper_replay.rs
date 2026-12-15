//! mapper 语料回放（014 任务 8.2）：库接口对 `corpus/mapper/cases/*.xml` 的输出
//! SHALL 与 `corpus/mapper/expected.jsonl` 的期望逐字节一致（冻结语料 = 可执行规格）。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use liannu::dialect::Dialect;
use liannu::Policy;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/mapper")
}

#[test]
fn mapper_corpus_replays_byte_identical() {
    let cases = root().join("cases");
    let mut ids: Vec<String> = std::fs::read_dir(&cases)
        .expect("cases dir")
        .filter_map(|e| {
            let name = e.expect("entry").file_name().into_string().expect("utf8");
            name.strip_suffix(".xml").map(String::from)
        })
        .collect();
    ids.sort();

    let expected: BTreeMap<String, (Dialect, String)> =
        std::fs::read_to_string(root().join("expected.jsonl"))
            .expect("expected.jsonl")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let v: serde_json::Value = serde_json::from_str(l).expect("jsonl line");
                let id = v["id"].as_str().expect("id").to_string();
                let dialect = Dialect::from_name(v["dialect"].as_str().expect("dialect"))
                    .expect("registered dialect");
                (
                    id,
                    (
                        dialect,
                        v["expected"].as_str().expect("expected").to_string(),
                    ),
                )
            })
            .collect();

    assert!(!ids.is_empty(), "corpus/mapper/cases is empty");
    for id in &ids {
        let src = std::fs::read_to_string(cases.join(format!("{id}.xml"))).expect("read case");
        let (dialect, exp) = expected
            .get(id)
            .unwrap_or_else(|| panic!("case {id} has no expected.jsonl entry"));
        let policy = Policy::new(liannu::PolicyDoc::default(), *dialect).expect("policy");
        let report = liannu_mapper::analyze(*dialect, &policy, &[&src]);
        assert_eq!(
            report.to_canonical_json(),
            *exp,
            "case {id} replay diverged from frozen expectation"
        );
    }
    assert_eq!(
        ids.len(),
        expected.len(),
        "expected.jsonl has stale entries"
    );
}
