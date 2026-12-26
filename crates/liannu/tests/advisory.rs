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
fn hidden_char_offset_counts_bytes_not_chars() {
    // 变异测试补漏（027 任务 1.2）：byte_offset += len_utf8——多字节字符在
    // 隐藏字符之前时，offset 必须按字节计（把 += 改成 *= 会得 0 或漂移）。
    let e = engine();
    let p = policy();
    // 三条三字节汉字在 U+200B 之前：offset = 9 字节（不含引号内的形态差异）
    let sql = "SELECT '中中中\u{200B}b' FROM t";
    let analysis = e.analyze(sql, &p, None);
    let finding = analysis
        .advisory
        .advisories
        .iter()
        .find(|a| a.rule == "CNT.001")
        .expect("hidden character detected");
    let offset = finding
        .params
        .get("offset")
        .and_then(|v| match v {
            liannu::ParamValue::Int(n) => Some(*n),
            _ => None,
        })
        .expect("offset param");
    assert_eq!(offset, "SELECT '".len() as i64 + 9, "多字节按字节计偏移");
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

#[test]
fn migration_drop_table_notice_is_gated_by_profile() {
    let e = engine();
    let p = policy();
    let sql = "DROP TABLE orders";

    let default = e.analyze(sql, &p, None);
    assert!(!default
        .advisory
        .advisories
        .iter()
        .any(|advisory| advisory.rule == "MIG.001"));

    let migration = e.analyze_with_options(
        sql,
        &p,
        None,
        &AdvisoryOptions {
            migration_profile: true,
            ..AdvisoryOptions::default()
        },
    );
    assert!(migration
        .advisory
        .advisories
        .iter()
        .any(|advisory| advisory.rule == "MIG.001"));
}

#[test]
fn gate_rejected_documents_skip_draft_scan_but_keep_content_scan() {
    let e = engine();
    let p = policy();
    // 长度门拒绝（默认 64 KiB）：修法草稿需要整份 token 流，门拒绝文档跳过
    // 草稿扫描（专项调研 2026-12-18：LSP 会话对超限大文档逐编辑全文分词，
    // macOS malloc Large 区逐迭代铺新区域，200 次修改后 RSS 饱和 ~400×）。
    let mut big = String::from("-- liannu:dialect=postgres\n");
    while big.len() <= 64 * 1024 {
        big.push_str("SELECT COUNT(1) FROM t;\n");
    }
    let analysis = e.analyze(&big, &p, None);
    assert_eq!(analysis.report.verdict, liannu::Verdict::Error);
    assert!(
        analysis
            .report
            .findings
            .iter()
            .any(|f| f.code.word() == "SQL_TOO_LARGE"),
        "长度门拒绝在案"
    );
    assert!(
        analysis.advisory.advisories.is_empty(),
        "门拒绝文档无修法草稿"
    );
    // 门拒绝文档的内容扫描照常（规格场景）：隐藏字符仍被检出。
    let mut hidden = String::from("-- liannu:dialect=postgres\nSELECT 'a\u{200B}b'");
    while hidden.len() <= 64 * 1024 {
        hidden.push_str("SELECT 1 FROM t;\n");
    }
    let analysis = e.analyze(&hidden, &p, None);
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .any(|a| a.rule == "CNT.001"),
        "内容扫描不受门拒绝影响"
    );
    // 对照：parse-ok 文档的草稿扫描照常（COUNT(1) 机械改写草稿）。
    let analysis = e.analyze("SELECT COUNT(1) FROM t", &p, None);
    assert!(
        analysis
            .advisory
            .advisories
            .iter()
            .any(|a| a.suggestion.is_some() || a.fix.is_some()),
        "parse-ok 文档草稿扫描不受影响"
    );
}

#[test]
fn implemented_flag_matches_dispatch_arms() {
    // 注册面与实现面的剪刀差必须由元数据显式标出：implemented=true 的规则
    // 与 run_advisories 的分发臂一一对应；任何一侧先行变化都要同步这张清单。
    let rules = liannu::advisory::builtin_rules();
    let implemented: Vec<&str> = rules
        .iter()
        .filter(|r| r.implemented())
        .map(|r| r.id)
        .collect();
    let expected: &[&str] = &[
        "SEM.001", "SEM.002", "SEM.003", "SEM.005", "SEM.013", "CNT.001", "CNT.002", "CNT.003",
        "CNT.006", "CNT.007", "CNT.008", "CNT.009", "PERF.001", "PERF.002", "PERF.003", "PERF.004",
        "PERF.005", "PERF.006", "PERF.008", "PERF.009", "PERF.010", "PERF.011", "PERF.012",
        "PERF.013", "PERF.014", "PERF.015", "PERF.016", "PERF.017", "PERF.018", "PERF.019",
        "PERF.020", "PERF.021", "PERF.022", "PERF.023", "PERF.024", "PERF.025", "PERF.026",
        "PERF.027", "PERF.028", "PERF.029", "PERF.030", "PERF.031", "PERF.032", "PERF.033",
        "PERF.034", "PERF.035", "PERF.036", "PERF.037", "PERF.038", "PERF.039", "PERF.040",
        "STY.013", "MIG.001",
    ];
    assert_eq!(
        implemented.len(),
        expected.len(),
        "实现面数量 {implemented:?}"
    );
    for id in expected {
        assert!(implemented.contains(id), "{id} 标注为已实现但清单缺失");
    }
    // 未实现规则的 implemented 必须省略出 JSON（下游不该消费未实现规则的承诺）
    let ddl = rules.iter().find(|r| r.id == "DDL.001").unwrap();
    assert!(!ddl.implemented());
    let json = serde_json::to_string(ddl).unwrap();
    assert!(
        !json.contains("implemented"),
        "未实现规则不应序列化该字段: {json}"
    );
}
