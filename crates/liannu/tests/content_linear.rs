//! 内容校验器的规模基准（029 任务 2.2）：输入翻四倍扫描耗时大体持平线性。
//! 时钟断言放集成测试侧（核心库零 IO 红线禁时钟；基准面与本测试同口径）。

#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::time::Instant;

#[test]
fn scan_time_scales_linearly() {
    // 规模口径：4× 输入耗时 ≤ 5×（翻四倍基准持平）；规格场景 GIVEN 为
    // 16 KiB / 64 KiB——122/488 次重复 ≈16.5/65.9 KiB，恰 4× 候选数
    let unit = "SELECT * FROM users WHERE note = '13812345678' AND email = 'a@example.com' OR id = '110101199003077758' AND card = '4111111111111111'; ";
    let small = unit.repeat(122);
    let large = unit.repeat(488);
    let t1 = {
        let s = Instant::now();
        let n = liannu_probe(&small);
        (s.elapsed().as_nanos(), n)
    };
    let t2 = {
        let s = Instant::now();
        let n = liannu_probe(&large);
        (s.elapsed().as_nanos(), n)
    };
    assert_eq!(t1.1 * 4, t2.1, "候选数随输入线性");
    let ratio = t2.0 as f64 / t1.0.max(1) as f64;
    assert!(ratio <= 5.0, "扫描应线性（4× 输入耗时 {ratio:.2}×）");
}

/// 经公开面驱动内容扫描（analyze 通道）：返回 SENSITIVE 候选类别的命中数。
fn liannu_probe(sql: &str) -> usize {
    let engine =
        liannu::Engine::new(liannu::Dialect::Postgres, Default::default()).expect("engine");
    let policy = liannu::Policy::new(liannu::PolicyDoc::default(), liannu::Dialect::Postgres)
        .expect("policy");
    let analysis = engine.analyze(sql, &policy, None);
    analysis
        .advisory
        .advisories
        .iter()
        .filter(|a| {
            a.params
                .get("category")
                .is_some_and(|v| v.as_str().is_some())
        })
        .count()
}
