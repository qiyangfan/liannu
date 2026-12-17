//! 审核语料期望重生成（017 任务 5.5）：读 corpus/advisory/perf-cases.jsonl，
//! 逐条跑 analyze（默认审核选项），把 advisory 段的规范 JSON 写入
//! perf-expected.jsonl。产出后须人工甄别再冻结（与 mapper 语料同一纪律）。
//!
//! 运行：cargo run -p liannu --example gen_perf_corpus

// 生成器读语料、写期望文件：构建期工具的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let cases_path = root.join("corpus/advisory/perf-cases.jsonl");
    let expected_path = root.join("corpus/advisory/perf-expected.jsonl");
    let text = std::fs::read_to_string(&cases_path)
        .unwrap_or_else(|e| panic!("open {}: {e}", cases_path.display()));
    let mut records: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let case: serde_json::Value = serde_json::from_str(line).expect("case json");
        let id = case["id"].as_str().expect("id").to_string();
        let dialect: liannu::Dialect =
            liannu::Dialect::from_name(case["dialect"].as_str().expect("dialect"))
                .unwrap_or_else(|| panic!("{id}: unknown dialect"));
        let sql = case["sql"].as_str().expect("sql").to_string();
        let catalog = case
            .get("catalog")
            .and_then(|c| c.as_str())
            .map(liannu::catalog::Catalog::from_json)
            .map(|r| r.expect("catalog valid"));
        let engine =
            liannu::Engine::new(dialect, liannu::EngineOptions::default()).expect("engine");
        let policy = liannu::Policy::new(Default::default(), dialect).expect("policy");
        let analysis = engine.analyze(&sql, &policy, catalog.as_ref());
        let advisory = serde_json::to_string(&analysis.advisory).expect("advisory serialize");
        let record = serde_json::json!({ "id": id, "expected": advisory });
        records.push(record.to_string());
    }
    let mut out = String::new();
    for record in records {
        out.push_str(&record);
        out.push('\n');
    }
    std::fs::write(&expected_path, out)
        .unwrap_or_else(|e| panic!("write {}: {e}", expected_path.display()));
    println!("wrote {}", expected_path.display());
}
