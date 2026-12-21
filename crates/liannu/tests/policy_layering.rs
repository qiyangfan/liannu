use liannu::{
    ColumnActionDoc, ColumnRuleDoc, ColumnSelectorDoc, Dialect, FunctionMode, MaskTemplateDoc,
    Policy, PolicyDoc, PolicySection,
};
use proptest::prelude::*;

fn policy_digest(doc: PolicyDoc) -> String {
    Policy::new(doc, Dialect::Postgres)
        .expect("valid policy")
        .digest()
        .to_string()
}

#[test]
fn merge_unions_lists_tightens_modes_and_limits() {
    let base = PolicyDoc {
        reserved_table_prefixes: vec!["sys_".to_string()],
        forbidden_functions: vec!["dangerous".to_string()],
        allowed_schemas: Some(vec!["public".to_string()]),
        function_mode: FunctionMode::Deny,
        max_complexity: Some(100),
        max_in_values: Some(500),
        ..PolicyDoc::default()
    };
    let overlay = PolicyDoc {
        reserved_table_prefixes: vec!["tmp_".to_string()],
        forbidden_functions: vec!["unsafe_fn".to_string()],
        allowed_schemas: Some(vec!["analytics".to_string()]),
        function_mode: FunctionMode::Strict,
        max_complexity: Some(10),
        max_in_values: Some(100),
        ..PolicyDoc::default()
    };
    let merged = PolicyDoc::merge_layers(&base, &[overlay], &[]).expect("merge");
    assert_eq!(merged.reserved_table_prefixes, ["sys_", "tmp_"]);
    assert_eq!(merged.forbidden_functions, ["dangerous", "unsafe_fn"]);
    assert_eq!(
        merged.allowed_schemas,
        Some(vec!["analytics".to_string(), "public".to_string()])
    );
    assert_eq!(merged.function_mode, FunctionMode::Strict);
    assert_eq!(merged.max_complexity, Some(10));
    assert_eq!(merged.max_in_values, Some(100));
}

#[test]
fn locked_section_rejects_overlay_changes() {
    let base = PolicyDoc {
        max_complexity: Some(100),
        ..PolicyDoc::default()
    };
    let loosen = PolicyDoc {
        max_complexity: Some(1000),
        ..PolicyDoc::default()
    };
    let error = PolicyDoc::merge_layers(&base, &[loosen], &[PolicySection::Limits])
        .expect_err("locked limit change must fail");
    assert!(error.message.contains("limits"));
}

#[test]
fn overlay_order_does_not_change_document_or_digest() {
    let base = PolicyDoc::default();
    let first = PolicyDoc {
        reserved_table_prefixes: vec!["sys_".to_string()],
        max_complexity: Some(100),
        ..PolicyDoc::default()
    };
    let second = PolicyDoc {
        forbidden_functions: vec!["dangerous".to_string()],
        max_complexity: Some(10),
        ..PolicyDoc::default()
    };
    let a = PolicyDoc::merge_layers(&base, &[first.clone(), second.clone()], &[]).unwrap();
    let b = PolicyDoc::merge_layers(&base, &[second, first], &[]).unwrap();
    assert_eq!(
        serde_json::to_vec(&a).expect("serialize"),
        serde_json::to_vec(&b).expect("serialize")
    );
    assert_eq!(policy_digest(a), policy_digest(b));
}

#[test]
fn overlay_order_does_not_change_row_rules_or_digest() {
    // policy-layering「合并与顺序无关、逐字节相同」对 row_rules 同样成立
    // （评审缺陷：纯 extend 让覆盖层次序影响合并字节与 policy_digest）
    let base = PolicyDoc::default();
    let first: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [{"table": "goods", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": false}}]}"#,
    )
    .expect("doc");
    let second: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [{"table": "orders", "predicate": {"kind": "is_null", "column": "deleted_at", "negated": false}}]}"#,
    )
    .expect("doc");
    let a = PolicyDoc::merge_layers(&base, &[first.clone(), second.clone()], &[]).unwrap();
    let b = PolicyDoc::merge_layers(&base, &[second, first], &[]).unwrap();
    assert_eq!(
        serde_json::to_vec(&a).expect("serialize"),
        serde_json::to_vec(&b).expect("serialize")
    );
    assert_eq!(policy_digest(a), policy_digest(b));
}

