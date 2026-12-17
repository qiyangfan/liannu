//! 名字解析（ADR-0013）：作用域树 + 五遍算法。
//!
//! 输出一张归属表：每个列引用得到 已归属 / 有歧义 / 未找到 / 目录缺失 四种状态之一
//! （「说不清」永远是最后一种），并记下来源与路径。解析不了的标记而不猜；方言差异
//! 只通过事实表进入（名字比较语义），算法本身没有方言分支。

use serde::{Deserialize, Serialize};
use sqlparser::ast::{Expr, ObjectName, Query, Select, Statement, TableFactor, Visit, Visitor};

use crate::adapt::object_name_parts as object_parts;
use crate::catalog::{Catalog, Table as CatalogTable, TableLookup};
use crate::model::Ident;

/// 归属状态四种（「说不清」不混进「不存在」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResolveStatus {
    /// 已归属：引用落到某个来源的某个列。
    Resolved,
    /// 有歧义：本层多个来源都能提供该名字。
    Ambiguous,
    /// 未找到：所在作用域与可见来源完整，但没有该列。
    NotFound,
    /// 目录缺失：目录不在或不完整，说不清。
    CatalogMissing,
}

/// FROM 来源的五种归类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// 目录里的表。
    Table,
    /// CTE 引用。
    Cte,
    /// 派生表（子作用域）。
    Derived,
    /// 表函数。
    Function,
    /// 无法识别（解析得了但归类不了——fail-closed 的兜底）。
    Unrecognized,
}

/// 作用域的来源（SEM.013 文案区分真 CTE 与派生表别名；评审发现 D-8）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScopeOrigin {
    /// CTE 定义体。
    Cte,
    /// 派生表子查询。
    Derived,
}

/// 一个查询块（作用域）。
#[derive(Debug, Clone)]
pub struct Scope {
    /// 作用域序号（先序）。
    pub index: usize,
    /// 父作用域序号（根为 None）。
    pub parent: Option<usize>,
    /// 别名（派生表别名 / CTE 名）。
    pub alias: Option<Ident>,
    /// 作用域来源。
    pub origin: Option<ScopeOrigin>,
    /// FROM 来源：别名（小写折叠键）→ 归类。
    pub sources: Vec<SourceEntry>,
    /// 输出列（推断结果）。
    pub output_columns: Vec<OutputColumn>,
    /// 本作用域可见的 CTE（名、定义是否加引号；自身与祖先链）。
    pub visible_ctes: Vec<(String, bool)>,
}

/// FROM 的一项来源。
#[derive(Debug, Clone)]
pub struct SourceEntry {
    pub alias: Option<Ident>,
    /// 无别名时的表名（供限定名匹配）。
    pub name: Option<Ident>,
    pub kind: SourceKind,
    /// 派生表 / CTE 对应的子作用域序号。
    pub scope: Option<usize>,
    /// 目录里的表（kind=Table 且目录命中时填）。
    pub catalog_table: Option<CatalogTable>,
    /// 目录缺失标记。
    pub catalog_missing: bool,
}

/// 输出列（pass ③ 的结果）。
#[derive(Debug, Clone)]
pub struct OutputColumn {
    pub name: String,
    /// 来源表限定名（血缘用：表名 / CTE 名 / 派生表别名）。
    pub source_table: Option<String>,
    pub source_column: Option<String>,
    /// 直通列（`SELECT a FROM t` 的 a）才带；表达式列 None。
    pub is_passthrough: bool,
}

/// 一个列引用的归属记录（归属表的一行）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ResolvedColumn {
    /// 先序遍历的引用序号（逐字节稳定）。
    pub index: usize,
    /// 所属作用域序号。
    pub scope: usize,
    /// 引用文本（限定名带点）。
    pub text: String,
    /// 限定段（若有）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifier: Option<String>,
    /// 位置（行列从 1 计；字节偏移由 engine 回填——取不到则省略）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::report::Span>,
    pub status: ResolveStatus,
    /// 来源归类（resolved 时填）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceKind>,
    /// 归属的表 / CTE 名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// 目录里的列名（目录命中时）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    /// 走过的路径（相关子查询向上层数；0 = 本层）。
    pub depth: usize,
}

/// 归属表（挂在判定报告的可选 `resolved` 段）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ResolvedSection {
    pub scopes: Vec<ScopeSummary>,
    pub columns: Vec<ResolvedColumn>,
    /// 归属表（先序）里的表引用清单（003 任务 1.8）。
    pub tables: Vec<ResolvedTable>,
}

