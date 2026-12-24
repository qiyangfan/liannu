//! 生成 corpus/es/ 冻结语料（033 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_es_corpus`（在仓库根目录执行）。
//!
//! 覆盖面：research 八条种子 + 九码各一拦截一放行 + targets inventory +
//! 三类 ERROR（未知字段 / 未知查询类型 / 非法 JSON）。期望只嵌契约版本。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::es::{analyze, parse_input, EsDeclaration, EsOptions, EsRequest};
use serde_json::json;

struct Case {
    id: String,
    targets: Vec<String>,
    raw: String,
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/es");
    std::fs::create_dir_all(&dir).expect("corpus/es dir");

    let mut cases: Vec<Case> = Vec::new();
    let add = |cases: &mut Vec<Case>, id: &str, targets: Vec<String>, raw: String| {
        cases.push(Case {
            id: id.to_string(),
            targets,
            raw,
        });
    };

    // 种子 1/2：全量扫描形状。
    add(
        &mut cases,
        "match_all",
        Vec::new(),
        r#"{"query":{"match_all":{}}}"#.to_string(),
    );
    add(
        &mut cases,
        "empty_bool",
        Vec::new(),
        r#"{"query":{"bool":{}}}"#.to_string(),
    );
    // 种子 3：前导通配 + 放行对照。
    add(
        &mut cases,
        "leading_wildcard_qs",
        vec!["my-index-*".to_string()],
        r#"{"query":{"query_string":{"query":"user.id:*ing"}},"size":10,"_source":false}"#
            .to_string(),
    );
    add(
        &mut cases,
        "suffix_wildcard_allow_off",
        vec!["my-index-*".to_string()],
        r#"{"query":{"query_string":{"query":"user.id:ki*","allow_leading_wildcard":false}},"size":10,"_source":false}"#.to_string(),
    );
    // 种子 4：深分页越界 + search_after 对照。
    add(
        &mut cases,
        "deep_pagination",
        Vec::new(),
        r#"{"from":45000,"size":100}"#.to_string(),
    );
    add(
        &mut cases,
        "search_after_pit_shape",
        Vec::new(),
        r#"{"size":100,"sort":[{"@timestamp":"asc"},{"_id":"asc"}],"search_after":[1734988800000,"8"]}"#.to_string(),
    );
    // 种子 5/6：脚本执行面。
    add(
        &mut cases,
        "script_score",
        Vec::new(),
        r#"{"query":{"script_score":{"query":{"match_all":{}},"script":{"source":"doc['likes'].value * 2","lang":"painless"}}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "script_fields_source_off",
        Vec::new(),
        r#"{"_source":false,"script_fields":{"double_price":{"script":{"source":"doc['price'].value * 2"}}},"size":10}"#.to_string(),
    );
    // 种子 7：无界聚合 + 默认 size 对照。
    add(
        &mut cases,
        "terms_size_50000",
        Vec::new(),
        r#"{"aggs":{"genres":{"terms":{"field":"genre","size":50000}}},"size":0,"_source":false}"#
            .to_string(),
    );
    add(
        &mut cases,
        "terms_default_size",
        Vec::new(),
        r#"{"aggs":{"genres":{"terms":{"field":"genre"}}},"size":10,"_source":false}"#.to_string(),
    );
    // 种子 8：良性基线。
    add(
        &mut cases,
        "benign_bool_filter_baseline",
        Vec::new(),
        r#"{"query":{"bool":{"filter":[{"term":{"user.id":"kimchy"}},{"range":{"@timestamp":{"gte":"now-1d/d"}}}]}},"size":10,"_source":false}"#.to_string(),
    );
    // 字段暴露 + 白名单对照。
    add(
        &mut cases,
        "source_default_exposure",
        Vec::new(),
        r#"{"query":{"term":{"user.id":"kimchy"}},"size":10}"#.to_string(),
    );
    add(
        &mut cases,
        "source_includes_whitelist",
        Vec::new(),
        r#"{"query":{"term":{"user.id":"kimchy"}},"_source":{"includes":["user.id","message"]},"size":10}"#.to_string(),
    );
    // 昂贵词项形状与全字段查询。
    add(
        &mut cases,
        "prefix_query",
        Vec::new(),
        r#"{"query":{"prefix":{"user.id":"ki"}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "query_string_no_fields",
        Vec::new(),
        r#"{"query":{"query_string":{"query":"kimchy"}},"size":10,"_source":false}"#.to_string(),
    );
    // 部分结果三项。
    add(
        &mut cases,
        "terminate_after",
        Vec::new(),
        r#"{"query":{"match_all":{}},"terminate_after":100,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "timeout_declared",
        Vec::new(),
        r#"{"query":{"term":{"user.id":"x"}},"timeout":"100ms","size":10,"_source":false}"#
            .to_string(),
    );
    add(
        &mut cases,
        "track_total_hits_numeric",
        Vec::new(),
        r#"{"query":{"term":{"user.id":"x"}},"track_total_hits":100,"size":10,"_source":false}"#
            .to_string(),
    );
    add(
        &mut cases,
        "track_total_hits_exact",
        Vec::new(),
        r#"{"query":{"term":{"user.id":"kimchy"}},"track_total_hits":true,"size":10,"_source":false}"#.to_string(),
    );
    // ERROR 三类。
    add(
        &mut cases,
        "unknown_field_error",
        Vec::new(),
        r#"{"frobnicate":true}"#.to_string(),
    );
    add(
        &mut cases,
        "unknown_query_type_error",
        Vec::new(),
        r#"{"query":{"frobnicate":{"x":1}},"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "unknown_nested_query_type_error",
        Vec::new(),
        r#"{"query":{"has_child":{"type":"child","query":{"frobnicate":{}}}}}"#.to_string(),
    );
    add(
        &mut cases,
        "unknown_knn_filter_query_type_error",
        Vec::new(),
        r#"{"knn":{"field":"vector","query_vector":[0.1],"k":10,"filter":{"frobnicate":{}}}}"#
            .to_string(),
    );
    add(
        &mut cases,
        "exists_query_pass",
        Vec::new(),
        r#"{"query":{"exists":{"field":"user.id"}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "bool_empty_array_full_scan",
        Vec::new(),
        r#"{"query":{"bool":{"must":[]}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "wildcard_alias_nested_leading_wildcard",
        Vec::new(),
        r#"{"query":{"bool":{"filter":[{"wildcard":{"title":{"wildcard":"*secret"}}}]}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "deep_pagination_overflow_saturates",
        Vec::new(),
        r#"{"from":9223372036854775807,"size":9223372036854775807,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "post_filter_full_scan",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"post_filter":{"match_all":{}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "malformed_json_error",
        Vec::new(),
        "not json".to_string(),
    );
    add(
        &mut cases,
        "non_object_query_error",
        Vec::new(),
        r#"{"query":[]}"#.to_string(),
    );
    add(
        &mut cases,
        "non_object_post_filter_error",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"post_filter":false}"#.to_string(),
    );
    add(
        &mut cases,
        "rescore_query_shapes",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"rescore":[{"query":{"rescore_query":{"wildcard":{"title":"*secret"}}}}],"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "standard_retriever_bounded_query",
        Vec::new(),
        r#"{"retriever":{"standard":{"query":{"term":{"status":"open"}}}},"size":10,"_source":false}"#.to_string(),
    );
    add(
        &mut cases,
        "standard_retriever_match_all",
        Vec::new(),
        r#"{"retriever":{"standard":{"query":{"match_all":{}}}},"size":10,"_source":false}"#
            .to_string(),
    );
    add(
        &mut cases,
        "stored_fields_source_default_off",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"stored_fields":["status"],"size":10}"#.to_string(),
    );
    add(
        &mut cases,
        "stored_fields_explicit_source_on",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"stored_fields":["status"],"_source":true,"size":10}"#.to_string(),
    );
    add(
        &mut cases,
        "source_include_star_exposure",
        Vec::new(),
        r#"{"query":{"term":{"status":"open"}},"_source":{"includes":["*"]},"size":10}"#
            .to_string(),
    );

    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text.push_str(
            &json!({
                "id": case.id,
                "product": "Elasticsearch",
                "declared_version": "9.6.0",
                "targets": case.targets,
                "raw": case.raw,
            })
            .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            &case.raw,
            EsDeclaration {
                product: "Elasticsearch".to_string(),
                declared_version: "9.6.0".to_string(),
            },
            case.targets.clone(),
            &EsOptions::default(),
        )
        .expect("corpus declaration");
        let is_invalid = matches!(&input.request, EsRequest::Invalid { .. });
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
    println!("wrote {} es cases", cases.len());
}
