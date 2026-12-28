//! 生成 contracts/ 下的 JSON Schema（由 Rust 类型派生，入库后由测试核对逐字节一致）。
//! 运行：`cargo run -p liannu --example gen_contracts`（在仓库根目录执行）。
//!
//! 覆盖面 = JS 绑定的全部结果/参数类型（012 任务 3.1）+ mapper 报告（014 任务 1.2）。
//! guard 的结果是 ExecutePlan 与 Report 的运行时联合（canonical 文本两种形态），
//! schema 在生成期用 oneOf 组合——仍是 Rust 类型派生，不手写第二遍。

// 生成器写 contracts/ 是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use schemars::generate::SchemaGenerator;
use schemars::Schema;

fn write_schema(name: &str, schema: &Schema) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    std::fs::create_dir_all(&root).expect("contracts dir");
    let path = root.join(format!("{name}.schema.json"));
    let mut text = serde_json::to_string_pretty(schema).expect("serialize schema");
    text.push('\n');
    std::fs::write(&path, text).expect("write schema");
    println!("wrote {}", path.display());
}

/// 生成器每次全量重建同一组 schema：类型 → 契约文件一一对应。
fn schema_for<T: schemars::JsonSchema>() -> Schema {
    SchemaGenerator::default().into_root_schema_for::<T>()
}

fn main() {
    write_schema("report", &schema_for::<liannu::Report>());
    write_schema(
        "workload",
        &schema_for::<liannu::workload::WorkloadReport>(),
    );
    // 031 多模型证据外壳：payload 为透传 Value，模型负载 schema 随各模型变更登记。
    write_schema(
        "model-envelope",
        &schema_for::<liannu::envelope::ModelEnvelope>(),
    );
    write_schema("policy", &schema_for::<liannu::PolicyDoc>());
    write_schema("analysis", &schema_for::<liannu::Analysis>());
    write_schema(
        "advisory",
        &schema_for::<liannu::advisory::AdvisoryReport>(),
    );
    write_schema("lineage", &schema_for::<liannu::lineage::LineageOutput>());
    // 018 迁移：旧语义报告契约改名 interpretation/1；计划分析是独立契约。
    write_schema(
        "interpretation",
        &schema_for::<liannu::interpret::InterpretationReport>(),
    );
    write_schema(
        "query-plan-analysis",
        &schema_for::<liannu::explain::PlanReport>(),
    );
    write_schema("plan-input", &schema_for::<liannu::explain::PlanInput>());
    write_schema("catalog", &schema_for::<liannu::catalog::Catalog>());
    write_schema("format", &schema_for::<liannu::FormatReport>());
    write_schema("format-options", &schema_for::<liannu::FormatOptions>());
    // 009 任务 7.x：配置文件结构定义公开。生成口径单点在核心库
    // `WorkspaceConfig::schema_text`（liannu schema config 与同步守卫同源）。
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/config.schema.json");
    std::fs::write(&path, liannu::config::schema_text()).expect("write schema");
    println!("wrote {}", path.display());
    write_schema(
        "default-policy-doc",
        &schema_for::<liannu::DefaultPolicyDoc>(),
    );
    write_schema("mapper", &schema_for::<liannu::MapperReport>());
    // 032–035：各分析入口的归一化输入与模型负载契约。
    write_schema("mongodb-input", &schema_for::<liannu::mongo::MongoInput>());
    write_schema(
        "mongodb-analysis",
        &schema_for::<liannu::mongo::MongoPayload>(),
    );
    write_schema("elasticsearch-input", &schema_for::<liannu::es::EsInput>());
    write_schema(
        "elasticsearch-analysis",
        &schema_for::<liannu::es::EsPayload>(),
    );
    write_schema("redis-input", &schema_for::<liannu::redis::RedisInput>());
    write_schema(
        "redis-analysis",
        &schema_for::<liannu::redis::RedisPayload>(),
    );
    write_schema("milvus-input", &schema_for::<liannu::milvus::MilvusInput>());
    write_schema(
        "milvus-analysis",
        &schema_for::<liannu::milvus::MilvusPayload>(),
    );
    write_schema(
        "memcached-input",
        &schema_for::<liannu::memcached::MemcachedInput>(),
    );
    write_schema(
        "memcached-analysis",
        &schema_for::<liannu::memcached::MemcachedPayload>(),
    );

    // guard：canonical 文本 = ExecutePlan（放行）| Report（拒绝）。运行时联合在
    // schema 层用 oneOf 表达——两支都从 Rust 类型派生。
    let execute = schema_for::<liannu::ExecutePlan>();
    let blocked = schema_for::<liannu::Report>();
    let guard = serde_json::from_value::<Schema>(serde_json::json!({
        "oneOf": [
            serde_json::to_value(&execute).expect("execute schema"),
            serde_json::to_value(&blocked).expect("blocked schema"),
        ]
    }))
    .expect("guard schema composes");
    write_schema("guard", &guard);
}
