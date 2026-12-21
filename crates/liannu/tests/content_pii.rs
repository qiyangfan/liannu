//! content-scan 规格「个人信息只报线索」的场景验证（029 任务 2.1）：四个
//! 候选校验器接入命中分级——手机号 / 身份证 / 银行卡警告、邮箱提示，verdict
//! 不变；校验不通过（号段不对 / 校验位错）不报。

use liannu::advisory::AdvisoryLevel;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

fn engine() -> Engine {
    Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine")
}

fn policy() -> Policy {
    Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy")
}

fn findings(sql: &str) -> Vec<(String, AdvisoryLevel, String)> {
    let e = engine();
    let p = policy();
    let analysis = e.analyze(sql, &p, None);
    analysis
        .advisory
        .advisories
        .iter()
        .filter(|a| {
            a.rule.starts_with("CNT.006")
                || a.rule.starts_with("CNT.007")
                || a.rule.starts_with("CNT.008")
                || a.rule.starts_with("CNT.009")
        })
        .map(|a| {
            (
                a.rule.to_string(),
                a.level,
                a.params
                    .get("category")
                    .map(|v| v.as_str().unwrap_or_default().to_string())
                    .unwrap_or_default(),
            )
        })
        .collect()
}

#[test]
fn pii_candidates_carry_byte_offset() {
    // 规格承诺 params「SHALL 含 category 与 offset、SHALL NOT 回显候选值」
    // （content-scan/spec.md:92）：四校验器全批此前对 offset 零断言——变异或
    // 回归掉 offset 插入不会有测试红。钉一处正例字节值。
    let e = engine();
    let p = policy();
    let analysis = e.analyze("contact 13812345678", &p, None);
    let a = analysis
        .advisory
        .advisories
        .iter()
        .find(|a| a.rule.starts_with("CNT.006"))
        .expect("phone candidate");
    assert_eq!(a.params.get("offset").and_then(|v| v.as_i64()), Some(8));
    // 不回显：候选值本体不得出现在 params
    let dumped = format!("{:?}", a.params);
    assert!(
        !dumped.contains("13812345678"),
        "params 不得回显候选值: {dumped}"
    );
}

#[test]
fn phone_scenario_reports_warning_with_category() {
    // Scenario: 手机号——verdict=PASS；SENSITIVE_DATA 线索（CNT.006），类别
    // phone，级别警告
    let e = engine();
    let p = policy();
    let analysis = e.analyze("SELECT * FROM users WHERE phone = '13812345678'", &p, None);
    assert_eq!(analysis.report.verdict, liannu::Verdict::Pass);
    let rows = findings("SELECT * FROM users WHERE phone = '13812345678'");
    assert!(
        rows.iter().any(|(rule, level, category)| rule == "CNT.006"
            && *level == AdvisoryLevel::Warning
            && category == "phone"),
        "{rows:?}"
    );
}

#[test]
fn id_card_valid_reported_bank_luhn_invalid_not_reported() {
    // Scenario: 身份证号与银行卡号要过校验位
    let rows = findings("SELECT '110101199003077758' AS id, '4111111111111112' AS card FROM t");
    assert!(
        rows.iter()
            .any(|(rule, _, category)| rule == "CNT.007" && category == "id_card"),
        "身份证（日期与校验位通过）应报: {rows:?}"
    );
    assert!(
        !rows.iter().any(|(_, _, category)| category == "bank_card"),
        "银行卡校验位不对不报: {rows:?}"
    );
}

#[test]
fn wrong_prefix_11_digits_not_reported() {
    // Scenario: 号段不对的 11 位数字不报
    let rows = findings("SELECT * FROM t WHERE x = '12345678901'");
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn email_scenario_reports_hint() {
    // Scenario: 邮箱——类别 email，级别提示
    let rows = findings("SELECT * FROM users WHERE email = 'a@example.com'");
    assert!(
        rows.iter().any(|(rule, level, category)| rule == "CNT.009"
            && *level == AdvisoryLevel::Hint
            && category == "email"),
        "{rows:?}"
    );
}

#[test]
fn bank_card_luhn_valid_reported() {
    // 银行卡正例：Luhn 通过的 16 位卡号报警告（规格场景的镜像面）
    let rows = findings("SELECT '4111111111111111' AS card FROM t");
    assert!(
        rows.iter().any(|(rule, level, category)| rule == "CNT.008"
            && *level == AdvisoryLevel::Warning
            && category == "bank_card"),
        "{rows:?}"
    );
}

#[test]
fn id_card_with_x_checksum_reported_as_id_card() {
    // GB 11643 余 2 的合法身份证以 X 收尾——不得漏报，也不得被 17 位前缀
    // 的巧合 Luhn 误报成银行卡
    let rows = findings("SELECT '11010119900307002X' AS id FROM t");
    assert!(
        rows.iter()
            .any(|(rule, _, category)| rule == "CNT.007" && category == "id_card"),
        "X 校验位的合法身份证应报: {rows:?}"
    );
    assert!(
        !rows.iter().any(|(_, _, category)| category == "bank_card"),
        "不得误报银行卡: {rows:?}"
    );
}
