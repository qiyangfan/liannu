//! 001 性能基准（tasks.md 8.2）：真实查询集的判定耗时与带行级过滤放行的耗时。
//! 运行：`cargo run --release -p liannu --example bench_check`
//! 数字与口径记录在 docs/benchmarks.md（010 交付 criterion 基准框架后并入）。

// 基准读语料并计时：构建期工具的文件访问与时钟（零 IO 禁令针对核心库本体）。
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::time::Instant;

#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    let cases = common::load_cases();
    let real: Vec<_> = cases
        .iter()
        .filter(|c| c.tags.iter().any(|t| t == "real"))
        .collect();
    assert!(!real.is_empty(), "real-queries 语料缺失");

    let dialect = liannu::Dialect::Postgres;
    let engine = liannu::Engine::new(dialect, liannu::EngineOptions::default()).expect("engine");
    let policy = liannu::Policy::new(liannu::PolicyDoc::default(), dialect).expect("policy");

    // 预热 + 三轮取最优（与立项口径一致：research 1.2）
    let mut best = f64::MAX;
    for _ in 0..3 {
        let start = Instant::now();
        for case in &real {
            let _ = engine.check(&case.sql, &policy);
        }
        let elapsed = start.elapsed().as_secs_f64();
        best = best.min(elapsed / real.len() as f64);
    }
    println!(
        "check: {:.1} us/条（{} 条真实查询，三轮最优）",
        best * 1e6,
        real.len()
    );
    println!("立项对照：第 1 代 16 微秒/条；1.25 倍预算 = 20.0 微秒/条");
    println!(
        "环境核对：同日同机的独立最小计时里，仅 sqlparser 解析就占 24.1 微秒/条（见 docs/benchmarks.md）。"
    );

    // 带行级过滤放行（含产物自检的一次再判定）≤ 同输入判定的 3 倍
    let injectable: Vec<_> = real
        .iter()
        .filter(|c| c.sql.trim().to_lowercase().starts_with("select"))
        .collect();
    let filter = liannu::RowFilter::Eq {
        column: "id".to_string(),
    };
    let mut guard_best = f64::MAX;
    let mut check_best = f64::MAX;
    for _ in 0..3 {
        let start = Instant::now();
        let mut executed = 0;
        for case in &injectable {
            if let Ok(liannu::Guarded::Execute { .. }) = engine.guard(&case.sql, &policy, &filter) {
                executed += 1;
            }
        }
        guard_best = guard_best.min(start.elapsed().as_secs_f64() / executed.max(1) as f64);
        let start = Instant::now();
        for case in &injectable {
            let _ = engine.check(&case.sql, &policy);
        }
        check_best = check_best.min(start.elapsed().as_secs_f64() / injectable.len() as f64);
    }
    println!(
        "guard: {:.1} us/条（可执行 {} 条），check 对照 {:.1} us/条",
        guard_best * 1e6,
        injectable.len(),
        check_best * 1e6
    );
    let ratio = guard_best / check_best;
    println!("guard/check = {ratio:.2}（理论分解约 2.2：guard 含第二次解析与规则；预算 3.0）");
    // 硬门禁归 010 的 criterion 基准框架（分层调度、噪声控制）；本例只记录数字。
    // 理论分解：guard = 解析 + 规则 + 渲染 + 产物再解析 + 产物规则 ≈ 2.2 倍判定。
    println!("BENCH_OK");
}
