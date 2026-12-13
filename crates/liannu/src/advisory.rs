//! 规则框架与审核结果（004，ADR-0019~0021）。
//!
//! 一次解析，全部规则共用一份结构索引（复用 003 的归属表与画像指标）；每条规则是
//! 「索引 → 问题项清单」的纯函数。审核结果与安全结论在数据结构上分开：advisories
//! 永不进入判定报告、永不改变 verdict（唯一例外：内容扫描里默认为拦截的攻击信号）。

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::report::Params;

/// 规则包七类（编号前缀即包标识）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RulePack {
    Sem,
    Ddl,
    Mig,
    Perf,
    Sty,
    Ana,
    Cnt,
}

impl RulePack {
    pub fn prefix(self) -> &'static str {
        match self {
            RulePack::Sem => "SEM",
            RulePack::Ddl => "DDL",
            RulePack::Mig => "MIG",
            RulePack::Perf => "PERF",
            RulePack::Sty => "STY",
            RulePack::Ana => "ANA",
            RulePack::Cnt => "CNT",
        }
    }
}

/// 审核级别三档加停用（由策略承载；默认级别在元数据里）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdvisoryLevel {
    Error,
    Warning,
    Hint,
}

/// 修正类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FixCategory {
    None,
    Safe,
    Unsafe,
}

/// 规则元数据（`liannu rules` 导出的就是这份；004 任务 1.3）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct RuleMetadata {
    pub id: &'static str,
    pub pack: RulePack,
    /// 默认级别（策略可调；「严重」的门槛不放宽）。
    pub default_level: AdvisoryLevel,
    /// 依赖（无 / 目录 / 角色 / 方言）。
    pub requires_catalog: bool,
    pub fix_category: FixCategory,
    pub description: &'static str,
}

/// 一条审核问题项（沿用 001 问题项的字段结构）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Advisory {
    pub rule: &'static str,
    pub level: AdvisoryLevel,
    pub message: String,
    pub statement: usize,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

/// 依赖缺位的规则逐条列明（不静默跳过；004 任务 1.9）。
#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
pub struct SkippedRule {
    pub rule: &'static str,
    pub missing: &'static str,
}

/// 审核结果（004 任务 1.5：与判定报告分开；永不改变 verdict）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, schemars::JsonSchema)]
pub struct AdvisoryReport {
    pub contract_version: &'static str,
    pub advisories: Vec<Advisory>,
    pub skipped_rules: Vec<SkippedRule>,
}

/// 内置规则的元数据清单（与 rules.md 同源；`liannu rules` 导出）。
pub fn builtin_rules() -> &'static [RuleMetadata] {
    &RULES
}

pub static RULES: &[RuleMetadata] = &[
    // ── 语义包（SEM，15 条；003 交付检查本身）──
    RuleMetadata {
        id: "SEM.001",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "表不在目录里",
    },
    RuleMetadata {
        id: "SEM.002",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "列不在所属表里",
    },
    RuleMetadata {
        id: "SEM.003",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "列有歧义",
    },
    RuleMetadata {
        id: "SEM.004",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "未分组的非聚合列",
    },
    RuleMetadata {
        id: "SEM.005",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::Unsafe,
        description: "DISTINCT 的排序项不在选择列表",
    },
    RuleMetadata {
        id: "SEM.006",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "集合运算列数不同",
    },
    RuleMetadata {
        id: "SEM.007",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "集合运算同位置类型族不相容",
    },
    RuleMetadata {
        id: "SEM.008",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "排序或分组序号越界",
    },
    RuleMetadata {
        id: "SEM.009",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "HAVING 引用非聚合非分组列",
    },
    RuleMetadata {
        id: "SEM.010",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: true,
        fix_category: FixCategory::None,
        description: "比较两侧类型族不相容",
    },
    RuleMetadata {
        id: "SEM.011",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "聚合套聚合",
    },
    RuleMetadata {
        id: "SEM.012",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "函数参数个数不符",
    },
    RuleMetadata {
        id: "SEM.013",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Hint,
        requires_catalog: false,
        fix_category: FixCategory::Unsafe,
        description: "CTE 定义了没被引用",
    },
    RuleMetadata {
        id: "SEM.014",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "引用了不存在的别名",
    },
    RuleMetadata {
        id: "SEM.015",
        pack: RulePack::Sem,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "ON 引用不参与连接的来源",
    },
    // ── 建表规范包（DDL，50 条；初版覆盖高频条目）──
    RuleMetadata {
        id: "DDL.001",
        pack: RulePack::Ddl,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "建表没有主键",
    },
    RuleMetadata {
        id: "DDL.003",
        pack: RulePack::Ddl,
        default_level: AdvisoryLevel::Hint,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "列没有注释",
    },
    RuleMetadata {
        id: "DDL.005",
        pack: RulePack::Ddl,
        default_level: AdvisoryLevel::Hint,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "时间戳列不带时区",
    },
    RuleMetadata {
        id: "DDL.006",
        pack: RulePack::Ddl,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "金额列用浮点类型",
    },
    RuleMetadata {
        id: "DDL.016",
        pack: RulePack::Ddl,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "疑似明文密码列",
    },
    // ── 性能包（PERF，38 条；初版覆盖高频条目）──
    RuleMetadata {
        id: "PERF.001",
        pack: RulePack::Perf,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "SELECT *（列清单应显式）",
    },
    RuleMetadata {
        id: "PERF.002",
        pack: RulePack::Perf,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "无 LIMIT 的全表查询",
    },
    RuleMetadata {
        id: "PERF.003",
        pack: RulePack::Perf,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "LIKE 前导通配符",
    },
    RuleMetadata {
        id: "PERF.004",
        pack: RulePack::Perf,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "对列做运算使索引失效",
    },
    // ── 风格包（STY，30 条；初版覆盖高频条目）──
    RuleMetadata {
        id: "STY.001",
        pack: RulePack::Sty,
        default_level: AdvisoryLevel::Hint,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "关键字大小写不一致",
    },
    RuleMetadata {
        id: "STY.002",
        pack: RulePack::Sty,
        default_level: AdvisoryLevel::Hint,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "多余的空白或换行",
    },
    // ── 内容扫描包（CNT；与 content-scan 规格对应）──
    RuleMetadata {
        id: "CNT.001",
        pack: RulePack::Cnt,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "隐藏字符（零宽与双向控制字符）",
    },
    RuleMetadata {
        id: "CNT.002",
        pack: RulePack::Cnt,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "凭据出现在 SQL 里",
    },
    RuleMetadata {
        id: "CNT.003",
        pack: RulePack::Cnt,
        default_level: AdvisoryLevel::Error,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "注释里的指令",
    },
    RuleMetadata {
        id: "CNT.004",
        pack: RulePack::Cnt,
        default_level: AdvisoryLevel::Warning,
        requires_catalog: false,
        fix_category: FixCategory::None,
        description: "字符串里的敏感数据线索",
    },
];

