//! 「Schema 与类型一致」校验：contracts/ 下的 JSON Schema 由 Rust 类型生成入库，
//! 测试核对重新生成的结果与入库文件逐字节一致（手改会被测试拦下）。
//! 重新生成：`cargo run -p liannu --example gen_contracts`。

// 测试读语料与契约文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use schemars::generate::SchemaGenerator;

fn committed(name: &str, generated: &schemars::Schema) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(format!("{name}.schema.json"));
    let committed = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "missing {}: {e}（运行 cargo run -p liannu --example gen_contracts 重新生成）",
            path.display()
        )
    });
    let mut text = serde_json::to_string_pretty(generated).expect("serialize");
    text.push('\n');
    assert_eq!(
        text, committed,
        "{name}.schema.json 与 Rust 类型不一致（重新运行 gen_contracts 并提交）"
    );
}

/// 生成器写出的全部契约文件（`crates/liannu/examples/gen_contracts.rs`）。
const GENERATED_SCHEMAS: &[&str] = &[
    "report",
    "workload",
    "model-envelope",
    "policy",
    "analysis",
    "advisory",
    "lineage",
    "interpretation",
    "query-plan-analysis",
    "plan-input",
    "catalog",
    "format",
    "format-options",
    "config",
    "default-policy-doc",
    "mapper",
    "mongodb-input",
    "mongodb-analysis",
    "elasticsearch-input",
    "elasticsearch-analysis",
    "redis-input",
    "redis-analysis",
    "milvus-input",
    "milvus-analysis",
    "memcached-input",
    "memcached-analysis",
    "guard",
];

#[test]
fn contracts_directory_matches_generator_manifest() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let mut actual: Vec<String> = std::fs::read_dir(&dir)
        .expect("contracts dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|name| {
            name.strip_suffix(".schema.json")
                .map(|stem| stem.to_owned())
        })
        .collect();
    actual.sort();
    let mut expected: Vec<String> = GENERATED_SCHEMAS.iter().map(|s| (*s).to_owned()).collect();
    expected.sort();
    assert_eq!(
        actual, expected,
        "contracts/ 的 schema 集合与生成器清单不一致（运行 gen_contracts 或更新清单）"
    );
}

#[test]
fn report_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::Report>();
    committed("report", &schema);
}

#[test]
fn workload_schema_matches_types() {
    let schema =
        SchemaGenerator::default().into_root_schema_for::<liannu::workload::WorkloadReport>();
    committed("workload", &schema);
}

#[test]
fn analysis_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::Analysis>();
    committed("analysis", &schema);
}

#[test]
fn advisory_schema_matches_types() {
    let schema =
        SchemaGenerator::default().into_root_schema_for::<liannu::advisory::AdvisoryReport>();
    committed("advisory", &schema);
}

#[test]
fn lineage_schema_matches_types() {
    let schema =
        SchemaGenerator::default().into_root_schema_for::<liannu::lineage::LineageOutput>();
    committed("lineage", &schema);
}

#[test]
fn catalog_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::catalog::Catalog>();
    committed("catalog", &schema);
}

#[test]
fn format_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::FormatReport>();
    committed("format", &schema);
}

#[test]
fn format_options_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::FormatOptions>();
    committed("format-options", &schema);
}

#[test]
fn default_policy_doc_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::DefaultPolicyDoc<'_>>();
    committed("default-policy-doc", &schema);
}

#[test]
fn guard_schema_matches_types() {
    let execute = SchemaGenerator::default().into_root_schema_for::<liannu::ExecutePlan>();
    let blocked = SchemaGenerator::default().into_root_schema_for::<liannu::Report>();
    let guard: schemars::Schema = serde_json::from_value(serde_json::json!({
        "oneOf": [
            serde_json::to_value(&execute).expect("execute schema"),
            serde_json::to_value(&blocked).expect("blocked schema"),
        ]
    }))
    .expect("guard schema composes");
    committed("guard", &guard);
}

