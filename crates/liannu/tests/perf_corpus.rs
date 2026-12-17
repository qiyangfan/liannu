//! 审核语料回放（017 任务 5.5）：corpus/advisory/perf-cases.jsonl 逐条跑
//! analyze（默认审核选项），advisory 段的规范 JSON 与 perf-expected.jsonl
//! 逐字节比对。语料与冻结期望由 `cargo run -p liannu --example gen_perf_corpus`
//! 生成，产出后人工甄别再冻结；手改期望会被这里拦下。

#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

struct PerfCase {
    dialect: liannu::Dialect,
    sql: String,
    catalog: Option<liannu::catalog::Catalog>,
}

fn load_cases() -> Vec<(String, PerfCase)> {
    let path = repo_root().join("corpus/advisory/perf-cases.jsonl");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("open {}: {e}", path.display()));
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let case: serde_json::Value = serde_json::from_str(line).expect("case json");
        let dialect = liannu::Dialect::from_name(case["dialect"].as_str().expect("dialect"))
            .unwrap_or_else(|| panic!("unknown dialect in {}", case["id"]));
        let catalog = case
            .get("catalog")
            .and_then(|c| c.as_str())
            .map(|text| liannu::catalog::Catalog::from_json(text).expect("catalog valid"));
        out.push((
            case["id"].as_str().expect("id").to_string(),
            PerfCase {
                dialect,
                sql: case["sql"].as_str().expect("sql").to_string(),
                catalog,
            },
        ));
    }
    out
}

fn load_expected() -> BTreeMap<String, String> {
    let path = repo_root().join("corpus/advisory/perf-expected.jsonl");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("open {}: {e}", path.display()));
    let mut map = BTreeMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let entry: serde_json::Value = serde_json::from_str(line).expect("expected json");
        map.insert(
            entry["id"].as_str().expect("id").to_string(),
            entry["expected"].as_str().expect("expected").to_string(),
        );
    }
    map
}

#[test]
fn perf_corpus_replay() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(
        cases.len(),
        expected.len(),
        "perf-expected.jsonl must cover every case exactly once"
    );
    let mut mismatch = Vec::new();
    for (id, case) in &cases {
        let engine =
            liannu::Engine::new(case.dialect, liannu::EngineOptions::default()).expect("engine");
        let policy = liannu::Policy::new(Default::default(), case.dialect).expect("policy");
        let analysis = engine.analyze(&case.sql, &policy, case.catalog.as_ref());
        let actual = serde_json::to_string(&analysis.advisory).expect("advisory serialize");
        let want = expected
            .get(id)
            .unwrap_or_else(|| panic!("missing expected for {id}"));
        if &actual != want {
            mismatch.push(format!("{id}\n  want: {want}\n  got:  {actual}"));
        }
    }
    assert!(
        mismatch.is_empty(),
        "{} advisory corpus cases mismatched:\n{}",
        mismatch.len(),
        mismatch.join("\n")
    );
}

/// 39 个输出编号在语料里都有命中与放行两条（4.45 的语料下限；单测逐码更细）。
#[test]
fn perf_corpus_covers_every_output_code() {
    let cases = load_cases();
    let mut hit: std::collections::BTreeSet<&'static str> = Default::default();
    let rules: Vec<&'static str> = liannu::advisory::builtin_rules()
        .iter()
        .filter(|r| r.pack == liannu::advisory::RulePack::Perf)
        .map(|r| r.id)
        .collect();
    for (_, case) in &cases {
        let engine =
            liannu::Engine::new(case.dialect, liannu::EngineOptions::default()).expect("engine");
        let policy = liannu::Policy::new(Default::default(), case.dialect).expect("policy");
        let analysis = engine.analyze(&case.sql, &policy, case.catalog.as_ref());
        for advisory in &analysis.advisory.advisories {
            hit.insert(advisory.rule);
        }
    }
    for rule in &rules {
        assert!(
            hit.contains(rule),
            "PERF 语料里没有 {rule} 的命中用例（语料须覆盖全部输出编号）"
        );
    }
}
