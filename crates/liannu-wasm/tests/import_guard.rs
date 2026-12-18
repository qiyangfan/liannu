//! 导入表白名单守卫（wasm-binding 规格「不需要宿主能力」的机器证明）。
//!
//! 本测试读 pkg 产物文件，属于测试驱动；与 corpus_replay.rs 同款豁免（只豁免本文件）。
#![allow(clippy::disallowed_methods)]
//!
//! 前提：先跑 `wasm-pack build --target web --out-dir pkg`（CI 与本地脚本保证顺序）。
//! 守卫口径：pkg 产物的导入段只允许 wasm-bindgen 胶水（`__wbg_*` / `__wbindgen_*` /
//! `__externref_*` 前缀，模块 `env`）；出现时钟、随机、文件、网络、环境变量等宿主
//! 导入即失败——内核零 IO（红线 2）在这里被产物级复核。
//!
//! 对抗用例：手工构造一个带时钟导入的最小 wasm，守卫必须拒绝。

use wasmparser::{Parser, Payload};

/// 单条导入的白名单判定：模块必须是相对 JS 路径（target web 的胶水兄弟文件），
/// 名字必须是 wasm-bindgen 胶水前缀；任何宿主能力（时钟/随机/文件/网络/环境）
/// 都不在这些前缀里。
fn import_allowed(module: &str, name: &str) -> bool {
    module.starts_with("./")
        && (name.starts_with("__wbg_")
            || name.starts_with("__wbindgen_")
            || name.starts_with("__externref_")
            || name.starts_with("__wasm_bindgen_"))
}

/// fail-closed：任何解析错误直接 panic——守卫不允许「跳过看不懂的段」。
fn collect_imports(bytes: &[u8]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for payload in Parser::new(0).parse_all(bytes) {
        match payload.expect("wasm payload parses") {
            Payload::ImportSection(s) => {
                for import in s {
                    // wasmparser 0.264：导入段按组读出（组内共享模块名的紧凑编码），
                    // 每组是迭代器，逐条展开为 Result<(段内序号, Import)>。
                    let imports = import.expect("import section parses");
                    for import in imports {
                        let (_, import) = import.expect("import parses");
                        out.push((import.module.to_string(), import.name.to_string()));
                    }
                }
            }
            Payload::End(_) => {}
            _ => {}
        }
    }
    out
}

fn assert_whitelisted(imports: &[(String, String)], label: &str) {
    let bad: Vec<&(String, String)> = imports
        .iter()
        .filter(|(m, n)| !import_allowed(m, n))
        .collect();
    assert!(bad.is_empty(), "{label}: non-glue imports found: {bad:?}");
}

#[test]
fn pkg_imports_are_glue_only() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/pkg/liannu_wasm_bg.wasm");
    let bytes =
        std::fs::read(path).expect("pkg/liannu_wasm_bg.wasm exists (run wasm-pack build first)");
    let imports = collect_imports(&bytes);
    assert!(
        !imports.is_empty(),
        "wasm-bindgen glue must import something"
    );
    assert_whitelisted(&imports, "pkg product");
}

#[test]
fn guard_rejects_host_imports() {
    // 对抗：最小 wasm 模块，导入段含 ("env", "now")——时钟导入必须被拒。
    // 二进制布局：magic+version；type 段（()->i64）；import 段（env.now: func 0）。
    let clock_import: &[u8] = &[
        0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // magic + version
        0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7e, // type: [] -> [i64]（段长 5）
        0x02, 0x0b, 0x01, 0x03, b'e', b'n', b'v', 0x03, b'n', b'o', b'w', 0x00,
        0x00, // import env.now func#0（段长 11）
    ];
    let imports = collect_imports(clock_import);
    assert_eq!(imports, vec![("env".to_string(), "now".to_string())]);
    assert!(
        !import_allowed("env", "now"),
        "clock import must not pass the whitelist"
    );
    let bad: Vec<&(String, String)> = imports
        .iter()
        .filter(|(m, n)| !import_allowed(m, n))
        .collect();
    assert_eq!(bad.len(), 1, "adversarial clock import is flagged");
}

#[test]
fn guard_allows_glue_named_imports() {
    // 正向对抗：胶水命名规则的边界（大小写敏感、前缀完整）。
    assert!(import_allowed("./liannu_wasm_bg.js", "__wbg_now_abc123"));
    assert!(import_allowed("./x.js", "__wbindgen_throw"));
    assert!(import_allowed("./x.js", "__externref_table_alloc"));
    assert!(!import_allowed("wasi_clock", "now"));
    assert!(!import_allowed("env", "__wbg_env_module_import"));
    assert!(!import_allowed("./x.js", "_wbg_lookalike"));
    assert!(!import_allowed("./x.js", "__WBG_uppercase"));
    assert!(!import_allowed("./x.js", "now"));
    assert!(!import_allowed("https://cdn.example/x.js", "__wbg_remote"));
}