/// 作用域摘要。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ScopeSummary {
    pub index: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// 作用域来源（根作用域为 None）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<ScopeOrigin>,
}

/// 归属的表引用（带位置，先序）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ResolvedTable {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub kind: SourceKind,
    /// 目录里的表（命中时）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::report::Span>,
}

/// 归一化的名字键：目录的 case_sensitive 决定是否折叠（方言语义已并入目录）。
/// 折叠是 ASCII 折叠（KP-05）：Unicode 折叠会让非 ASCII 别名撞出错误目标。
fn name_key(name: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        name.to_string()
    } else {
        name.to_ascii_lowercase()
    }
}

/// 作用域树 + 五遍解析。解析失败（调用方保证解析门已过）不应发生。
pub(crate) fn resolve(stmt: &Statement, catalog: Option<&Catalog>) -> ResolvedSection {
    let mut builder = ScopeBuilder::new(catalog);
    let _ = stmt.visit(&mut builder);
    let mut section = builder.finish();
    // pass ④：列引用解析（在树建完、输出列推断完之后）
    builder.resolve_columns(&mut section);
    section
}

/// 归属表构建器：建作用域树（pass ①②）+ 输出列推断（pass ③）。
/// 分类全部在 pre_visit_table_factor 钩子里单遍完成（评审发现 C-P1-1：
/// classify 手动递归 + 遍历器自动下沉会把派生表子查询访问两遍，嵌套 N 层 2^N 遍）。
struct ScopeBuilder<'a> {
    catalog: Option<&'a Catalog>,
    scopes: Vec<Scope>,
    current: usize,
    /// 列引用（先序收集，最后统一解析）。
    column_refs: Vec<ColumnRef>,
    /// 派生表子作用域栈（pre 压、post 弹并回填来源）。
    derived_scopes: Vec<usize>,
    /// 待消费的 CTE 定义体（query 节点指针 → 名字、定义名是否加引号；指针匹配
    /// 无误消费——「下一个 Query」启发式会被定义体内的子查询误触发，评审发现
    /// N2/N3）。quoted 必须随名字存档：CTE 可见性按引号区分（name-resolution
    /// 规格与真引擎探针一致——PG 未引号折叠/引号原文，CH、MySQL 全精确）。
    pending_cte_bodies: Vec<(usize, String, bool)>,
    /// 正在遍历的 CTE 定义体（query 指针 → 作用域序号；post 按指针配对弹出）。
    active_cte_bodies: Vec<(usize, usize)>,
    /// CTE（名、定义是否加引号）→ 定义体作用域（引用侧据此继承输出列）。
    cte_defs: Vec<(String, bool, usize)>,
    /// 表引用清单（归属表的 tables 段；003 任务 1.8）。
    tables: Vec<ResolvedTable>,
}

struct ColumnRef {
    scope: usize,
    text: String,
    qualifier: Option<String>,
    span: Option<(u64, u64, u64, u64)>,
}

impl<'a> ScopeBuilder<'a> {
    fn new(catalog: Option<&'a Catalog>) -> Self {
        let root = Scope {
            index: 0,
            parent: None,
            alias: None,
            origin: None,
            sources: Vec::new(),
            output_columns: Vec::new(),
            visible_ctes: Vec::new(),
        };
        Self {
            catalog,
            scopes: vec![root],
            current: 0,
            column_refs: Vec::new(),
            derived_scopes: Vec::new(),
            pending_cte_bodies: Vec::new(),
            active_cte_bodies: Vec::new(),
            cte_defs: Vec::new(),
            tables: Vec::new(),
        }
    }

    fn push_scope(&mut self, alias: Option<Ident>, origin: ScopeOrigin) -> usize {
        let index = self.scopes.len();
        let parent = self.current;
        let visible_ctes = self.scopes[parent].visible_ctes.clone();
        self.scopes.push(Scope {
            index,
            parent: Some(parent),
            alias,
            origin: Some(origin),
            sources: Vec::new(),
            output_columns: Vec::new(),
            visible_ctes,
        });
        self.current = index;
        index
    }

