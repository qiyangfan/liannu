//! 引擎门面：构造与 check / guard 两个方法，把各层串成管线（code-design 3.1 / 3.4）。

use sqlparser::ast::{SetExpr, Statement};

use crate::catalog::Catalog;
use crate::columns;
use crate::dialect::{Dialect, Evidence, Tier};
use crate::error::{EngineError, GuardError, InputError};
use crate::model::StatementModel;
use crate::parse;
use crate::parse::gate::{parse_gate, Limits, Parsed};
use crate::parse::render;
use crate::policy::Policy;
use crate::report::{
    Code, Finding, Guarded, Params, Report, RowFilter, Span, StatementInfo, TableRef,
};
use crate::rules;
use crate::scope::{self, Qualifier, ScopeReason};

/// 引擎选项：上限。002 起十四种方言全部默认可用（实验档开关已取消，ADR-0010）。
#[derive(Debug, Clone)]
pub struct EngineOptions {
    /// 语法树深度上限（预扫描与语法树两层共用；默认 32）。
    pub max_depth: u32,
    /// 输入字节长度上限（默认 64 KiB）。
    pub max_length: usize,
}

impl EngineOptions {
    /// 输入字节长度的默认契约值：入口的文件/stdin 有界读取与引擎判定共用
    /// 同一来源（超限输入的对外输出不变，只省掉注定被拒的读取内存）。
    pub const DEFAULT_MAX_LENGTH: usize = 64 * 1024;
}

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_length: Self::DEFAULT_MAX_LENGTH,
        }
    }
}

/// 引擎：构造后不变（判定确定性，红线 3）。
pub struct Engine {
    dialect: Dialect,
    /// 002 起十四种方言一律 certified（tier 字段按弃用政策保留）。
    tier: Tier,
    evidence: Evidence,
    limits: Limits,
}

struct ResolutionStage {
    section: Option<crate::resolve::ResolvedSection>,
    catalog_digest: Option<String>,
}

impl Engine {
    /// 引擎方言（默认策略清单与函数登记表按方言取用）。
    pub fn dialect(&self) -> Dialect {
        self.dialect
    }

    /// 构造：方言校验、实验档显式开启、上限校验（深度上限小于 1、长度上限为 0
    /// 均为输入错误；最大整数合法）。
    pub fn new(dialect: Dialect, options: EngineOptions) -> Result<Engine, InputError> {
        let _pack = dialect.pack();
        if options.max_depth < 1 {
            return Err(InputError::new(
                "max_depth must be at least 1 (the maximum integer is legal)",
            ));
        }
        if options.max_length == 0 {
            return Err(InputError::new(
                "max_length must be a positive number of bytes",
            ));
        }
        Ok(Engine {
            dialect,
            tier: Tier::Certified,
            evidence: dialect.evidence(),
            limits: Limits {
                max_length: options.max_length,
                max_depth: options.max_depth,
            },
        })
    }

    /// 判定：SQL 文本能引起的一切结果都在 `Report` 里，不返回 `Result`。
    /// SQL 结构指纹（019 workload）：`liannu-fingerprint/1` 哈希；解析失败或
    /// 超限返回 None（不抛异常——调用方按缺失处理）。供工作负载分析注入使用。
    pub fn sql_fingerprint(&self, dialect: Dialect, sql: &str) -> Option<String> {
        let limits = crate::parse::gate::Limits {
            max_length: self.limits.max_length,
            max_depth: self.limits.max_depth,
        };
        let parsed = crate::parse::gate::parse_gate(sql, dialect, &limits);
        if !parsed.findings.is_empty() {
            return None;
        }
        if parsed.statements.is_empty() {
            return None;
        }
        // 指纹只需要语句和方言，不读取目录策略（023 D3）。
        let profile = crate::profile::profile(
            &parsed.statements,
            dialect.pack().identifier_matching.table_mode(),
        );
        Some(profile.fingerprint.hash)
    }

    pub fn check(&self, sql: &str, policy: &Policy) -> Report {
        self.check_with_catalog(sql, policy, None)
    }

    /// 判定（带可选目录）：目录是第二个输入；不带目录时与 `check` 逐字节相同。
    pub fn check_with_catalog(
        &self,
        sql: &str,
        policy: &Policy,
        catalog: Option<&Catalog>,
    ) -> Report {
        let parsed = parse_gate(sql, self.dialect, &self.limits);
        let findings = self.run_rules(&parsed, policy);
        self.build_report_with_extras(sql, &parsed, findings, catalog)
    }

    /// 带行级过滤放行：只有「可执行」与「拒绝」两种结果（ADR-0005）。
    /// 拒绝的结果里没有 SQL 文本；「没过滤却拿到可执行 SQL」在类型上不存在。
    /// 调用通道的错误区分两类（code-design 3.5）：调用方给错参数走 `Input`，
    /// 引擎自身不变量被破坏（产物自检失败）走 `Engine`。
    pub fn guard(
        &self,
        sql: &str,
        policy: &Policy,
        filter: &RowFilter,
    ) -> Result<Guarded, GuardError> {
        self.guard_with_catalog(sql, policy, filter, None)
    }

    /// 限额发现（006 任务 4.4）：复杂度评分与 IN 列表长度，不改写查询，
    /// 超限即拦截。只算指标不算指纹（guard 预算 3× 判定）。
    fn limit_findings(&self, parsed: &Parsed, policy: &Policy) -> Vec<Finding> {
        let mut findings = Vec::new();
        if policy.max_complexity().is_none() && policy.max_in_values().is_none() {
            return findings;
        }
        let (score, in_len) = crate::profile::complexity_metrics(
            &parsed.statements,
            self.dialect.pack().identifier_matching.table_mode(),
        );
        if let Some(limit) = policy.max_complexity() {
            if score > limit {
                let mut params = Params::new();
                params.insert("reason".to_string(), "COMPLEXITY".into());
                params.insert("score".to_string(), score.into());
                params.insert("limit".to_string(), limit.into());
                findings.push(Finding::new(Code::LimitNotEnforced, 0, params));
            }
        }
        if let Some(limit) = policy.max_in_values() {
            if in_len > limit {
                let mut params = Params::new();
                params.insert("reason".to_string(), "IN_LIST".into());
                params.insert("score".to_string(), in_len.into());
                params.insert("limit".to_string(), limit.into());
                findings.push(Finding::new(Code::LimitNotEnforced, 0, params));
            }
        }
        findings
    }