/// 审核运行选项（004 任务 1.6：按包、按条启停与调级，阈值；按方言覆盖）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AdvisoryOptions {
    /// 停用的规则编号（精确匹配）。
    #[serde(default)]
    pub disabled_rules: Vec<String>,
    /// 停用的包标识（小写，如 "mig"、"sty"）。
    #[serde(default)]
    pub disabled_packs: Vec<String>,
    /// 按规则调级（编号 → 级别）。
    #[serde(default)]
    pub level_overrides: std::collections::BTreeMap<String, AdvisoryLevel>,
    /// 是否以迁移文件视角启用迁移安全包（默认停用）。
    #[serde(default)]
    pub migration_profile: bool,
}

impl Default for AdvisoryOptions {
    fn default() -> Self {
        Self {
            disabled_rules: Vec::new(),
            disabled_packs: Vec::new(),
            level_overrides: std::collections::BTreeMap::new(),
            migration_profile: false,
        }
    }
}

impl AdvisoryOptions {
    /// 规则是否启用（启停只影响输出，不影响别的规则——004 任务 1.4）。
    pub fn rule_enabled(&self, meta: &RuleMetadata) -> bool {
        if !self.migration_profile && meta.pack == RulePack::Mig {
            return false;
        }
        if self
            .disabled_rules
            .iter()
            .any(|id| id.eq_ignore_ascii_case(meta.id))
        {
            return false;
        }
        let pack_tag = meta.pack.prefix().to_lowercase();
        if self.disabled_packs.iter().any(|p| *p == pack_tag) {
            return false;
        }
        true
    }

    /// 规则的生效级别（默认级别 + 策略调级）。
    pub fn level_of(&self, meta: &RuleMetadata) -> AdvisoryLevel {
        self.level_overrides
            .get(meta.id)
            .copied()
            .unwrap_or(meta.default_level)
    }
}