    fn pop_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current].parent {
            self.current = parent;
        }
    }

    /// pass ②：归类一个 FROM 项（表 / 表函数 / 无法识别；CTE 与派生表在钩子里处理）。
    fn classify_table_factor(&mut self, factor: &TableFactor) {
        match factor {
            TableFactor::Table {
                name, args, alias, ..
            } => {
                let entry = if args.is_some() {
                    // 表函数（带参数的表名）——既记表引用又记函数调用（adapt 同款纪律）
                    SourceEntry {
                        alias: None,
                        name: object_last(name),
                        kind: SourceKind::Function,
                        scope: None,
                        catalog_table: None,
                        catalog_missing: true,
                    }
                } else {
                    let mut source = self.table_source(name);
                    if let Some(a) = alias {
                        source.alias = Some(Ident {
                            text: a.name.value.clone(),
                            quoted: a.name.quote_style.is_some(),
                            span: None,
                        });
                    }
                    source
                };
                if let Some(rt) = resolved_table_of(name, &entry) {
                    self.tables.push(rt);
                }
                self.scopes[self.current].sources.push(entry);
            }
            TableFactor::NestedJoin { .. } => {
                // 嵌套连接：成员 TableFactor 由遍历逐个触发本钩子归类
            }
            TableFactor::TableFunction { expr, alias, .. } => {
                let alias_ident = alias.as_ref().map(|a| Ident {
                    text: a.name.value.clone(),
                    quoted: a.name.quote_style.is_some(),
                    span: None,
                });
                self.scopes[self.current].sources.push(SourceEntry {
                    alias: alias_ident,
                    name: None,
                    kind: SourceKind::Function,
                    scope: None,
                    catalog_table: None,
                    catalog_missing: true,
                });
                let _ = expr;
            }
            TableFactor::UNNEST { alias, .. } => {
                let alias_ident = alias.as_ref().map(|a| Ident {
                    text: a.name.value.clone(),
                    quoted: a.name.quote_style.is_some(),
                    span: None,
                });
                self.scopes[self.current].sources.push(SourceEntry {
                    alias: alias_ident,
                    name: None,
                    kind: SourceKind::Function,
                    scope: None,
                    catalog_table: None,
                    catalog_missing: true,
                });
            }
            _ => {
                // OPEN / PIVOT / UNPIVOT 等形态：无法识别（fail-closed 标记）
                self.scopes[self.current].sources.push(SourceEntry {
                    alias: None,
                    name: None,
                    kind: SourceKind::Unrecognized,
                    scope: None,
                    catalog_table: None,
                    catalog_missing: true,
                });
            }
        }
    }

    /// 表名 → 目录表 / CTE / 无法识别。
    fn table_source(&mut self, name: &ObjectName) -> SourceEntry {
        let parts = object_parts(name);
        let last = parts.last().cloned();
        let schema: Option<String> = if parts.len() >= 2 {
            parts.get(parts.len() - 2).map(|i| i.text.clone())
        } else {
            None
        };
        let catalog_missing = self.catalog.is_none();
        // CTE 引用：裸名命中本作用域链可见的 CTE（先定义后引用）
        let is_cte = schema.is_none()
            && last
                .as_ref()
                .map(|i| self.is_visible_cte(&i.text, i.quoted))
                .unwrap_or(false);
        let catalog_table = if is_cte {
            None
        } else {
            self.lookup_catalog(schema.as_deref(), last.as_ref().map(|i| i.text.as_str()))
        };
        let found_in_catalog = catalog_table.is_some();
        SourceEntry {
            alias: None,
            name: last.clone(),
            kind: match (is_cte, found_in_catalog) {
                (true, _) => SourceKind::Cte,
                (false, true) => SourceKind::Table,
                (false, false) if catalog_missing => SourceKind::Unrecognized,
                (false, false) => SourceKind::Table,
            },
            // CTE 引用挂定义体作用域：输出列继承与列归属都经它走（评审发现 C-P1-2）
            scope: if is_cte {
                last.as_ref()
                    .and_then(|i| self.cte_scope_of(&i.text, i.quoted, self.current))
            } else {
                None
            },
            catalog_table,
            catalog_missing: catalog_missing || !found_in_catalog,
        }
    }

    /// CTE 名 → 定义体作用域。同名取最近一次定义，且定义体的注册作用域必须
    /// 在引用点的祖先链上——嵌套 WITH 的同名定义不会遮蔽外层引用
    ///（二次评审 N9）。
    /// CTE 可见性匹配。目录标为大小写敏感 → 全精确（CH、MySQL 实测语义）；
    /// 否则未引号折叠、引号原文（name-resolution 规格；PG 实测语义）。
    /// 折叠用 ASCII（KP-05 口径）。SQLite/DuckDB 连引号也折叠，属已知边缘，
    /// 语料零踩踏（三条 CTE 用例皆 PARSE_ERROR），登记不追。
    fn cte_matches(def: &str, def_quoted: bool, name: &str, quoted: bool, cs: bool) -> bool {
        if cs || def_quoted || quoted {
            def == name
        } else {
            def.eq_ignore_ascii_case(name)
        }
    }

    /// CTE 名 → 定义体作用域。同名取最近一次定义，且定义体的注册作用域必须
    /// 在引用点的祖先链上——嵌套 WITH 的同名定义不会遮蔽外层引用
    ///（二次评审 N9）。
    fn cte_scope_of(&self, name: &str, quoted: bool, from_scope: usize) -> Option<usize> {
        let cs = self.case_sensitive();
        let mut chain = std::collections::BTreeSet::new();
        let mut s = Some(from_scope);
        while let Some(i) = s {
            chain.insert(i);
            s = self.scopes[i].parent;
        }
        self.cte_defs
            .iter()
            .rev()
            .find(|(n, q, idx)| {
                Self::cte_matches(n, *q, name, quoted, cs)
                    && self.scopes[*idx]
                        .parent
                        .map(|p| chain.contains(&p))
                        .unwrap_or(false)
            })
            .map(|(_, _, idx)| *idx)
    }

    fn is_visible_cte(&self, name: &str, quoted: bool) -> bool {
        let cs = self.case_sensitive();
        self.scopes[self.current]
            .visible_ctes
            .iter()
            .any(|(c, q)| Self::cte_matches(c, *q, name, quoted, cs))
    }

    fn lookup_catalog(&self, schema: Option<&str>, table: Option<&str>) -> Option<CatalogTable> {
        let catalog = self.catalog?;
        let table = table?;
        match catalog.find_table(schema, table) {
            TableLookup::Found(_, t) => Some(t),
            _ => None,
        }
    }

    /// pass ③：输出列推断（选择列表逐项定名）。
    fn infer_output_columns(&mut self, select: &Select) {
        let scope = self.current;
        for item in &select.projection {
            match item {
                sqlparser::ast::SelectItem::UnnamedExpr(expr) => {
                    let (name, src) = expr_output_name(expr);
                    self.scopes[scope].output_columns.push(OutputColumn {
                        name,
                        source_table: src.0,
                        source_column: src.1,
                        is_passthrough: src.2,
                    });
                }
                sqlparser::ast::SelectItem::ExprWithAlias { expr, alias } => {
                    let (_n, src) = expr_output_name(expr);
                    self.scopes[scope].output_columns.push(OutputColumn {
                        name: alias.value.clone(),
                        source_table: src.0,
                        source_column: src.1,
                        is_passthrough: src.2,
                    });
                }
                sqlparser::ast::SelectItem::ExprWithAliases { expr, aliases } => {
                    let (name, src) = match aliases.first() {
                        Some(alias) => {
                            let (_n, src) = expr_output_name(expr);
                            (alias.value.clone(), src)
                        }
                        None => expr_output_name(expr),
                    };
                    self.scopes[scope].output_columns.push(OutputColumn {
                        name,
                        source_table: src.0,
                        source_column: src.1,
                        is_passthrough: src.2,
                    });
                }
                sqlparser::ast::SelectItem::QualifiedWildcard(_, _) => {
                    // 限定星号：目录在才能展开；解析成来源的全部列
                    self.expand_wildcard(scope, true);
                }
                sqlparser::ast::SelectItem::Wildcard(_) => {
                    self.expand_wildcard(scope, false);
                }
            }
        }
    }

    /// 星号按来源顺序展开；目录不在标 unexpanded（归属表里记 unknown）。
    fn expand_wildcard(&mut self, scope: usize, _qualified: bool) {
        let sources = self.scopes[scope].sources.clone();
        let catalog_ok = self.catalog.is_some();
        for entry in &sources {
            if let Some(table) = &entry.catalog_table {
                for col in &table.columns {
                    self.scopes[scope].output_columns.push(OutputColumn {
                        name: col.name.clone(),
                        source_table: Some(
                            entry
                                .name
                                .as_ref()
                                .map(|i| i.text.clone())
                                .unwrap_or_default(),
                        ),
                        source_column: Some(col.name.clone()),
                        is_passthrough: true,
                    });
                }
            } else if catalog_ok {
                // 目录在但来源不是目录表（CTE / 派生表）：从对应作用域的输出列继承
                if let Some(src_scope) = entry.scope {
                    for oc in self.scopes[src_scope].output_columns.clone() {
                        self.scopes[scope].output_columns.push(oc);
                    }
                } else {
                    self.scopes[scope].output_columns.push(OutputColumn {
                        name: "*".to_string(),
                        source_table: entry.name.as_ref().map(|i| i.text.clone()),
                        source_column: None,
                        is_passthrough: false,
                    });
                }
            } else {
                // 目录缺失：标 unexpanded
                self.scopes[scope].output_columns.push(OutputColumn {
                    name: "*".to_string(),
                    source_table: entry.name.as_ref().map(|i| i.text.clone()),
                    source_column: None,
                    is_passthrough: false,
                });
            }
        }
    }

    /// pass ④：解析全部列引用。
    fn resolve_columns(&self, section: &mut ResolvedSection) {
        for (index, r) in self.column_refs.iter().enumerate() {
            let result = self.resolve_one(r);
            let location = r.span.map(|(l1, c1, l2, c2)| crate::report::Span {
                start: crate::report::Position {
                    line: l1 as usize,
                    column: c1 as usize,
                    offset: 0,
                },
                end: crate::report::Position {
                    line: l2 as usize,
                    column: c2 as usize,
                    offset: 0,
                },
            });
            section.columns.push(ResolvedColumn {
                index,
                scope: r.scope,
                text: r.text.clone(),
                qualifier: r.qualifier.clone(),
                location,
                status: result.status,
                source: result.source,
                table: result.table,
                column: result.column,
                depth: result.depth,
            });
        }
    }

    fn resolve_one(&self, r: &ColumnRef) -> ResolveResult {
        // 限定名：找别名（别名优先；起别名后原表名不可用——001 口径）
        if let Some(qualifier) = &r.qualifier {
            let key = name_key(qualifier, self.case_sensitive());
            let mut scope = Some(r.scope);
            let mut depth = 0usize;
            while let Some(s) = scope {
                let matches: Vec<&SourceEntry> = self.scopes[s]
                    .sources
                    .iter()
                    .filter(|entry| {
                        entry
                            .alias
                            .as_ref()
                            .map(|a| name_key(&a.text, self.case_sensitive()) == key)
                            .unwrap_or(false)
                            || (entry.alias.is_none()
                                && entry
                                    .name
                                    .as_ref()
                                    .map(|n| name_key(&n.text, self.case_sensitive()) == key)
                                    .unwrap_or(false))
                    })
                    .collect();
                if matches.len() > 1 {
                    return ResolveResult::amb(ResolveKind::from_entry(matches[0]));
                }
                if let Some(entry) = matches.first() {
                    return self.column_in_entry(entry, r, depth);
                }
                // 向外层（相关子查询）
                scope = self.scopes[s].parent;
                depth += 1;
            }
            return ResolveResult::not_found(None);
        }
        // 未限定名：本层找、找不到去外层
        let key = name_key(&r.text, self.case_sensitive());
        let mut scope = Some(r.scope);
        let mut depth = 0usize;
        let mut last_single_source: Option<&SourceEntry> = None;
        while let Some(s) = scope {
            let mut hits: Vec<(&SourceEntry, &crate::catalog::Column)> = Vec::new();
            for entry in &self.scopes[s].sources {
                if let Some(table) = &entry.catalog_table {
                    for col in &table.columns {
                        if name_key(&col.name, self.case_sensitive()) == key {
                            hits.push((entry, col));
                        }
                    }
                } else if let Some(src_scope) = entry.scope {
                    // CTE / 派生表：从输出列继承
                    for oc in &self.scopes[src_scope].output_columns {
                        if name_key(&oc.name, self.case_sensitive()) == key {
                            hits.push((entry, &PLACEHOLDER_COL));
                        }
                    }
                }
            }
            if hits.len() > 1 {
                return ResolveResult::amb(ResolveKind::from_entry(hits[0].0));
            }
            if let Some((entry, col)) = hits.first() {
                return ResolveResult::ok(
                    ResolveKind::from_entry(entry),
                    entry_display_name(entry).unwrap_or_default(),
                    col.name.clone(),
                    depth,
                );
            }
            // 来源唯一时记下来：NotFound 的 SEM.002 报告需要知道「在哪张表里没找到」
            if self.scopes[s].sources.len() == 1 {
                last_single_source = self.scopes[s].sources.first();
            }
            // 本层输出别名可见性：只在排序子句里可见（pass ④ 事实表的严格版——
            // 表达式位置的别名引用按未找到处理，003 任务 1.6 的方言事实落方言包后扩展）
            scope = self.scopes[s].parent;
            depth += 1;
        }
        // 未找到：若沿途有唯一的目录来源，带上表名供 SEM.002 使用
        match last_single_source {
            Some(entry) if entry.catalog_table.is_some() => {
                ResolveResult::not_found(Some(ResolveKind::from_entry(entry)))
            }
            _ => ResolveResult::not_found(None),
        }
    }

    fn column_in_entry(&self, entry: &SourceEntry, r: &ColumnRef, depth: usize) -> ResolveResult {
        if let Some(table) = &entry.catalog_table {
            let key = name_key(&r.text, self.case_sensitive());
            let col = table
                .columns
                .iter()
                .find(|c| name_key(&c.name, self.case_sensitive()) == key);
            return match col {
                Some(col) => ResolveResult::ok(
                    ResolveKind::from_entry(entry),
                    entry_display_name(entry).unwrap_or_default(),
                    col.name.clone(),
                    depth,
                ),
                None => ResolveResult::not_found(Some(ResolveKind::from_entry(entry))),
            };
        }
        // CTE / 派生表：从对应作用域的输出列找
        if let Some(src_scope) = entry.scope {
            let key = name_key(&r.text, self.case_sensitive());
            let hits: Vec<&OutputColumn> = self.scopes[src_scope]
                .output_columns
                .iter()
                .filter(|oc| name_key(&oc.name, self.case_sensitive()) == key)
                .collect();
            return match hits.first() {
                Some(oc) => ResolveResult::ok(
                    ResolveKind::from_entry(entry),
                    entry_display_name(entry).unwrap_or_default(),
                    oc.name.clone(),
                    depth,
                ),
                None => ResolveResult::not_found(Some(ResolveKind::from_entry(entry))),
            };
        }
        // 目录缺失：说不清
        ResolveResult::catalog_missing()
    }

    fn case_sensitive(&self) -> bool {
        self.catalog.map(|c| c.case_sensitive).unwrap_or(false)
    }

    fn finish(&mut self) -> ResolvedSection {
        let scopes = self
            .scopes
            .iter()
            .map(|s| ScopeSummary {
                index: s.index,
                parent: s.parent,
                alias: s.alias.as_ref().map(|i| i.text.clone()),
                origin: s.origin,
            })
            .collect();
        ResolvedSection {
            scopes,
            columns: Vec::new(),
            tables: std::mem::take(&mut self.tables),
        }
    }
}