    /// 列级检查（006）：目录强制 + 动作匹配，产出改写目标。返回 Err=拒绝发现。
    fn column_targets_for(
        &self,
        parsed: &Parsed,
        policy: &Policy,
        catalog: &Catalog,
    ) -> Result<(Option<crate::columns::ColumnTargets>, columns::StarRef), Vec<Finding>> {
        let resolution = self.resolve_stage(parsed, Some(catalog));
        let empty = crate::resolve::ResolvedSection::default();
        let section = resolution.section.as_ref().unwrap_or(&empty);
        let projection =
            parse::columns::projection_ref_spans(parsed.statements.first().map(|(s, _)| s));
        let alias = parsed
            .statements
            .first()
            .and_then(|(s, _)| render::main_table_alias(s));
        let alias_text = alias.as_ref().map(|a| a.value.clone());
        let main_ref = main_table_ref(parsed);
        let main_kind = main_source(parsed).map(|m| match m {
            MainSource::Base(..) => (
                columns::MainSourceKind::Base,
                main_ref
                    .as_ref()
                    .map(|(n, _)| n.clone())
                    .unwrap_or_default(),
            ),
            MainSource::Cte(name) => (columns::MainSourceKind::Cte, name),
        });
        let star = columns::classify_star(
            &parse::columns::scan_stars(parsed.statements.first().map(|(s, _)| s)),
            alias_text.as_deref(),
            main_kind.as_ref().map(|(k, n)| (*k, n.as_str())),
        );
        match columns::check(
            policy,
            catalog,
            self.dialect,
            section,
            &projection,
            main_ref.as_ref().map(|(n, q)| (n.as_str(), *q)),
            star.clone(),
        ) {
            columns::ColumnCheck::Blocked(column_findings) => Err(column_findings),
            columns::ColumnCheck::Proceed(targets) => Ok((Some(targets), star)),
        }
    }

