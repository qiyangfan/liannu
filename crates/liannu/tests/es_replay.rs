//! es 语料回放：`corpus/es/` 冻结样例重放，内核输出与
//! `expected.jsonl` 逐字节一致；重复分析逐字节相同。
//! 装配闭包之外的全部骨架（loader/ID 对账/逐字节对比/确定性断言）在
//! tests/common 的 `replay_model_corpus`（评审 2026-12-27 D-2 收敛）。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

mod common;

use liannu::es::{analyze, parse_input, EsDeclaration, EsOptions};

#[test]
fn es_corpus_replays_byte_identical() {
    common::replay_model_corpus("es", |case: &serde_json::Value| {
        let targets: Vec<String> = case["targets"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|v| v.as_str().expect("target").to_string())
                    .collect()
            })
            .unwrap_or_default();
        let input = parse_input(
            case["raw"].as_str().expect("raw"),
            EsDeclaration {
                product: case["product"].as_str().expect("product").to_string(),
                declared_version: case["declared_version"]
                    .as_str()
                    .expect("declared_version")
                    .to_string(),
            },
            targets,
            &EsOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(analyze(&input).to_canonical_json())
    });
}
