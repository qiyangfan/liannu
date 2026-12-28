//! 一致性语料的加载与格式（ADR-0007）。加载器做最小校验：必填字段、方言可识别、
//! id 唯一。expected 由 `cargo run -p liannu --example gen_corpus` 产出
//! `corpus/expected.jsonl`（id → 规范序列化报告文本）。

// 本模块被多个测试与生成器共享，个别条目在部分使用者处不触发。
#![allow(clippy::disallowed_methods, dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CaseFile {
    pub id: String,
    pub dialect: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub legal: bool,
    pub sql: String,
    #[serde(default)]
    pub policy: Option<serde_json::Value>,
    #[serde(default)]
    pub limits: Option<serde_json::Value>,
    #[serde(default)]
    pub expected: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExpectedLine {
    pub id: String,
    pub expected: String,
}

fn corpus_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus")
}

pub fn load_cases() -> Vec<CaseFile> {
    let dir = corpus_dir().join("cases");
    let mut all = Vec::new();
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .expect("corpus/cases directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "jsonl").unwrap_or(false))
        .collect();
    entries.sort();
    for path in entries {
        let text = std::fs::read_to_string(&path).expect("read case file");
        for (line_no, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let case: CaseFile = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("{}:{}: {e}", path.display(), line_no + 1));
            assert!(
                liannu::Dialect::from_name(&case.dialect).is_some(),
                "{} dialect",
                case.id
            );
            assert!(
                seen.insert(case.id.clone(), ()).is_none(),
                "duplicate id {}",
                case.id
            );
            all.push(case);
        }
    }
    all
}

pub fn load_expected() -> BTreeMap<String, String> {
    let path = corpus_dir().join("expected.jsonl");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing {}: {e}（运行 cargo run -p liannu --example gen_corpus）",
            path.display()
        )
    });
    let mut map = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let line: ExpectedLine = serde_json::from_str(line).expect("expected line");
        map.insert(line.id, line.expected);
    }
    map
}

/// 由语料的 policy / limits 构造引擎与策略（回放与生成共用，保证同一构造路径）。
pub fn build_engine_and_policy(case: &CaseFile) -> (liannu::Engine, liannu::Policy) {
    let dialect = liannu::Dialect::from_name(&case.dialect).expect("dialect");
    let mut options = liannu::EngineOptions::default();
    if let Some(limits) = &case.limits {
        if let Some(v) = limits.get("max_depth").and_then(|v| v.as_u64()) {
            options.max_depth = v as u32;
        }
        if let Some(v) = limits.get("max_length").and_then(|v| v.as_u64()) {
            options.max_length = v as usize;
        }
    }
    let engine = liannu::Engine::new(dialect, options).expect("engine");
    let doc: liannu::PolicyDoc = match &case.policy {
        None => serde_json::from_value(serde_json::json!({})).expect("default policy"),
        Some(v) => serde_json::from_value(v.clone()).expect("policy doc"),
    };
    let policy = liannu::Policy::new(doc, dialect).expect("policy");
    (engine, policy)
}

/// 语料的抽象：供回放与统计共用。
pub fn canonical(report: &liannu::Report) -> String {
    report.to_canonical_json()
}

// ── 模型语料回放 harness（评审 2026-12-27 D-2）──
//
// 五份模型回放（mongo/es/redis/milvus/memcached）是 032→033→034→035→043
// 「照抄上一期再改路径」的逐字复制品：load_cases/load_expected/ID 集合断言/
// 逐字节对比/重复解析断言完全同构。收敛到这一个骨架后，回放纪律升级只改
// 一处；各回放文件只保留「逐行 case → 规范 JSON」的装配闭包。

/// 期望文件加载（id → 冻结的规范 JSON 文本）。
pub fn load_model_expected(model_dir: &str) -> std::collections::BTreeMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus")
        .join(model_dir)
        .join("expected.jsonl");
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

/// 模型语料回放骨架：ID 集合对账 + 逐字节对比 + 重复分析确定性断言。
/// `replay_one` 收原始 case JSON 行，返回规范序列化文本（Err = 装配失败）。
pub fn replay_model_corpus(
    model_dir: &str,
    replay_one: impl Fn(&serde_json::Value) -> Result<String, String>,
) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus")
        .join(model_dir)
        .join("cases.jsonl");
    let cases: Vec<serde_json::Value> = std::fs::read_to_string(path)
        .expect("cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect();
    let expected = load_model_expected(model_dir);
    assert_eq!(cases.len(), expected.len(), "cases 与 expected 数量不一致");
    let case_ids: std::collections::BTreeSet<&str> = cases
        .iter()
        .map(|case| case["id"].as_str().expect("case id"))
        .collect();
    assert_eq!(case_ids.len(), cases.len(), "cases 含重复 ID");
    let expected_ids: std::collections::BTreeSet<&str> =
        expected.keys().map(String::as_str).collect();
    assert_eq!(case_ids, expected_ids, "cases 与 expected ID 集合不一致");
    for case in &cases {
        let id = case["id"].as_str().expect("case id").to_string();
        let actual = replay_one(case).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(&actual, &expected[&id], "{id} 不一致");
        let again = replay_one(case).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(&again, &expected[&id], "{id} 重复不一致");
    }
}