    /// 列级放行（006）：无行级过滤的放行通道——列级权限 + 脱敏改写 + 产物自检；
    /// 不做谓词注入（没有过滤条件就没有注入位），CTE 等主表形态可用。
    /// 策略含列级规则而未给目录时按 CATALOG_REQUIRED 拒绝（fail-closed）。
    pub fn release_with_catalog(
        &self,
        sql: &str,
        policy: &Policy,
        catalog: Option<&Catalog>,
    ) -> Result<Guarded, GuardError> {
        let parsed = parse_gate(sql, self.dialect, &self.limits);
        let mut findings = self.run_rules(&parsed, policy);
        if !findings.is_empty() {
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        findings.extend(self.limit_findings(&parsed, policy));
        let mut column_targets: Option<crate::columns::ColumnTargets> = None;
        if policy.has_column_rules() {
            let Some(catalog) = catalog else {
                findings.push(columns::catalog_required_finding("NO_CATALOG"));
                let report = self.build_report_with_extras(sql, &parsed, findings, None);
                return Ok(Guarded::Blocked(Box::new(report)));
            };
            let (targets, star) = match self.column_targets_for(&parsed, policy, catalog) {
                Err(mut column_findings) => {
                    findings.append(&mut column_findings);
                    let report =
                        self.build_report_with_extras(sql, &parsed, findings, Some(catalog));
                    return Ok(Guarded::Blocked(Box::new(report)));
                }
                Ok(pair) => pair,
            };
            column_targets = targets;
            if let Some(targets) = &mut column_targets {
                if let columns::StarRef::Cte(name) = &star {
                    targets.star_items = parsed
                        .statements
                        .first()
                        .and_then(|(s, _)| parse::columns::cte_projection_text(s, name));
                }
            }
        }
        if !findings.is_empty() {
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        // 列改写（无谓词注入）：不可改写形态 fail-closed 拒绝。
        let (stmt, _) = parsed
            .statements
            .first()
            .expect("release requires at least one statement");
        if let (Some(targets), Some(MainSource::Cte(name))) =
            (&mut column_targets, main_source(&parsed))
        {
            targets.star_items = parse::columns::cte_projection_text(stmt, &name);
        }
        let product_sql = match &column_targets {
            Some(targets) => {
                let masks: Vec<crate::parse::columns::MaskSpec> = targets
                    .masks
                    .iter()
                    .map(|(span, expr_sql, alias)| crate::parse::columns::MaskSpec {
                        span: *span,
                        expr_sql: expr_sql.clone(),
                        alias: alias.clone(),
                    })
                    .collect();
                let star =
                    targets
                        .star_items
                        .as_ref()
                        .map(|items| crate::parse::columns::StarSpec {
                            items_sql: items.clone(),
                        });
                crate::parse::columns::rewrite(stmt, &masks, star.as_ref(), self.dialect)
                    .map(|s| s.to_string())
            }
            None => Some(sql.to_string()),
        };
        let Some(product_sql) = product_sql else {
            findings.push(Finding::new(
                Code::ScopeNotApplied,
                0,
                scope::scope_finding_params(ScopeReason::UnsupportedBody),
            ));
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        };
        // 产物自检：再判定不是 PASS → 引擎错误，不交出 SQL
        let recheck_parsed = parse_gate(&product_sql, self.dialect, &self.limits);
        let recheck_findings = self.run_rules(&recheck_parsed, policy);
        let equivalent = recheck_findings.is_empty() && same_statements(&parsed, &recheck_parsed);
        if !equivalent {
            return Err(GuardError::Engine(EngineError::new(
                "product self-check failed: the released SQL did not re-verify as equivalent",
            )));
        }
        Ok(Guarded::Execute {
            sql: product_sql,
            params: Vec::new(),
            metadata: crate::report::PlanMetadata {
                pre: Vec::new(),
                post: Vec::new(),
                max_rows: None,
                timeout_ms: None,
                row_limit_by: None,
                timeout_by: None,
                read_only_by: None,
                row_conditions: 0,
                masked_columns: column_targets
                    .as_ref()
                    .map_or(0, |targets| targets.masks.len() as u32),
                omitted_columns: 0,
                policy_digest: policy.digest().to_string(),
            },
        })
    }

    /// 带行级过滤与列级权限的放行（006）：目录为第二个输入。策略含列级规则而
    /// 未给目录时按 CATALOG_REQUIRED 拒绝（fail-closed：看不见列就判断不了权限）；
    /// 策略含行级规则时走逐表注入路径（026），主体属性走缺省空绑定（规则引用
    /// 主体属性时按输入错误拒绝）；否则与 `guard` 逐字节相同。
    pub fn guard_with_catalog(
        &self,
        sql: &str,
        policy: &Policy,
        filter: &RowFilter,
        catalog: Option<&Catalog>,
    ) -> Result<Guarded, GuardError> {
        self.guard_with_principal(
            sql,
            policy,
            &crate::authorization::SubjectBindings::default(),
            Some(filter),
            catalog,
        )
    }

    /// 三通道统一入口：按策略形态与过滤条件在逐表注入 / 行级过滤放行 / 列级
    /// 放行之间分派（调用方不再各自复制 if/else 分派，分派口径只有这一处）。
    /// 行为与各通道直调逐字节相同。
    pub fn guard_dispatch(
        &self,
        sql: &str,
        policy: &Policy,
        bindings: &crate::authorization::SubjectBindings,
        filter: Option<&RowFilter>,
        catalog: Option<&Catalog>,
    ) -> Result<Guarded, GuardError> {
        if policy.has_row_rules() {
            self.guard_with_principal(sql, policy, bindings, filter, catalog)
        } else {
            match filter {
                Some(rf) => self.guard_with_catalog(sql, policy, rf, catalog),
                None => self.release_with_catalog(sql, policy, catalog),
            }
        }
    }

    /// 逐表注入放行（026）：主体属性绑定显式带入。策略行级规则引用的主体属性
    /// 缺失即输入错误（不产出 SQL）；过滤条件折算成主表上的临时行级规则参与
    /// 逐表注入（006 口径）。
    pub fn guard_with_principal(
        &self,
        sql: &str,
        policy: &Policy,
        bindings: &crate::authorization::SubjectBindings,
        filter: Option<&RowFilter>,
        catalog: Option<&Catalog>,
    ) -> Result<Guarded, GuardError> {
        // ⓪ 过滤参数校验：非法参数报输入错误，不产出 SQL 文本
        if let Some(filter) = filter {
            filter.validate().map_err(GuardError::Input)?;
        }
        // ① 同 check 的解析门；② 判定不是 PASS → Blocked，报告与直接判定逐字节相同
        let parsed = parse_gate(sql, self.dialect, &self.limits);
        let mut findings = self.run_rules(&parsed, policy);
        if !findings.is_empty() {
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        // ②½ 执行限额（006 任务 4.4）：复杂度评分与 IN 列表长度，不改写查询。
        findings.extend(self.limit_findings(&parsed, policy));
        // ③ 行级过滤注入前置：注入不了 → 报告追加 SCOPE_NOT_APPLIED → Blocked
        //    （先于列级检查：行级过滤是本通道的授权手段，注入不了即无法放行）
        let models = Self::statement_models(&parsed);
        if policy.has_row_rules() {
            // 逐表注入路径：多条语句拒绝；其余拒绝面（可空侧不可包装、无规则
            // 的视图）在站点匹配后判（026）。
            if models.len() > 1 {
                findings.push(Finding::new(
                    Code::ScopeNotApplied,
                    0,
                    scope::scope_finding_params(ScopeReason::MultiStatement),
                ));
                let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
                return Ok(Guarded::Blocked(Box::new(report)));
            }
        } else if let Some(reason) = scope::why_not_filter(&models) {
            findings.push(Finding::new(
                Code::ScopeNotApplied,
                0,
                scope::scope_finding_params(reason),
            ));
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        // ④ 列级权限（006）：只在放行通道执行——判定入口不受影响（column-permissions
        //    规格「列级权限不影响判定入口」）。
        let mut column_targets: Option<crate::columns::ColumnTargets> = None;
        if policy.has_column_rules() {
            let Some(catalog) = catalog else {
                findings.push(columns::catalog_required_finding("NO_CATALOG"));
                let report = self.build_report_with_extras(sql, &parsed, findings, None);
                return Ok(Guarded::Blocked(Box::new(report)));
            };
            let (targets, star) = match self.column_targets_for(&parsed, policy, catalog) {
                Err(mut column_findings) => {
                    findings.append(&mut column_findings);
                    let report =
                        self.build_report_with_extras(sql, &parsed, findings, Some(catalog));
                    return Ok(Guarded::Blocked(Box::new(report)));
                }
                Ok(pair) => pair,
            };
            column_targets = targets;
            if let (Some(targets), columns::StarRef::Cte(name)) = (&mut column_targets, &star) {
                // CTE 主表的星号：展开为定义体投影（内层脱敏替换按 span 独立生效）
                targets.star_items = parsed
                    .statements
                    .first()
                    .and_then(|(s, _)| parse::columns::cte_projection_text(s, name));
            }
        }
        if !findings.is_empty() {
            let report = self.build_report_with_extras(sql, &parsed, findings, catalog);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        // ⑤ 注入计划 → 列改写 → 渲染 → 产物自检（code-design 3.4）。
        if policy.has_row_rules() {
            self.inject_per_table(
                sql,
                policy,
                bindings,
                &parsed,
                filter,
                catalog,
                column_targets,
            )
        } else {
            let Some(filter) = filter else {
                // 无过滤条件就没有注入位；策略无行级规则时「放行」由
                // release_with_catalog 承担。guard 系入口恒带过滤条件，
                // 此分支按不可达兜底（fail-closed）。
                return Err(GuardError::Input(crate::error::InputError::new(
                    "guard requires a row filter when the policy has no row rules",
                )));
            };
            self.inject_and_selfcheck(sql, policy, &parsed, filter, catalog, column_targets)
        }
    }

    /// 注入计划 → 列改写 → 渲染 → 产物自检（code-design 3.4）。
    fn inject_and_selfcheck(
        &self,
        sql: &str,
        policy: &Policy,
        parsed: &Parsed,
        filter: &RowFilter,
        catalog: Option<&Catalog>,
        column_targets: Option<crate::columns::ColumnTargets>,
    ) -> Result<Guarded, GuardError> {
        let (stmt, model) = parsed
            .statements
            .first()
            .expect("why_not passed means one statement");
        let alias = render::main_table_alias(stmt).map(|pi| Qualifier {
            text: pi.value,
            quote_style: pi.quote_style,
        });
        // 注入编号避开用户自带的 :ds_N（与逐表注入路径同一撞名避让口径）
        let ds_offset = parse::row_scope::max_ds_placeholder_index(stmt).map_or(0, |m| m + 1);
        let plan = scope::plan(
            model,
            alias,
            self.dialect.pack().ident_quote,
            filter,
            ds_offset,
        );
        // ④½ 列改写（006）：脱敏替换与星号展开在谓词注入前落到同一份副本上。
        let rewritten_stmt = match &column_targets {
            Some(targets) => {
                let masks: Vec<crate::parse::columns::MaskSpec> = targets
                    .masks
                    .iter()
                    .map(|(span, expr_sql, alias)| crate::parse::columns::MaskSpec {
                        span: *span,
                        expr_sql: expr_sql.clone(),
                        alias: alias.clone(),
                    })
                    .collect();
                let star =
                    targets
                        .star_items
                        .as_ref()
                        .map(|items| crate::parse::columns::StarSpec {
                            items_sql: items.clone(),
                        });
                crate::parse::columns::rewrite(stmt, &masks, star.as_ref(), self.dialect)
            }
            None => Some(stmt.clone()),
        };
        // ⑤ 渲染产物（scope::why_not 已排除不可注入形态；此处 None 按 fail-closed 拒绝）
        let Some(product_sql) = rewritten_stmt
            .as_ref()
            .and_then(|s| render::render(s, &plan))
        else {
            let findings = vec![Finding::new(
                Code::ScopeNotApplied,
                0,
                scope::scope_finding_params(ScopeReason::UnsupportedBody),
            )];
            return Ok(Guarded::Blocked(Box::new(
                self.build_report_with_extras(sql, parsed, findings, catalog),
            )));
        };
        // ⑥ 产物自检：对产物再判定一次（一次解析 + 一次规则，不重复解析）；
        //    不是 PASS，或语句类型与表引用变了 → 引擎错误，不交出 SQL
        let recheck_parsed = parse_gate(&product_sql, self.dialect, &self.limits);
        let recheck_findings = self.run_rules(&recheck_parsed, policy);
        // 占位符增量：产物 = 列改写基线的用户 :ds_N + 注入参数（编号避让正确性
        // 的自检；基线取列改写后副本，与逐表注入路径同口径）
        let base_placeholders = rewritten_stmt
            .as_ref()
            .map_or(0, parse::row_scope::count_param_placeholders);
        let product_placeholders = recheck_parsed
            .statements
            .first()
            .map_or(0, |(s, _)| parse::row_scope::count_param_placeholders(s));
        let equivalent = recheck_findings.is_empty()
            && same_statements(parsed, &recheck_parsed)
            && same_tables(parsed, &recheck_parsed)
            && product_placeholders == base_placeholders + plan.params.len();
        if !equivalent {
            return Err(GuardError::Engine(EngineError::new(
                "product self-check failed: the guarded SQL did not re-verify as equivalent",
            )));
        }
        Ok(Guarded::Execute {
            sql: product_sql,
            params: plan.params,
            metadata: crate::report::PlanMetadata {
                pre: Vec::new(),
                post: Vec::new(),
                max_rows: None,
                timeout_ms: None,
                row_limit_by: None,
                timeout_by: None,
                read_only_by: None,
                row_conditions: 1,
                masked_columns: column_targets
                    .as_ref()
                    .map_or(0, |targets| targets.masks.len() as u32),
                omitted_columns: 0,
                policy_digest: policy.digest().to_string(),
            },
        })
    }

    /// SCOPE_NOT_APPLIED 拒绝的统一出口（逐表注入路径）。
    fn scope_blocked(
        &self,
        sql: &str,
        parsed: &Parsed,
        reason: ScopeReason,
        catalog: Option<&Catalog>,
    ) -> Guarded {
        let findings = vec![Finding::new(
            Code::ScopeNotApplied,
            0,
            scope::scope_finding_params(reason),
        )];
        Guarded::Blocked(Box::new(
            self.build_report_with_extras(sql, parsed, findings, catalog),
        ))
    }

    /// 逐表注入（026）：枚举基表引用站点，按策略行级规则（与折算成主表临时
    /// 规则的过滤条件）匹配；非空侧条件 AND 并进所在块 WHERE，可空侧包装成
    /// 派生表。产物自检加字面量逐个保留与注入个数相等（row-injection 产物
    /// 复核口径）。
    #[allow(clippy::too_many_arguments)]
    fn inject_per_table(
        &self,
        sql: &str,
        policy: &Policy,
        bindings: &crate::authorization::SubjectBindings,
        parsed: &Parsed,
        filter: Option<&RowFilter>,
        catalog: Option<&Catalog>,
        column_targets: Option<crate::columns::ColumnTargets>,
    ) -> Result<Guarded, GuardError> {
        let (stmt, model) = parsed
            .statements
            .first()
            .expect("policy path requires at least one statement");
        // 列改写（006）：脱敏替换与星号展开先落到同一份副本上
        let base_stmt = self.apply_column_rewrite(stmt, column_targets.as_ref())?;
        // 过滤条件折算成主表上的临时行级规则（006 口径）：限定名取模型主表；
        // 带过滤条件而主表定位不到（集合运算 / VALUES 根 / 无 FROM）时过滤
        // 条件无处安放——按 guard-cli「定位不到主表」口径拒绝（fail-closed）；
        // 未带过滤条件时仅按策略行级规则注入。
        let main_pattern = match (filter, model.main_table.as_ref()) {
            (None, _) => None,
            (_, None) => {
                return Ok(self.scope_blocked(sql, parsed, ScopeReason::MainTableNotFound, catalog))
            }
            // 主表形态与 why_not_filter 同口径：CTE/函数名引用不是基表，过滤
            // 条件注在其输出列上会被调用方的投影别名架空——按 MAIN_TABLE_NOT_FOUND
            // 拒绝（fail-closed）
            (Some(_), Some(t)) if t.kind != crate::model::TableKind::Base => {
                return Ok(self.scope_blocked(sql, parsed, ScopeReason::MainTableNotFound, catalog))
            }
            (Some(_), Some(t)) => {
                let mut segs = Vec::new();
                if let Some(c) = &t.catalog {
                    segs.push(c.clone());
                }
                if let Some(sc) = &t.schema {
                    segs.push(sc.clone());
                }
                segs.push(t.name.clone());
                Some(crate::policy::TablePattern::from_segments(&segs))
            }
        };
        // 站点枚举 + 规则匹配 + 计划构造
        let sites = parse::row_scope::enumerate(&base_stmt);
        let quote = self.dialect.pack().ident_quote;
        let mode = self.dialect.pack().identifier_matching.table_mode();
        // 注入编号避开用户自带的 :ds_N（撞名会让调用方的绑定把两处条件绑到
        // 同一个值上）：从用户最大序号 +1 起编，无用户占位符从 0 起编
        let ds_offset = parse::row_scope::max_ds_placeholder_index(&base_stmt).map_or(0, |m| m + 1);
        let mut plan_items: Vec<parse::row_scope::InjectItem> = Vec::new();
        let mut params: Vec<String> = Vec::new();
        for site in &sites {
            if site.table_function {
                continue;
            }
            let matched = policy.row_rules_for(&site.segments);
            // 过滤条件折算成主表的临时规则：与主表限定名一致的站点都要过滤
            // （同名引用逐表口径）；001 语义下占位符裸带、值由调用方绑定。
            let filter_here = main_pattern
                .as_ref()
                .is_some_and(|pattern| pattern.matches(&site.segments));
            if matched.is_empty() && !filter_here {
                // 无规则也无过滤位：目录标视图 → VIEW_WITHOUT_RULE（目录不在
                // 时视图与表无法区分，按表名匹配规则——已知边界）；否则保持
                // 原样。主表站点带过滤位时不做视图拒绝（预过滤视图 + 过滤是
                // 001 的合法场景）。
                if let Some(catalog) = catalog {
                    if self.catalog_is_view(catalog, &site.segments, mode) {
                        return Ok(self.scope_blocked(
                            sql,
                            parsed,
                            ScopeReason::ViewWithoutRule,
                            Some(catalog),
                        ));
                    }
                }
                continue;
            }
            // 不可包装形态需要包装（可空侧）→ UNSUPPORTED_TABLE_FORM；过滤位
            // 站点同样受此约束（过滤条件没有可落的位置即拒绝）
            if site.nullable && site.unwrappable.is_some() {
                return Ok(self.scope_blocked(
                    sql,
                    parsed,
                    ScopeReason::UnsupportedTableForm,
                    catalog,
                ));
            }
            let qualifier = site
                .alias
                .as_ref()
                .unwrap_or_else(|| site.segments.last().expect("base site has name"));
            let action = if site.nullable {
                parse::row_scope::InjectAction::Wrap
            } else {
                parse::row_scope::InjectAction::Where
            };
            // 同一站点的多条规则与过滤临时规则之间是与（006 D：同一张表的
            // 多条规则之间是与）；合并成单个计划项（改写按站点对齐）。
            let mut conditions: Vec<sqlparser::ast::Expr> = Vec::new();
            for pred in matched {
                let first = ds_offset + params.len();
                let (expr, mut site_params) =
                    parse::row_scope::predicate_expr(pred, qualifier, quote, bindings, first)
                        .map_err(|e| {
                            GuardError::Input(crate::error::InputError::new(&e.message))
                        })?;
                params.append(&mut site_params);
                conditions.push(expr);
            }
            if let (true, Some(filter)) = (filter_here, filter) {
                let (column, arity) = match filter {
                    RowFilter::Eq { column } => (column, 1usize),
                    RowFilter::In { column, values } => (column, *values),
                };
                let first = ds_offset + params.len();
                let (expr, n) =
                    parse::row_scope::filter_expr(column, arity, qualifier, quote, first);
                for i in first..first + n {
                    params.push(format!("ds_{i}"));
                }
                conditions.push(expr);
            }
            let combined = fold_and_nested(&mut conditions);
            plan_items.push(parse::row_scope::InjectItem {
                order: site.order,
                action,
                expr: combined,
            });
        }
        // 零命中且无列改写（无规则站点也无过滤位、无脱敏）→ 产物 = 原文。
        // 有列改写时产物必须来自改写副本：原文会静默丢掉脱敏，而
        // masked_columns 已在元数据里承诺（fail-open 缺口）。命中与否看计划
        // 项数而不是占位符数——为空判定（IsNull）等无值谓词不产占位符，注入照常
        let product_sql = if plan_items.is_empty() && column_targets.is_none() {
            // 语句里没有任何受保护的引用与脱敏：产物不含注入条件，原文原样放行
            sql.to_string()
        } else {
            // 空计划 + 有列改写时 rewrite 返回改写副本本身（列脱敏在产物生效）
            let product_stmt = parse::row_scope::rewrite(&base_stmt, &plan_items);
            let product_text = product_stmt.to_string();
            // ⑥ 产物自检：再判定 PASS + 表引用集合 + 字面量逐个（基线取列
            // 改写后的副本——脱敏模板字面量是合法新增）+ 占位符增量（用户
            // 自带的 :ds_N 原样保留，只计注入新增）
            let recheck_parsed = parse_gate(&product_text, self.dialect, &self.limits);
            let recheck_findings = self.run_rules(&recheck_parsed, policy);
            let base_placeholders = parse::row_scope::count_param_placeholders(&base_stmt);
            let placeholders = parse::row_scope::count_param_placeholders(&product_stmt);
            let equivalent = recheck_findings.is_empty()
                && same_tables(parsed, &recheck_parsed)
                && stmt_literals(&base_stmt) == stmt_literals(&product_stmt)
                && placeholders == base_placeholders + params.len();
            if !equivalent {
                return Err(GuardError::Engine(EngineError::new(
                    "product self-check failed: the guarded SQL did not re-verify as equivalent",
                )));
            }
            product_text
        };
        Ok(Guarded::Execute {
            sql: product_sql,
            params,
            metadata: crate::report::PlanMetadata {
                pre: Vec::new(),
                post: Vec::new(),
                max_rows: None,
                timeout_ms: None,
                row_limit_by: None,
                timeout_by: None,
                read_only_by: None,
                // 行级注入条件个数 = 命中引用个数（与 001 单条件路径的
                // row_conditions: 1 同语义；占位符个数不等于条件个数——IN
                // 过滤一条条件带多个占位符）
                row_conditions: plan_items.len() as u32,
                masked_columns: column_targets
                    .as_ref()
                    .map_or(0, |targets| targets.masks.len() as u32),
                omitted_columns: 0,
                policy_digest: policy.digest().to_string(),
            },
        })
    }

    /// 列改写副本（006）：有列级目标时脱敏/星号展开落到克隆上；不可改写
    /// 形态按列级通道口径 fail-closed 拒绝。
    fn apply_column_rewrite(
        &self,
        stmt: &sqlparser::ast::Statement,
        column_targets: Option<&crate::columns::ColumnTargets>,
    ) -> Result<sqlparser::ast::Statement, GuardError> {
        let Some(targets) = column_targets else {
            return Ok(stmt.clone());
        };
        let masks: Vec<crate::parse::columns::MaskSpec> = targets
            .masks
            .iter()
            .map(|(span, expr_sql, alias)| crate::parse::columns::MaskSpec {
                span: *span,
                expr_sql: expr_sql.clone(),
                alias: alias.clone(),
            })
            .collect();
        let star = targets
            .star_items
            .as_ref()
            .map(|items| crate::parse::columns::StarSpec {
                items_sql: items.clone(),
            });
        crate::parse::columns::rewrite(stmt, &masks, star.as_ref(), self.dialect).ok_or_else(|| {
            GuardError::Engine(EngineError::new(
                "column rewrite returned no statement for a rewritable form",
            ))
        })
    }

    /// 目录对象是否标为视图（tags 里的 `view`）。查找不完整 / schema 缺失等
    /// 不下结论的形态一律按「不是视图」处理——依赖归属的检查不得对拿不准的
    /// 归属 fail-closed（resolver Ambiguous 口径；行级规则不依赖目录）。
    fn catalog_is_view(
        &self,
        catalog: &Catalog,
        segments: &[crate::model::Ident],
        mode: crate::dialect::pack::MatchMode,
    ) -> bool {
        let Some(name) = segments.last() else {
            return false;
        };
        let schema = segments.len().checked_sub(2).and_then(|i| segments.get(i));
        match catalog.find_table(
            schema.map(|s| (s.text.as_str(), s.quoted)),
            (name.text.as_str(), name.quoted),
            mode,
        ) {
            crate::catalog::TableLookup::Found(_, table) => table
                .tags
                .iter()
                .any(|tag| tag.eq_ignore_ascii_case("view")),
            _ => false,
        }
    }

    /// 统一分析入口（003）：判定 + 语义校验 + 血缘 + 画像；一次解析。
    /// 目录可选；语义问题项不进安全结论。
    pub fn analyze(
        &self,
        sql: &str,
        policy: &Policy,
        catalog: Option<&Catalog>,
    ) -> crate::Analysis {
        self.analyze_with_options(
            sql,
            policy,
            catalog,
            &crate::advisory::AdvisoryOptions::default(),
        )
    }

    /// 统一分析（带审核选项，004）：语义问题项并入审核结果；安全结论不变。
    pub fn analyze_with_options(
        &self,
        sql: &str,
        policy: &Policy,
        catalog: Option<&Catalog>,
        advisory_options: &crate::advisory::AdvisoryOptions,
    ) -> crate::Analysis {
        let parsed = parse_gate(sql, self.dialect, &self.limits);
        let findings = self.run_rules(&parsed, policy);
        let mut report = self.build_report_with_extras(sql, &parsed, findings, catalog);
        let mut semantic = self.semantic_stage(&parsed, &report, catalog);
        let lineage = self.lineage_stage(&parsed, &report);
        let profile = self.profile_stage(&parsed);
        let char_map = CharMap::new(sql);
        let mut advisory = self.advisory_stage(
            sql,
            &parsed,
            &semantic,
            catalog,
            advisory_options,
            &profile,
            &char_map,
        );
        Self::map_analysis_positions(&char_map, &mut report, &mut semantic, &mut advisory);
        crate::Analysis {
            report,
            semantic,
            advisory,
            lineage,
            profile,
        }
    }

    /// lint 分析入口：先屏蔽客户端指令与例程体，再复用统一分析管线。
    pub fn analyze_lint_with_options(
        &self,
        sql: &str,
        policy: &Policy,
        catalog: Option<&Catalog>,
        advisory_options: &crate::advisory::AdvisoryOptions,
    ) -> crate::Analysis {
        crate::lint::analyze(self, sql, policy, catalog, advisory_options)
    }

    /// 语义阶段只读取解析门已有的模型和目录归属结果。
    fn semantic_stage(
        &self,
        parsed: &Parsed,
        report: &Report,
        catalog: Option<&Catalog>,
    ) -> Vec<crate::semantic::SemanticFinding> {
        let mut findings = Vec::new();
        if let Some(section) = &report.resolved {
            let models = Self::statement_models(parsed);
            crate::semantic::check(&models, section, self.dialect, catalog, &mut findings);
        }
        findings
    }

    /// 血缘阶段借用解析门里的语句，只保留公开输出所需的列数据。
    fn lineage_stage(&self, parsed: &Parsed, report: &Report) -> crate::lineage::LineageOutput {
        let root_select = parsed.statements.first().and_then(|(stmt, _)| {
            let Statement::Query(query) = stmt else {
                return None;
            };
            let SetExpr::Select(select) = effective_body(&query.body) else {
                return None;
            };
            Some(select)
        });
        let mut outputs = root_select
            .map(|select| {
                let mut outputs: Vec<crate::resolve::OutputColumn> = Vec::new();
                for item in &select.projection {
                    match item {
                        sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                            let (name, source) = expr_name(expr);
                            let quoted = match expr {
                                sqlparser::ast::Expr::Identifier(id) => id.quote_style.is_some(),
                                sqlparser::ast::Expr::CompoundIdentifier(parts) => parts
                                    .last()
                                    .map(|ident| ident.quote_style.is_some())
                                    .unwrap_or(false),
                                _ => false,
                            };
                            outputs.push(crate::resolve::OutputColumn {
                                name,
                                quoted,
                                source_table: source.0,
                                source_column: source.1,
                                is_passthrough: source.2,
                            });
                        }
                        sqlparser::ast::SelectItem::ExprWithAlias { expr, alias } => {
                            let (_, source) = expr_name(expr);
                            outputs.push(crate::resolve::OutputColumn {
                                name: alias.value.clone(),
                                quoted: alias.quote_style.is_some(),
                                source_table: source.0,
                                source_column: source.1,
                                is_passthrough: source.2,
                            });
                        }
                        _ => outputs.push(crate::resolve::OutputColumn {
                            name: "*".to_string(),
                            quoted: false,
                            source_table: None,
                            source_column: None,
                            is_passthrough: false,
                        }),
                    }
                }
                outputs
            })
            .unwrap_or_default();

        if let Some(section) = &report.resolved {
            for output in &mut outputs {
                if output.source_table.is_none() {
                    if let Some(column) = &output.source_column {
                        for resolved in &section.columns {
                            if resolved.column.as_deref() == Some(column.as_str())
                                && resolved.status == crate::resolve::ResolveStatus::Resolved
                            {
                                output.source_table = resolved.table.clone();
                                break;
                            }
                        }
                    }
                }
            }
        }

        let empty = crate::resolve::ResolvedSection::default();
        let section = report.resolved.as_ref().unwrap_or(&empty);
        crate::lineage::lineage(section, &outputs)
    }

    /// 画像阶段复用解析门构建的 AST 与结构模型。
    fn profile_stage(&self, parsed: &Parsed) -> crate::profile::Profile {
        let table_mode = self.dialect.pack().identifier_matching.table_mode();
        crate::profile::profile(&parsed.statements, table_mode)
    }

    /// 审核阶段复用结构模型，并只在修法字节化时读取字符位置映射。
    #[allow(clippy::too_many_arguments)]
    fn advisory_stage(
        &self,
        sql: &str,
        parsed: &Parsed,
        semantic: &[crate::semantic::SemanticFinding],
        catalog: Option<&Catalog>,
        options: &crate::advisory::AdvisoryOptions,
        profile: &crate::profile::Profile,
        char_map: &CharMap,
    ) -> crate::advisory::AdvisoryReport {
        let models = Self::statement_models(parsed);
        // 修法草稿扫描需要整份 token 流；解析门已拒绝的文档跳过——草稿是纯增益
        // 步骤（fix_scan 口径），门拒绝文档只有错误级问题项；内容扫描照常（规格
        // 「解析失败时内容扫描照常」只覆盖内容扫描）。否则 LSP 会话对超过长度门
        // 的大文档每次编辑都全文分词，交错的大块分配让 macOS malloc Large 区逐
        // 迭代铺新区域（实测 ~65 次编辑后 RSS 饱和在 ~400× 文档大小；009 条件②
        // 回归根因，专项调研 2026-12-18）。
        let drafts: Vec<crate::advisory::Advisory> = if parsed.statements.is_empty() {
            Vec::new()
        } else {
            let tokens = crate::parse::tokenize_sql(self.dialect, sql);
            drafts_from_tokens(&tokens, &models, char_map)
        };
        crate::advisory::run_advisories(
            sql,
            self.dialect,
            &models,
            semantic,
            catalog,
            options,
            profile,
            &drafts,
        )
    }

    /// 将所有仍使用行列位置的分析结果映射回输入字节偏移。
    fn map_analysis_positions(
        char_map: &CharMap,
        report: &mut Report,
        semantic: &mut [crate::semantic::SemanticFinding],
        advisory: &mut crate::advisory::AdvisoryReport,
    ) {
        for item in &mut advisory.advisories {
            if let Some(span) = &mut item.location {
                if !char_map.apply(span) {
                    item.location = None;
                }
            }
        }
        for finding in semantic {
            if let Some(span) = &mut finding.location {
                if !char_map.apply(span) {
                    finding.location = None;
                }
            }
        }
        if let Some(section) = report.resolved.as_mut() {
            for column in &mut section.columns {
                if let Some(span) = &mut column.location {
                    if !char_map.apply(span) {
                        column.location = None;
                    }
                }
            }
            for table in &mut section.tables {
                if let Some(span) = &mut table.location {
                    if !char_map.apply(span) {
                        table.location = None;
                    }
                }
            }
        }
    }

    /// 解析门产物 + 七条规则；每条规则直接读取解析门持有的模型。
    fn run_rules(&self, parsed: &Parsed, policy: &Policy) -> Vec<Finding> {
        if !parsed.findings.is_empty() {
            return parsed.findings.clone();
        }
        let mut findings = Vec::new();
        for (_, model) in &parsed.statements {
            rules::judge(model, policy, &mut findings);
        }
        findings
    }

    fn build_report_with_extras(
        &self,
        sql: &str,
        parsed: &Parsed,
        mut findings: Vec<Finding>,
        catalog: Option<&Catalog>,
    ) -> Report {
        // 位置回填：行列号按输入文本换算（取不到位置的项保持省略）
        map_positions(&mut findings, sql);
        let resolution = self.resolve_stage(parsed, catalog);
        self.assemble_report(parsed, findings, resolution)
    }

    /// 目录存在且解析成功时构造名称解析阶段的结果。
    fn resolve_stage(&self, parsed: &Parsed, catalog: Option<&Catalog>) -> ResolutionStage {
        let Some(catalog) = catalog.filter(|_| parsed.findings.is_empty()) else {
            return ResolutionStage {
                section: None,
                catalog_digest: None,
            };
        };
        let mut section = crate::resolve::ResolvedSection::default();
        let mut scope_base = 0usize;
        for (stmt, _) in &parsed.statements {
            let mut resolved = crate::resolve::resolve(stmt, self.dialect, Some(catalog));
            let scope_count = resolved.scopes.len();
            if scope_base > 0 {
                for scope in &mut resolved.scopes {
                    scope.index += scope_base;
                    if let Some(parent) = scope.parent.as_mut() {
                        *parent += scope_base;
                    }
                }
                for column in &mut resolved.columns {
                    column.scope += scope_base;
                }
            }
            section.columns.extend(resolved.columns);
            section.scopes.extend(resolved.scopes);
            section.tables.extend(resolved.tables);
            scope_base += scope_count;
        }
        ResolutionStage {
            section: Some(section),
            catalog_digest: Some(catalog.digest()),
        }
    }

    /// 把规则、解析门与名称解析阶段的结果组装成公开报告。
    fn assemble_report(
        &self,
        parsed: &Parsed,
        findings: Vec<Finding>,
        resolution: ResolutionStage,
    ) -> Report {
        let infos: Vec<StatementInfo> = parsed
            .statements
            .iter()
            .enumerate()
            .map(|(i, (_, model))| StatementInfo {
                index: i,
                kind: model.kind.word(),
                readonly: model.kind.readonly(),
            })
            .collect();
        let main_table = parsed
            .statements
            .first()
            .and_then(|(_, model)| model.main_table.as_ref())
            .map(public_table_ref);
        let tables: Vec<TableRef> = parsed
            .statements
            .iter()
            .flat_map(|(_, model)| model.tables.iter())
            .map(public_table_ref)
            .collect();
        Report::build_with_extras(
            self.dialect,
            self.tier,
            self.evidence,
            infos,
            main_table,
            tables,
            findings,
            resolution.section,
            resolution.catalog_digest,
        )
    }

    fn statement_models(parsed: &Parsed) -> Vec<&StatementModel> {
        parsed.statements.iter().map(|(_, model)| model).collect()
    }
}

/// 主表引用（列级权限检查用）：基表名与引号形态；无主表或非基表返回 None。
/// 主表来源（列级权限检查用）：基表走目录展开；CTE 走定义体投影克隆。
enum MainSource {
    Base(String, bool),
    Cte(String),
}

fn main_source(parsed: &Parsed) -> Option<MainSource> {
    let (_, model) = parsed.statements.first()?;
    let table = model.main_table.as_ref()?;
    match table.kind {
        crate::model::TableKind::Base => {
            Some(MainSource::Base(table.name.text.clone(), table.name.quoted))
        }
        crate::model::TableKind::Cte => Some(MainSource::Cte(table.name.text.clone())),
        _ => None,
    }
}

/// 主表引用（基表形态专用；CTE/其他返回 None）。
fn main_table_ref(parsed: &Parsed) -> Option<(String, bool)> {
    match main_source(parsed) {
        Some(MainSource::Base(name, quoted)) => Some((name, quoted)),
        _ => None,
    }
}

/// 语句类型集合一致（按根 kind；比较去位置——注入谓词的括号会平移产物中
/// 引用的 span，位置不参与等价性，对抗评审缺陷 3）。逐表注入会在可空侧
/// 新增包装块，查询块清单不再逐项对齐；块级结构由表引用集合与字面量清单
/// 两道检查兜住。
fn same_statements(a: &Parsed, b: &Parsed) -> bool {
    a.statements.len() == b.statements.len()
        && a.statements
            .iter()
            .zip(&b.statements)
            .all(|((_, x), (_, y))| x.kind == y.kind)
}

/// 表引用集合一致（catalog / schema / name 的文本与引号形态、种类）。比较取
/// 多重集（按键排序后逐项比较）：逐表注入的包装与 TABLE 简写改写会平移引用
/// 的先序位，「引用的表集合不变」才是安全不变量——顺序不参与比较。
fn same_tables(a: &Parsed, b: &Parsed) -> bool {
    let key = |t: &crate::model::TableRef| {
        (
            t.catalog.as_ref().map(|i| (i.text.clone(), i.quoted)),
            t.schema.as_ref().map(|i| (i.text.clone(), i.quoted)),
            t.name.text.clone(),
            t.name.quoted,
            t.kind,
        )
    };
    a.statements.len() == b.statements.len()
        && a.statements
            .iter()
            .zip(&b.statements)
            .all(|((_, x), (_, y))| {
                let mut xs: Vec<_> = x.tables.iter().map(&key).collect();
                let mut ys: Vec<_> = y.tables.iter().map(&key).collect();
                xs.sort();
                ys.sort();
                xs == ys
            })
}

/// 字面量逐个保留（row-injection 产物复核）：原查询与产物的字面量清单一致。
/// 字符串按解析后的值比较（登记过的等价规整——转义形态改写——值不变）；
/// 数字按原文比较（0.50 不许变成 0.5）；十六进制按归一化数字值比较
/// （登记规整 0x1F ↔ X'1F'）。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Literal {
    Str(String),
    Num(String),
    Hex(String),
    Bool(bool),
    Null,
}

fn hex_normalize(text: &str) -> String {
    let digits = text
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .trim_start_matches("X'")
        .trim_end_matches('\'')
        .to_ascii_uppercase();
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

fn literal_of(value: &sqlparser::ast::Value) -> Option<Literal> {
    use sqlparser::ast::Value as V;
    Some(match value {
        V::Number(text, _) => {
            if text.starts_with("0x") || text.starts_with("0X") {
                Literal::Hex(hex_normalize(text))
            } else {
                Literal::Num(text.clone())
            }
        }
        V::HexStringLiteral(text) => Literal::Hex(hex_normalize(text)),
        V::Boolean(b) => Literal::Bool(*b),
        V::Null => Literal::Null,
        // 占位符不进字面量清单：注入会新增 `:ds_N`，个数由专门的计数检查管
        V::Placeholder(_) => return None,
        V::SingleQuotedString(s)
        | V::DoubleQuotedString(s)
        | V::TripleSingleQuotedString(s)
        | V::TripleDoubleQuotedString(s)
        | V::EscapedStringLiteral(s)
        | V::UnicodeStringLiteral(s)
        | V::NationalStringLiteral(s)
        | V::SingleQuotedByteStringLiteral(s)
        | V::DoubleQuotedByteStringLiteral(s)
        | V::TripleSingleQuotedByteStringLiteral(s)
        | V::TripleDoubleQuotedByteStringLiteral(s)
        | V::SingleQuotedRawStringLiteral(s)
        | V::DoubleQuotedRawStringLiteral(s)
        | V::TripleSingleQuotedRawStringLiteral(s)
        | V::TripleDoubleQuotedRawStringLiteral(s) => Literal::Str(s.clone()),
        V::DollarQuotedString(dq) => Literal::Str(dq.value.clone()),
        _ => return None,
    })
}

/// 字面量清单（先序，单语句；visitor 按 AST 变体穷尽生成，漏不了位置）。
/// 字符串按解析后的值比较（登记过的等价规整——转义形态改写——值不变）；
/// 数字按原文比较（0.50 不许变成 0.5）；十六进制按归一化数字值比较
/// （登记规整 0x1F ↔ X'1F'）；占位符不进清单（注入新增的 `:ds_N` 由专门的
/// 占位符增量检查管）。
fn stmt_literals(stmt: &sqlparser::ast::Statement) -> Vec<Literal> {
    struct LitVisitor {
        current: Vec<Literal>,
    }
    impl sqlparser::ast::Visitor for LitVisitor {
        type Break = ();
        fn pre_visit_value(
            &mut self,
            value: &sqlparser::ast::ValueWithSpan,
        ) -> std::ops::ControlFlow<()> {
            if let Some(lit) = literal_of(&value.value) {
                self.current.push(lit);
            }
            std::ops::ControlFlow::Continue(())
        }
    }
    let clone = stmt.clone();
    let mut visitor = LitVisitor {
        current: Vec::new(),
    };
    let _ = sqlparser::ast::Visit::visit(&clone, &mut visitor);
    visitor.current
}

fn expr_name(expr: &sqlparser::ast::Expr) -> (String, (Option<String>, Option<String>, bool)) {
    match expr {
        sqlparser::ast::Expr::Identifier(id) => {
            (id.value.clone(), (None, Some(id.value.clone()), true))
        }
        sqlparser::ast::Expr::CompoundIdentifier(parts) => {
            let last = parts.last().expect("non-empty").value.clone();
            let table = if parts.len() >= 2 {
                Some(parts[parts.len() - 2].value.clone())
            } else {
                None
            };
            let last_ref = last.clone();
            (last_ref, (table, Some(last), true))
        }
        other => (other.to_string(), (None, None, false)),
    }
}

fn effective_body(body: &SetExpr) -> &SetExpr {
    match body {
        SetExpr::Query(inner) => effective_body(&inner.body),
        other => other,
    }
}

/// 站点内多条件 AND 合并（各自加括号，不化简）；单条件原样。
fn fold_and_nested(conditions: &mut Vec<sqlparser::ast::Expr>) -> sqlparser::ast::Expr {
    let mut acc = conditions.remove(0);
    for cond in conditions.drain(..) {
        acc = sqlparser::ast::Expr::BinaryOp {
            left: Box::new(sqlparser::ast::Expr::Nested(Box::new(acc))),
            op: sqlparser::ast::BinaryOperator::And,
            right: Box::new(cond),
        };
    }
    acc
}

fn public_table_ref(t: &crate::model::TableRef) -> TableRef {
    TableRef {
        schema: t.schema.as_ref().map(|s| s.text.clone()),
        name: t.name.text.clone(),
        kind: match t.kind {
            crate::model::TableKind::Base => crate::report::TableKind::Base,
            crate::model::TableKind::Cte => crate::report::TableKind::Cte,
            crate::model::TableKind::Function => crate::report::TableKind::Function,
        },
    }
}

/// 字符表：行列号 → 字节偏移（多字节安全）。判定报告的问题项、语义问题项与
/// 归属表共用同一张表换算（评审发现 C-P2-2/D-6：resolved/semantic 此前带假 0）。
pub(crate) struct CharMap {
    byte_offsets: Vec<usize>,
    line_start_chars: Vec<usize>,
    /// 输入总字节数：token 的 end 位置是排他的，恰好落在 EOF 时合法。
    total: usize,
}

impl CharMap {
    pub(crate) fn new(sql: &str) -> Self {
        let chars: Vec<char> = sql.chars().collect();
        let byte_offsets: Vec<usize> = chars
            .iter()
            .scan(0usize, |acc, c| {
                let offset = *acc;
                *acc += c.len_utf8();
                Some(offset)
            })
            .collect();
        let line_start_chars: Vec<usize> = std::iter::once(0)
            .chain(
                chars
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| **c == '\n')
                    .map(|(i, _)| i + 1),
            )
            .collect();
        Self {
            byte_offsets,
            line_start_chars,
            total: sql.len(),
        }
    }

    pub(crate) fn offset(&self, line: usize, column: usize) -> Option<usize> {
        if line == 0 || column == 0 {
            return None;
        }
        let line_index = line.checked_sub(1)?;
        let start_char = *self.line_start_chars.get(line_index)?;
        let char_index = start_char.checked_add(column.checked_sub(1)?)?;
        // end 位置是排他的：恰好落在 EOF（char_index == 字符总数）合法，
        // 返回总字节数——不混用字节/字符计数（二次评审 N7）
        match self.byte_offsets.get(char_index) {
            Some(o) => Some(*o),
            None if char_index == self.byte_offsets.len() => Some(self.total),
            None => None,
        }
    }

    /// 回填一个 span 的字节偏移；取不到返回 false（调用方把位置整段置 None——
    /// 绝不给错位置）。
    fn apply(&self, span: &mut crate::report::Span) -> bool {
        let (Some(s), Some(e)) = (
            self.offset(span.start.line, span.start.column),
            self.offset(span.end.line, span.end.column),
        ) else {
            return false;
        };
        span.start.offset = s;
        span.end.offset = e;
        true
    }
}

/// 修法草稿 → 审核项：token 行列经字符表换算为字节偏移；换算失败整条放弃
/// 修正详情（保留其余字段——取不到就不给，绝不给错位置）。
fn drafts_from_tokens(
    tokens: &[sqlparser::tokenizer::TokenWithSpan],
    models: &[&crate::model::StatementModel],
    char_map: &CharMap,
) -> Vec<crate::advisory::Advisory> {
    crate::parse::fix_scan::scan(tokens, models)
        .into_iter()
        .map(|mut draft| {
            let fix = draft.fix.take().and_then(|fix| {
                let start = char_map.offset(fix.start.0 as usize, fix.start.1 as usize);
                let end = char_map.offset(fix.end.0 as usize, fix.end.1 as usize);
                match (start, end) {
                    (Some(start), Some(end)) if start <= end => Some(crate::advisory::FixDetail {
                        start_byte: start as u64,
                        end_byte: end as u64,
                        replacement: fix.replacement,
                        safety: fix.safety,
                    }),
                    _ => None,
                }
            });
            crate::advisory::Advisory {
                rule: draft.rule,
                level: crate::advisory::AdvisoryLevel::Hint,
                message: draft.message,
                statement: draft.statement,
                location: None,
                params: draft.params,
                suggestion: draft.suggestion,
                fix,
            }
        })
        .collect()
}

/// 字节偏移回填：解析器给的行列按「字符」计（从 1 起），这里按字符表换算成
/// 字节偏移；换算越界或行列非法的位置整段丢弃（取不到就不给，绝不给错位置）。
fn map_positions(findings: &mut [Finding], sql: &str) {
    if !findings.iter().any(|f| f.location.is_some()) {
        return;
    }
    let map = CharMap::new(sql);
    for finding in findings.iter_mut() {
        let Some(span) = &mut finding.location else {
            continue;
        };
        if !map.apply(span) {
            finding.location = None;
        }
    }
}

// Statement 与 Span 只在测试里直接用到时才需要导入；这里保留 Params 的引用供后续扩展。
#[allow(unused)]
fn _assert_types(_: Params, _: Span, _: &Statement) {}

// ═════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod char_map_tests {
    use super::CharMap;

    // ---- 杀伤：engine.rs:1411:21 replace match guard
    //          char_index == self.byte_offsets.len() with true in CharMap::offset
    // "ab\ncd"（5 字节；行首字符 [0,3]）：end 恰落 EOF 合法返回总字节数；
    // char_index 越过全文必须 None——guard 恒真后 (1,7) 也返回 Some(5)，被杀。
    // 行越界与正常行内位置两钉防假绿。
    #[test]
    fn offset_rejects_out_of_range_positions() {
        let m = CharMap::new("ab\ncd");
        // end 恰落 EOF：合法，返回总字节数（排他 end，二次评审 N7 口径）
        assert_eq!(m.offset(2, 3), Some(5));
        // char_index 越过全文 → None（变异版 Some(5)）
        assert_eq!(m.offset(1, 7), None);
        // 行越界 → None
        assert_eq!(m.offset(5, 1), None);
        // 正常行内位置：第 2 行第 1 列 → 字节 3
        assert_eq!(m.offset(2, 1), Some(3));
    }
}
