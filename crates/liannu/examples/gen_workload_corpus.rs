//! 工作负载语料生成（019 任务 5.9）：共享一致性向量写入 `corpus/workload/`。
//! 用例=规格场景的代表形态；产出后人工甄别再冻结。指纹闭合：Rust 侧用真实
//! 引擎闭包（与 JVM/Go/Py/Node/WASM 同一内核实现）。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::workload::{analyze, parse_input, WorkloadOptions};

struct Case {
    id: &'static str,
    dialect: &'static str,
    input: String,
}

fn main() {
    let threshold = |metric: &str, statistic: &str, temporality: &str, unit: &str, coef: i64| {
        format!(
            r#"{{"metric_id":"{metric}","statistic":"{statistic}","temporality":"{temporality}","unit":"{unit}","op":">","value":{{"coefficient":{coef},"scale":0}}}}"#
        )
    };
    let obs_sample = |native_id: &str, sql: Option<&str>, metric: &str, coef: i64| -> String {
        let sql_part = match sql {
            Some(s) => format!(r#""sql":{},"#, serde_json::to_string(s).unwrap()),
            None => String::new(),
        };
        format!(
            r#"{{"kind":"execution_sample","identity":{{"namespace":"pg-prod","scope":{{"db":"app"}},"native_id":"{native_id}"}},{sql_part}"metrics":[{{"metric_id":"{metric}","value":{{"coefficient":{coef},"scale":0}},"unit":"ms","statistic":"sample","temporality":"single","source_field":"elapsed"}}]}}"#
        )
    };
    let obs_aggregate = |native_id: &str,
                         metric: &str,
                         coef: i64,
                         statistic: &str,
                         temporality: &str,
                         unit: &str,
                         sampled: bool| {
        format!(
            r#"{{"kind":"aggregate_observation","identity":{{"namespace":"pg-prod","scope":{{"db":"app"}},"native_id":"{native_id}"}},"window":{{"start":"2026-12-17T00:00:00Z","end":"2026-12-17T01:00:00Z"}},"source_sample_count":42,"sampled":{sampled},"metrics":[{{"metric_id":"{metric}","value":{{"coefficient":{coef},"scale":0}},"unit":"{unit}","statistic":"{statistic}","temporality":"{temporality}","source_field":"src"}}]}}"#
        )
    };

    let cases: Vec<Case> = vec![
        // 规格场景：执行耗时 1200ms > 阈值 1000ms → BLOCKED + 发现。
        Case {
            id: "wl-threshold-hit",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}],"policy":{{"thresholds":[{}]}}}}"#,
                obs_sample("q1", Some("SELECT a FROM t"), "duration.execution", 1200),
                threshold("duration.execution", "sample", "single", "ms", 1000),
            ),
        },
        // 无阈值：不产生慢 SQL 发现 → PASS。
        Case {
            id: "wl-no-threshold",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}]}}"#,
                obs_sample("q1", None, "duration.execution", 9999)
            ),
        },
        // 累计计数冒充窗口次数：逐项跳过 TEMPORALITY_MISMATCH → BLOCKED。
        Case {
            id: "wl-cumulative-mismatch",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}],"policy":{{"thresholds":[{}]}}}}"#,
                obs_aggregate(
                    "q9",
                    "executions.count",
                    999,
                    "sum",
                    "cumulative",
                    "count",
                    false
                ),
                threshold("executions.count", "sum", "window", "count", 10),
            ),
        },
        // 单位不兼容：UNIT_INCOMPATIBLE 跳过。
        Case {
            id: "wl-unit-incompatible",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}],"policy":{{"thresholds":[{}]}}}}"#,
                obs_sample("q1", None, "duration.execution", 1200),
                threshold("duration.execution", "sample", "single", "s", 1),
            ),
        },
        // 未知 metric：保留为不透明观测并跳过。
        Case {
            id: "wl-unknown-metric",
            dialect: "postgres",
            input: r#"{"dialect":"postgres","observations":[{"kind":"execution_sample","identity":{"namespace":"pg-prod","scope":{},"native_id":"q1"},"metrics":[{"metric_id":"vendor.custom","value":{"coefficient":1,"scale":0},"unit":"u","statistic":"sample","temporality":"single","source_field":"x"}]}]}"#.to_string(),
        },
        // 排名：窗口总耗时降序 + 身份键 tie-break。
        Case {
            id: "wl-ranking",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{},{},{}],"policy":{{"ranking":{{"metric_id":"duration.total","statistic":"sum","unit":"ms","temporality":"window"}}}}}}"#,
                obs_aggregate("q2", "duration.total", 500, "sum", "window", "ms", false),
                obs_aggregate("q1", "duration.total", 700, "sum", "window", "ms", false),
                obs_aggregate("q3", "duration.total", 700, "sum", "window", "ms", false),
            ),
        },
        // 抽样标记：完整度缺口 → BLOCKED。
        Case {
            id: "wl-sampled",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}]}}"#,
                obs_aggregate("q7", "duration.execution", 50, "mean", "window", "ms", true)
            ),
        },
        // SQL 指纹并列保留（可解析样本）。
        Case {
            id: "wl-fingerprint",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}]}}"#,
                obs_sample(
                    "q1",
                    Some("SELECT a FROM orders WHERE a = 1"),
                    "duration.execution",
                    10
                )
            ),
        },
        // 任务 4.3：导入样本组推导统计（observed_input）+ 推导 mean 阈值命中。
        Case {
            id: "wl-observed-mean",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{},{},{}],"policy":{{"thresholds":[{}]}}}}"#,
                obs_sample("q1", None, "duration.execution", 100),
                obs_sample("q1", None, "duration.execution", 200),
                obs_sample("q1", None, "duration.execution", 300),
                threshold("duration.execution", "mean", "single", "ms", 150),
            ),
        },
        // 任务 3.3：显式关联声明并列保留（不派生发现、不改状态）。
        Case {
            id: "wl-related-evidence",
            dialect: "postgres",
            input: format!(
                r#"{{"dialect":"postgres","observations":[{}],"related_evidence":[{{"target":{{"namespace":"pg-prod","scope":{{"db":"app"}},"native_id":"q1"}},"reference_kind":"query-plan-analysis","reference_id":"plan-2026-12-17-001","association_kind":"same-execution"}},{{"target":{{"namespace":"pg-prod","scope":{{"db":"app"}},"native_id":"q1"}},"reference_kind":"advisory","reference_id":"adv-001","association_kind":"explains-sample"}}]}}"#,
                obs_sample("q1", Some("SELECT a FROM t"), "duration.execution", 250),
            ),
        },
    ];

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/workload");
    std::fs::create_dir_all(dir).expect("mkdir");
    let mut cases_out = String::new();
    let mut expected_out = String::new();
    for case in &cases {
        cases_out.push_str(&format!(
            "{{\"id\":\"{}\",\"dialect\":\"{}\",\"input\":{}}}\n",
            case.id,
            case.dialect,
            serde_json::to_string(&case.input).expect("input json"),
        ));
        let input = parse_input(&case.input, &WorkloadOptions::default())
            .unwrap_or_else(|e| panic!("case {}: {e}", case.id));
        let engine = liannu::Engine::new(
            liannu::Dialect::from_name(case.dialect).expect("dialect"),
            liannu::EngineOptions::default(),
        )
        .expect("engine");
        let report = analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql));
        expected_out.push_str(&format!(
            "{{\"id\":\"{}\",\"expected\":{}}}\n",
            case.id,
            serde_json::to_string(&report.to_canonical_json()).expect("expected json"),
        ));
    }
    std::fs::write(format!("{dir}/cases.jsonl"), cases_out).expect("write cases");
    std::fs::write(format!("{dir}/expected.jsonl"), expected_out).expect("write expected");
    println!(
        "wrote {dir}/{{cases,expected}}.jsonl ({} cases)",
        cases.len()
    );
}
