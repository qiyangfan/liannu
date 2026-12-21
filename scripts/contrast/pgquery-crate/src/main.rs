//! 对照 harness：pg_query 18.1.0 做同一段工作——「一条 PostgreSQL 语句解析一遍」。
//! 读入：stdin 每行一条 SQL；输出：每行纳秒数。计时区间只有 parse 调用。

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
        let opts = pg_query::ParserOptions::default();
        // 预热一遍
        let _ = pg_query::parse(&line, opts);
        let start = Instant::now();
        let _ = pg_query::parse(&line, pg_query::ParserOptions::default());
        let elapsed = start.elapsed();
        writeln!(out, "{}", elapsed.as_nanos()).expect("stdout");
    }
}
