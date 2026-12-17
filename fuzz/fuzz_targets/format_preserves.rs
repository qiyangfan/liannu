//! fuzzing 规格「格式化与放行的模糊目标」之 format_preserves：幂等 + 判定不变。
//! 只在产物为 Formatted 时验证（Passthrough 即原文，语义不变是定义保证）。

#![no_main]

use libfuzzer_sys::fuzz_target;
use liannu::format::FormatOutcome;
use liannu_fuzz::{structured_sql, DIALECT_NAMES, Gen};

fuzz_target!(|data: &[u8]| {
    let mut g = Gen::new(data);
    let sqls = [structured_sql(&mut g), String::from_utf8_lossy(data).to_string()];
    let name = DIALECT_NAMES[data.first().copied().unwrap_or(0) as usize % DIALECT_NAMES.len()];
    let Some(dialect) = liannu::Dialect::from_name(name) else {
        unreachable!("十四种方言名必须都能识别");
    };
    let options = liannu::FormatOptions::default();
    let policy = liannu::Policy::new(Default::default(), dialect).expect("默认策略");
    for sql in sqls {
        let Ok(engine) = liannu::Engine::new(dialect, liannu::EngineOptions::default()) else {
            panic!("引擎构造不得失败");
        };
        let verdict_before = engine.analyze(&sql, &policy, None).report.verdict;
        let once = liannu::format_sql(&sql, dialect, &options);
        if let FormatOutcome::Formatted(text) = once {
            // 幂等：再排一次输出相同
            let twice = liannu::format_sql(&text, dialect, &options);
            match twice {
                FormatOutcome::Formatted(text2) => {
                    assert_eq!(text, text2, "格式化必须幂等：{sql:?}");
                }
                liannu::format::FormatOutcome::Passthrough { reason, detail } => {
                    panic!("已格式化的产物再排一次不得原样退回：{reason:?} {detail} {sql:?}")
                }
            }
            // 语义保全：判定不变
            let verdict_after = engine.analyze(&text, &policy, None).report.verdict;
            assert_eq!(
                verdict_before, verdict_after,
                "格式化不得改变判定：{sql:?} -> {text:?}"
            );
        }
    }
});
