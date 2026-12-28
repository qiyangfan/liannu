//! memcached 语料回放：`corpus/memcached/` 冻结样例重放，内核输出与
//! `expected.jsonl` 逐字节一致；重复分析逐字节相同。
//! 装配闭包之外的全部骨架（loader/ID 对账/逐字节对比/确定性断言）在
//! tests/common 的 `replay_model_corpus`（评审 2026-12-27 D-2 收敛）。

// 测试读语料是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

mod common;

use liannu::memcached::{analyze, parse_input, MemcachedDeclaration, MemcachedOptions};

#[test]
fn memcached_corpus_replays_byte_identical() {
    common::replay_model_corpus("memcached", |case: &serde_json::Value| {
        let input = parse_input(
            case["raw"].as_str().expect("raw"),
            MemcachedDeclaration {
                product: case["product"].as_str().expect("product").to_string(),
                declared_version: case["declared_version"]
                    .as_str()
                    .expect("declared_version")
                    .to_string(),
            },
            &MemcachedOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        Ok(analyze(&input).to_canonical_json())
    });
}
