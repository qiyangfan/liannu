//! 架构约定的机器执法：AGENTS.md「认识解析器类型的只有 adapt.rs 与 parse/」。
//! 规则、策略、报告、scope、方言目录里出现 sqlparser 引用即失败。
//! 零 IO 红线只约束核心库运行时；测试做静态文件检查不受限。
//!
//! 白名单（不扫描，ADR-0072 口径）：树消费边界六模块 engine / format / catalog /
//! profile / resolve / lineage；proofs.rs 整文件 `#![cfg(kani)]`，kani 之外为空体。
//! 新增树消费模块必须同时改这里、AGENTS.md 与 ADR，三处清单不得漂移。

// 静态检查需要读源文件；豁免仅作用于本测试，不进核心库运行时路径。
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::{Path, PathBuf};

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

#[test]
fn parser_types_stay_in_adapt_and_parse() {
    let mut offenders = Vec::new();
    // 违规对象与 AGENTS.md 明文一致：规则、策略、报告、scope、方言目录
    for path in [
        src_dir().join("rules"),
        src_dir().join("policy.rs"),
        src_dir().join("report.rs"),
        src_dir().join("scope.rs"),
        src_dir().join("dialect"),
    ] {
        scan(&path, &mut offenders);
    }
    assert!(
        offenders.is_empty(),
        "以下文件出现 sqlparser 引用（解析器类型只允许存在于 adapt.rs 与 parse/）:\n{}",
        offenders.join("\n")
    );
}

fn scan(path: &Path, out: &mut Vec<String>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).expect("read_dir") {
            scan(&entry.expect("dir entry").path(), out);
        }
        return;
    }
    if path.extension().is_some_and(|e| e == "rs") {
        let text = fs::read_to_string(path).expect("read source");
        // 本仓惯例（AGENTS.md）：测试与实现同文件且测试总在文件尾。
        // 门禁只约束实现代码；测试块作为驱动用例允许使用解析器类型构造 AST。
        let implementation = text.split("#[cfg(test)]").next().unwrap_or(&text);
        if implementation.contains("sqlparser") {
            out.push(path.display().to_string());
        }
    }
}
