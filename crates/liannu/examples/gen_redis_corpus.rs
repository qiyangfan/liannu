//! 生成 corpus/redis/ 冻结语料（034 任务 3.2）。
//! 运行：`cargo run -p liannu --example gen_redis_corpus`（在仓库根目录执行）。
//!
//! 覆盖面：六码各一拦截一放行、UNKNOWN_COMMAND（含 Valkey-only 提示）、
//! arity/inline 两类 ERROR、批量扇出键数、Valkey 声明不改判定对照。
//! 期望只嵌契约版本，不嵌引擎版本。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::redis::{analyze, parse_input, RedisDeclaration, RedisOptions, RedisRequest};
use serde_json::json;

struct Case {
    id: String,
    product: &'static str,
    version: &'static str,
    raw: String,
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/redis");
    std::fs::create_dir_all(&dir).expect("corpus/redis dir");

    let mut cases: Vec<Case> = Vec::new();
    let add = |cases: &mut Vec<Case>,
               id: &str,
               product: &'static str,
               version: &'static str,
               args: &[&str]| {
        let raw = serde_json::to_string(&args.iter().map(|s| json!(s)).collect::<Vec<_>>())
            .expect("args json");
        cases.push(Case {
            id: id.to_string(),
            product,
            version,
            raw,
        });
    };

    add(&mut cases, "keys_blocked", "Redis", "8.12", &["KEYS", "*"]);
    add(
        &mut cases,
        "scan_pass",
        "Redis",
        "8.12",
        &["SCAN", "0", "MATCH", "user:*", "COUNT", "100"],
    );
    add(
        &mut cases,
        "smembers_blocked",
        "Redis",
        "8.12",
        &["SMEMBERS", "followers:123"],
    );
    add(
        &mut cases,
        "scard_pass",
        "Redis",
        "8.12",
        &["SCARD", "followers:123"],
    );
    add(
        &mut cases,
        "lrange_full_blocked",
        "Redis",
        "8.12",
        &["LRANGE", "feed:9", "0", "-1"],
    );
    add(
        &mut cases,
        "lrange_bounded_pass",
        "Redis",
        "8.12",
        &["LRANGE", "feed:9", "0", "49"],
    );
    add(
        &mut cases,
        "hgetall_blocked",
        "Redis",
        "8.12",
        &["HGETALL", "user:1:profile"],
    );
    add(
        &mut cases,
        "hmget_pass",
        "Redis",
        "8.12",
        &["HMGET", "user:1:profile", "name", "email"],
    );
    add(
        &mut cases,
        "flushall_blocked",
        "Redis",
        "8.12",
        &["FLUSHALL", "ASYNC"],
    );
    add(
        &mut cases,
        "del_single_pass",
        "Redis",
        "8.12",
        &["DEL", "session:42"],
    );
    add(
        &mut cases,
        "set_no_expiry_blocked",
        "Redis",
        "8.12",
        &["SET", "cache:page:42", "<html>…</html>"],
    );
    add(
        &mut cases,
        "set_with_ttl_pass",
        "Redis",
        "8.12",
        &["SET", "session:42", "v", "EX", "3600"],
    );
    add(
        &mut cases,
        "eval_script_blocked",
        "Redis",
        "8.12",
        &["EVAL", "return redis.call('GET',KEYS[1])", "1", "k"],
    );
    add(
        &mut cases,
        "config_set_admin_blocked",
        "Redis",
        "8.12",
        &["CONFIG", "SET", "maxmemory", "0"],
    );
    add(
        &mut cases,
        "type_pass",
        "Redis",
        "8.12",
        &["TYPE", "user:1"],
    );
    add(
        &mut cases,
        "unknown_command",
        "Redis",
        "8.12",
        &["FOOBAR", "k"],
    );
    add(
        &mut cases,
        "valkey_only_hint",
        "Valkey",
        "9.2",
        &["CONFIG", "INFO"],
    );
    add(
        &mut cases,
        "mget_key_count",
        "Redis",
        "8.12",
        &["MGET", "k1", "k2", "k3"],
    );
    add(
        &mut cases,
        "get_pass",
        "Redis",
        "8.12",
        &["GET", "cache:user:42"],
    );
    add(
        &mut cases,
        "set_keepttl_without_known_expiry_blocked",
        "Redis",
        "8.12",
        &["SET", "session:42", "v", "KEEPTTL"],
    );
    add(
        &mut cases,
        "sort_limit_tokens_only_in_values_unbounded",
        "Redis",
        "8.12",
        &["SORT", "LIMIT", "BY", "LIMIT", "GET", "LIMIT"],
    );
    add(
        &mut cases,
        "sort_with_real_limit_bounded",
        "Redis",
        "8.12",
        &["SORT", "k", "BY", "score_*", "LIMIT", "0", "10"],
    );
    add(
        &mut cases,
        "sort_ro_without_limit_unbounded",
        "Redis",
        "8.12",
        &["SORT_RO", "k"],
    );
    add(
        &mut cases,
        "config_parent_not_executable",
        "Redis",
        "8.12",
        &["CONFIG", "CONFIG"],
    );
    // Valkey 声明同判对照。
    add(
        &mut cases,
        "keys_valkey_same_verdict",
        "Valkey",
        "9.2",
        &["KEYS", "*"],
    );
    // 新式与旧式反向 sorted-set 全范围读。
    add(
        &mut cases,
        "zrange_reverse_score_full_blocked",
        "Redis",
        "8.12",
        &["ZRANGE", "z", "+inf", "-inf", "BYSCORE", "REV"],
    );
    add(
        &mut cases,
        "zrange_reverse_lex_full_blocked",
        "Redis",
        "8.12",
        &["ZRANGE", "z", "+", "-", "BYLEX", "REV"],
    );
    add(
        &mut cases,
        "zrevrangebyscore_full_blocked",
        "Redis",
        "8.12",
        &["ZREVRANGEBYSCORE", "z", "+inf", "-inf"],
    );
    add(
        &mut cases,
        "zrevrangebylex_full_blocked",
        "Redis",
        "8.12",
        &["ZREVRANGEBYLEX", "z", "+", "-"],
    );

