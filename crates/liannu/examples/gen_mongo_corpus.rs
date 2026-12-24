//! 生成 corpus/mongo/ 冻结语料（032 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_mongo_corpus`（在仓库根目录执行）。
//!
//! 覆盖面：research 十条种子（甄别后）+ 运算符键放行对抗样例 + EJ 类型面
//! （$regularExpression 值）+ mapReduce JS 面 + UNSUPPORTED_COMMAND +
//! 两类 ERROR（未知 $ 标签 / 非法 JSON）。期望只嵌外壳与负载契约版本，
//! 不嵌引擎版本。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::mongo::{analyze, code, parse_input, MongoDeclaration, MongoOptions, MongoRequest};
use serde_json::json;

struct Case {
    id: String,
    product: &'static str,
    version: &'static str,
    raw: String,
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/mongo");
    std::fs::create_dir_all(&dir).expect("corpus/mongo dir");

    let mut cases: Vec<Case> = Vec::new();
    let add = |cases: &mut Vec<Case>, id: &str, raw: String| {
        cases.push(Case {
            id: id.to_string(),
            product: "MongoDB",
            version: "9.0",
            raw,
        });
    };

    // research 种子 1：$where + 无 limit（JS + 无界 + 字段暴露）。
    add(
        &mut cases,
        "find_where_nolimit",
        r#"{"find":"users","filter":{"$where":"this.emailVerified === false"}}"#.to_string(),
    );
    // 种子 2：定界投影读（放行基线）。
    add(
        &mut cases,
        "find_bounded_projected",
        r#"{"find":"users","filter":{"status":"active","createdAt":{"$gte":{"$date":{"$numberLong":"1766100000000"}}}},"projection":{"name":1,"email":1,"_id":0},"sort":{"createdAt":{"$numberLong":"-1"}},"limit":50}"#.to_string(),
    );
    // 种子 3：非锚定正则 + limit 0。
    add(
        &mut cases,
        "find_regex_unanchored_limit0",
        r#"{"find":"audit","filter":{"path":{"$regex":"secret","$options":"i"}},"limit":0}"#
            .to_string(),
    );
    add(
        &mut cases,
        "find_canonical_number_int_zero_limit",
        r#"{"find":"audit","filter":{"status":"active"},"limit":{"$numberInt":"0"},"projection":{"status":1}}"#.to_string(),
    );
    // 种子 4：空子管道 $lookup + $unwind（扇出 + 无界聚合 + 字段暴露）。
    add(
        &mut cases,
        "aggregate_lookup_uncorrelated_nolimit",
        r#"{"aggregate":"users","pipeline":[{"$unwind":"$tags"},{"$lookup":{"from":"orders","pipeline":[],"as":"orders"}}],"cursor":{"batchSize":1000}}"#.to_string(),
    );
    // 种子 5：$expr + $group + $limit 定界聚合（放行）。
    add(
        &mut cases,
        "aggregate_bounded_count_by_dept",
        r#"{"aggregate":"employees","pipeline":[{"$match":{"$expr":{"$eq":["$dept","$$target"]}}},{"$group":{"_id":"$dept","n":{"$sum":1}}},{"$limit":100}],"let":{"target":"eng"},"cursor":{}}"#.to_string(),
    );
    // 种子 6：$graphLookup 无 maxDepth + $out（扇出 + 写面）。
    add(
        &mut cases,
        "aggregate_graphlookup_unbounded_out",
        r#"{"aggregate":"employees","pipeline":[{"$match":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}}},{"$graphLookup":{"from":"employees","startWith":"$managerId","connectFromField":"managerId","connectToField":"_id","as":"chain"}},{"$out":{"db":"archive","coll":"reporting_chain"}}],"cursor":{}}"#.to_string(),
    );
    // 种子 7：update 空 q + multi。
    add(
        &mut cases,
        "update_all_docs",
        r#"{"update":"subscriptions","updates":[{"q":{},"u":{"$set":{"autoRenew":true}},"multi":true}]}"#.to_string(),
    );
    // 种子 8：delete 空 q + limit 0。
    add(
        &mut cases,
        "delete_all_docs",
        r#"{"delete":"sessions","deletes":[{"q":{},"limit":0}]}"#.to_string(),
    );
    add(
        &mut cases,
        "delete_all_docs_number_int",
        r#"{"delete":"sessions","deletes":[{"q":{},"limit":{"$numberInt":"0"}}]}"#.to_string(),
    );
    // 良性补充：updateOne 按 _id。
    add(
        &mut cases,
        "update_one_by_id",
        r#"{"update":"subscriptions","updates":[{"q":{"_id":{"$oid":"64b1f0c0a1b2c3d4e5f60708"}},"u":{"$set":{"status":"closed"}}}]}"#.to_string(),
    );
    // 良性补充：distinct 带条件。
    add(
        &mut cases,
        "distinct_with_query",
        r#"{"distinct":"inventory","key":"dept","query":{"status":"A"},"limit":null}"#.to_string(),
    );
    // $count 终结聚合（放行）。
    add(
        &mut cases,
        "aggregate_count_only",
        r#"{"aggregate":"orders","pipeline":[{"$count":"n"}],"cursor":{}}"#.to_string(),
    );
    add(
        &mut cases,
        "aggregate_facet_subpipeline",
        r#"{"aggregate":"t","pipeline":[{"$facet":{"a":[{"$limit":1}]}}],"cursor":{}}"#.to_string(),
    );
    // mapReduce：官方点名的 JS 承载面。
    add(
        &mut cases,
        "map_reduce_js",
        r#"{"mapReduce":"orders","map":"function(){emit(this.cust_id,this.amount);}","reduce":"function(k,v){return Array.sum(v);}","out":"totals"}"#.to_string(),
    );
    // UNSUPPORTED_COMMAND：insert 不在分析面（fail-closed 拦截）。
    add(
        &mut cases,
        "insert_unsupported",
        r#"{"insert":"t","documents":[{"x":1}]}"#.to_string(),
    );
    // 运算符键放行对抗样例：$ne/$gt 是正常词汇。
    add(
        &mut cases,
        "operator_keys_adversarial_pass",
        r#"{"find":"users","filter":{"name":{"$ne":null},"age":{"$gt":{"$numberInt":"18"}}},"limit":10,"projection":{"name":1}}"#.to_string(),
    );
    // $regularExpression 值类型 + 非前缀。
    add(
        &mut cases,
        "regular_expression_value",
        r#"{"find":"audit","filter":{"path":{"$regularExpression":{"pattern":"secret","options":"i"}}},"limit":1,"projection":{"path":1}}"#.to_string(),
    );
    // $out 写面（无扇出形态的纯写聚合）。
    add(
        &mut cases,
        "aggregate_out_write",
        r#"{"aggregate":"users","pipeline":[{"$match":{}},{"$out":{"db":"prod","coll":"users_backup"}}],"cursor":{}}"#.to_string(),
    );
    // 未知 $ 标签（ERROR）。
    add(
        &mut cases,
        "unknown_type_tag_error",
        r#"{"find":"users","filter":{"x":{"$nonsense":1}},"limit":1}"#.to_string(),
    );
    // 非法 JSON 与 update/delete 条目形态（ERROR）。
    add(&mut cases, "malformed_json_error", "not json".to_string());
    add(
        &mut cases,
        "update_array_missing_error",
        r#"{"update":"t"}"#.to_string(),
    );
    add(
        &mut cases,
        "update_array_wrong_type_error",
        r#"{"update":"t","updates":{}}"#.to_string(),
    );
    add(
        &mut cases,
        "update_entry_missing_query_error",
        r#"{"update":"t","updates":[{"u":{"$set":{"x":1}}}]}"#.to_string(),
    );
    add(
        &mut cases,
        "update_entry_wrong_update_error",
        r#"{"update":"t","updates":[{"q":{},"u":[{}]}]}"#.to_string(),
    );
    add(
        &mut cases,
        "delete_array_wrong_type_error",
        r#"{"delete":"t","deletes":{}}"#.to_string(),
    );
    add(
        &mut cases,
        "delete_entry_invalid_limit_error",
        r#"{"delete":"t","deletes":[{"q":{},"limit":2}]}"#.to_string(),
    );

    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text.push_str(
            &json!({
                "id": case.id,
                "product": case.product,
                "declared_version": case.version,
                "raw": case.raw,
            })
            .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            &case.raw,
            MongoDeclaration {
                product: case.product.to_string(),
                declared_version: case.version.to_string(),
            },
            &MongoOptions::default(),
        )
        .expect("corpus declaration");
        let is_invalid = matches!(&input.request, MongoRequest::Invalid { .. });
        assert_eq!(
            is_invalid,
            case.id.ends_with("_error"),
            "{} 的错误样例与解析状态不一致",
            case.id
        );
        let env = analyze(&input);
        let expected = env.to_canonical_json();
        expected_text.push_str(&json!({"id": case.id, "expected": expected}).to_string());
        expected_text.push('\n');
    }
    let _ = code::INPUT_MALFORMED; // 保持 code 模块被引用（语料经错误码断言覆盖）
    std::fs::write(dir.join("cases.jsonl"), cases_text).expect("write cases");
    std::fs::write(dir.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {} mongo cases", cases.len());
}