static PLACEHOLDER_COL: crate::catalog::Column = crate::catalog::Column {
    name: String::new(),
    r#type: None,
    nullable: true,
    tags: Vec::new(),
    comment: None,
};

struct ResolveResult {
    status: ResolveStatus,
    source: Option<SourceKind>,
    table: Option<String>,
    column: Option<String>,
    depth: usize,
}

impl ResolveResult {
    fn ok(kind: ResolveKind, table: String, column: String, depth: usize) -> Self {
        Self {
            status: ResolveStatus::Resolved,
            source: Some(kind.kind),
            table: Some(table),
            column: Some(column),
            depth,
        }
    }
    fn amb(kind: ResolveKind) -> Self {
        Self {
            status: ResolveStatus::Ambiguous,
            source: Some(kind.kind),
            table: kind.table,
            column: None,
            depth: 0,
        }
    }
    fn not_found(kind: Option<ResolveKind>) -> Self {
        Self {
            status: ResolveStatus::NotFound,
            source: kind.as_ref().map(|k| k.kind),
            table: kind.as_ref().and_then(|k| k.table.clone()),
            column: None,
            depth: 0,
        }
    }
    fn catalog_missing() -> Self {
        Self {
            status: ResolveStatus::CatalogMissing,
            source: None,
            table: None,
            column: None,
            depth: 0,
        }
    }
}

