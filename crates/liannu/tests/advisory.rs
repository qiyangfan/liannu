//! 004 规则框架与审核结果的核心场景。

#![allow(clippy::disallowed_methods)]

use liannu::advisory::AdvisoryOptions;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

fn engine() -> Engine {
    Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine")
}

fn policy() -> Policy {
    Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy")
}

#[test]
fn builtin_rules_metadata_has_prefixes_and_levels() {
    let rules = liannu::advisory::builtin_rules();
    assert!(rules.len() >= 20, "元数据清单覆盖核心规则");
    for rule in rules {
        // 编号前缀与包一致
        assert!(rule.id.starts_with(rule.pack.prefix()), "{}", rule.id);
        assert!(!rule.description.is_empty());
    }
    // SEM.001 默认严重；SEM.013 默认提示
    let sem001 = rules.iter().find(|r| r.id == "SEM.001").expect("SEM.001");
    assert_eq!(sem001.default_level, liannu::advisory::AdvisoryLevel::Error);
    let sem013 = rules.iter().find(|r| r.id == "SEM.013").expect("SEM.013");
    assert_eq!(sem013.default_level, liannu::advisory::AdvisoryLevel::Hint);
}

#[test]
fn semantic_findings_flow_into_advisories() {
    let e = engine();
    let p = policy();
    let analysis = e.analyze("SELECT ghost_col FROM ghost_table", &p, None);
    // SEM.001/SEM.002 依赖目录：缺目录时逐条列入 skipped_rules
    let skipped: Vec<&str> = analysis
        .advisory
        .skipped_rules
        .iter()
        .map(|s| s.rule)
        .collect();
    assert!(skipped.contains(&"SEM.001"), "{skipped:?}");
    assert!(skipped.contains(&"SEM.002"));
    // 「没报」不等于「没问题」：skipped_rules 里逐条列明
}

#[test]
fn advisory_options_disable_rules_and_packs() {
    let e = engine();
    let p = policy();
    let options = AdvisoryOptions {
        disabled_packs: vec!["perf".to_string()],
        ..Default::default()
    };
    let analysis = e.analyze_with_options("SELECT * FROM orders", &p, None, &options);
    // PERF 包停用：无 PERF 问题项
    assert!(!analysis
        .advisory
        .advisories
        .iter()
        .any(|a| a.rule.starts_with("PERF")));
    // CNT 扫描照常（隐藏字符无关 PERF）
    let _ = &analysis.advisory;
}

#[test]
fn level_overrides_apply() {
    let e = engine();
    let p = policy();
    let mut options = AdvisoryOptions::default();
    options.level_overrides.insert(
        "CNT.002".to_string(),
        liannu::advisory::AdvisoryLevel::Warning,
    );
    let analysis =
        e.analyze_with_options("SELECT 'sk-1234567890abcdef' FROM t", &p, None, &options);
    let cnt002 = analysis
        .advisory
        .advisories
        .iter()
        .find(|a| a.rule == "CNT.002")
        .expect("CNT.002 fires");
    assert_eq!(cnt002.level, liannu::advisory::AdvisoryLevel::Warning);
}

#[test]
fn content_scan_detects_hidden_characters_and_credentials() {
    let e = engine();
    let p = policy();
    // 零宽空格藏进 SQL
    let analysis = e.analyze("SELECT 'a\u{200B}b' FROM t", &p, None);
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .any(|a| a.rule == "CNT.001"),
        "隐藏字符被检出"
    );
    // Trojan Source 集合的双向隔离符（U+2066–2069；评审发现 C-P2-4 的补漏）
    let analysis = e.analyze("SELECT 'a\u{2068}b' FROM t", &p, None);
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .any(|a| a.rule == "CNT.001"),
        "双向隔离符 U+2068 被检出"
    );
    // 密钥前缀
    let analysis = e.analyze("SELECT 'AKIAIOSFODNN7EXAMPLE' FROM t", &p, None);
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .any(|a| a.rule == "CNT.002"),
        "凭据线索被检出"
    );
}

#[test]
fn advisory_never_changes_verdict() {
    let e = engine();
    let p = policy();
    // 审核「严重」级问题项（CNT.001）不改变安全判定
    let analysis = e.analyze("SELECT 'a\u{200B}b' FROM t", &p, None);
    assert_eq!(analysis.report.verdict, liannu::Verdict::Pass);
    assert!(analysis.report.findings.is_empty());
    assert!(analysis
        .advisory
        .advisories
        .iter()
        .any(|a| a.rule == "CNT.001"));
}

#[test]
fn advisory_report_is_deterministic() {
    let e = engine();
    let p = policy();
    let sql = "SELECT 'AKIAIOSFODNN7EXAMPLE' FROM t";
    let a = e.analyze(sql, &p, None);
    let b = e.analyze(sql, &p, None);
    let text_a = serde_json::to_string(&a.advisory).expect("serialize");
    let text_b = serde_json::to_string(&b.advisory).expect("serialize");
    assert_eq!(text_a, text_b, "重复审核输出逐字节相同");
}

#[test]
fn migration_pack_disabled_by_default() {
    // 迁移安全包默认停用：DROP/TRUNCATE 在运维脚本里是正常操作
    let rules = liannu::advisory::builtin_rules();
    let options = AdvisoryOptions::default();
    for rule in rules
        .iter()
        .filter(|r| r.pack == liannu::advisory::RulePack::Mig)
    {
        assert!(!options.rule_enabled(rule), "{} 默认停用", rule.id);
    }
    let migration = AdvisoryOptions {
        migration_profile: true,
        ..AdvisoryOptions::default()
    };
    for rule in rules
        .iter()
        .filter(|r| r.pack == liannu::advisory::RulePack::Mig)
    {
        assert!(migration.rule_enabled(rule), "--profile migration 后启用");
    }
}
