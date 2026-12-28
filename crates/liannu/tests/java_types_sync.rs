//! java 类型声明同步守卫（019 任务 2.3）：重新生成 LiannuTypes.java 并与
//! 入库产物逐字节比对——生成物手改即红（与 ts_types_sync 同口径）。

// 测试读契约文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

#[allow(dead_code)] // write_all 是 example 入口的落盘路径，测试只比对内存文本
#[path = "../examples/gen_java_types/core.rs"]
mod gen_java_types_core;

#[test]
fn java_types_match_regeneration() {
    let expected = gen_java_types_core::generate_java();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../java/src/main/java/io/github/qiyangfan/liannu/gen/LiannuTypes.java");
    let actual = std::fs::read_to_string(&path).expect("LiannuTypes.java 入库产物");
    assert_eq!(
        actual, expected,
        "LiannuTypes.java 与重新生成不一致：手改了生成物，或契约漂移未重生成"
    );
}

#[test]
fn java_types_preserve_nullable_values_enums_and_json_payloads() {
    let generated = gen_java_types_core::generate_java();
    assert!(generated.contains("String product_version"));
    assert!(generated.contains("PlanSourceKind source_kind"));
    assert!(generated.contains("EvidenceCategory evidence"));
    assert!(generated.contains("ModelKind model"));
    assert!(generated.contains("Object payload"));
    assert!(generated.contains("public enum EvidenceCategory"));
    assert!(generated.contains("public enum PlanSourceKind"));
    assert!(generated.contains("import java.math.BigInteger;"));
    assert!(generated.contains("BigInteger coefficient"));
}
