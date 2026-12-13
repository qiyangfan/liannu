//! macOS 上裸 `cargo build` 链接 cdylib 时不允许未解析符号；扩展模块的 Python 符号
//! 要到加载进解释器才解析，这里按 maturin 的做法放开检查。Linux 的 ELF 默认就允许。

fn main() {
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-arg=-Wl,-undefined,dynamic_lookup");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
