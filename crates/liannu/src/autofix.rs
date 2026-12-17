//! autofix（021）：修法的分组应用引擎。纯计算、零 IO——文件读写只在 CLI
//! 边界（`liannu fix`）。规格 `autofix` 七条 requirement 在这里落地：
//! 默认只应用安全修法（unsafe 只出现在报告并需显式开启）、重叠整组放弃、
//! 应用后复检回滚、修正一次到位、修正不改变安全结论（安全修法下判定报告
//! 逐字节相同）。
//!
//! 位置口径：`FixDetail` 的字节偏移在 engine 侧由字符表换算（坑册 #27/#37），
//! 本模块只做区间代数——不回读原文定位、不做字符串搜索。

use crate::advisory::{FixCategory, FixDetail};
use crate::engine::Engine;
use crate::policy::Policy;
use serde::Serialize;

/// 已应用的修正。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppliedFix {
    pub statement: usize,
    pub rule: String,
    pub start_byte: u64,
    pub end_byte: u64,
    pub replacement: String,
    pub safety: FixCategory,
}

/// 整语句回滚（复检不过或区间非法）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RolledBack {
    pub statement: usize,
    pub rules: Vec<String>,
    pub reason: String,
}

/// 整语句放弃（重叠：同语句区间交叉时一组都不应用）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Abandoned {
    pub statement: usize,
    pub rules: Vec<String>,
    pub reason: String,
}

/// 未开启的不安全修正（只在报告出现，标明需要 `--unsafe`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedUnsafe {
    pub statement: usize,
    pub rule: String,
}

/// 应用结果。`text` 是修正后的完整文本；未发生修正时与输入逐字节相同。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FixOutcome {
    pub text: String,
    pub changed: bool,
    pub applied: Vec<AppliedFix>,
    pub rolled_back: Vec<RolledBack>,
    pub abandoned: Vec<Abandoned>,
    pub skipped_unsafe: Vec<SkippedUnsafe>,
}

impl FixOutcome {
    /// 确定性序列化（字段顺序=声明顺序；结构与报告契约同口径，无映射无浮点）。
    pub fn to_canonical_json(&self) -> String {
        serde_json::to_string(self).expect("fix outcome serialization cannot fail")
    }
}

/// 应用一份分析里携带的修法。
///
/// 流程：按语句分组 → 重叠整组放弃 → 安全过滤（`include_unsafe` 才应用
/// unsafe 类）→ 区间代数重建文本 → 复检（解析成功、被修规则不再命中、
/// 安全修法下判定报告逐字节相同 / 涉及不安全修法时 verdict 与问题清单
/// 相同）→ 不过则整语句回滚并重试，直到通过或全部回滚。
pub fn apply_fixes(
    engine: &Engine,
    policy: &Policy,
    sql: &str,
    include_unsafe: bool,
) -> FixOutcome {
    let before = engine.analyze(sql, policy, None);
    // 逐字节比较对象是「判定报告」（verdict + 问题清单；规格原文），不是
    // 含审核段的整个 Analysis——被修规则在修后不再命中，审核段本来就会变。
    let before_json = before.report.to_canonical_json();

    // 候选分组：fix 只在审核问题项上；同语句按起点排序。
    let mut skipped_unsafe = Vec::new();
    let mut groups: Vec<FixGroup> = Vec::new();
    for advisory in &before.advisory.advisories {
        let Some(fix) = &advisory.fix else {
            continue;
        };
        if fix.safety == FixCategory::Unsafe && !include_unsafe {
            skipped_unsafe.push(SkippedUnsafe {
                statement: advisory.statement,
                rule: advisory.rule.to_string(),
            });
            continue;
        }
        let group = match groups.last_mut() {
            Some(g) if g.statement == advisory.statement => g,
            _ => {
                groups.push(FixGroup {
                    statement: advisory.statement,
                    fixes: Vec::new(),
                    rules: std::collections::BTreeSet::new(),
                });
                groups.last_mut().expect("just pushed")
            }
        };
        group.fixes.push(fix.clone());
        group.rules.insert(advisory.rule.to_string());
    }

    // 区间合法性 + 重叠检测（组内起点有序后两两相接不交叉）。
    let mut abandoned = Vec::new();
    let mut applicable: Vec<FixGroup> = Vec::new();
    for mut group in groups {
        group.fixes.sort_by_key(|f| (f.start_byte, f.end_byte));
        let invalid = group.fixes.iter().any(|f| !valid_range(sql, f));
        if invalid || overlap(&group.fixes) {
            abandoned.push(Abandoned {
                statement: group.statement,
                rules: group.rules.into_iter().collect(),
                reason: if overlap(&group.fixes) {
                    "overlapping fix ranges".to_string()
                } else {
                    "fix range outside the statement text".to_string()
                },
            });
        } else {
            applicable.push(group);
        }
    }

    // 逐迭代重建文本并复检：通过即收工；不过则按语句序号降序回滚一组。
    let mut remaining = applicable;
    let mut rolled_back = Vec::new();
    let mut text: String;
    let mut applied_out = Vec::new();
    loop {
        text = rebuild(sql, &remaining);
        let after = engine.analyze(&text, policy, None);
        if recheck_ok(&before, &before_json, &after, &remaining) {
            applied_out = remaining
                .iter()
                .flat_map(|g| {
                    g.fixes.iter().map(move |f| AppliedFix {
                        statement: g.statement,
                        rule: g.rules.iter().cloned().collect::<Vec<_>>().join("+"),
                        start_byte: f.start_byte,
                        end_byte: f.end_byte,
                        replacement: f.replacement.clone(),
                        safety: f.safety,
                    })
                })
                .collect();
            break;
        }
        let Some(victim) = victim_group(&after, &remaining) else {
            // 复检仍不过且无法归因：全量回滚（fail-closed）。
            rolled_back.push(RolledBack {
                statement: usize::MAX,
                rules: vec!["*".to_string()],
                reason: "re-check still failing; rolled back all fixes".to_string(),
            });
            remaining.clear();
            text = sql.to_string();
            break;
        };
        let group = remaining.remove(victim);
        rolled_back.push(RolledBack {
            statement: group.statement,
            rules: group.rules.into_iter().collect(),
            reason: "re-check failed after applying fixes".to_string(),
        });
        if remaining.is_empty() {
            text = sql.to_string();
            break;
        }
    }

    let changed = text != sql;
    FixOutcome {
        text,
        changed,
        applied: applied_out,
        rolled_back,
        abandoned,
        skipped_unsafe,
    }
}

