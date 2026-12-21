//! 对照 harness：sqlformat 0.5.1 做同一段工作——「一条语句格式化一遍」。
//! 读入：stdin 每行一条 SQL（JSON 无需解析，原文本行）；输出：每行纳秒数。
//! 计时区间只有 format 调用（sqlformat 0.5.1 没有 format_query，
//! format(&str, &QueryParams, &FormatOptions) 是唯一公开入口；读文件与构造
//! 都在区间外，spec 口径）。

use std::io::{BufRead, Write};
use std::time::Instant;

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.expect("stdin");
        if line.trim().is_empty() {
            continue;
        }
        let query = sqlformat::QueryParams::default();
        let fmt = sqlformat::FormatOptions::default();
        // 预热一遍（与被测对象同口径：不计入计时）
        let _ = sqlformat::format(&line, &query, &fmt);
        let start = Instant::now();
        let _ = sqlformat::format(&line, &query, &fmt);
        let elapsed = start.elapsed();
        writeln!(out, "{}", elapsed.as_nanos()).expect("stdout");
    }
}
