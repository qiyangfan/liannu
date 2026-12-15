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
fn report_schema_has_no_floats() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/report.schema.json");
    let text = std::fs::read_to_string(&path).expect("schema");
    assert!(!text.contains("\"number\""), "契约里不允许浮点数类型");
}
