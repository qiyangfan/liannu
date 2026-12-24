//! 生成 corpus/milvus/ 冻结语料（035 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_milvus_corpus`（在仓库根目录执行）。
//!
//! 覆盖面：research C1–C8 种子（甄别后）+ 各码拦截/放行成对 + 控制面族 +
//! 默认库事实 + 三类 ERROR（未知端点 / 未知字段 / 非法 JSON）。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::milvus::{analyze, parse_input, MilvusDeclaration, MilvusOptions, MilvusRequest};
use serde_json::json;

struct Case {
    id: String,
    endpoint: &'static str,
    raw: String,
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/milvus");
    std::fs::create_dir_all(&dir).expect("corpus/milvus dir");

    let mut cases: Vec<Case> = Vec::new();
    let add = |cases: &mut Vec<Case>, id: &str, endpoint: &'static str, raw: String| {
        cases.push(Case {
            id: id.to_string(),
            endpoint,
            raw,
        });
    };

    // 种子 C2：过滤 + 分区 + 模板占位（放行基线）。
    add(
        &mut cases,
        "search_filtered_partitioned",
        "search",
        r#"{"collectionName":"docs","data":[[0.1,0.2,0.3,0.4]],"annsField":"embedding","filter":"color like \"red_%\" and likes > {likes}","exprParams":{"likes":50},"partitionNames":["hot"],"limit":10,"offset":0,"outputFields":["title","likes"],"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}"#.to_string(),
    );
    // 种子 C1 甄别版：无 filter + 向量列外带 + 大 limit（缺分区 + 无界 + 外带 + 内嵌字面量）。
    add(
        &mut cases,
        "search_unfiltered_vector_egress",
        "search",
        r#"{"collectionName":"docs","data":[[0.1,0.2,0.3,0.4]],"annsField":"embedding","limit":16384,"outputFields":["embedding","title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}"#.to_string(),
    );
    // 种子 C3：query 空 filter + 硬限违规 + "*"。
    add(
        &mut cases,
        "query_unfiltered_hard_limit",
        "query",
        r#"{"collectionName":"docs","filter":"","limit":16384,"offset":1,"outputFields":["*"]}"#
            .to_string(),
    );
    // 种子 C4：主键精确 query（放行）。
    add(
        &mut cases,
        "query_pk_exact",
        "query",
        r#"{"collectionName":"docs","filter":"id == 4321034832910","outputFields":["title"],"limit":1}"#.to_string(),
    );
    // 种子 C6：hybrid 过滤 + weighted rerank（放行）。
    add(
        &mut cases,
        "hybrid_filtered_weighted",
        "hybrid_search",
        r#"{"collectionName":"test_collection","search":[{"data":[[0.1,0.2]],"annsField":"text_dense","filter":"TEXT_MATCH(text, {term})","exprParams":{"term":"machine"},"limit":10},{"data":[[0.3,0.4]],"annsField":"text_sparse","filter":"TEXT_MATCH(text, {term})","exprParams":{"term":"machine"},"limit":10}],"rerank":{"strategy":"weighted","params":{"weights":[7,3],"norm_score":true}},"limit":5,"outputFields":["title"],"partitionNames":["hot"]}"#.to_string(),
    );
    // 种子 C5 甄别版：hybrid 双路无 filter + "*" + 16384。
    add(
        &mut cases,
        "hybrid_unfiltered_star",
        "hybrid_search",
        r#"{"collectionName":"test_collection","search":[{"data":[[0.67,0.73]],"annsField":"float_vector_1","limit":10,"outputFields":["*"]},{"data":[[0.07,0.99]],"annsField":"float_vector_2","limit":10,"outputFields":["*"]}],"rerank":{"strategy":"rrf","params":{"k":10}},"limit":16384}"#.to_string(),
    );
    add(
        &mut cases,
        "hybrid_leg_extreme_ann_params",
        "hybrid_search",
        r#"{"collectionName":"docs","search":[{"data":[[0.1]],"annsField":"embedding","filter":"id > {id}","exprParams":{"id":1},"params":{"ef":100000},"limit":10}],"partitionNames":["hot"],"limit":5}"#.to_string(),
    );
    // 种子 C7 甄别版：insert 重复 id 无分区。
    add(
        &mut cases,
        "insert_duplicate_pk",
        "insert",
        r#"{"collectionName":"quick_setup","data":[{"id":"a","vector":[0.35]},{"id":"a","vector":[0.1]}]}"#.to_string(),
    );
    // 种子 C8：delete 宽过滤 + 主键对照。
    add(
        &mut cases,
        "delete_wide_filter",
        "delete",
        r#"{"collectionName":"medium_articles","filter":"reading_time > 15"}"#.to_string(),
    );
    add(
        &mut cases,
        "delete_pk_exact",
        "delete",
        r#"{"collectionName":"medium_articles","filter":"id == 4321034832910"}"#.to_string(),
    );
    // ANN 参数事实 + 范围倒置。
    add(
        &mut cases,
        "search_extreme_ann_params",
        "search",
        r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"ef":100000,"nprobe":70000}}}"#.to_string(),
    );
    add(
        &mut cases,
        "search_range_inversion_cosine",
        "search",
        r#"{"collectionName":"docs","data":[[0.1]],"annsField":"embedding","filter":"likes > 5","partitionNames":["hot"],"limit":10,"outputFields":["title"],"searchParams":{"metric_type":"COSINE","params":{"radius":6,"range_filter":4}}}"#.to_string(),
    );
    // 控制面族 + 默认库事实（query 无 dbName）。
    add(
        &mut cases,
        "collection_drop",
        "collections/drop",
        r#"{"collectionName":"docs"}"#.to_string(),
    );
    add(
        &mut cases,
        "query_default_db",
        "query",
        r#"{"collectionName":"docs","filter":"id == 1","partitionNames":["hot"],"limit":1,"outputFields":["title"]}"#.to_string(),
    );
    // ERROR 三类。
    add(
        &mut cases,
        "unknown_endpoint_error",
        "frobnicate",
        r#"{"collectionName":"docs"}"#.to_string(),
    );
    add(
        &mut cases,
        "unknown_field_error",
        "search",
        r#"{"collectionName":"docs","frobnicate":1}"#.to_string(),
    );
    add(
        &mut cases,
        "malformed_json_error",
        "search",
        "not json".to_string(),
    );

    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text.push_str(
            &json!({
                "id": case.id,
                "endpoint": case.endpoint,
                "product": "Milvus",
                "declared_version": "3.0",
                "raw": case.raw,
            })
            .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            case.endpoint,
            &case.raw,
            MilvusDeclaration {
                product: "Milvus".to_string(),
                declared_version: "3.0".to_string(),
            },
            &MilvusOptions::default(),
        )
        .expect("corpus declaration");
        let is_invalid = matches!(&input.request, MilvusRequest::Invalid { .. });
        assert_eq!(
            is_invalid,
            case.id.ends_with("_error"),
            "{} 的错误样例与解析状态不一致",
            case.id
        );
        let env = analyze(&input);
        expected_text
            .push_str(&json!({"id": case.id, "expected": env.to_canonical_json()}).to_string());
        expected_text.push('\n');
    }
    std::fs::write(dir.join("cases.jsonl"), cases_text).expect("write cases");
    std::fs::write(dir.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {} milvus cases", cases.len());
}