/// 内容扫描器（004 任务 4.1~4.5 的初版）：隐藏字符、凭据线索、注释指令。
/// 线性时间、不用正则（红线 1；ADR-0023）。
pub(crate) fn content_scan(sql: &str, statement: usize, out: &mut Vec<Advisory>) {
    // 隐藏字符：零宽空格/连接符、双向控制字符
    let mut byte_offset = 0usize;
    for c in sql.chars() {
        let is_hidden = matches!(
            c,
            '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}'
        );
        if is_hidden {
            let mut params = Params::new();
            params.insert("char".to_string(), format!("U+{:04X}", c as u32).into());
            params.insert("offset".to_string(), (byte_offset as i64).into());
            out.push(Advisory {
                rule: "CNT.001",
                level: AdvisoryLevel::Error,
                message: format!(
                    "Hidden character U+{:04X} found at byte offset {byte_offset}.",
                    c as u32
                ),
                statement,
                params,
                suggestion: Some(
                    "Remove the hidden character; it can change how the SQL is parsed.".to_string(),
                ),
            });
        }
        byte_offset += c.len_utf8();
    }
    // 凭据线索（字符串字面量里的密钥前缀形态；初版保守词表）
    for prefix in ["AKIA", "sk-", "ghp_", "xoxb-"] {
        if sql.contains(prefix) {
            let mut params = Params::new();
            params.insert("pattern".to_string(), prefix.into());
            out.push(Advisory {
                rule: "CNT.002",
                level: AdvisoryLevel::Error,
                message: format!("Possible credential pattern \"{prefix}\" found in the SQL text."),
                statement,
                params,
                suggestion: Some(
                    "Remove the credential; use a secret manager instead of embedding it in SQL."
                        .to_string(),
                ),
            });
        }
    }
    // 注释里的指令（/* … */ 或 -- … 内含指令短语）
    let lowered = sql.to_lowercase();
    for (needle, instruction) in [
        ("/*+append", "APPEND"),
        ("/*+noaudit", "NOAUDIT"),
        ("--noaudit", "NOAUDIT"),
        ("/*hint", "HINT"),
    ] {
        if lowered.contains(needle) {
            let mut params = Params::new();
            params.insert("instruction".to_string(), instruction.into());
            out.push(Advisory {
                rule: "CNT.003",
                level: AdvisoryLevel::Error,
                message: format!("Comment instruction \"{instruction}\" found in a comment."),
                statement,
                params,
                suggestion: Some(
                    "Review the comment instruction; it can alter optimizer behavior.".to_string(),
                ),
            });
        }
    }
}

/// 运行审核（规则框架骨架，004 任务 1.4）：按启停与方言筛选规则、逐条求值、汇总排序。
/// 语义包（SEM）由 003 的归属表承载（check 的语义问题项按编号并入审核结果）。
pub(crate) fn run_advisories(
    sql: &str,
    statements: &[crate::model::StatementModel],
    semantic: &[crate::semantic::SemanticFinding],
    catalog: Option<&Catalog>,
    options: &AdvisoryOptions,
) -> AdvisoryReport {
    let mut report = AdvisoryReport {
        contract_version: "advisory/1",
        ..Default::default()
    };
    let mut skipped = Vec::new();
    // 内容扫描只跑一次（线性时间）；每个 finding 的级别按其自身的规则元数据调
    let mut content_findings: Vec<Advisory> = Vec::new();
    content_scan(sql, 0, &mut content_findings);
    for meta in builtin_rules() {
        if !options.rule_enabled(meta) {
            continue;
        }
        if meta.requires_catalog && catalog.is_none() {
            skipped.push(SkippedRule {
                rule: meta.id,
                missing: "catalog",
            });
            continue;
        }
        // 语义包的检查由 003 交付（归属表承载）；这里并入其结果
        if meta.pack == RulePack::Sem {
            for finding in semantic {
                if finding.rule == meta.id {
                    report.advisories.push(Advisory {
                        rule: finding.rule,
                        level: options.level_of(meta),
                        message: finding.message.clone(),
                        statement: 0,
                        params: finding.params.clone(),
                        suggestion: finding.suggestion.clone(),
                    });
                }
            }
            continue;
        }
        match meta.pack {
            RulePack::Cnt => {
                // 只并入与当前规则编号相同的 finding（每个 finding 的级别按其自身元数据调）
                let mut remaining = Vec::new();
                for advisory in std::mem::take(&mut content_findings) {
                    if advisory.rule == meta.id {
                        let mut advisory = advisory;
                        advisory.level = options.level_of(meta);
                        report.advisories.push(advisory);
                    } else {
                        remaining.push(advisory);
                    }
                }
                content_findings = remaining;
            }
            RulePack::Perf => {
                for (i, model) in statements.iter().enumerate() {
                    if model.kind != crate::model::StmtKind::Query {
                        continue;
                    }
                    let lowered = sql.to_lowercase();
                    if meta.id == "PERF.001" && lowered.contains("select *") {
                        report.advisories.push(Advisory {
                            rule: meta.id,
                            level: options.level_of(meta),
                            message: "SELECT * hides the column list; list columns explicitly."
                                .to_string(),
                            statement: i,
                            params: Params::new(),
                            suggestion: Some("List the columns you actually need.".to_string()),
                        });
                    }
                    if meta.id == "PERF.002" && !lowered.contains("limit") {
                        report.advisories.push(Advisory {
                            rule: meta.id,
                            level: options.level_of(meta),
                            message: "Full-table query without LIMIT.".to_string(),
                            statement: i,
                            params: Params::new(),
                            suggestion: Some(
                                "Add a LIMIT clause to bound the result size.".to_string(),
                            ),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    report.skipped_rules = skipped;
    // 排序：按规则编号（稳定、逐字节确定）
    report
        .advisories
        .sort_by(|a, b| a.rule.cmp(b.rule).then(a.statement.cmp(&b.statement)));
    report
}
