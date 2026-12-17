//! 引擎门面：构造与 check / guard 两个方法，把各层串成管线（code-design 3.1 / 3.4）。

use sqlparser::ast::{SetExpr, Statement};

use crate::catalog::Catalog;
use crate::dialect::{Dialect, Evidence, Tier};
use crate::error::{EngineError, GuardError, InputError};
use crate::model::StatementModel;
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
        let stmts: Vec<sqlparser::ast::Statement> =
            parsed.statements.iter().map(|(s, _)| s.clone()).collect();
        if stmts.is_empty() {
            return None;
        }
        let profile = crate::profile::profile(&stmts, sql);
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
        let (models, findings) = self.run_rules(&parsed, policy);
        self.build_report_with_extras(sql, &parsed, &models, findings, catalog)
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
        // ⓪ 过滤参数校验：非法参数报输入错误，不产出 SQL 文本
        filter.validate().map_err(GuardError::Input)?;
        // ① 同 check 的解析门；② 判定不是 PASS → Blocked，报告与直接判定逐字节相同
        let parsed = parse_gate(sql, self.dialect, &self.limits);
        let (models, mut findings) = self.run_rules(&parsed, policy);
        if !findings.is_empty() {
            let report = self.build_report(sql, &models, findings);
            return Ok(Guarded::Blocked(Box::new(report)));
        }
        // ③ scope::why_not：注入不了 → 报告追加 SCOPE_NOT_APPLIED → Blocked
        let Some(reason) = scope::why_not(&models) else {
            return self.inject_and_selfcheck(sql, policy, &parsed, &models, filter);
        };
        findings.push(Finding::new(
            Code::ScopeNotApplied,
            0,
            scope::scope_finding_params(reason),
        ));
        let report = self.build_report(sql, &models, findings);
        Ok(Guarded::Blocked(Box::new(report)))
    }

    /// ④ 注入计划 → ⑤ 渲染 → ⑥ 产物自检（code-design 3.4）。
    fn inject_and_selfcheck(
        &self,
        sql: &str,
        policy: &Policy,
        parsed: &Parsed,
        models: &[StatementModel],
        filter: &RowFilter,
    ) -> Result<Guarded, GuardError> {
        let (stmt, model) = parsed
            .statements
            .first()
            .cloned()
            .expect("why_not passed means at least one statement");
        let alias = render::main_table_alias(&stmt).map(|pi| Qualifier {
            text: pi.value,
            quote_style: pi.quote_style,
        });
        let plan = scope::plan(&model, alias, self.dialect.pack().ident_quote, filter);
        // ⑤ 渲染产物（scope::why_not 已排除不可注入形态；此处 None 按 fail-closed 拒绝）
        let Some(product_sql) = render::render(&stmt, &plan) else {
            let findings = vec![Finding::new(
                Code::ScopeNotApplied,
                0,
                scope::scope_finding_params(ScopeReason::UnsupportedBody),
            )];
            return Ok(Guarded::Blocked(Box::new(
                self.build_report(sql, models, findings),
            )));
        };
        // ⑥ 产物自检：对产物再判定一次（一次解析 + 一次规则，不重复解析）；
        //    不是 PASS，或语句类型与表引用变了 → 引擎错误，不交出 SQL
        let recheck_parsed = parse_gate(&product_sql, self.dialect, &self.limits);
        let (recheck_models, recheck_findings) = self.run_rules(&recheck_parsed, policy);
        let equivalent = recheck_findings.is_empty()
            && recheck_models.len() == models.len()
            && same_statements(models, &recheck_models)
            && same_tables(models, &recheck_models);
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
        let (models, findings) = self.run_rules(&parsed, policy);
        let report = self.build_report_with_extras(sql, &parsed, &models, findings, catalog);
        let mut semantic = Vec::new();
        let section = match &report.resolved {
            Some(section) => {
                crate::semantic::check(&models, section, catalog, &mut semantic);
                section.clone()
            }
            None => Default::default(),
        };
        // 血缘：根作用域的输出列（从归属表作用域 0 的输出推断；初版从归属表重建）
        let stmts: Vec<Statement> = parsed.statements.iter().map(|(s, _)| s.clone()).collect();
        let lineage_output = {
            // 根输出列：从语法树直接取（归属表 ScopeSummary 没带输出列；
            // 这里对第一条语句的根 SELECT 推断一次）
            let outputs = stmts
                .first()
                .and_then(|stmt| {
                    let Statement::Query(query) = stmt else {
                        return None;
                    };
                    let SetExpr::Select(select) = effective_body(&query.body) else {
                        return None;
                    };
                    Some(select.clone())
                })
                .map(|select| {
                    let mut outs: Vec<crate::resolve::OutputColumn> = Vec::new();
                    for item in &select.projection {
                        match item {
                            sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                                let (name, src) = expr_name(expr);
                                outs.push(crate::resolve::OutputColumn {
                                    name,
                                    source_table: src.0,
                                    source_column: src.1,
                                    is_passthrough: src.2,
                                });
                            }
                            sqlparser::ast::SelectItem::ExprWithAlias { expr, alias } => {
                                let (_n, src) = expr_name(expr);
                                outs.push(crate::resolve::OutputColumn {
                                    name: alias.value.clone(),
                                    source_table: src.0,
                                    source_column: src.1,
                                    is_passthrough: src.2,
                                });
                            }
                            _ => outs.push(crate::resolve::OutputColumn {
                                name: "*".to_string(),
                                source_table: None,
                                source_column: None,
                                is_passthrough: false,
                            }),
                        }
                    }
                    outs
                })
                .unwrap_or_default();
            let mut outputs = outputs;
            // 直通列的 source_table 从归属表回填（归属不了的保持 None）
            if let Some(section) = &report.resolved {
                for oc in outputs.iter_mut() {
                    if oc.source_table.is_none() {
                        if let Some(col) = &oc.source_column {
                            for rc in &section.columns {
                                if rc.column.as_deref() == Some(col.as_str())
                                    && rc.status == crate::resolve::ResolveStatus::Resolved
                                {
                                    oc.source_table = rc.table.clone();
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            crate::lineage::lineage(&section, &outputs)
        };
        let profile = crate::profile::profile(&stmts, sql);
        // 修法草稿（021 autofix）：token 级扫描给出行列区间，字节化用与位置
        // 回填同一张字符表；字节化不了的草稿不给修法（advisory 照常出现）。
        let char_map = CharMap::new(sql);
        // 修法草稿 → 预构建审核项（字节化在此完成；级别由 advisory 合并时按
        // 策略覆盖）。字节化不了的草稿不带修法，问题项照常出现。
        let drafts: Vec<crate::advisory::Advisory> =
            crate::parse::fix_scan::scan(&crate::parse::tokenize_sql(self.dialect, sql), &models)
                .into_iter()
                .map(|mut d| {
                    let fix = d.fix.take().and_then(|f| {
                        let start = char_map.offset(f.start.0 as usize, f.start.1 as usize);
                        let end = char_map.offset(f.end.0 as usize, f.end.1 as usize);
                        match (start, end) {
                            (Some(s), Some(e)) if s <= e => Some(crate::advisory::FixDetail {
                                start_byte: s as u64,
                                end_byte: e as u64,
                                replacement: f.replacement,
                                safety: f.safety,
                            }),
                            _ => None,
                        }
                    });
                    crate::advisory::Advisory {
                        rule: d.rule,
                        level: crate::advisory::AdvisoryLevel::Hint,
                        message: d.message,
                        statement: d.statement,
                        location: None,
                        params: d.params,
                        suggestion: d.suggestion,
                        fix,
                    }
                })
                .collect();
        let mut advisory_report = crate::advisory::run_advisories(
            sql,
            self.dialect,
            &models,
            &semantic,
            catalog,
            advisory_options,
            &profile,
            &drafts,
        );
        // 位置回填：语义问题项、审核问题项与归属表的 span 同样按输入文本换算——
        // offset 不得输出假 0（评审发现 C-P2-2/D-6）；换算不了的位置整段省略
        for advisory in &mut advisory_report.advisories {
            if let Some(span) = &mut advisory.location {
                if !char_map.apply(span) {
                    advisory.location = None;
                }
            }
        }
        for finding in &mut semantic {
            if let Some(span) = &mut finding.location {
                if !char_map.apply(span) {
                    finding.location = None;
                }
            }
        }
        let mut report = report;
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
        crate::Analysis {
            report,
            semantic,
            advisory: advisory_report,
            lineage: lineage_output,
            profile,
        }
    }

    /// 解析门产物 + 七条规则：models 与 findings 一起返回（guard 需要区分
    /// 「判定已拦」与「判定通过但注入不了」两种拒绝）。
    fn run_rules(&self, parsed: &Parsed, policy: &Policy) -> (Vec<StatementModel>, Vec<Finding>) {
        if !parsed.findings.is_empty() {
            return (Vec::new(), parsed.findings.clone());
        }
        let models: Vec<StatementModel> =
            parsed.statements.iter().map(|(_, m)| m.clone()).collect();
        let mut findings = Vec::new();
        for model in &models {
            rules::judge(model, policy, &mut findings);
        }
        (models, findings)
    }

    fn build_report(&self, sql: &str, models: &[StatementModel], findings: Vec<Finding>) -> Report {
        self.build_report_with_extras(sql, &Parsed::empty(), models, findings, None)
    }

    fn build_report_with_extras(
        &self,
        sql: &str,
        parsed: &Parsed,
        models: &[StatementModel],
        mut findings: Vec<Finding>,
        catalog: Option<&Catalog>,
    ) -> Report {
        // 位置回填：行列号按输入文本换算（取不到位置的项保持省略）
        map_positions(&mut findings, sql);
        let infos: Vec<StatementInfo> = models
            .iter()
            .enumerate()
            .map(|(i, m)| StatementInfo {
                index: i,
                kind: m.kind.word(),
                readonly: m.kind.readonly(),
            })
            .collect();
        let main_table = models
            .first()
            .and_then(|m| m.main_table.as_ref())
            .map(public_table_ref);
        let tables: Vec<TableRef> = models
            .iter()
            .flat_map(|m| m.tables.iter())
            .map(public_table_ref)
            .collect();
        // 归属表只在被请求时出现；解析失败时不出现（003 任务 1.8）
        let mut resolved = None;
        let mut catalog_digest = None;
        if catalog.is_some() && !parsed.findings.is_empty() {
            // 解析门未过：resolved 不出现
        } else if let Some(catalog) = catalog {
            let mut section = crate::resolve::ResolvedSection::default();
            let mut scope_base = 0usize;
            for stmt in parsed.statements.iter().map(|(s, _)| s) {
                let mut sec = crate::resolve::resolve(stmt, Some(catalog));
                // 多语句合并：作用域序号按语句加基址偏移（评审发现 C-P3-2——
                // 每条语句的 scopes 都从 0 编号，直接 extend 会让 columns[].scope
                // 指到别的语句的作用域）
                let scope_count = sec.scopes.len();
                if scope_base > 0 {
                    for scope in &mut sec.scopes {
                        scope.index += scope_base;
                        if let Some(parent) = scope.parent.as_mut() {
                            *parent += scope_base;
                        }
                    }
                    for column in &mut sec.columns {
                        column.scope += scope_base;
                    }
                }
                section.columns.extend(sec.columns);
                section.scopes.extend(sec.scopes);
                section.tables.extend(sec.tables);
                scope_base += scope_count;
            }
            resolved = Some(section);
            catalog_digest = Some(catalog.digest());
        }
        Report::build_with_extras(
            self.dialect,
            self.tier,
            self.evidence,
            infos,
            main_table,
            tables,
            findings,
            resolved,
            catalog_digest,
        )
    }
}

/// 语句类型集合一致（按 kind 与查询体类别；比较去位置——注入谓词的括号
/// 会平移产物中引用的 span，位置不参与等价性，对抗评审缺陷 3）。
fn same_statements(a: &[StatementModel], b: &[StatementModel]) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| {
        x.kind == y.kind
            && x.queries
                .iter()
                .zip(y.queries.iter())
                .all(|(qx, qy)| qx.body == qy.body)
    })
}

/// 表引用集合一致（catalog / schema / name 的文本与引号形态、种类；顺序一致——
/// 先序遍历稳定；位置不参与比较）。
fn same_tables(a: &[StatementModel], b: &[StatementModel]) -> bool {
    let key = |t: &crate::model::TableRef| {
        (
            t.catalog.as_ref().map(|i| (i.text.clone(), i.quoted)),
            t.schema.as_ref().map(|i| (i.text.clone(), i.quoted)),
            t.name.text.clone(),
            t.name.quoted,
            t.kind,
        )
    };
    a.iter().zip(b.iter()).all(|(x, y)| {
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
