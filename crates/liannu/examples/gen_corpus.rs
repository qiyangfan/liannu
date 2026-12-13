//! 生成 corpus/expected.jsonl：对语料逐条判定，产出规范序列化报告文本。
//! 期望值冻结后语料即回归网：修改期望须附理由（ADR-0007）。
//! 运行：`cargo run -p liannu --example gen_corpus`（写 corpus/expected.jsonl）。

// 生成器读语料、写期望文件：构建期工具的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    let cases = common::load_cases();
    let mut out = Vec::with_capacity(cases.len());
    for case in &cases {
        let (engine, policy) = common::build_engine_and_policy(case);
        let report = engine.check(&case.sql, &policy);
        out.push(format!(
            "{{\"id\":{},\"expected\":{}}}",
            serde_json::to_string(&case.id).expect("id"),
            serde_json::to_string(&report.to_canonical_json()).expect("expected")
        ));
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus");
    let path = dir.join("expected.jsonl");
    std::fs::write(&path, out.join("\n") + "\n").expect("write expected.jsonl");
    println!("wrote {} expectations to {}", out.len(), path.display());
}
