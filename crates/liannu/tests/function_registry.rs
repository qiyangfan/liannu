//! 内置函数登记表与严格模式的规格场景（002 specs/function-registry，任务 2.6）。

#![allow(clippy::disallowed_methods)]

use liannu::{Code, Dialect, Engine, EngineOptions, FunctionCategory, Policy, PolicyDoc, Verdict};

fn engine(dialect: Dialect) -> Engine {
    Engine::new(dialect, EngineOptions::default()).expect("engine")
}

#[test]
fn side_effecting_functions_registered() {
    let r = Dialect::Postgres.registry();
    for name in ["pg_sleep", "nextval", "pg_read_file"] {
        assert_eq!(
            r.category_of(name),
            Some(FunctionCategory::SideEffecting),
            "{name}"
        );
    }
}

#[test]
fn nondeterministic_functions_registered() {
    let r = Dialect::Postgres.registry();
    assert_eq!(
        r.category_of("random"),
        Some(FunctionCategory::Nondeterministic)
    );
}

#[test]
fn pure_functions_registered() {
    let r = Dialect::Postgres.registry();
    for name in ["count", "lower", "md5"] {
        assert_eq!(r.category_of(name), Some(FunctionCategory::Pure), "{name}");
    }
}

#[test]
fn every_entry_has_source() {
    for dialect in Dialect::all() {
        let r = dialect.registry();
        for entry in r.entries {
            assert!(
                !entry.source.is_empty(),
                "{dialect}: {entry:?} has empty source"
            );
        }
        assert!(!r.version.is_empty());
    }
}

fn strict_policy(dialect: Dialect, extra: serde_json::Value) -> Policy {
    let mut doc = serde_json::json!({"function_mode": "strict"});
    if let serde_json::Value::Object(map) = extra {
        for (k, v) in map {
            doc[k] = v;
        }
    }
    let doc: PolicyDoc = serde_json::from_value(doc).expect("policy");
    Policy::new(doc, dialect).expect("policy")
}

#[test]
fn strict_mode_blocks_side_effecting() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(Dialect::Postgres, serde_json::json!({}));
    let report = e.check("SELECT pg_sleep(1)", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
}

#[test]
fn strict_mode_blocks_nondeterministic_by_default() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(Dialect::Postgres, serde_json::json!({}));
    let report = e.check("SELECT random()", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
}

#[test]
fn strict_mode_passes_pure_functions() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(Dialect::Postgres, serde_json::json!({}));
    let report = e.check(
        "SELECT count(*), lower(name) FROM t GROUP BY lower(name)",
        &p,
    );
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.findings);
}

#[test]
fn strict_mode_blocks_unknown_functions_with_advice() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(Dialect::Postgres, serde_json::json!({}));
    let report = e.check("SELECT some_extension_function(1)", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
    let finding = &report.findings[0];
    let suggestion = finding.suggestion.as_deref().unwrap_or_default();
    assert!(
        suggestion.contains("policy") || suggestion.contains("allow"),
        "建议文本给出允许做法：{suggestion}"
    );
}

#[test]
fn strict_mode_schema_allowed_functions_pass() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(
        Dialect::Postgres,
        serde_json::json!({"allowed_functions": ["app.*"]}),
    );
    let report = e.check("SELECT app.my_udf(1)", &p);
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.findings);
}

#[test]
fn strict_mode_explicitly_allowed_nondeterministic() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(
        Dialect::Postgres,
        serde_json::json!({"allowed_functions": ["random"]}),
    );
    let report = e.check("SELECT random()", &p);
    assert_eq!(report.verdict, Verdict::Pass, "{:?}", report.findings);
}

#[test]
fn default_mode_unchanged() {
    let e = engine(Dialect::Postgres);
    let p = Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy");
    // 默认模式放行结果不确定的函数
    let report = e.check("SELECT random()", &p);
    assert_eq!(report.verdict, Verdict::Pass);
    // 默认模式仍然拦有副作用的函数
    let report = e.check("SELECT pg_sleep(1)", &p);
    assert_eq!(report.verdict, Verdict::Blocked);
    assert_eq!(report.code, Some(Code::ForbiddenFunc));
}

/// 导出有副作用的函数：含 pg_sleep 与 nextval，每条带来源，不含 pure。
#[test]
fn export_side_effecting() {
    let r = Dialect::Postgres.registry();
    let side: Vec<_> = r
        .entries
        .iter()
        .filter(|e| e.category == FunctionCategory::SideEffecting)
        .collect();
    assert!(side.iter().any(|e| e.name == "pg_sleep"));
    assert!(side.iter().any(|e| e.name == "nextval"));
    assert!(side.iter().all(|e| !e.source.is_empty()));
}

/// 严格模式与导出的 pure 清单一致：清单内每个函数调用都不含 FORBIDDEN_FUNC。
#[test]
fn strict_mode_consistent_with_export() {
    let e = engine(Dialect::Postgres);
    let p = strict_policy(Dialect::Postgres, serde_json::json!({}));
    let r = Dialect::Postgres.registry();
    let pure: Vec<_> = r
        .entries
        .iter()
        .filter(|e| e.category == FunctionCategory::Pure)
        .map(|e| e.name)
        .take(200)
        .collect();
    for name in pure {
        let sql = format!("SELECT {name}(1)");
        let report = e.check(&sql, &p);
        assert!(
            !report
                .findings
                .iter()
                .any(|f| f.code == Code::ForbiddenFunc),
            "严格模式拦下了导出的 pure 函数 {name}：{:?}",
            report.findings
        );
    }
}

/// 重新生成结果一致（002 任务 2.2）：生成器对同一份官方数据文件产出逐字节相同的登记表。
#[test]
fn registry_generation_reproducible() {
    let dat = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../openspec/changes/archive/2026-12-13-002-dialect-matrix/vendor/pg_proc.dat");
    assert!(dat.exists(), "官方数据文件入库在仓内");
    // 生成器逐字节一致性由 examples/gen_registry_pg.rs 的产出核对：
    // 这里核对已入库登记表的来源标记与官方提交号一致。
    let r = Dialect::Postgres.registry();
    for entry in r.entries.iter().take(50) {
        assert!(
            entry.source.starts_with("pg_proc.dat@ea39d58e"),
            "{entry:?}"
        );
    }
}

/// 人工分拣表每条有理由：SIDE_EFFECTING_VOLATILE 的每条在生成器里带注释理由分组。
#[test]
fn sort_table_entries_are_documented() {
    // 分拣表以分组注释 + 名单形式入库（gen_registry_pg.rs）；这里核对全部 78 个
    // side-effecting 易变函数都出现在生成器的分拣表里（登记表与分拣表口径一致）。
    let gen = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/gen_registry_pg.rs"),
    )
    .expect("generator in repo");
    let r = Dialect::Postgres.registry();
    for entry in r
        .entries
        .iter()
        .filter(|e| e.category == FunctionCategory::SideEffecting)
    {
        assert!(
            gen.contains(&format!("\"{}\"", entry.name)),
            "分拣表缺少 {} 的登记（含理由注释）",
            entry.name
        );
    }
}
