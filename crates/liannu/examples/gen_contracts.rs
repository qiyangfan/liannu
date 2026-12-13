//! 生成 contracts/ 下的 JSON Schema（由 Rust 类型派生，入库后由测试核对逐字节一致）。
//! 运行：`cargo run -p liannu --example gen_contracts`（在仓库根目录执行）。

// 生成器写 contracts/ 是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use schemars::generate::SchemaGenerator;

fn write_schema(name: &str, schema: &schemars::Schema) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    std::fs::create_dir_all(&root).expect("contracts dir");
    let path = root.join(format!("{name}.schema.json"));
    let mut text = serde_json::to_string_pretty(schema).expect("serialize schema");
    text.push('\n');
    std::fs::write(&path, text).expect("write schema");
    println!("wrote {}", path.display());
}

fn main() {
    let report = SchemaGenerator::default().into_root_schema_for::<liannu::Report>();
    write_schema("report", &report);
    let policy = SchemaGenerator::default().into_root_schema_for::<liannu::PolicyDoc>();
    write_schema("policy", &policy);
}
