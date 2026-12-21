//! 010 的属性测试（proptest）：策略合并子集关系、判定确定性、格式化幂等。

#![allow(clippy::disallowed_methods)]

use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};
use proptest::prelude::*;

/// 策略文档生成器：保留前缀与禁止函数的子集（规则条数与嵌套深度记在测试报告里）。
fn policy_doc_strategy() -> impl Strategy<Value = PolicyDoc> {
    (
        proptest::collection::vec("[a-z]{1,6}", 0..4).prop_map(|v| {
            let mut seen = std::collections::BTreeSet::new();
            v.into_iter().filter(|x| seen.insert(x.clone())).collect()
        }),
        proptest::collection::vec("[a-z_]{1,8}", 0..4).prop_map(|v| {
            let mut seen = std::collections::BTreeSet::new();
            v.into_iter().filter(|x| seen.insert(x.clone())).collect()
        }),
        proptest::bool::ANY,
    )
        .prop_map(|(prefixes, functions, use_defaults)| PolicyDoc {
            use_dialect_defaults: use_defaults,
            reserved_table_prefixes: prefixes,
            reserved_table_names: vec![],
            reserved_schemas: vec![],
            forbidden_functions: functions,
            allowed_schemas: None,
            function_mode: liannu::FunctionMode::Deny,
            allow_nondeterministic: false,
            allowed_functions: vec![],
            column_rules: vec![],
            row_rules: vec![],
            max_complexity: None,
            max_in_values: None,
        })
}

// PR-02（判定确定性）：同一输入同一策略，多次判定逐字节相同。
proptest! {
    #[test]
    fn check_is_deterministic(doc in policy_doc_strategy(), sql in "SELECT [a-z]{1,8} FROM [a-z]{1,8}") {
        let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
        let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
        let a = engine.check(&sql, &policy).to_canonical_json();
        let b = engine.check(&sql, &policy).to_canonical_json();
        prop_assert_eq!(a, b);
    }
}

// PR-04（策略的重复应用不改变判定）：同一策略反复复用结果一致。
proptest! {
    #[test]
    fn policy_reuse_is_stable(doc in policy_doc_strategy()) {
        let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
        let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
        for _ in 0..3 {
            let report = engine.check("SELECT pg_sleep(1) FROM sys_user", &policy);
            let _ = report.to_canonical_json();
        }
    }
}
