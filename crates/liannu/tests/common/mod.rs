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
        if let Some(true) = limits.get("enable_experimental").and_then(|v| v.as_bool()) {
            options.enable_experimental = true;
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