proptest! {
    #[test]
    fn merged_numeric_limits_never_exceed_any_layer(
        base_limit in 1_i64..10_000,
        first_limit in 1_i64..10_000,
        second_limit in 1_i64..10_000,
    ) {
        let base = PolicyDoc {
            max_complexity: Some(base_limit),
            ..PolicyDoc::default()
        };
        let first = PolicyDoc {
            max_complexity: Some(first_limit),
            ..PolicyDoc::default()
        };
        let second = PolicyDoc {
            max_complexity: Some(second_limit),
            ..PolicyDoc::default()
        };
        let merged = PolicyDoc::merge_layers(&base, &[first, second], &[]).unwrap();
        prop_assert_eq!(
            merged.max_complexity,
            Some(base_limit.min(first_limit).min(second_limit))
        );
    }
}

// ---- 簇 1：merge 布尔单调性（2 条）----

// 杀 crates/liannu/src/policy.rs:93:41: replace |= with &= in PolicyDoc::merge_layers
//   （base 关 + overlay 开必须得开；base 开 + overlay 关必须仍开，双向夹杀）
// 杀 crates/liannu/src/policy.rs:113:43: replace &= with |= in PolicyDoc::merge_layers
//   （allow_nondeterministic 是「与」：任何一层 false 即 false）
#[test]
fn merge_layers_boolean_flags_are_monotone() {
    // use_dialect_defaults：任何一层开启即开启
    let base_off = PolicyDoc {
        use_dialect_defaults: false,
        ..PolicyDoc::default()
    };
    let overlay_on = PolicyDoc {
        use_dialect_defaults: true,
        ..PolicyDoc::default()
    };
    let opened =
        PolicyDoc::merge_layers(&base_off, std::slice::from_ref(&overlay_on), &[]).expect("merge");
    assert!(opened.use_dialect_defaults);
    let kept =
        PolicyDoc::merge_layers(&overlay_on, std::slice::from_ref(&base_off), &[]).expect("merge");
    assert!(kept.use_dialect_defaults);
    // allow_nondeterministic：任何一层关闭即关闭（base false + overlay true 收紧）
    let overlay_loose = PolicyDoc {
        allow_nondeterministic: true,
        ..PolicyDoc::default()
    };
    let tightened = PolicyDoc::merge_layers(&base_off, std::slice::from_ref(&overlay_loose), &[])
        .expect("merge");
    assert!(!tightened.allow_nondeterministic);
    let loose_base = PolicyDoc {
        allow_nondeterministic: true,
        ..PolicyDoc::default()
    };
    let strict_overlay = PolicyDoc {
        allow_nondeterministic: false,
        ..PolicyDoc::default()
    };
    let tightened2 = PolicyDoc::merge_layers(&loose_base, &[strict_overlay], &[]).expect("merge");
    assert!(!tightened2.allow_nondeterministic);
}

// ---- 簇 2：row_rules 排序去重（1 条）----

