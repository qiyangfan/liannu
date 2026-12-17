//! fuzzing 规格「任意输入不让引擎崩溃或挂起」：任意字节 + 14 种方言调判定。
//! 不 panic、不超时（libFuzzer 的 -timeout 在运行侧兜底）；结论恒为三态之一；
//! 同输入两次判定逐字节一致（确定性）。

#![no_main]

use libfuzzer_sys::fuzz_target;
use liannu_fuzz::{structured_sql, DIALECT_NAMES, Gen};

fuzz_target!(|data: &[u8]| {
    let mut g = Gen::new(data);
    let structured = structured_sql(&mut g);
    let raw = String::from_utf8_lossy(data).to_string();
    let name = DIALECT_NAMES[data.first().copied().unwrap_or(0) as usize % DIALECT_NAMES.len()];
    let Some(dialect) = liannu::Dialect::from_name(name) else {
        unreachable!("十四种方言名必须都能识别");
    };
    let Ok(engine) = liannu::Engine::new(dialect, liannu::EngineOptions::default()) else {
        panic!("引擎构造不得失败");
    };
    for sql in [structured, raw] {
        let policy = liannu::Policy::new(Default::default(), dialect).expect("默认策略");
        let a = engine.analyze(&sql, &policy, None);
        let b = engine.analyze(&sql, &policy, None);
        let sa = serde_json::to_string(&a.report).expect("报告可序列化");
        let sb = serde_json::to_string(&b.report).expect("报告可序列化");
        assert_eq!(sa, sb, "同输入两次判定必须一致：{sql:?}");
        assert!(
            matches!(
                a.report.verdict,
                liannu::Verdict::Pass
                    | liannu::Verdict::Blocked
                    | liannu::Verdict::Error
            ),
            "结论必须是三态之一"
        );
    }
});
