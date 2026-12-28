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

/// 用例枚举：`cases/*.xml` 单文件用例 + `cases/<dir>/*.xml` 多文件用例（目录名即
/// 用例 id，文件按路径字典序为 file 序——与 CLI 的目录收集口径一致）。
fn enumerate_cases(cases: &std::path::Path) -> Vec<(String, Vec<PathBuf>)> {
    let mut out: Vec<(String, Vec<PathBuf>)> = Vec::new();
    for e in std::fs::read_dir(cases).expect("cases dir") {
        let path = e.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if let Some(id) = name.strip_suffix(".xml") {
            out.push((id.to_string(), vec![path]));
        } else if path.is_dir() {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&path)
                .expect("case dir")
                .filter_map(|e| {
                    let p = e.expect("entry").path();
                    (p.extension().and_then(|x| x.to_str()) == Some("xml")).then_some(p)
                })
                .collect();
            files.sort();
            assert!(!files.is_empty(), "case dir {} has no xml", name);
            out.push((name, files));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn mapper_corpus_replays_byte_identical() {
    let cases = root().join("cases");
    let entries = enumerate_cases(&cases);
    let ids: Vec<String> = entries.iter().map(|(id, _)| id.clone()).collect();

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

    assert!(!entries.is_empty(), "corpus/mapper/cases is empty");
    for (id, files) in &entries {
        let mut srcs = Vec::new();
        for f in files {
            srcs.push(std::fs::read_to_string(f).expect("read case file"));
        }
        let refs: Vec<&str> = srcs.iter().map(String::as_str).collect();
        let (dialect, exp) = expected
            .get(id)
            .unwrap_or_else(|| panic!("case {id} has no expected.jsonl entry"));
        let policy = Policy::new(liannu::PolicyDoc::default(), *dialect).expect("policy");
        let report = liannu_mapper::analyze(*dialect, &policy, &refs);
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