// 杀 crates/liannu/src/policy.rs:146:21: replace == with != in PolicyDoc::merge_layers
//   （dedup_by 谓词 a.table == b.table：变异后把「同谓词不同表」误删、真重复留下；
//     两个断言分别从两侧杀伤。既有 overlay_order_does_not_change_row_rules_or_digest
//     只比字节序不比条数，触不到 dedup。）
#[test]
fn merge_layers_row_rules_dedup_exact_duplicates_only() {
    let doc = |table: &str| -> PolicyDoc {
        serde_json::from_str(&format!(
            r#"{{"use_dialect_defaults":false,"row_rules":[{{"table":"{table}","predicate":{{"kind":"is_null","column":"deleted_at","negated":false}}}}]}}"#
        ))
        .expect("doc json")
    };
    let base = PolicyDoc::default();
    // 同谓词不同表：不得误并
    let distinct =
        PolicyDoc::merge_layers(&base, &[doc("goods"), doc("orders")], &[]).expect("merge");
    assert_eq!(distinct.row_rules.len(), 2);
    // 逐字节相同（谓词同 + 表同）：必须去重
    let same = PolicyDoc::merge_layers(&base, &[doc("goods"), doc("goods")], &[]).expect("merge");
    assert_eq!(same.row_rules.len(), 1);
}

// ---- 簇 3：Lists 锁定段变化检测（6 条）----
// 锁定段数组只传目标段，保证单臂杀伤的隔离性。

// 杀 crates/liannu/src/policy.rs:197:40: replace && with || in overlay_changes_section
//   （③ 双方都关方言默认且无增量：变异后 `!false || false` 恒真误报锁）
// 杀 crates/liannu/src/policy.rs:203:17: replace || with && in overlay_changes_section
//   （② 仅 reserved_schemas 增量：变异后 names-adds(false) && schemas-adds(true)=false 漏判）
// 杀 crates/liannu/src/policy.rs:204:17: replace || with && in overlay_changes_section
//   （② 仅 forbidden_functions 增量：同法杀伤）
// 杀 crates/liannu/src/policy.rs:206:17: replace || with && in overlay_changes_section
//   （② 仅 allowed_schemas 增量：变异后与 allowed_functions 臂相与漏判）
// 杀 crates/liannu/src/policy.rs:234:5: replace list_adds -> bool with false
//   （② 任一增量场景：变异后 Lists 锁永不触发，expect_err 失败）
// 杀 crates/liannu/src/policy.rs:234:5: replace list_adds -> bool with true
//   （① 空 overlay：变异后无增量也报锁，expect 失败）
#[test]
fn locked_lists_section_rejects_only_real_additions() {
    // ① overlay 无任何清单增量：不得触发锁
    let base = PolicyDoc::default();
    PolicyDoc::merge_layers(&base, &[PolicyDoc::default()], &[PolicySection::Lists])
        .expect("no addition must pass");
    // ② 各清单单侧增量的 overlay：必须触发锁
    let additions = [
        PolicyDoc {
            reserved_table_prefixes: vec!["tmp_".to_string()],
            ..PolicyDoc::default()
        },
        PolicyDoc {
            reserved_table_names: vec!["tmp_v".to_string()],
            ..PolicyDoc::default()
        },
        PolicyDoc {
            reserved_schemas: vec!["rag".to_string()],
            ..PolicyDoc::default()
        },
        PolicyDoc {
            forbidden_functions: vec!["dangerous".to_string()],
            ..PolicyDoc::default()
        },
    ];
    for overlay in &additions {
        let error = PolicyDoc::merge_layers(
            &base,
            std::slice::from_ref(overlay),
            &[PolicySection::Lists],
        )
        .expect_err("locked lists addition must fail");
        assert!(error.message.contains("lists"));
    }
    // allowed_schemas 臂：base 必须已配置（None×Any 永不算变化），overlay 新增一段
    let base_scoped = PolicyDoc {
        allowed_schemas: Some(vec!["public".to_string()]),
        ..PolicyDoc::default()
    };
    let overlay_schema = PolicyDoc {
        allowed_schemas: Some(vec!["analytics".to_string()]),
        ..PolicyDoc::default()
    };
    let error = PolicyDoc::merge_layers(&base_scoped, &[overlay_schema], &[PolicySection::Lists])
        .expect_err("locked allowed_schemas addition must fail");
    assert!(error.message.contains("lists"));
    // ③ 双方都关方言默认且无清单增量：不得触发锁
    let base_off = PolicyDoc {
        use_dialect_defaults: false,
        ..PolicyDoc::default()
    };
    let overlay_off = PolicyDoc {
        use_dialect_defaults: false,
        ..PolicyDoc::default()
    };
    PolicyDoc::merge_layers(&base_off, &[overlay_off], &[PolicySection::Lists])
        .expect("no dialect-default turn-on must pass");
    // ④ 对照正例：base 关 + overlay 开方言默认 → 触发锁
    let overlay_on = PolicyDoc {
        use_dialect_defaults: true,
        ..PolicyDoc::default()
    };
    let error = PolicyDoc::merge_layers(&base_off, &[overlay_on], &[PolicySection::Lists])
        .expect_err("locked dialect-default turn-on must fail");
    assert!(error.message.contains("lists"));
}

