//! go 类型声明同步守卫（019 任务 2.3）：重新生成 types_gen.go 并与入库产物
//! 逐字节比对（与 java_types_sync 同口径）。

// 测试读契约文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

#[allow(dead_code)] // write_all 是 example 入口的落盘路径，测试只比对内存文本
#[path = "../examples/gen_go_types/core.rs"]
mod gen_go_types_core;

#[test]
fn go_types_match_regeneration() {
    let expected = gen_go_types_core::generate_go();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../go/types_gen.go");
    let actual = std::fs::read_to_string(&path).expect("types_gen.go 入库产物");
    assert_eq!(
        actual, expected,
        "types_gen.go 与重新生成不一致：手改了生成物，或契约漂移未重生成"
    );
}

#[test]
fn go_types_preserve_nullable_values_and_string_enums() {
    let generated = gen_go_types_core::generate_go();
    assert!(generated.contains("ProductVersion *string `json:\"product_version,omitempty\"`"));
    assert!(generated.contains("SourceKind *PlanSourceKind `json:\"source_kind,omitempty\"`"));
    assert!(generated.contains("Evidence EvidenceCategory `json:\"evidence\"`"));
    assert!(generated.contains("Model ModelKind `json:\"model\"`"));
    assert!(generated.contains("type EvidenceCategory string"));
    assert!(generated.contains("type PlanSourceKind string"));
    assert!(generated.contains("\"math/big\""));
    assert!(generated.contains("Coefficient *big.Int `json:\"coefficient\"`"));
    assert!(!generated.contains("json:\"time_window,\""));
}
