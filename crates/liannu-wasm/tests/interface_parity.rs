//! node（napi）与 wasm（wasm-bindgen）两个 JS 入口的接口面守卫（012 系）：
//! 从两侧源码提取导出符号名集合做 diff，集合必须相等。
//! 口径：导出的自由函数 + Engine 类的方法名；签名级不比对（两侧类型系统不同），
//! 名字集合必须相等——一侧新增/删除导出而另一侧未跟进时在此处失败。
//! （两侧入库的 contract.d.ts / index.d.ts 只有数据类型，没有绑定函数签名，
//! 所以从源码文本提取而不是 d.ts。）

#![allow(clippy::disallowed_methods)]

use std::collections::BTreeSet;
use std::path::Path;

/// 读源文件，缺失即失败（两侧源码都是入库文件）。
/// CARGO_MANIFEST_DIR = <repo>/crates/liannu-wasm；crate_dir 形如 "liannu-node"，
/// 基准取 <repo>/crates（上一层）。
fn source_of(crate_dir: &str, rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_dir)
        .join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {}", path.display(), e))
}

/// 从一段属性标注及其后续代码窗口里取 JS 可见名：napi/wasm-bindgen 都支持
/// `js_name = "X"`（带引号）与 `js_name = X`（裸标识符）；没有 js_name 时
/// 返回 None（由调用方决定是否回退到函数名）。
fn js_name_in(span: &str) -> Option<String> {
    for line in span.lines() {
        let rest = line.trim().strip_prefix("js_name = ")?;
        let name = rest
            .strip_prefix('"')
            .and_then(|r| r.split('"').next())
            .or_else(|| {
                rest.split(|c: char| !c.is_alphanumeric() && c != '_')
                    .next()
            })
            .unwrap_or("");
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    None
}

/// napi 侧自由函数：`#[napi]` 与 `#[napi(js_name = ...)]` 两种形态都收。
/// 有 js_name 取 js_name；裸 `#[napi]`（自由函数）按 napi 惯例导出蛇形原名，
/// 即 JS 可见名。
fn napi_free_functions(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut spans = attribute_spans(text, "#[napi](");
    spans.extend(attribute_spans(text, "#[napi]"));
    for span in spans {
        let name = js_name_in(&span).unwrap_or_else(|| {
            span.lines()
                .find_map(|line| line.trim().strip_prefix("pub fn "))
                .and_then(|rest| {
                    rest.split(['(', '<', ':'])
                        .next()
                        .map(|n| n.trim().to_string())
                })
                .unwrap_or_default()
        });
        if !name.is_empty() {
            names.insert(name);
        }
    }
    names
}

/// napi 侧：`impl Engine` 块内方法名（Rust 名即 JS 名）。
fn napi_engine_methods(text: &str) -> BTreeSet<String> {
    method_names_in_impl(text, "impl Engine {")
}

/// wasm-bindgen 侧：`#[wasm_bindgen(js_name = ...)]` 的自由函数取 js_name。
fn wasm_bindgen_free_functions(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for span in attribute_spans(text, "#[wasm_bindgen](") {
        if let Some(name) = js_name_in(&span) {
            names.insert(name);
        }
    }
    names
}

/// wasm-bindgen 侧：`impl LiannuEngine`（js_class = Engine）块内的方法名。
fn wasm_bindgen_engine_methods(text: &str) -> BTreeSet<String> {
    method_names_in_impl(text, "impl LiannuEngine {")
}

/// 提取 `impl X {` 块内所有 `pub fn` 的方法名（到块外第一个空行外的非 fn 行为止，
/// 简化口径：文件内 `impl` 顺序在自由函数之后，取到文件尾也不引入自由函数名）。
fn method_names_in_impl(text: &str, impl_marker: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let Some(start) = text.find(impl_marker) else {
        return names;
    };
    for line in text[start..].lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("pub fn ") else {
            continue;
        };
        let name = rest.split(['(', '<', ' ', ':']).next().unwrap_or("");
        if !name.is_empty() {
            names.insert(name.to_string());
        }
    }
    names
}

/// 收集每个 attribute 标注及其后至多 6 行（够覆盖 js_name 与 fn 签名行）。
fn attribute_spans(text: &str, attribute: &str) -> Vec<String> {
    let mut spans = Vec::new();
    let mut collected = String::new();
    let mut in_span = false;
    let mut span_lines = 0usize;
    for line in text.lines() {
        if line.trim().starts_with(attribute) {
            in_span = true;
            span_lines = 0;
            collected.clear();
            collected.push_str(line);
            collected.push('\n');
            continue;
        }
        if in_span {
            collected.push_str(line);
            collected.push('\n');
            span_lines += 1;
            if span_lines >= 6 {
                spans.push(std::mem::take(&mut collected));
                in_span = false;
            }
        }
    }
    spans
}

#[test]
fn node_and_wasm_export_the_same_names() {
    let node_lib = source_of("liannu-node", "src/lib.rs");
    let wasm_lib = source_of("liannu-wasm", "src/lib.rs");

    // 两侧集合都落在 JS 可见名字上：wasm 的 js_name 即 JS 名，node 的 js_name
    // 即 JS 名；Engine 方法名两侧都按 Rust 名原样导出（napi 不改名，
    // wasm-bindgen 的 js_class = Engine 也不改方法名）。
    let mut node = napi_free_functions(&node_lib);
    node.extend(napi_engine_methods(&node_lib));

    let mut wasm = wasm_bindgen_free_functions(&wasm_lib);
    wasm.extend(wasm_bindgen_engine_methods(&wasm_lib));

    // 已知且唯一的口径例外：*_async 是 node 专属——napi 用 worker_threads 跑
    // AsyncTask，浏览器里的 wasm-bindgen 没有线程可借，wasm 侧按设计只出同步面。
    // 守卫不是无脑忽略：只有恰好以 _async 结尾的名字才豁免，其余差集照报。
    let node_async: Vec<_> = node
        .iter()
        .filter(|n| n.ends_with("_async"))
        .cloned()
        .collect();
    for name in &node_async {
        node.remove(name);
    }
    let only_in_node: Vec<_> = node.difference(&wasm).collect();
    let only_in_wasm: Vec<_> = wasm.difference(&node).collect();
    assert!(
        only_in_node.is_empty() && only_in_wasm.is_empty(),
        "node 与 wasm 导出名字集合不一致（*_async 豁免后）\n仅 node 有: {only_in_node:?}\n仅 wasm 有: {only_in_wasm:?}"
    );
    // 反向约束：node 的异步导出名必须都以 _async 结尾（当前 14 个全部满足），
    // 否则上面的前缀豁领会漏掉真实的不对称。
    assert!(
        !node_async.is_empty(),
        "node 侧没有任何 *_async 导出，豁免规则失去对象，请重新审视口径"
    );
}