// ---- 簇 4：FunctionMode 锁定段变化检测（6 条）----

// 杀 crates/liannu/src/policy.rs:210:35: replace == with != in overlay_changes_section
//   （① overlay=Strict 报锁与 ③ 双 Deny 不报锁两侧夹杀）
// 杀 crates/liannu/src/policy.rs:211:17: replace && with || in overlay_changes_section
//   （② 双 Strict：变异后恒真误报锁）
// 杀 crates/liannu/src/policy.rs:211:39: replace != with == in overlay_changes_section
//   （② 双 Strict：变异后为真误报锁）
// 杀 crates/liannu/src/policy.rs:212:17: replace || with && in overlay_changes_section
//   （④ nd 翻转：变异后与第一臂相与，Deny overlay 下恒假漏判）
// 杀 crates/liannu/src/policy.rs:212:51: replace != with == in overlay_changes_section
//   （④ nd 翻转：变异后相等判断为假漏判）
// 杀 crates/liannu/src/policy.rs:216:33: delete ! in overlay_changes_section
//   （⑤ allowed_functions 条目相同：变异后 base.contains 为真误报锁）
#[test]
fn locked_function_mode_section_rejects_only_real_changes() {
    let base = PolicyDoc::default(); // Deny / nd=false / 无 allowed_functions
                                     // ① overlay 收紧为 Strict：必须报锁
    let strict = PolicyDoc {
        function_mode: FunctionMode::Strict,
        ..PolicyDoc::default()
    };
    let error = PolicyDoc::merge_layers(
        &base,
        std::slice::from_ref(&strict),
        &[PolicySection::FunctionMode],
    )
    .expect_err("locked tightening must fail");
    assert!(error.message.contains("function_mode"));
    // ② 双方都 Strict：不得报锁
    let merged = PolicyDoc::merge_layers(
        &strict,
        std::slice::from_ref(&strict),
        &[PolicySection::FunctionMode],
    )
    .expect("same strict mode must pass");
    assert_eq!(merged.function_mode, FunctionMode::Strict);
    // ③ 双方都 Deny（overlay 缺省）：不得报锁
    PolicyDoc::merge_layers(
        &base,
        &[PolicyDoc::default()],
        &[PolicySection::FunctionMode],
    )
    .expect("same deny mode must pass");
    // ④ allow_nondeterministic 翻转（false→true）：必须报锁
    let loose = PolicyDoc {
        allow_nondeterministic: true,
        ..PolicyDoc::default()
    };
    let error = PolicyDoc::merge_layers(&base, &[loose], &[PolicySection::FunctionMode])
        .expect_err("locked nondeterministic flip must fail");
    assert!(error.message.contains("function_mode"));
    // ⑤ allowed_functions 条目相同：不得报锁
    let base_fn = PolicyDoc {
        allowed_functions: vec!["fn_a".to_string()],
        ..PolicyDoc::default()
    };
    let overlay_fn = PolicyDoc {
        allowed_functions: vec!["fn_a".to_string()],
        ..PolicyDoc::default()
    };
    PolicyDoc::merge_layers(&base_fn, &[overlay_fn], &[PolicySection::FunctionMode])
        .expect("identical allow-list entry must pass");
}

