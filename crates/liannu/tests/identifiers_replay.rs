//! 标识符匹配对抗语料回放（023 任务 3.1/3.3 Rust 侧）：`corpus/identifiers/`
//! 冻结样例重放，统一分析输出与 `expected.jsonl` 逐字节一致；其余九入口各自
//! 回放同一份。矩阵覆盖：带引号定义×大小写不同引用、带引号引用×目录匹配、
//! 折叠方向、策略合成、对象类分裂与列引号轴（每案的方向甄别记录在生成器与
//! 023 research.md）。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::catalog::Catalog;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};
use serde::Deserialize;

#[derive(Deserialize)]
struct IdentifiersCase {
    id: String,
    dialect: String,
    sql: String,
    catalog: serde_json::Value,
}

fn corpus_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/identifiers")
}

fn load_cases() -> Vec<IdentifiersCase> {
    std::fs::read_to_string(corpus_dir().join("cases.jsonl"))
        .expect("corpus/identifiers/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let mut map = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(corpus_dir().join("expected.jsonl"))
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

fn replay(case: &IdentifiersCase) -> String {
    let dialect = Dialect::from_name(&case.dialect).expect("dialect");
    let engine = Engine::new(dialect, EngineOptions::default()).expect("engine");
    let policy = Policy::new(PolicyDoc::default(), dialect).expect("policy");
    let catalog = Catalog::from_json(&case.catalog.to_string()).expect("catalog");
    engine
        .analyze(&case.sql, &policy, Some(&catalog))
        .to_canonical_json()
}

#[test]
fn identifiers_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(cases.len(), expected.len(), "cases 与 expected 数量不一致");
    assert!(cases.len() >= 28, "每方言至少 2 案的矩阵下限");
    let mut dialects = std::collections::BTreeSet::new();
    for case in &cases {
        dialects.insert(case.dialect.clone());
        let actual = replay(case);
        assert_eq!(&actual, &expected[&case.id], "{} 不一致", case.id);
        // 确定性（023 任务 2.3）：同一输入重复分析逐字节相同。
        let again = replay(case);
        assert_eq!(&again, &expected[&case.id], "{} 重复不一致", case.id);
    }
    assert_eq!(dialects.len(), 14, "14 方言全覆盖");
}
