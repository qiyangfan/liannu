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

    // ── 变异测试补漏（夜批 2026-12-20）───────────────────────────────
    // T1-T6 覆盖分组守卫、valid_range 直测、防火墙回滚红线、交叉形态隔离、
    // 不安全组复检分支与确定性回滚次序。B 类等价变异（119:20 invalid‖overlap、
    // 229:18 相邻区间、279:51 稳定排序推导、294:38/53 弃组双规则）登记于
    // docs/mutation-baseline.md，不写测试。

    /// 多语句分组：每组修法的 statement 序号必须与所属语句一一对应。
    /// 守卫翻 `!=` 或右操作数归零会把两条修法并进同一组：applied 长度塌成 1
    /// 或 applied[1].statement 塌成 0。
    #[test]
    fn grouping_keeps_two_statements_in_two_groups() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT(1) FROM orders; SELECT COUNT(1) FROM items";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert!(outcome.changed);
        assert_eq!(
            outcome.text,
            "SELECT COUNT(*) FROM orders; SELECT COUNT(*) FROM items"
        );
        assert_eq!(outcome.applied.len(), 2, "两条语句各一组，不得并组");
        assert_eq!(outcome.applied[0].statement, 0);
        assert_eq!(outcome.applied[1].statement, 1);
        assert!(outcome.applied[0].rule.contains("STY.013"));
        assert!(outcome.applied[1].rule.contains("STY.013"));
        assert!(outcome.rolled_back.is_empty() && outcome.abandoned.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 字节区间合法性：在文本范围内、落在 UTF-8 字符边界上，四个条件缺一不可。
    /// 基准串 "a中befg"（字节 0='a'，1..4='中'，4..8 为 ASCII，总长 8）：
    /// 3 字节「中」使 mk(0,2) 与 mk(1,3) 同时为 false 且各杀不同 `&&`→`||` 位点。
    #[test]
    fn valid_range_accepts_only_in_bounds_char_boundary_spans() {
        fn mk(start: u64, end: u64) -> bool {
            valid_range(
                "a中befg",
                &FixDetail {
                    start_byte: start,
                    end_byte: end,
                    replacement: String::new(),
                    safety: FixCategory::Safe,
                },
            )
        }
        // 放行面。
        assert!(mk(7, 8), "end 恰为 EOF 字符边界");
        assert!(mk(5, 5), "空区间落在字符边界上合法");
        // 拒绝面：end 越界。
        assert!(!mk(0, 99), "end 超出文本长度");
        // 拒绝面：start>end（两端都是合法边界，唯一败因是次序）。
        assert!(!mk(7, 6), "start>end 且边界全成立");
        assert!(!mk(5, 3), "start>end 常规形态");
        // 拒绝面：端点落在「中」内部（字节 2、3 非字符边界）。
        assert!(!mk(1, 3), "end 落在多字节字符内部");
        assert!(!mk(0, 2), "end 落在多字节字符内部");
        assert!(!mk(2, 5), "start 落在多字节字符内部");
    }

    /// 修法删除防火墙发现（pg_sleep）时必须整语句回滚，不得静默应用。
    /// SEM.005 修法把 ORDER BY 整段删掉后 ForbiddenFunc 判定随之消失，
    /// 安全结论被修法改变 → 复检必须不过。
    #[test]
    fn unsafe_fix_that_removes_a_forbidden_func_finding_must_rollback() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t ORDER BY pg_sleep(1)";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert!(!outcome.changed, "复检不过，文本必须逐字节还原");
        assert_eq!(outcome.text, sql);
        assert!(outcome.applied.is_empty());
        assert_eq!(outcome.rolled_back.len(), 1);
        assert_eq!(outcome.rolled_back[0].statement, 0);
        assert_eq!(outcome.rolled_back[0].rules, vec!["SEM.005"]);
        assert_eq!(
            outcome.rolled_back[0].reason,
            "re-check failed after applying fixes"
        );
        assert!(outcome.abandoned.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 交叉形态（ORDER BY 内 COUNT(1)：SEM.005 整段区间罩住 STY.013 字面量
    /// 区间）整组放弃后，不得污染其余语句的复检。include_unsafe 必须传 true——
    /// false 时 SEM.005 修法先进 skipped_unsafe、根本不进组。
    #[test]
    fn abandoned_cross_form_does_not_poison_other_statement_recheck() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT(1) FROM orders; SELECT DISTINCT a FROM t ORDER BY COUNT(1)";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert!(outcome.changed);
        assert_eq!(
            outcome.text, "SELECT COUNT(*) FROM orders; SELECT DISTINCT a FROM t ORDER BY COUNT(1)",
            "只有 stmt0 被修，stmt1 原文逐字节保留"
        );
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(outcome.applied[0].statement, 0);
        assert!(outcome.applied[0].rule.contains("STY.013"));
        assert_eq!(outcome.abandoned.len(), 1);
        assert_eq!(outcome.abandoned[0].statement, 1);
        assert_eq!(outcome.abandoned[0].rules, vec!["SEM.005", "STY.013"]);
        assert_eq!(outcome.abandoned[0].reason, "overlapping fix ranges");
        assert!(outcome.rolled_back.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 不安全组复检走 verdict+问题清单口径：删 ORDER BY 引起的跨语句位置漂移
    /// 不算失败。翻 `!=` 后 all_safe 恒真 → 误走逐字节比较分支 → 假回滚。
    #[test]
    fn unsafe_group_recheck_uses_verdict_and_codes_branch() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t ORDER BY b; SELECT pg_sleep(1)";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert!(outcome.changed);
        assert_eq!(outcome.text, "SELECT DISTINCT a FROM t; SELECT pg_sleep(1)");
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(outcome.applied[0].statement, 0);
        assert_eq!(outcome.applied[0].rule, "SEM.005");
        assert!(
            outcome.rolled_back.is_empty(),
            "verdict 与问题清单均不变，复检应通过"
        );
        assert!(outcome.abandoned.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 复检失败时的归因回滚次序确定性：每次迭代按语句序号降序回滚一组。
    /// stmt0 安全（留下），stmt1/stmt2 各一个 pg_sleep 不安全修法（必回滚）。
    #[test]
    fn rollback_order_is_deterministic_by_statement_desc() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT COUNT(1) FROM orders; SELECT DISTINCT a FROM t ORDER BY pg_sleep(1); \
                   SELECT DISTINCT b FROM u ORDER BY pg_sleep(2)";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert!(outcome.changed);
        assert_eq!(
            outcome.text,
            "SELECT COUNT(*) FROM orders; SELECT DISTINCT a FROM t ORDER BY pg_sleep(1); \
             SELECT DISTINCT b FROM u ORDER BY pg_sleep(2)",
            "只有 stmt0 留下修正，两条 pg_sleep 语句逐字节还原"
        );
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(outcome.applied[0].statement, 0);
        assert!(outcome.applied[0].rule.contains("STY.013"));
        assert_eq!(outcome.rolled_back.len(), 2, "一次迭代回滚一组，恰两轮");
        assert_eq!(
            outcome.rolled_back[0].statement, 2,
            "首个被回滚的是语句序号最大的一组"
        );
        assert_eq!(outcome.rolled_back[1].statement, 1);
        assert_eq!(outcome.rolled_back[0].rules, vec!["SEM.005"]);
        assert_eq!(outcome.rolled_back[1].rules, vec!["SEM.005"]);
        assert_eq!(
            outcome.rolled_back[0].reason,
            "re-check failed after applying fixes"
        );
        assert!(outcome.abandoned.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 杀 crates/liannu/src/parse/fix_scan.rs:143:17: delete match arm Token::LParen in scan_sem005
    /// 杀 crates/liannu/src/parse/fix_scan.rs:143:46: replace += with *= in scan_sem005
    /// 杀 crates/liannu/src/parse/fix_scan.rs:144:46: replace -= with += in scan_sem005
    /// （143:46 -= 为疑似等价变异，见文件头「现场核对」第 1 条，两测试均不杀。）
    /// SEM.005 括号深度：子查询内 ORDER BY 不顶替根层——只有根层 ORDER 被整段丢弃。
    /// delete-LParen / *= 变异下深度恒 0 → 内层 ORDER 被选中 → 草稿把子查询截断 →
    /// 复检解析失败整组回滚；-=→+= 变异下根层深度 ≥1 → 永不选中 → 无修法。
    #[test]
    fn sem005_ignores_order_by_inside_parens() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t WHERE x IN (SELECT y FROM u ORDER BY y) ORDER BY b";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert_eq!(
            outcome.text, "SELECT DISTINCT a FROM t WHERE x IN (SELECT y FROM u ORDER BY y)",
            "只丢根层 ORDER BY b，子查询内 ORDER BY y 原样保留"
        );
        assert!(outcome.changed);
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(outcome.applied[0].rule, "SEM.005");
        assert!(outcome.rolled_back.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 杀 crates/liannu/src/parse/fix_scan.rs:144:46: replace -= with /= in scan_sem005
    /// 三层嵌套：/= 变异在第二个 ) 后深度已整除归零（3/2=1 → 1/2=0）→ 内层 ORDER
    /// BY x 被选中 → 草稿丢掉收尾括号 → 非法 SQL → 回滚。单层括号下 /= 不露破绽
    /// （1/2==0 恰归零），必须嵌套到第三层才杀。
    #[test]
    fn sem005_survives_triple_nested_subqueries() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql =
        "SELECT DISTINCT a FROM (SELECT 1 FROM (SELECT 2 FROM (SELECT 3 FROM t) p) q ORDER BY x) s ORDER BY b";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert_eq!(
        outcome.text,
        "SELECT DISTINCT a FROM (SELECT 1 FROM (SELECT 2 FROM (SELECT 3 FROM t) p) q ORDER BY x) s",
        "只丢根层 ORDER BY b，内层 ORDER BY x 原样保留"
    );
        assert!(outcome.changed);
        assert!(outcome.rolled_back.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 杀 crates/liannu/src/parse/fix_scan.rs:146:24: replace match guard
    ///   w.quote_style.is_none() && w.value.eq_ignore_ascii_case("order")
    ///   && slice_depth == 0 with true in scan_sem005
    /// 杀 crates/liannu/src/parse/fix_scan.rs:147:25: replace && with || in scan_sem005
    /// 根层 ORDER 识别：GROUP BY 的 GROUP 词不得顶替 ORDER（guard 失效变异把草稿
    /// 起点错到 FROM 之后 → 非法 SQL → 回滚）。
    #[test]
    fn sem005_root_order_found_after_group_by() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT DISTINCT a FROM t GROUP BY a ORDER BY b";
        let outcome = apply_fixes(&engine, &policy, sql, true);
        assert_eq!(outcome.text, "SELECT DISTINCT a FROM t GROUP BY a");
        assert!(outcome.changed);
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(outcome.applied[0].rule, "SEM.005");
        assert!(outcome.rolled_back.is_empty());
        assert!(outcome.skipped_unsafe.is_empty());
    }

    /// 杀 crates/liannu/src/parse/fix_scan.rs:29:13: delete match arm Token::RParen in statement_slices
    /// 杀 crates/liannu/src/parse/fix_scan.rs:29:36: replace -= with += in statement_slices
    /// 语句切分：括号必须归零后 ; 才切分。现有用例 `SELECT 1; SELECT COUNT(1) …`
    /// 语句内无括号故漏。变异下第一条语句的括号深度残留 ≥1 → ; 不切分 → COUNT(1)
    /// 的修法 statement 序号错落 0。
    #[test]
    fn sty013_statement_index_survives_paren_before_semicolon() {
        let engine = pg_engine();
        let policy = pg_policy();
        let sql = "SELECT f(1); SELECT COUNT(1) FROM orders";
        let outcome = apply_fixes(&engine, &policy, sql, false);
        assert_eq!(outcome.text, "SELECT f(1); SELECT COUNT(*) FROM orders");
        assert_eq!(outcome.applied.len(), 1);
        assert_eq!(
            outcome.applied[0].statement, 1,
            "括号归零后 ; 才切分：COUNT 属第二条语句"
        );
        assert!(outcome.applied[0].rule.contains("STY.013"));
        assert!(outcome.rolled_back.is_empty());
    }
}
