//! fuzzing 规格「格式化与放行的模糊目标」之 guard_monotonic：随机生成一对
//! 「子策略与超策略」，子策略拦下的超策略也拦（放行单调：限制只增不减时，
//! 放行集合只减不增）。
//!
//! 超策略 = 子策略的全部限制 ∪ 额外禁用函数 ∪ 方言默认清单（use_dialect_defaults
//! 从 false 变 true，合并语义是叠加默认清单）。

#![no_main]

use libfuzzer_sys::fuzz_target;
use liannu::PolicyDoc;
use liannu_fuzz::{structured_sql, DIALECT_NAMES, Gen, FUNC_POOL};

fuzz_target!(|data: &[u8]| {
    let mut g = Gen::new(data);
    let sql = structured_sql(&mut g);
    let name = DIALECT_NAMES[data.first().copied().unwrap_or(0) as usize % DIALECT_NAMES.len()];
    let Some(dialect) = liannu::Dialect::from_name(name) else {
        unreachable!("十四种方言名必须都能识别");
    };

    // 子策略：额外禁用从函数池里取 0..3 个（字节选择，可复现）
    let mut sub_functions = Vec::new();
    for f in FUNC_POOL {
        if g.byte() % 3 == 0 {
            sub_functions.push(f.to_string());
        }
    }
    let sub = PolicyDoc {
        use_dialect_defaults: false,
        forbidden_functions: sub_functions.clone(),
        ..Default::default()
    };
    // 超策略：子清单 ∪ 随机再加 1 个（去重：策略校验拒绝重复成员——首轮冒烟
    // 第二个工件 crash-a5a0d95e… 抓的就是生成器没去重）+ 方言默认清单
    let mut super_functions = sub_functions;
    let extra = g.pick(&FUNC_POOL);
    if !super_functions.iter().any(|f| f == extra) {
        super_functions.push(extra.to_string());
    }
    let sup = PolicyDoc {
        use_dialect_defaults: true,
        forbidden_functions: super_functions,
        ..Default::default()
    };

    let Ok(engine) = liannu::Engine::new(dialect, liannu::EngineOptions::default()) else {
        panic!("引擎构造不得失败");
    };
    let sub_policy = liannu::Policy::new(sub, dialect).expect("子策略可构造");
    let super_policy = liannu::Policy::new(sup, dialect).expect("超策略可构造");
    let verdict_sub = engine.analyze(&sql, &sub_policy, None).report.verdict;
    let verdict_super = engine.analyze(&sql, &super_policy, None).report.verdict;
    // 放行单调（fuzzing 规格「子策略拦下的超策略也拦」）：限制只增不减 ⇒ 放行只减
    // 不增。子策略拦下（或判错）的输入，超策略（限制 ⊇ 子策略）绝不能放行。
    // 注：子策略放行而超策略拦下是预期方向（限制更多），不在此断言——首轮冒烟曾
    // 把方向写反，被 libFuzzer 当场抓回（工件 crash-175b34…，此注释即回归记录）。
    if verdict_sub != liannu::Verdict::Pass {
        assert_ne!(
            verdict_super,
            liannu::Verdict::Pass,
            "放行单调被破坏：子策略 {verdict_sub:?} 而超策略放行：{sql:?}"
        );
    }
});
