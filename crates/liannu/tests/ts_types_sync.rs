//! 契约 .d.ts 同步守卫（012 任务 3.3）：重新生成与 packages 入库产物逐字节比对。
//! 手改生成文件或生成器漂移都会在这里变红（与 contracts_sync 同一模式）。
//!
//! 生成逻辑以 `#[path]` 与 example 共享同一模块（单一来源）。
#![allow(clippy::disallowed_methods)]

#[allow(dead_code)] // write_all 是 example 入口的落盘路径，测试只比对内存文本
#[path = "../examples/gen_ts_types/core.rs"]
mod gen_ts_types_core;

use std::path::Path;

#[test]
fn packages_dts_match_regeneration() {
    let expected = gen_ts_types_core::generate_dts();
    for (package, file) in [
        ("packages/wasm", "index.d.ts"),
        ("crates/liannu-node", "contract.d.ts"),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../{package}/{file}"));
        let on_disk = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("读 {}: {e}（先跑 gen_ts_types）", path.display()));
        assert_eq!(
            on_disk, expected,
            "{package}/index.d.ts 与重新生成不一致：手改了生成物，或契约与生成器漂移"
        );
    }
}

#[test]
fn adversarial_hand_edit_is_caught() {
    // 对抗：生成文本里任一字符被改动，与磁盘产物立即不一致（结构性成立）。
    let mut tampered = gen_ts_types_core::generate_dts();
    tampered.replace_range(0..1, "");
    let on_disk = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/wasm/index.d.ts"),
    )
    .expect("read");
    assert_ne!(on_disk, tampered, "篡改后的文本不应与产物一致");
}

#[test]
fn ts_types_preserve_nullable_values_and_arbitrary_json_payloads() {
    let generated = gen_ts_types_core::generate_dts();
    assert!(generated.contains("product_version?: string | null;"));
    assert!(generated.contains("payload: IntegerJsonValue;"));
    assert!(generated.contains("export type IntegerJsonValue = null | boolean | number | string"));
    // 自引用对象位必须内联索引签名（Record<string, T> 是立即求值位，tsc 报
    // TS2456 循环引用——js-bindings CI 的 TypeScript 严格门实证）。
    assert!(generated.contains("{ [key: string]: IntegerJsonValue }"));
    assert!(!generated.contains("Record<string, IntegerJsonValue>"));
    assert!(!generated.contains("Record<string, unknown>"));
    assert!(generated.contains("export type PlanSourceKind = 'actual' | 'dynamic' | 'estimated';"));
}