#[test]
fn format_options_schema_uses_canonical_newline_values() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts/format-options.schema.json");
    let text = std::fs::read_to_string(path).expect("format-options schema");
    let schema: serde_json::Value = serde_json::from_str(&text).expect("valid schema");
    assert_eq!(
        schema["$defs"]["Newline"]["enum"],
        serde_json::json!(["lf", "crlf", "auto"])
    );
    assert_eq!(schema["properties"]["indent"]["minimum"], 1);
    assert_eq!(schema["properties"]["indent"]["maximum"], 8);
    assert_eq!(schema["properties"]["line_width"]["minimum"], 20);
    assert_eq!(schema["properties"]["line_width"]["maximum"], 1000);
    assert_eq!(
        schema["properties"]["lines_between_statements"]["maximum"],
        5
    );
}

#[test]
fn policy_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::PolicyDoc>();
    committed("policy", &schema);
}

#[test]
fn config_schema_matches_types() {
    // 009 任务 7.x：配置文件结构定义公开。生成口径单点在核心库
    // `liannu::config::schema_text`（liannu schema config、gen_contracts 与
    // 本守卫同源）；入库文件与它逐字节一致。
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/config.schema.json");
    let committed = std::fs::read_to_string(&path).expect("config schema");
    assert_eq!(
        liannu::config::schema_text(),
        committed,
        "config.schema.json 与生成口径不一致（运行 gen_contracts 重新生成）"
    );
}

#[test]
fn config_schema_format_section_has_eight_options() {
    // 009 规格「结构定义公开」场景：format 一节下恰有 005 约定的八个排版选项。
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let text = std::fs::read_to_string(dir.join("config.schema.json")).expect("schema");
    let schema: serde_json::Value = serde_json::from_str(&text).expect("valid schema");
    let format = &schema["properties"]["format"];
    let mut keys: Vec<&str> = format["properties"]
        .as_object()
        .expect("format section inlined under properties")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "comma_position",
            "indent",
            "indent_style",
            "keyword_case",
            "layout",
            "line_width",
            "lines_between_statements",
            "newline"
        ]
    );
    assert_eq!(format["additionalProperties"], serde_json::json!(false));
}

#[test]
fn mapper_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::MapperReport>();
    committed("mapper", &schema);
}

#[test]
fn interpretation_schema_matches_types() {
    // 018 迁移：旧语义报告契约改名 interpretation/1（旧 explain.schema.json 移除）。
    let schema = SchemaGenerator::default()
        .into_root_schema_for::<liannu::interpret::InterpretationReport>();
    committed("interpretation", &schema);
}

#[test]
fn query_plan_analysis_schema_matches_types() {
    // 计划分析报告与输入信封是两份独立 schema（018 任务 1.1）。
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::explain::PlanReport>();
    committed("query-plan-analysis", &schema);
}

#[test]
fn plan_input_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::explain::PlanInput>();
    committed("plan-input", &schema);
}

#[test]
fn model_envelope_schema_matches_types() {
    // 031：外壳契约由 Rust 类型派生；payload 为透传 Value，模型负载 schema 随各模型变更登记。
    let schema =
        SchemaGenerator::default().into_root_schema_for::<liannu::envelope::ModelEnvelope>();
    let value = serde_json::to_value(&schema).expect("schema JSON");
    for bound in ["start", "end"] {
        assert_eq!(
            value["$defs"]["TimeWindow"]["properties"][bound]["minimum"],
            i64::MIN
        );
        assert_eq!(
            value["$defs"]["TimeWindow"]["properties"][bound]["maximum"],
            i64::MAX
        );
    }
    let model_values: Vec<_> = value["$defs"]["ModelKind"]["oneOf"]
        .as_array()
        .expect("ModelKind oneOf")
        .iter()
        .filter_map(|variant| variant["const"].as_str())
        .collect();
    assert_eq!(
        model_values,
        ["mongodb", "elasticsearch", "redis", "milvus", "memcached"]
    );
    committed("model-envelope", &schema);
}

#[test]
fn mongodb_analysis_schema_matches_types() {
    // 032：模型负载契约由 Rust 类型派生。
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::mongo::MongoPayload>();
    committed("mongodb-analysis", &schema);
}

#[test]
fn elasticsearch_analysis_schema_matches_types() {
    // 033：模型负载契约由 Rust 类型派生。
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::es::EsPayload>();
    committed("elasticsearch-analysis", &schema);
}

