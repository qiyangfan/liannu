//! formatter 规格「打印耗时与词数成正比」（005 任务 2.4）的断言面（028 任务
//! 1.2）：一百词 vs 五千词语句的打印耗时 ≤ 150 倍。计时的基准面在
//! `benches/core_workloads.rs` 的 07-print-scaling 组（criterion 统计口径），
//! 这里锁断言（回归即红，不依赖基准数字）。

#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::time::Instant;

use liannu::{Dialect, FormatOptions};

fn words(n: usize) -> String {
    (0..n)
        .map(|i| format!("col{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_words(n: usize) -> u128 {
    let sql = format!("SELECT {}", words(n));
    // 预热
    let _ = liannu::format::format_sql(&sql, Dialect::Postgres, &FormatOptions::default());
    let start = Instant::now();
    let _ = liannu::format::format_sql(&sql, Dialect::Postgres, &FormatOptions::default());
    start.elapsed().as_nanos()
}

#[test]
fn print_cost_scales_linearly_with_word_count() {
    // 50 倍词数，打印耗时 ≤ 150 倍（规格口径 005-2.4；一万词 ≈89KB 超打印
    // 门 64KiB 会 O(1) 早退测不到打印——5000 词 ≈44KB 是门内的等价量级，
    // 勘误登记 028 任务 1.2）
    let small = format_words(100);
    let large = format_words(5_000);
    let ratio = large as f64 / small.max(1) as f64;
    assert!(
        ratio <= 150.0,
        "打印耗时应随词数线性增长（100 词 {small}ns vs 5000 词 {large}ns = {ratio:.1}×）"
    );
}
