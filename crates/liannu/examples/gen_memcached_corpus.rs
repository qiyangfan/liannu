//! 生成 corpus/memcached/ 冻结语料；期望只嵌模型契约，不嵌引擎版本。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::memcached::{analyze, parse_input, MemcachedDeclaration, MemcachedOptions};
use serde_json::json;

struct Case {
    id: &'static str,
    product: &'static str,
    version: &'static str,
    raw: String,
}

fn command(args: &[&str]) -> String {
    serde_json::to_string(&args.iter().map(|value| json!(value)).collect::<Vec<_>>())
        .expect("command JSON")
}

fn add(cases: &mut Vec<Case>, id: &'static str, args: &[&str]) {
    cases.push(Case {
        id,
        product: "Memcached",
        version: "1.6.47",
        raw: command(args),
    });
}

fn add_raw(cases: &mut Vec<Case>, id: &'static str, raw: &str) {
    cases.push(Case {
        id,
        product: "Memcached",
        version: "1.6.47",
        raw: raw.to_string(),
    });
}

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/memcached");
    std::fs::create_dir_all(&root).expect("corpus/memcached dir");

    let mut cases = Vec::new();
    add(&mut cases, "flush_all_bare_blocked", &["flush_all"]);
    add(&mut cases, "flush_all_delay_blocked", &["flush_all", "120"]);
    add(
        &mut cases,
        "flush_all_noreply_blocked",
        &["flush_all", "noreply"],
    );
    add(
        &mut cases,
        "flush_all_delay_noreply_blocked",
        &["flush_all", "120", "noreply"],
    );
    add(
        &mut cases,
        "delete_single_key_pass",
        &["delete", "session:42"],
    );
    add(
        &mut cases,
        "meta_delete_single_key_pass",
        &["md", "session:42", "I"],
    );
    add(&mut cases, "shutdown_admin_blocked", &["shutdown"]);
    add(
        &mut cases,
        "cache_memlimit_admin_blocked",
        &["cache_memlimit", "64"],
    );
    add(&mut cases, "watch_admin_blocked", &["watch", "fetchers"]);
    add(
        &mut cases,
        "storage_data_command_pass",
        &["set", "user:1", "0", "3600", "5"],
    );
    add(
        &mut cases,
        "stats_cachedump_keyspace_blocked",
        &["stats", "cachedump", "1", "100"],
    );
    add(
        &mut cases,
        "lru_crawler_metadump_keyspace_blocked",
        &["lru_crawler", "metadump", "all"],
    );
    add(
        &mut cases,
        "lru_crawler_mgdump_keyspace_blocked",
        &["lru_crawler", "mgdump", "hash"],
    );
    add(&mut cases, "stats_without_subshape_pass", &["stats"]);
    add(&mut cases, "uppercase_command_unknown", &["GET", "user:1"]);
    add(&mut cases, "unknown_stats_subshape", &["stats", "sizes"]);
    add(&mut cases, "unknown_command", &["new_command", "key"]);
    add(&mut cases, "get_multikey_count", &["get", "k1", "k2", "k3"]);
    add(&mut cases, "gat_multikey_count", &["gat", "60", "k1", "k2"]);
    add(&mut cases, "meta_noop_pass", &["mn"]);
    add(&mut cases, "meta_get_single_key_pass", &["mg", "k1", "v"]);
    add(
        &mut cases,
        "meta_set_declared_length_pass",
        &["ms", "k1", "0", "T60"],
    );
    add_raw(&mut cases, "inline_form_error", r#""get user:1""#);
    add_raw(&mut cases, "object_form_error", r#"{"command":"get"}"#);
    add_raw(&mut cases, "arity_mismatch_error", r#"["set","k"]"#);
    add_raw(
        &mut cases,
        "key_whitespace_error",
        r#"["get","key with spaces"]"#,
    );
    add_raw(
        &mut cases,
        "numeric_shape_error",
        r#"["set","k","zero","0","0"]"#,
    );
    let long_key = "k".repeat(251);
    cases.push(Case {
        id: "key_length_error",
        product: "Memcached",
        version: "1.6.47",
        raw: command(&["get", &long_key]),
    });
    cases.push(Case {
        id: "get_same_analysis_other_declared_version",
        product: "Memcached",
        version: "1.6.30",
        raw: command(&["get", "k1", "k2", "k3"]),
    });

    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text.push_str(
            &json!({
                "id": case.id,
                "product": case.product,
                "declared_version": case.version,
                "raw": case.raw
            })
            .to_string(),
        );
        cases_text.push('\n');
        let input = parse_input(
            &case.raw,
            MemcachedDeclaration {
                product: case.product.to_string(),
                declared_version: case.version.to_string(),
            },
            &MemcachedOptions::default(),
        )
        .expect("corpus declaration");
        let report = analyze(&input);
        expected_text
            .push_str(&json!({"id": case.id, "expected": report.to_canonical_json()}).to_string());
        expected_text.push('\n');
    }
    std::fs::write(root.join("cases.jsonl"), cases_text).expect("write cases");
    std::fs::write(root.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {} Memcached corpus cases", cases.len());
}
