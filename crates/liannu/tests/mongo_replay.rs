//! mongo 语料回放：`corpus/mongo/` 冻结样例重放，内核输出与
//! `expected.jsonl` 逐字节一致；重复分析逐字节相同。
//! 装配闭包之外的全部骨架（loader/ID 对账/逐字节对比/确定性断言）在
//! tests/common 的 `replay_model_corpus`（评审 2026-12-27 D-2 收敛）。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

mod common;

use liannu::mongo::{analyze, parse_input, MongoDeclaration, MongoOptions};

#[test]
fn mongo_corpus_replays_byte_identical() {
    common::replay_model_corpus("mongo", |case: &serde_json::Value| {
        let input = parse_input(
            case["raw"].as_str().expect("raw"),
            MongoDeclaration {
                product: case["product"].as_str().expect("product").to_string(),
                declared_version: case["declared_version"]
                    .as_str()
                    .expect("declared_version")
                    .to_string(),
            },
            &MongoOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(analyze(&input).to_canonical_json())
    });
}