    // ERROR 两类：arity 不合 / inline（对象形态）。
    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text.push_str(
            &json!({"id": case.id, "product": case.product, "declared_version": case.version, "raw": case.raw})
                .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            &case.raw,
            RedisDeclaration {
                product: case.product.to_string(),
                declared_version: case.version.to_string(),
            },
            &RedisOptions::default(),
        )
        .expect("corpus declaration");
        if let RedisRequest::Invalid { code, .. } = &input.request {
            panic!("{} 意外解析失败：{:?}", case.id, code);
        }
        let env = analyze(&input);
        expected_text
            .push_str(&json!({"id": case.id, "expected": env.to_canonical_json()}).to_string());
        expected_text.push('\n');
    }
    // ERROR 样例（不入常规数组，单独构建）。
    let error_cases: Vec<(&str, String, &str)> = vec![
        ("arity_mismatch_error", r#"["GET"]"#.to_string(), "arity"),
        (
            "mset_odd_arguments_error",
            r#"["MSET","k","v","extra"]"#.to_string(),
            "shape",
        ),
        (
            "bitcount_missing_end_error",
            r#"["BITCOUNT","k","1"]"#.to_string(),
            "shape",
        ),
        (
            "bitcount_invalid_mode_error",
            r#"["BITCOUNT","k","0","10","INVALID"]"#.to_string(),
            "shape",
        ),
        (
            "sort_limit_missing_count_error",
            r#"["SORT","k","LIMIT","0"]"#.to_string(),
            "shape",
        ),
        (
            "inline_form_error",
            r#""GET user:1""#.to_string(),
            "malformed",
        ),
        (
            "object_form_error",
            r#"{"cmd":"GET"}"#.to_string(),
            "malformed",
        ),
    ];
    let mut count = cases.len();
    for (id, raw, kind) in error_cases {
        cases_text.push_str(
            &json!({"id": id, "product": "Redis", "declared_version": "8.12", "raw": raw})
                .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            &raw,
            RedisDeclaration {
                product: "Redis".to_string(),
                declared_version: "8.12".to_string(),
            },
            &RedisOptions::default(),
        )
        .expect("declaration");
        if !matches!(&input.request, RedisRequest::Invalid { .. }) {
            panic!("{id} 预期解析失败，实得 {:?}（{kind}）", input.request);
        }
        let env = analyze(&input);
        let expected = env.to_canonical_json();
        expected_text.push_str(&json!({"id": id, "expected": expected}).to_string());
        expected_text.push('\n');
        count += 1;
    }
    std::fs::write(dir.join("cases.jsonl"), cases_text).expect("write cases");
    std::fs::write(dir.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {count} redis cases");
}