/// 一个语句的修正组（fixes 按起点排序）。
struct FixGroup {
    statement: usize,
    fixes: Vec<FixDetail>,
    rules: std::collections::BTreeSet<String>,
}

/// 字节区间合法：在文本范围内且落在 UTF-8 字符边界上。
fn valid_range(sql: &str, f: &FixDetail) -> bool {
    let start = f.start_byte as usize;
    let end = f.end_byte as usize;
    end <= sql.len() && start <= end && sql.is_char_boundary(start) && sql.is_char_boundary(end)
}

/// 区间交叉检测：起点有序后，后一区间起点落在前一区间内部即交叉。
fn overlap(fixes: &[FixDetail]) -> bool {
    fixes.windows(2).any(|w| w[1].start_byte < w[0].end_byte)
}

/// 从原文按剩余分组重建文本（区间互不交叉；从后往前拼接保持偏移有效）。
fn rebuild(sql: &str, groups: &[FixGroup]) -> String {
    let mut spans: Vec<(usize, usize, &str)> = groups
        .iter()
        .flat_map(|g| {
            g.fixes.iter().map(move |f| {
                (
                    f.start_byte as usize,
                    f.end_byte as usize,
                    f.replacement.as_str(),
                )
            })
        })
        .collect();
    spans.sort_unstable();
    let mut out = String::with_capacity(sql.len());
    let mut cursor = 0usize;
    for (start, end, replacement) in spans {
        if start < cursor {
            continue;
        }
        out.push_str(&sql[cursor..start]);
        out.push_str(replacement);
        cursor = end;
    }
    out.push_str(&sql[cursor..]);
    out
}

/// 复检：解析成功、被修规则不再命中、安全结论不变。
/// 只涉及安全修法时要求判定报告逐字节相同（文本等长，位置不漂移）；
/// 涉及不安全修法时要求 verdict 与问题清单（code 多重集）相同。
fn recheck_ok(
    before: &crate::Analysis,
    before_report_json: &str,
    after: &crate::Analysis,
    groups: &[FixGroup],
) -> bool {
    // 被修正的规则不得再命中（同语句位置）。
    for g in groups {
        let rules: Vec<&str> = g.rules.iter().map(|s| s.as_str()).collect();
        if after
            .advisory
            .advisories
            .iter()
            .any(|a| a.statement == g.statement && rules.contains(&a.rule))
        {
            return false;
        }
    }
    let all_safe = groups
        .iter()
        .all(|g| g.fixes.iter().all(|f| f.safety == FixCategory::Safe));
    if all_safe {
        // 判定报告逐字节相同（spec：修正前后判定一致）。
        return after.report.to_canonical_json() == before_report_json;
    }
    // verdict 与问题清单相同（问题清单以 code 多重集计；位置允许漂移）。
    let codes = |a: &crate::Analysis| {
        let mut v: Vec<String> = a
            .report
            .findings
            .iter()
            .map(|f| format!("{:?}", f.code))
            .collect();
        v.sort();
        v
    };
    after.report.verdict == before.report.verdict && codes(after) == codes(before)
}

