//! 计划分析语料回放（018 任务 4.1）：`corpus/plans/` 的冻结样例全格式回放，
//! 内核输出与 `expected.jsonl` 逐字节一致；cases.jsonl 由
//! `cargo run -p liannu --example gen_plan_corpus` 重新生成时必须一致（输入即契约）。

// 测试读语料与契约文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::explain::{PlanInput, PlanOptions, PlanSourceKind};
use serde::Deserialize;

#[derive(Deserialize)]
struct PlanCase {
    id: String,
    dialect: String,
    format_id: String,
    #[serde(default)]
    product_version: Option<String>,
    source_kind: String,
    payload: String,
    #[serde(default)]
    plan003_ratio_min: Option<u32>,
}

fn load_cases() -> Vec<PlanCase> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/plans/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/plans/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected_file(name: &str) -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/plans")
        .join(name);
    let mut map = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path)
        .expect("expected jsonl")
        .lines()
    {
        if line.trim().is_empty() {
            continue;
        }
        let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
        map.insert(
            row["id"].as_str().expect("id").to_string(),
            row["expected"].as_str().expect("expected").to_string(),
        );
    }
    map
}

#[test]
fn plan_corpus_replays_byte_identical() {
    let cases = load_cases();
    let expected = load_expected_file("expected.jsonl");
    // 14 种方言都至少有一个样例（格式覆盖不缩水）。
    let dialects: std::collections::BTreeSet<&str> =
        cases.iter().map(|c| c.dialect.as_str()).collect();
    for d in [
        "postgres",
        "mysql",
        "sqlite",
        "duckdb",
        "clickhouse",
        "oracle",
        "mssql",
        "snowflake",
        "bigquery",
        "redshift",
        "hive",
        "spark",
        "databricks",
        "teradata",
    ] {
        assert!(dialects.contains(d), "方言 {d} 缺计划语料");
    }
    for case in &cases {
        let input = PlanInput {
            dialect: case.dialect.clone(),
            format_id: case.format_id.clone(),
            product_version: case.product_version.clone(),
            source_kind: match case.source_kind.as_str() {
                "actual" => PlanSourceKind::Actual,
                _ => PlanSourceKind::Estimated,
            },
            payload: case.payload.clone(),
            sql: None,
            plan003_ratio_min: case.plan003_ratio_min,
        };
        let options = PlanOptions::default();
        let report = liannu::explain::explain(&input, &options);
        let actual = report.to_canonical_json();
        let want = expected
            .get(&case.id)
            .unwrap_or_else(|| panic!("{} 缺期望", case.id));
        assert_eq!(&actual, want, "case {} 与冻结期望不一致", case.id);
        // 重复分析逐字节相同（确定性）。
        let again = liannu::explain::explain(&input, &options).to_canonical_json();
        assert_eq!(&again, want, "case {} 重复分析不一致", case.id);
    }
}

// ── 隔离语料（018 任务 4.3）：静态 PERF 审核、计划分析与安全判定的证据分层。

#[test]
fn plan_analysis_never_changes_verdict_or_advisory() {
    // 同一条 SQL：判定 → 计划分析 → 再判定，前后两份统一分析逐字节一致；
    // 计划发现只出现在 query-plan-analysis/1，不进 advisories / findings / verdict。
    let sql = "SELECT * FROM orders";
    let engine = liannu::Engine::new(liannu::Dialect::Postgres, liannu::EngineOptions::default())
        .expect("engine");
    let policy = liannu::Policy::new(liannu::PolicyDoc::default(), liannu::Dialect::Postgres)
        .expect("policy");
    let before = engine.analyze(sql, &policy, None).to_canonical_json();
    // 一份命中 PLAN.001 的计划 + 一份 ERROR 计划：都不影响 SQL 侧。
    for payload in [
        r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":10,"Total Cost":1.0}}]"#,
        "{oops",
    ] {
        let input = liannu::explain::PlanInput {
            dialect: "postgres".into(),
            format_id: "postgres-json".into(),
            product_version: Some("16.4".into()),
            source_kind: liannu::explain::PlanSourceKind::Estimated,
            payload: payload.to_string(),
            sql: Some(sql.to_string()),
            plan003_ratio_min: None,
        };
        let plan_report =
            liannu::explain::explain(&input, &liannu::explain::PlanOptions::default());
        let text = plan_report.to_canonical_json();
        // 计划报告不携带判定/审核字段（分层在数据结构上成立）。
        assert!(
            !text.contains("\"verdict\""),
            "计划报告不携带判定字段: {text}"
        );
        assert!(
            !text.contains("advisories") && !text.contains("PERF."),
            "计划报告不携带静态审核"
        );
    }
    let after = engine.analyze(sql, &policy, None).to_canonical_json();
    assert_eq!(before, after, "计划分析前后判定逐字节一致");
    // 静态 PERF 基线：advisory 段的 contract_version 与 PERF 编号不被本变更触碰。
    let analysis = engine.analyze(sql, &policy, None);
    assert_eq!(analysis.advisory.contract_version, "advisory/1");
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .all(|a| a.rule.starts_with("PERF.")
                || a.rule.starts_with("SEM.")
                || a.rule.starts_with("DDL.")
                || a.rule.starts_with("MIG.")
                || a.rule.starts_with("STY.")
                || a.rule.starts_with("ANA.")
                || a.rule.starts_with("CNT.")
                || a.rule.starts_with("QUALITY")),
        "审核编号族保持基线"
    );
    assert!(
        !analysis.to_canonical_json().contains("PLAN."),
        "统一分析不含 PLAN 编号"
    );
}
