//! 头文件同步守卫：重新生成的头文件与 include/liannu.h 逐字节一致
//! （018 任务 3.4；手改生成物或 ABI 面漂移即红）。

// 测试做静态文件检查与生成是合法的；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

fn generate() -> String {
    let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut config = cbindgen::Config {
        language: cbindgen::Language::C,
        header: Some(
            "/* liannu C ABI (version 2): JSON in/out; free returned strings with liannu_string_free; engine handles with liannu_engine_free. */"
                .to_string(),
        ),
        ..Default::default()
    };
    config.documentation = true;
    let bindings = cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
        .expect("cbindgen generation");
    bindings_text(&bindings)
}

/// cbindgen 0.29 的 `Bindings` 只提供 `write(F: Write)`；借 Vec<u8> 拿文本。
fn bindings_text(bindings: &cbindgen::Bindings) -> String {
    let mut buffer = Vec::new();
    bindings.write(&mut buffer);
    String::from_utf8(buffer).expect("header is UTF-8")
}

#[test]
fn header_matches_regeneration() {
    let expected = generate();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("include/liannu.h");
    let on_disk = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "读 {}: {e}（先跑 cargo run -p liannu-c --example gen_header）",
            path.display()
        )
    });
    assert_eq!(
        on_disk, expected,
        "include/liannu.h 与重新生成不一致：手改了生成物，或 ABI 面漂移"
    );
}

#[test]
fn header_declares_abi_version_2_and_both_operations() {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("include/liannu.h"),
    )
    .expect("header");
    assert!(text.contains("liannu_interpret"), "语义解释符号在头文件");
    assert!(text.contains("liannu_explain"), "计划分析符号在头文件");
    assert!(text.contains("liannu_abi_version"), "ABI 版本查询在头文件");
}