struct ResolveKind {
    kind: SourceKind,
    table: Option<String>,
}

impl ResolveKind {
    fn from_entry(entry: &SourceEntry) -> Self {
        Self {
            kind: entry.kind,
            table: entry_display_name(entry),
        }
    }
}

fn entry_display_name(entry: &SourceEntry) -> Option<String> {
    entry
        .alias
        .as_ref()
        .map(|a| a.text.clone())
        .or_else(|| entry.name.as_ref().map(|n| n.text.clone()))
}

/// 表达式的输出列名与直通信息（`SELECT a` → (a, (表?, a?, true))）。
fn expr_output_name(expr: &Expr) -> (String, (Option<String>, Option<String>, bool)) {
    match expr {
        Expr::Identifier(id) => (id.value.clone(), (None, Some(id.value.clone()), true)),
        Expr::CompoundIdentifier(parts) => {
            let last = parts.last().expect("non-empty").value.clone();
            let table = if parts.len() >= 2 {
                Some(parts[parts.len() - 2].value.clone())
            } else {
                None
            };
            let last_ref = last.clone();
            (last_ref, (table, Some(last), true))
        }
        other => (render_expr_brief(other), (None, None, false)),
    }
}

/// 表达式的简短文本（输出列的未命名兜底；不追求逐字节渲染）。
fn render_expr_brief(expr: &Expr) -> String {
    match expr {
        Expr::Value(v) => v.to_string(),
        _ => {
            // 用解析器的 Display（expr 级）；规范归一由指纹模块负责
            expr.to_string()
        }
    }
}

