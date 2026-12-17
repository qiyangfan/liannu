//! 生成 include/liannu.h（018 任务 3.4；c-abi 规格场景「头文件与生成结果一致」）。
//! 运行：`cargo run -p liannu-c --example gen_header`；tests/header_sync.rs
//! 重新生成比对逐字节一致，手改入库头文件会被测试拦下。

// 构建期工具写文件；零 IO 禁令针对核心库本体。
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

fn main() {
    let header = generate();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("include/liannu.h");
    std::fs::write(&path, header).expect("write header");
    println!("wrote {}", path.display());
}