// ---- 簇 5：ColumnRules 锁定段变化检测（1 条）----

// 杀 crates/liannu/src/policy.rs:221:25: delete ! in overlay_changes_section
//   （当前源码 Read 行号 220：`.any(|rule| !base.column_rules.contains(rule))`；
//     变异后相同规则误报锁。行号登记可能有 ±1 漂移，现场按全名核对。）
#[test]
fn locked_column_rules_section_rejects_only_real_additions() {
    let rule = ColumnRuleDoc {
        select: ColumnSelectorDoc::Tag {
            tag: "pii".to_string(),
        },
        action: ColumnActionDoc::Deny,
    };
    let base = PolicyDoc {
        column_rules: vec![rule.clone()],
        ..PolicyDoc::default()
    };
    let overlay = PolicyDoc {
        column_rules: vec![rule],
        ..PolicyDoc::default()
    };
    let merged = PolicyDoc::merge_layers(&base, &[overlay], &[PolicySection::ColumnRules])
        .expect("identical rule is not a change");
    assert_eq!(merged.column_rules.len(), 1);
}

// ---- 簇 6：合并后列规则按动作分级排序（2 条）----
// 设计要点：让 tie-break 与分级排序相反——合并排序是「rank 降序，同 rank 按序列化
// 字节升序」，而 serde tag 字节序 "column_pattern" < "table_column"（c<t）。
// Deny 规则用 TableColumn 选择器、Mask 规则用 ColumnPattern 选择器，则 rank 变异
// （全等）时 tie-break 必把 Mask 排到 Deny 前面。不能把两个选择器对调：那样字节序
// 恰好也是 Deny 在前，变异会被 tie-break 巧合救活。

// 杀 crates/liannu/src/policy.rs:246:5: replace column_action_rank -> u8 with 0
// 杀 crates/liannu/src/policy.rs:246:5: replace column_action_rank -> u8 with 1
#[test]
fn merged_column_rules_rank_deny_above_mask() {
    let base = PolicyDoc {
        column_rules: vec![ColumnRuleDoc {
            select: ColumnSelectorDoc::TableColumn {
                table: "members".to_string(),
                column: "ssn".to_string(),
            },
            action: ColumnActionDoc::Deny,
        }],
        ..PolicyDoc::default()
    };
    let overlay = PolicyDoc {
        column_rules: vec![ColumnRuleDoc {
            select: ColumnSelectorDoc::ColumnPattern {
                pattern: "ssn".to_string(),
            },
            action: ColumnActionDoc::Mask {
                template: MaskTemplateDoc::KeepEdges {
                    prefix: 3,
                    suffix: 4,
                },
            },
        }],
        ..PolicyDoc::default()
    };
    let merged = PolicyDoc::merge_layers(&base, &[overlay], &[]).expect("merge");
    assert_eq!(merged.column_rules.len(), 2);
    assert!(matches!(
        merged.column_rules[0].action,
        ColumnActionDoc::Deny
    ));
}

// ---- 簇 7：stricter_function_mode（1 条）----

// 杀 crates/liannu/src/policy.rs:238:13: replace == with != in stricter_function_mode
//   （变异后 Strict+Strict→Deny 放宽、Deny+Deny→Strict 误紧；两个断言各杀一侧。
//     既有合并测试只覆盖 Deny+Strict→Strict，恰好两态都与变异一致。）
#[test]
fn stricter_function_mode_never_loosens() {
    let strict = PolicyDoc {
        function_mode: FunctionMode::Strict,
        ..PolicyDoc::default()
    };
    let merged =
        PolicyDoc::merge_layers(&strict, std::slice::from_ref(&strict), &[]).expect("merge");
    assert_eq!(merged.function_mode, FunctionMode::Strict);
    let merged = PolicyDoc::merge_layers(&PolicyDoc::default(), &[PolicyDoc::default()], &[])
        .expect("merge");
    assert_eq!(merged.function_mode, FunctionMode::Deny);
}

// ==========================================================================