/// 归因回滚对象：被修规则仍命中的语句优先；否则语句序号最大的一组
/// （确定性：每次迭代固定回滚一组）。
fn victim_group(after: &crate::Analysis, groups: &[FixGroup]) -> Option<usize> {
    let mut ranked: Vec<(usize, usize)> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let rules: Vec<&str> = g.rules.iter().map(|s| s.as_str()).collect();
            let still_fires = after
                .advisory
                .advisories
                .iter()
                .any(|a| a.statement == g.statement && rules.contains(&a.rule));
            (usize::from(still_fires), i)
        })
        .collect();
    // 仍命中的排最前（优先回滚）；同分数按语句序号降序。
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0).then_with(|| {
            let stmt = |i: usize| groups[i].statement;
            stmt(b.1).cmp(&stmt(a.1))
        })
    });
    ranked.first().map(|(_, i)| *i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{Policy, PolicyDoc};

    fn pg_engine() -> Engine {
        Engine::new(crate::Dialect::Postgres, crate::EngineOptions::default())
            .expect("postgres engine")
    }

    fn pg_policy() -> Policy {
        Policy::new(PolicyDoc::default(), crate::Dialect::Postgres).expect("policy")
    }

    /// STY.013：安全修法默认应用，修后 STY.013 不再命中，判定报告逐字节一致。
    #[test]
    fn sty013_safe_fix_applies_and_verdict_is_byte_identical() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT(1) FROM orders";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert_eq!(outcome.text, "SELECT COUNT(*) FROM orders");
        assert!(outcome.changed);
        assert_eq!(outcome.applied.len(), 1);
        assert!(outcome.applied[0].rule.contains("STY.013"));
        assert!(outcome.rolled_back.is_empty() && outcome.abandoned.is_empty());
        // 幂等：对修正后文本再跑一遍，无任何可应用修正。
        let again = apply_fixes(&engine, &policy, &outcome.text, false);
        assert!(!again.changed);
        assert!(again.applied.is_empty());
    }

    /// SEM.005：默认（不带 unsafe）不应用，修正记录只在报告里。
    #[test]
    fn sem005_unsafe_fix_skipped_by_default() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t ORDER BY b";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert!(!outcome.changed);
        assert_eq!(outcome.text, sql);
        assert!(outcome.applied.is_empty());
        assert_eq!(outcome.skipped_unsafe.len(), 1);
        assert_eq!(outcome.skipped_unsafe[0].rule, "SEM.005");
    }

    /// SEM.005：显式开启后应用——去掉整段 ORDER BY；判定 verdict 与问题清单不变。
    #[test]
    fn sem005_unsafe_fix_applies_when_enabled() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t ORDER BY b";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert_eq!(outcome.text, "SELECT DISTINCT a FROM t");
        assert!(outcome.changed);
        let after = engine.analyze(&outcome.text, &policy, None);
        assert_eq!(after.report.verdict, before_verdict(&engine, &policy, sql));
    }

    fn before_verdict(engine: &Engine, policy: &Policy, sql: &str) -> crate::report::Verdict {
        engine.analyze(sql, policy, None).report.verdict
    }

    /// 修正不改变安全结论：安全修法前后判定报告逐字节相同（文本等长）。
    #[test]
    fn safe_fix_keeps_judgment_report_byte_identical() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT(1) FROM orders";
        let before = engine
            .analyze(sql, &policy, None)
            .report
            .to_canonical_json();
        let outcome = apply_fixes(&engine, &policy, sql, false);
        let after = engine
            .analyze(&outcome.text, &policy, None)
            .report
            .to_canonical_json();
        assert_eq!(before, after);
    }

    /// 重叠区间整组放弃（合成输入：同语句两条交叉区间）。
    #[test]
    fn overlapping_ranges_abandon_the_whole_group() {
        assert!(overlap(&[
            FixDetail {
                start_byte: 0,
                end_byte: 5,
                replacement: String::new(),
                safety: FixCategory::Safe,
            },
            FixDetail {
                start_byte: 3,
                end_byte: 8,
                replacement: String::new(),
                safety: FixCategory::Safe,
            },
        ]));
        assert!(!overlap(&[
            FixDetail {
                start_byte: 0,
                end_byte: 5,
                replacement: String::new(),
                safety: FixCategory::Safe,
            },
            FixDetail {
                start_byte: 5,
                end_byte: 8,
                replacement: String::new(),
                safety: FixCategory::Safe,
            },
        ]));
    }

    /// 多语句：只有带修法的语句被改，其余语句逐字节保留。
    #[test]
    fn multi_statement_fix_touches_only_flagged_statement() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT 1; SELECT COUNT(1) FROM orders; SELECT 2";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert_eq!(
            outcome.text,
            "SELECT 1; SELECT COUNT(*) FROM orders; SELECT 2"
        );
    }

    /// 空白与换行里的 COUNT(1)：模式匹配跨空白仍成立（偏移走字符表）。
    #[test]
    fn count_fix_survives_whitespace_and_newlines() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT\n  COUNT( 1 )\nFROM orders";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert_eq!(outcome.text, "SELECT\n  COUNT( * )\nFROM orders");
    }

    /// 字符串字面量里的形似文本不触发（tokenizer 排除）。
    #[test]
    fn string_literal_count_is_not_a_fix() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT 'COUNT(1)' FROM orders";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert!(!outcome.changed);
    }

    /// 回归（评审发现）：`COUNT (1)`——函数名与括号间有空白——同样是 STY.013
    /// 形态，修法不应漏给。
    #[test]
    fn count_fix_survives_space_between_function_and_paren() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT (1) FROM orders";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert_eq!(
            outcome.text, "SELECT COUNT (*) FROM orders",
            "带空格形态漏修"
        );
    }
}
