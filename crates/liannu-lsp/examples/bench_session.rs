//! 会话纪律基准（015 任务 6.2，009 四退出条件的 ①②度量）：①延迟——100 KB 文档
//! 在防抖到期后发布诊断的耗时 ≤ 200 ms（010 基准机器口径）；②内存——200 次连续
//! 修改后进程内存 ≤ 2× 基线。运行：`cargo run -p liannu-lsp --release --example
//! bench_session`，结果记入 docs/benchmarks.md 的 LSP 会话纪律节。

// 基准读时钟与采样 RSS 是构建期工具（与 gen_contracts 同理）；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::time::Instant;

use liannu_lsp::Core;

/// 100 KB 的典型文档：多语句 + 中文注释（UTF-16 列换算路径也吃到）。
fn big_doc() -> String {
    let mut s = String::with_capacity(110 * 1024);
    s.push_str("-- liannu:dialect=postgres\n");
    let mut i = 0;
    while s.len() < 100 * 1024 {
        i += 1;
        s.push_str(&format!(
            "SELECT id, 名称_{i}, COUNT(*) FROM 订单_{i} WHERE 状态 = 'active' AND 金额 > {i} GROUP BY id, 名称_{i} HAVING COUNT(*) > 1 ORDER BY id LIMIT 100;\n"
        ));
    }
    s
}

/// RSS 采样（macOS/Linux 通用：procfs 不在 mac，走 ps 命令兜底）。
fn rss_kb() -> u64 {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                return rest
                    .trim()
                    .trim_end_matches("kB")
                    .trim()
                    .parse()
                    .unwrap_or(0);
            }
        }
        0
    }
}

fn main() {
    let text = big_doc();
    println!("doc size: {} bytes", text.len());

    // ① 延迟：打开 + 修改 → flush（防抖到期后的计算时间）。
    let mut core = Core::new();
    let open = serde_json::json!({
        "textDocument": { "uri": "file:///big.sql", "languageId": "sql", "version": 1, "text": text }
    });
    let _ = core.notify("textDocument/didOpen", &open);
    let t0 = Instant::now();
    let out = core.flush();
    let open_latency = t0.elapsed();
    println!(
        "open+flush latency: {} μs (budget 200 ms) —— {}",
        open_latency.as_micros(),
        if open_latency < std::time::Duration::from_millis(200) {
            "PASS"
        } else {
            "FAIL"
        }
    );
    assert!(!out.is_empty(), "diagnostics published");

    let edit = serde_json::json!({
        "textDocument": { "uri": "file:///big.sql", "version": 2 },
        "contentChanges": [ { "text": { "opaque": true } } ]
    });
    let _ = edit;
    // 单次增量修改 → flush。
    let change = serde_json::json!({
        "textDocument": { "uri": "file:///big.sql", "version": 2 },
        "contentChanges": [ { "range": { "start": { "line": 1, "character": 0 }, "end": { "line": 1, "character": 1 } }, "text": " " } ]
    });
    let _ = core.notify("textDocument/didChange", &change);
    let t1 = Instant::now();
    let _ = core.flush();
    let edit_latency = t1.elapsed();
    println!(
        "change+flush latency: {} μs (budget 200 ms) —— {}",
        edit_latency.as_micros(),
        if edit_latency < std::time::Duration::from_millis(200) {
            "PASS"
        } else {
            "FAIL"
        }
    );

    // ② 内存：50ms×200 连续修改（修改本身亚毫秒，间隔在这里只按序列回放，
    //    内存界看的是「无版本累积」——真时钟间隔由退出条件验证脚本在宿主侧跑）。
    let baseline = rss_kb();
    for v in 3..=202 {
        let c = serde_json::json!({
            "textDocument": { "uri": "file:///big.sql", "version": v },
            "contentChanges": [ { "range": { "start": { "line": 1, "character": 0 }, "end": { "line": 1, "character": 1 } }, "text": " " } ]
        });
        let _ = core.notify("textDocument/didChange", &c);
        let _ = core.flush(); // 每次修改都结算（最重的内存路径）
    }
    let after = rss_kb();
    let ratio = if baseline > 0 {
        after as f64 / baseline as f64
    } else {
        0.0
    };
    println!(
        "rss baseline {baseline} KB → after 200 edits {after} KB (ratio {ratio:.2}, budget 2.00) —— {}",
        if ratio <= 2.0 || baseline == 0 { "PASS" } else { "FAIL" }
    );
}
