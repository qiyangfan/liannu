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

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_length: 64 * 1024,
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
        })
    }

    /// 带行级过滤与列级权限的放行（006）：目录为第二个输入。策略含列级规则而
    /// 未给目录时按 CATALOG_REQUIRED 拒绝（fail-closed：看不见列就判断不了权限）；
    /// 策略不含列级规则时与 `guard` 逐字节相同。
    pub fn guard_with_catalog(
        &self,
        sql: &str,
        policy: &Policy,
        filter: &RowFilter,
        catalog: Option<&Catalog>,
    ) -> Result<Guarded, GuardError> {
        // ⓪ 过滤参数校验：非法参数报输入错误，不产出 SQL 文本
        filter.validate().map_err(GuardError::Input)?;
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
        if let Some(reason) = scope::why_not(&models) {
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
        self.inject_and_selfcheck(sql, policy, &parsed, filter, catalog, column_targets)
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
        let plan = scope::plan(model, alias, self.dialect.pack().ident_quote, filter);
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
        let Some(product_sql) = rewritten_stmt.and_then(|s| render::render(&s, &plan)) else {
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
        let equivalent = recheck_findings.is_empty()
            && same_statements(parsed, &recheck_parsed)
            && same_tables(parsed, &recheck_parsed);
        if !equivalent {
            return Err(GuardError::Engine(EngineError::new(
                "product self-check failed: the guarded SQL did not re-verify as equivalent",
            )));
        }
        Ok(Guarded::Execute {
            sql: product_sql,
            params: plan.params,
        })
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

/// 语句类型集合一致（按 kind 与查询体类别；比较去位置——注入谓词的括号
/// 会平移产物中引用的 span，位置不参与等价性，对抗评审缺陷 3）。
fn same_statements(a: &Parsed, b: &Parsed) -> bool {
    a.statements.len() == b.statements.len()
        && a.statements
            .iter()
            .zip(&b.statements)
            .all(|((_, x), (_, y))| {
                x.kind == y.kind
                    && x.queries
                        .iter()
                        .zip(y.queries.iter())
                        .all(|(qx, qy)| qx.body == qy.body)
            })
}

/// 表引用集合一致（catalog / schema / name 的文本与引号形态、种类；顺序一致——
/// 先序遍历稳定；位置不参与比较）。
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
                x.tables.len() == y.tables.len()
                    && x.tables
                        .iter()
                        .zip(y.tables.iter())
                        .all(|(tx, ty)| key(tx) == key(ty))
            })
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
