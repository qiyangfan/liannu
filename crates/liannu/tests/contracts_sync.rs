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

#[test]
fn report_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::Report>();
    committed("report", &schema);
}

#[test]
fn policy_schema_matches_types() {
    let schema = SchemaGenerator::default().into_root_schema_for::<liannu::PolicyDoc>();
    committed("policy", &schema);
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