#[test]
fn redis_analysis_schema_matches_types() {
    // 034：模型负载契约由 Rust 类型派生。
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::redis::RedisPayload>();
    committed("redis-analysis", &schema);
}

#[test]
fn milvus_analysis_schema_matches_types() {
    // 035：模型负载契约由 Rust 类型派生。
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::milvus::MilvusPayload>();
    committed("milvus-analysis", &schema);
}

#[test]
fn memcached_analysis_schema_matches_types() {
    let schema =
        SchemaGenerator::default().into_root_schema_for::<liannu::memcached::MemcachedPayload>();
    committed("memcached-analysis", &schema);
}

#[test]
fn model_input_schemas_match_types() {
    let mongo = SchemaGenerator::default().into_root_schema_for::<liannu::mongo::MongoInput>();
    committed("mongodb-input", &mongo);
    let es = SchemaGenerator::default().into_root_schema_for::<liannu::es::EsInput>();
    committed("elasticsearch-input", &es);
    let redis = SchemaGenerator::default().into_root_schema_for::<liannu::redis::RedisInput>();
    committed("redis-input", &redis);
    let milvus = SchemaGenerator::default().into_root_schema_for::<liannu::milvus::MilvusInput>();
    committed("milvus-input", &milvus);
    let memcached =
        SchemaGenerator::default().into_root_schema_for::<liannu::memcached::MemcachedInput>();
    committed("memcached-input", &memcached);
}

#[test]
fn model_contract_version_schemas_use_fixed_values() {
    for (name, version) in [
        ("model-envelope", "model-envelope/1"),
        ("mongodb-analysis", "mongodb-analysis/1"),
        ("elasticsearch-analysis", "elasticsearch-analysis/1"),
        ("redis-analysis", "redis-analysis/1"),
        ("milvus-analysis", "milvus-analysis/1"),
        ("memcached-analysis", "memcached-analysis/1"),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../contracts")
            .join(format!("{name}.schema.json"));
        let text = std::fs::read_to_string(path).expect("model contract schema");
        let schema: serde_json::Value = serde_json::from_str(&text).expect("valid schema");
        assert_eq!(
            schema["properties"]["contract_version"]["const"], version,
            "{name} contract version must be fixed"
        );
    }
}

#[test]
fn model_envelope_schema_has_no_floats() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let text = std::fs::read_to_string(dir.join("model-envelope.schema.json")).expect("schema");
    assert!(
        !text.contains("\"number\""),
        "model-envelope 契约里不允许浮点数类型"
    );
    let schema: serde_json::Value = serde_json::from_str(&text).expect("valid schema JSON");
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["properties"]["product"]["pattern"], "[^\\s]");
    assert_eq!(
        schema["properties"]["declared_version"]["pattern"],
        "[^\\s]"
    );
    assert_eq!(
        schema["properties"]["payload"]["$ref"],
        "#/$defs/IntegerJsonValue"
    );
    assert_eq!(
        schema["$defs"]["IntegerJsonValue"]["oneOf"][2]["type"],
        "integer"
    );
    assert_eq!(
        schema["$defs"]["IntegerJsonValue"]["oneOf"][4]["items"]["$ref"],
        "#/$defs/IntegerJsonValue"
    );
}

#[test]
fn plan_contracts_have_no_floats_and_old_explain_removed() {
    // 契约里没有浮点数类型（conformance-vectors 规格）；旧 explain 契约不再存在。
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    for name in ["query-plan-analysis", "interpretation"] {
        let text =
            std::fs::read_to_string(dir.join(format!("{name}.schema.json"))).expect("schema");
        assert!(
            !text.contains("\"number\""),
            "{name} 契约里不允许浮点数类型"
        );
    }
    assert!(
        !dir.join("explain.schema.json").exists(),
        "旧语义 explain.schema.json 已迁移为 interpretation"
    );
}

#[test]
fn report_schema_has_no_floats() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/report.schema.json");
    let text = std::fs::read_to_string(&path).expect("schema");
    assert!(!text.contains("\"number\""), "契约里不允许浮点数类型");
}