fn object_last(name: &ObjectName) -> Option<Ident> {
    object_parts(name).into_iter().last()
}

/// 表引用清单条目（目录命中带目录名；位置取末段名，取不到则省略）。
fn resolved_table_of(name: &ObjectName, entry: &SourceEntry) -> Option<ResolvedTable> {
    let parts = object_parts(name);
    let last = parts.last()?;
    let schema = if parts.len() >= 2 {
        parts.get(parts.len() - 2).map(|i| i.text.clone())
    } else {
        None
    };
    Some(ResolvedTable {
        name: last.text.clone(),
        schema,
        kind: entry.kind,
        catalog: entry.catalog_table.as_ref().map(|t| t.name.clone()),
        location: last.span.map(|(l1, c1, l2, c2)| crate::report::Span {
            start: crate::report::Position {
                line: l1 as usize,
                column: c1 as usize,
                offset: 0,
            },
            end: crate::report::Position {
                line: l2 as usize,
                column: c2 as usize,
                offset: 0,
            },
        }),
    })
}

impl<'a> Visitor for ScopeBuilder<'a> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        // CTE 定义体独立作用域（评审发现 C-P1-2；二次评审 N2/N3 改指针匹配）：
        // 注册时记下 with.cte_tables[i].query 的节点指针，遍历到达同一节点时
        // 按指针精确消费——定义体内的子查询永不误消费，多 CTE 与嵌套 WITH
        // 天然正确。名字在其定义体开始前才进入父作用域可见清单（先定义可见、
        // 自引用可见、后定义不可见——与递归 CTE 语义一致，二次评审 R1）。
        let ptr = query as *const Query as usize;
        if self
            .pending_cte_bodies
            .first()
            .map(|(p, _, _)| *p == ptr)
            .unwrap_or(false)
        {
            let (_, name, quoted) = self.pending_cte_bodies.remove(0);
            self.scopes[self.current]
                .visible_ctes
                .push((name.clone(), quoted));
            let alias = Ident {
                text: name.clone(),
                quoted,
                span: None,
            };
            let idx = self.push_scope(Some(alias), ScopeOrigin::Cte);
            self.cte_defs.push((name, quoted, idx));
            self.active_cte_bodies.push((ptr, idx));
        }
        if let Some(with) = &query.with {
            // 注册到队首（与 adapt 一致；三次评审缺陷 1 的 resolve 侧同步）：
            // 定义体内的 CTE 按树的先序先于外层未消费的兄弟被访问
            for (i, cte) in with.cte_tables.iter().enumerate() {
                self.pending_cte_bodies.insert(
                    i,
                    (
                        cte.query.as_ref() as *const Query as usize,
                        cte.alias.name.value.clone(),
                        cte.alias.name.quote_style.is_some(),
                    ),
                );
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, query: &Query) -> std::ops::ControlFlow<()> {
        // 指针配对：本节点若是某个 CTE 定义体，其作用域在此弹出
        let ptr = query as *const Query as usize;
        if self
            .active_cte_bodies
            .last()
            .map(|(p, _)| *p == ptr)
            .unwrap_or(false)
        {
            let (_, idx) = self.active_cte_bodies.pop().expect("checked");
            self.current = idx;
            self.pop_scope();
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> std::ops::ControlFlow<()> {
        // pass ②：所有 FROM 来源在遍历钩子里单遍归类（含嵌套连接的成员）
        match factor {
            TableFactor::Derived { alias, .. } => {
                let alias_ident = alias.as_ref().map(|a| Ident {
                    text: a.name.value.clone(),
                    quoted: a.name.quote_style.is_some(),
                    span: None,
                });
                // 来源条目先入父作用域，子作用域在遍历子查询期间承载
                self.scopes[self.current].sources.push(SourceEntry {
                    alias: alias_ident,
                    name: None,
                    kind: SourceKind::Derived,
                    scope: None,
                    catalog_table: None,
                    catalog_missing: false,
                });
                let idx = self.push_scope(None, ScopeOrigin::Derived);
                if let Some(alias_ident) = alias.as_ref().map(|a| Ident {
                    text: a.name.value.clone(),
                    quoted: a.name.quote_style.is_some(),
                    span: None,
                }) {
                    self.scopes[idx].alias = Some(alias_ident);
                }
                self.derived_scopes.push(idx);
            }
            other => self.classify_table_factor(other),
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_table_factor(&mut self, factor: &TableFactor) -> std::ops::ControlFlow<()> {
        if matches!(factor, TableFactor::Derived { .. }) {
            if let Some(idx) = self.derived_scopes.pop() {
                self.current = idx;
                self.pop_scope();
                // 子作用域回填给本层最后一个未回填的 Derived 来源（先序：最后一个即当前）
                for entry in self.scopes[self.current].sources.iter_mut().rev() {
                    if entry.kind == SourceKind::Derived && entry.scope.is_none() {
                        entry.scope = Some(idx);
                        break;
                    }
                }
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    fn post_visit_select(&mut self, select: &Select) -> std::ops::ControlFlow<()> {
        // pass ③：输出列推断放在 post——此时本作用域的来源（含派生表子作用域
        // 的输出列）已全部归类完成；子作用域的推断先于父作用域（后序）
        self.infer_output_columns(select);
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> std::ops::ControlFlow<()> {
        match expr {
            Expr::Identifier(id) => {
                self.column_refs.push(ColumnRef {
                    scope: self.current,
                    text: id.value.clone(),
                    qualifier: None,
                    span: adapt_span(id.span),
                });
            }
            Expr::CompoundIdentifier(parts) => {
                let last = parts.last().expect("non-empty").value.clone();
                let qualifier = if parts.len() >= 2 {
                    Some(parts[parts.len() - 2].value.clone())
                } else {
                    None
                };
                self.column_refs.push(ColumnRef {
                    scope: self.current,
                    text: last,
                    qualifier,
                    span: adapt_span(parts.last().expect("non-empty").span),
                });
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }

    fn pre_visit_relation(&mut self, _relation: &ObjectName) -> std::ops::ControlFlow<()> {
        std::ops::ControlFlow::Continue(())
    }
}

fn adapt_span(span: sqlparser::tokenizer::Span) -> Option<(u64, u64, u64, u64)> {
    if span.start.line == 0 || span.end.line == 0 {
        return None;
    }
    Some((
        span.start.line,
        span.start.column,
        span.end.line,
        span.end.column,
    ))
}

#[cfg(test)]
mod cte_matches_tests {
    use super::ScopeBuilder;

    /// 真引擎探针矩阵的回归钉（2026-12-16 四引擎实测）：
    /// PG=未引号折叠/引号原文；ClickHouse、MySQL 8.4(lctn=0)=全精确；
    /// SQLite/DuckDB 连引号也折叠——已知边缘，登记不追（见 cte_matches 文档）。
    #[test]
    fn cte_visibility_matches_engine_probes() {
        let m = |d: &str, dq: bool, n: &str, q: bool, cs: bool| {
            ScopeBuilder::cte_matches(d, dq, n, q, cs)
        };
        // 未引号定义 + 大小写不同引用：目录不区分大小写时命中（PG/SQLite 形态）
        assert!(m("kate", false, "KATE", false, false));
        // 引号定义 + 折叠引用：PG 报 relation 不存在——不得命中
        assert!(!m("Kate", true, "kate", false, false));
        // 未引号定义 + 引号引用：PG 报 relation 不存在——不得命中
        assert!(!m("kate", false, "Kate", true, false));
        // 大小写敏感目录：全精确（CH/MySQL 形态）
        assert!(!m("kate", false, "KATE", false, true));
        assert!(m("kate", false, "kate", false, true));
        // 引号两侧全等永远命中
        assert!(m("Kate", true, "Kate", true, false));
        // KP-05：ASCII 口径——开尔文 K(U+212A) 定义不撞普通 k 引用
        assert!(!m("\u{212A}ate", false, "kate", false, false));
    }
}
