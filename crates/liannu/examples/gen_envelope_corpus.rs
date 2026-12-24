//! 生成 corpus/envelope/ 冻结语料（031 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_envelope_corpus`（在仓库根目录执行）。
//!
//! 覆盖面：五模型 × 证据类别 × 完整度、时间窗两态、三态各一例、拒绝样例。
//! 覆盖面：五模型 × 证据类别 × 完整度、时间窗两态、三态各一例、两类拒绝样例。
//! 不嵌引擎版本（随 workload/plans 口径，引擎 bump 不重生成）。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::envelope::{
    build, parse_envelope, EnvelopeBuild, EvidenceCategory, ModelKind, SamplingCompleteness,
    TimeWindow, TimeWindowUnit,
};
use liannu::Verdict;
use serde_json::json;

struct Case {
    id: String,
    kind: &'static str,
    raw: String,
}

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/envelope");
    std::fs::create_dir_all(&dir).expect("corpus/envelope dir");

    let mut cases: Vec<Case> = Vec::new();
    let push = |cases: &mut Vec<Case>, id: &str, kind: &'static str, b: EnvelopeBuild| {
        let env = build(b).expect("corpus envelope must construct");
        cases.push(Case {
            id: id.to_string(),
            kind,
            raw: env.to_canonical_json(),
        });
    };

    // 五模型来源身份 × 静态请求类别。
    let models = [
        (ModelKind::Mongodb, "MongoDB", "9.0", "mongo_static_full"),
        (
            ModelKind::Elasticsearch,
            "Elasticsearch",
            "9.6.0",
            "es_static_full",
        ),
        (ModelKind::Redis, "Redis", "8.12", "redis_static_blocked"),
        (ModelKind::Milvus, "Milvus", "3.0", "milvus_static_pass"),
        (
            ModelKind::Memcached,
            "Memcached",
            "1.6.47",
            "memcached_static_blocked",
        ),
    ];
    for (kind, product, version, id) in models {
        let verdict = match id {
            "redis_static_blocked" => Verdict::Blocked,
            "milvus_static_pass" => Verdict::Pass,
            _ => Verdict::Blocked,
        };
        let findings = if verdict == Verdict::Blocked {
            json!([{"code": "SAMPLE_BLOCKED", "message": "A structural finding is present."}])
        } else {
            json!([])
        };
        push(
            &mut cases,
            id,
            "valid",
            EnvelopeBuild {
                model: kind,
                product: product.to_string(),
                declared_version: version.to_string(),
                evidence: EvidenceCategory::StaticRequest,
                completeness: SamplingCompleteness::Complete,
                time_window: None,
                verdict,
                payload: json!({"kind": "static_request", "findings": findings}),
            },
        );
    }

    // 证据类别四值 × 完整度三值（外壳承载面全覆盖）。
    let evidence_rows = [
        (
            EvidenceCategory::Plan,
            "plan_import",
            SamplingCompleteness::Complete,
        ),
        (
            EvidenceCategory::RuntimeSample,
            "runtime_sampled",
            SamplingCompleteness::Sampled,
        ),
        (
            EvidenceCategory::Aggregate,
            "aggregate_window",
            SamplingCompleteness::Complete,
        ),
        (
            EvidenceCategory::RuntimeSample,
            "completeness_unknown",
            SamplingCompleteness::Unknown,
        ),
    ];
    for (evidence, id, completeness) in evidence_rows {
        push(
            &mut cases,
            id,
            "valid",
            EnvelopeBuild {
                model: ModelKind::Redis,
                product: "Valkey".to_string(),
                declared_version: "9.2".to_string(),
                evidence,
                completeness,
                time_window: Some(TimeWindow {
                    start: 1_766_100_000_000,
                    end: 1_766_186_000_000,
                    unit: TimeWindowUnit::Ms,
                }),
                verdict: Verdict::Pass,
                payload: json!({"window_unit": "ms"}),
            },
        );
    }

    // 时间窗另一单位（两态之一已覆盖；补一个不同单位样例钉序列化）。
    push(
        &mut cases,
        "time_window_days",
        "valid",
        EnvelopeBuild {
            model: ModelKind::Elasticsearch,
            product: "Easysearch".to_string(),
            declared_version: "2.4".to_string(),
            evidence: EvidenceCategory::Aggregate,
            completeness: SamplingCompleteness::Sampled,
            time_window: Some(TimeWindow {
                start: 0,
                end: 30,
                unit: TimeWindowUnit::D,
            }),
            verdict: Verdict::Error,
            payload: json!({"error_code": "SAMPLE_DECODING"}),
        },
    );

    // 拒绝样例一：未知字段。
    let base = build(EnvelopeBuild {
        model: ModelKind::Redis,
        product: "Redis".to_string(),
        declared_version: "8.12".to_string(),
        evidence: EvidenceCategory::StaticRequest,
        completeness: SamplingCompleteness::Complete,
        time_window: None,
        verdict: Verdict::Pass,
        payload: json!({}),
    })
    .expect("base envelope");
    let mut with_extra: serde_json::Value = serde_json::to_value(&base).expect("to value");
    with_extra
        .as_object_mut()
        .expect("object")
        .insert("extra_field".to_string(), json!(1));
    cases.push(Case {
        id: "reject_unknown_field".to_string(),
        kind: "reject",
        raw: with_extra.to_string(),
    });

    // 拒绝样例二：未知枚举值。
    let mut with_bad_enum: serde_json::Value = serde_json::to_value(&base).expect("to value");
    with_bad_enum["evidence"] = json!("hologram");
    cases.push(Case {
        id: "reject_unknown_enum".to_string(),
        kind: "reject",
        raw: with_bad_enum.to_string(),
    });

    // 拒绝样例三：契约版本不符。
    let mut with_bad_version: serde_json::Value = serde_json::to_value(&base).expect("to value");
    with_bad_version["contract_version"] = json!("model-envelope/2");
    cases.push(Case {
        id: "reject_contract_version".to_string(),
        kind: "reject",
        raw: with_bad_version.to_string(),
    });

    // cases.jsonl：输入原样；expected.jsonl：valid=canonical 输出，reject=稳定错误码。
    let mut cases_text = String::new();
    let mut expected_text = String::new();
    for case in &cases {
        cases_text
            .push_str(&json!({"id": case.id, "kind": case.kind, "raw": case.raw}).to_string());
        cases_text.push('\n');
        let expected = if case.kind == "valid" {
            parse_envelope(&case.raw)
                .unwrap_or_else(|e| panic!("{}: {e}", case.id))
                .to_canonical_json()
        } else {
            parse_envelope(&case.raw)
                .err()
                .unwrap_or_else(|| panic!("{}: expected rejection", case.id))
                .code
                .to_string()
        };
        expected_text.push_str(&json!({"id": case.id, "expected": expected}).to_string());
        expected_text.push('\n');
    }
    std::fs::write(dir.join("cases.jsonl"), cases_text).expect("write cases");
    std::fs::write(dir.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {} envelope cases", cases.len());
}
