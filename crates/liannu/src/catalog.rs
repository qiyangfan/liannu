//! 表结构目录（002→003 ADR-0014）：第二个输入，带完整性三级标记。
//!
//! 目录是不完整也能用：不完整时语义规则不判「不存在」（D2）。分片可合并：后加入的
//! 覆盖先加入的同名对象，完整标记「全部完整才完整」。目录的摘要哈希进判定报告。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::InputError;

/// 列定义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Column {
    pub name: String,
    /// 类型文本（不做类型系统，只供 SEM.010 的类型族归并）。
    #[serde(default)]
    pub r#type: Option<String>,
    #[serde(default = "default_true")]
    pub nullable: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

fn default_true() -> bool {
    true
}

/// 外键（带基数）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ForeignKey {
    pub columns: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_schema: Option<String>,
    pub ref_table: String,
    pub ref_columns: Vec<String>,
    /// one_to_one / many_to_one / one_to_many。
    #[serde(default)]
    pub cardinality: String,
}

/// 索引 key part：普通列（可带前缀长度）或表达式。前缀只对列有意义，
/// 表达式 key part 携带前缀按输入错误拒绝（017 任务 2.3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IndexKeyPart {
    Column {
        name: String,
        /// 前缀长度（MySQL 的 `col(10)`）；1 起计。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prefix: Option<u64>,
    },
    /// 表达式 key part（函数索引等），原文文本按输入保留。
    Expression { text: String },
}

impl IndexKeyPart {
    /// 列形态的折叠名（表达式 part 返回 None：不参与「前导列匹配」）。
    pub fn column_name(&self) -> Option<&str> {
        match self {
            IndexKeyPart::Column { name, .. } => Some(name),
            IndexKeyPart::Expression { .. } => None,
        }
    }
}

/// 索引定义（017 D3）：稳定名称、唯一性、可选方法与有序 key parts。
/// 名称在表内唯一（折叠比较），key parts 至少一项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct IndexDefinition {
    pub name: String,
    #[serde(default)]
    pub unique: bool,
    /// 索引方法（btree、hash 一类文本；未知方法由消费方自行解释）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default)]
    pub key_parts: Vec<IndexKeyPart>,
}

/// 表定义（完整性标记在表级：`complete` 为假时不判「列不存在」；
/// `indexes_complete` 缺省为假：旧目录一律按索引信息不完整处理，017 D3）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Table {
    pub name: String,
    #[serde(default = "default_true")]
    pub complete: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_key: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub foreign_keys: Vec<ForeignKey>,
    #[serde(default)]
    pub columns: Vec<Column>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// 有序索引清单；只有 `indexes_complete` 为真时才能把「未列出」当「没有」。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub indexes: Vec<IndexDefinition>,
    #[serde(default)]
    pub indexes_complete: bool,
}

impl Table {
    /// 按名字找列（名字比较由调用方按方言语义折好再传）。
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }
}

/// schema 定义（完整性标记在 schema 级：不完整时不判「表不存在」）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Schema {
    pub name: String,
    #[serde(default = "default_true")]
    pub complete: bool,
    #[serde(default)]
    pub tables: Vec<Table>,
}

impl Schema {
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.name == name)
    }
}

/// 目录（全局：版本、方言、名字是否区分大小写、默认 schema、搜索路径）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Catalog {
    pub version: u32,
    #[serde(default)]
    pub dialect: Option<String>,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_schema: Option<String>,
    /// 搜索路径（未限定名按此顺序解析；缺省用 default_schema）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_path: Vec<String>,
    pub schemas: Vec<Schema>,
}

impl Catalog {
    /// 构造即校验（003 任务 2.2）：缺版本号、类型不对即拒并指明位置；未知字段忽略。
    /// 文档级 JSON 重复键拒绝（serde last-wins 会静默丢前值）。
    pub fn from_json(text: &str) -> Result<Catalog, InputError> {
        if let Some(key) = crate::envelope::duplicate_json_key(text) {
            return Err(InputError::new(format!(
                "duplicate JSON object key {key:?}"
            )));
        }
        let catalog: Catalog = serde_json::from_str(text)
            .map_err(|e| InputError::new(format!("catalog is not valid: {e}")))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn validate(&self) -> Result<(), InputError> {
        if self.version == 0 {
            return Err(InputError::new(
                "catalog.version must be a positive integer",
            ));
        }
        if self.schemas.is_empty() {
            return Err(InputError::new("catalog.schemas must not be empty"));
        }
        let mut seen = std::collections::BTreeSet::new();
        let table_mode = self.identity_mode();
        let column_mode = self.column_identity_mode();
        for schema in &self.schemas {
            if schema.name.trim().is_empty() {
                return Err(InputError::new("catalog.schemas[] contains an empty name"));
            }
            if !seen.insert(crate::dialect::pack::identifier_key(
                &schema.name,
                true,
                table_mode,
            )) {
                return Err(InputError::new(format!(
                    "catalog.schemas contains duplicate name \"{}\"",
                    schema.name
                )));
            }
            // 表与列的重名检查用折叠键：find_table 按折叠名查找，精确名的重复
            // 会产生折叠等价的两个候选，命中结果取决于顺序（评审发现 C-P3-1）
            let mut tables_seen = std::collections::BTreeSet::new();
            for table in &schema.tables {
                if table.name.trim().is_empty() {
                    return Err(InputError::new(format!(
                        "catalog.schemas[{}].tables contains an empty name",
                        schema.name
                    )));
                }
                if !tables_seen.insert(crate::dialect::pack::identifier_key(
                    &table.name,
                    true,
                    table_mode,
                )) {
                    return Err(InputError::new(format!(
                        "catalog.schemas[{}].tables contains duplicate name \"{}\"",
                        schema.name, table.name
                    )));
                }
                let mut columns_seen = std::collections::BTreeSet::new();
                for column in &table.columns {
                    if column.name.trim().is_empty() {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] contains an empty column name",
                            schema.name, table.name
                        )));
                    }
                    if !columns_seen.insert(crate::dialect::pack::identifier_key(
                        &column.name,
                        true,
                        column_mode,
                    )) {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] contains duplicate column \"{}\"",
                            schema.name, table.name, column.name
                        )));
                    }
                }
                // 索引构造校验（017 任务 2.3）：名称非空且表内唯一、key parts
                // 非空、前缀只允许出现在列 key part 上且至少为 1
                let mut indexes_seen = std::collections::BTreeSet::new();
                for index in &table.indexes {
                    if index.name.trim().is_empty() {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] contains an index with an empty name",
                            schema.name, table.name
                        )));
                    }
                    if !indexes_seen.insert(crate::dialect::pack::identifier_key(
                        &index.name,
                        true,
                        table_mode,
                    )) {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] contains duplicate index name \"{}\"",
                            schema.name, table.name, index.name
                        )));
                    }
                    if index.key_parts.is_empty() {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] index \"{}\" has no key parts",
                            schema.name, table.name, index.name
                        )));
                    }
                    for part in &index.key_parts {
                        if let IndexKeyPart::Column {
                            name,
                            prefix: Some(prefix),
                        } = part
                        {
                            if *prefix == 0 {
                                return Err(InputError::new(format!(
                                    "catalog.schemas[{}].tables[{}] index \"{}\" column \"{}\" has prefix length 0",
                                    schema.name, table.name, index.name, name
                                )));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// 分片合并（003 任务 2.3）：同名对象（按归一后的 schema 限定全名判断）后者覆盖；
    /// 完整标记全部完整才完整。
    pub fn merge(self, other: Catalog) -> Catalog {
        let mut merged = self;
        merged.case_sensitive = merged.case_sensitive || other.case_sensitive;
        merged.dialect = merged.dialect.or(other.dialect);
        merged.default_schema = merged.default_schema.or(other.default_schema);
        if merged.search_path.is_empty() {
            merged.search_path = other.search_path.clone();
        }
        let table_mode = merged.identity_mode();
        for oschema in other.schemas {
            // 同名判定与 find_table 同口径：折叠键（评审发现 C-P3-1）
            match merged.schemas.iter_mut().find(|s| {
                crate::dialect::pack::identifier_matches(
                    &s.name,
                    true,
                    &oschema.name,
                    true,
                    table_mode,
                )
            }) {
                Some(schema) => {
                    schema.complete = schema.complete && oschema.complete;
                    for otable in oschema.tables {
                        match schema.tables.iter_mut().find(|t| {
                            crate::dialect::pack::identifier_matches(
                                &t.name,
                                true,
                                &otable.name,
                                true,
                                table_mode,
                            )
                        }) {
                            Some(table) => {
                                // 后加入的覆盖：整表替换，但完整标记取与
                                table.complete = table.complete && otable.complete;
                                if !otable.columns.is_empty() {
                                    table.columns = otable.columns;
                                }
                                table.primary_key = otable
                                    .primary_key
                                    .clone()
                                    .or_else(|| table.primary_key.clone());
                                if !otable.foreign_keys.is_empty() {
                                    table.foreign_keys = otable.foreign_keys;
                                }
                                if !otable.tags.is_empty() {
                                    table.tags = otable.tags;
                                }
                                table.comment = otable.comment.clone().or(table.comment.clone());
                                // 索引完整性取逻辑 AND（017 D3：分片合并后仍不完整
                                // 就不得当完整）；同名索引后加入的定义覆盖同名旧定义
                                table.indexes_complete =
                                    table.indexes_complete && otable.indexes_complete;
                                for oindex in otable.indexes {
                                    match table.indexes.iter_mut().find(|i| {
                                        crate::dialect::pack::identifier_matches(
                                            &i.name,
                                            true,
                                            &oindex.name,
                                            true,
                                            table_mode,
                                        )
                                    }) {
                                        Some(index) => *index = oindex,
                                        None => table.indexes.push(oindex),
                                    }
                                }
                            }
                            None => schema.tables.push(otable),
                        }
                    }
                }
                None => merged.schemas.push(oschema),
            }
        }
        merged
    }

    /// 目录摘要（BLAKE3，规范序列化的哈希；进判定报告，同目录同摘要）。
    pub fn digest(&self) -> String {
        let text = serde_json::to_string(self).expect("catalog serialize");
        format!("blake3:{}", blake3::hash(text.as_bytes()).to_hex())
    }

    /// 目录内部对象身份的表类口径；未知方言沿用既有 ASCII 小写兜底。
    fn identity_mode(&self) -> crate::dialect::pack::MatchMode {
        match self
            .dialect
            .as_deref()
            .and_then(crate::dialect::Dialect::from_name)
        {
            Some(dialect) => dialect
                .pack()
                .identifier_matching
                .with_policy_stricter(self.case_sensitive)
                .table_mode(),
            None => crate::dialect::pack::FOLD_LOWER_FOLD,
        }
    }

    /// 目录列身份的列类口径；BigQuery 等列类语义与表类不同。
    fn column_identity_mode(&self) -> crate::dialect::pack::MatchMode {
        match self
            .dialect
            .as_deref()
            .and_then(crate::dialect::Dialect::from_name)
        {
            Some(dialect) => dialect
                .pack()
                .identifier_matching
                .with_policy_stricter(self.case_sensitive)
                .column_mode(),
            None => crate::dialect::pack::FOLD_LOWER_FOLD,
        }
    }

    /// 找表：带 schema 限定名在指定 schema 找；未限定名按搜索路径（缺省 default_schema）。
    /// 引用侧（schema/table）各带引号标记，匹配走方言包共享入口
    /// `identifier_matches`（023 D3）；`mode` 只用于目录对象，并已合成
    /// `case_sensitive` 策略。目录登记名是数据库 canonical 名，定义侧按原文参与比较。
    /// **Rust API 签名破坏**（023/ADR-0088，并入未发布 3.0.0）：旧签名
    /// `find_table(schema: Option<&str>, table: &str)` 无引号感知，一行式迁移——
    /// `find_table(schema.map(|s| (s, false)), (table, quoted), mode)`。
    /// 返回 None 表示「所在 schema 完整且没有该表」；Some(schema_not_complete) 表示
    /// 「schema 不完整，不能判不存在」——两者由调用方区分。
    pub fn find_table(
        &self,
        schema: Option<(&str, bool)>,
        table: (&str, bool),
        mode: crate::dialect::pack::MatchMode,
    ) -> TableLookup {
        let (table_name, table_quoted) = table;
        let candidates: Vec<&Schema> = match schema {
            Some((s, s_quoted)) => self
                .schemas
                .iter()
                .filter(|sc| {
                    // 登记名（schema/表）是数据库 canonical 名，定义侧按原文参与
                    // 比较；引用侧按其自身引号形态归一（023 逐侧归一）
                    crate::dialect::pack::identifier_matches(&sc.name, true, s, s_quoted, mode)
                })
                .collect(),
            None => {
                let mut path: Vec<String> = self.search_path.clone();
                if path.is_empty() {
                    if let Some(def) = &self.default_schema {
                        path.push(def.clone());
                    }
                }
                self.schemas
                    .iter()
                    .filter(|sc| {
                        path.iter().any(|path_schema| {
                            crate::dialect::pack::identifier_matches(
                                &sc.name,
                                false,
                                path_schema,
                                false,
                                mode,
                            )
                        })
                    })
                    .collect()
            }
        };
        if candidates.is_empty() {
            // schema 段存在与否：限定了 schema 而目录里没有该 schema → 目录可能不完整
            return TableLookup::SchemaMissing;
        }
        for sc in &candidates {
            if !sc.complete {
                return TableLookup::Incomplete;
            }
            if let Some(t) = sc.tables.iter().find(|t| {
                // 目录登记名按原文（canonical）参与比较，见上（023 逐侧归一）
                crate::dialect::pack::identifier_matches(
                    &t.name,
                    true,
                    table_name,
                    table_quoted,
                    mode,
                )
            }) {
                return TableLookup::Found(sc.name.clone(), t.clone());
            }
        }
        TableLookup::NotFound
    }
}

/// 表查找结果（完整性三级语义在这里体现）。
#[derive(Debug, Clone)]
pub enum TableLookup {
    Found(String, Table),
    /// 该 schema 完整但没有这张表 → 可判「表不存在」。
    NotFound,
    /// schema 不完整 → 不判不存在。
    Incomplete,
    /// 限定了 schema 但目录里没有该 schema → 目录可能不完整，不判不存在。
    SchemaMissing,
}

/// 目录的规范 JSON 形态（`catalog build` / `catalog pull` 的输出契约）。
pub fn to_canonical_json(catalog: &Catalog) -> String {
    serde_json::to_string(catalog).expect("catalog serialize")
}

/// 从建表语句生成目录（003 任务 2.5/2.6）：解析 CREATE TABLE（列、主键、可空、注释）。
/// 解析不了的语句如实报出（返回 None），不输出残缺目录。ALTER TABLE 的结构提取
/// 随 004 的规则框架扩展（表选项与索引可见性方言差异大）。
pub fn build_from_ddl(sql: &str, dialect: &str) -> Option<Catalog> {
    use sqlparser::ast::{CharacterLength, ColumnOption, DataType, Statement, TableConstraint};
    let dialect = crate::dialect::Dialect::from_name(dialect)?;
    let identifier_matching = dialect.pack().identifier_matching;
    let table_mode = identifier_matching.table_mode();
    let column_mode = identifier_matching.column_mode();
    let parsed =
        sqlparser::parser::Parser::parse_sql(crate::parse::parser_for(dialect), sql).ok()?;
    let mut tables: Vec<Table> = Vec::new();
    for stmt in &parsed {
        if let Statement::CreateTable(create) = stmt {
            let name = crate::adapt::object_name_parts(&create.name)
                .last()
                .map(|i| crate::dialect::pack::identifier_key(&i.text, i.quoted, table_mode))
                .unwrap_or_default();
            let mut columns: Vec<Column> = Vec::new();
            let mut primary_key: Option<Vec<String>> = None;
            for column_def in &create.columns {
                let col_name = crate::dialect::pack::identifier_key(
                    &column_def.name.value,
                    column_def.name.quote_style.is_some(),
                    column_mode,
                );
                let mut nullable = true;
                let mut is_pk = false;
                let mut comment = None;
                for opt in &column_def.options {
                    match &opt.option {
                        ColumnOption::NotNull => nullable = false,
                        ColumnOption::PrimaryKey(_) => {
                            is_pk = true;
                            nullable = false;
                        }
                        ColumnOption::Comment(c) => comment = Some(c.clone()),
                        _ => {}
                    }
                }
                let type_text = match &column_def.data_type {
                    DataType::BigInt(_) => "bigint".to_string(),
                    DataType::Int(_) | DataType::Integer(_) => "integer".to_string(),
                    DataType::Text => "text".to_string(),
                    DataType::Varchar(n) => match n {
                        Some(CharacterLength::IntegerLength { length, .. }) => {
                            format!("varchar({length})")
                        }
                        _ => "varchar".to_string(),
                    },
                    DataType::Boolean => "boolean".to_string(),
                    DataType::Timestamp(_, _) => "timestamp".to_string(),
                    DataType::Date => "date".to_string(),
                    DataType::Decimal(_) | DataType::Numeric(_) => "numeric".to_string(),
                    DataType::Real | DataType::Float(_) | DataType::Double(_) => "real".to_string(),
                    _ => column_def.data_type.to_string().to_ascii_lowercase(),
                };
                columns.push(Column {
                    name: col_name.clone(),
                    r#type: Some(type_text),
                    nullable,
                    tags: Vec::new(),
                    comment,
                });
                if is_pk {
                    primary_key = Some(vec![col_name]);
                }
            }
            for constraint in &create.constraints {
                if let TableConstraint::PrimaryKey(pk) = constraint {
                    let cols = index_column_names(&pk.columns, column_mode);
                    if !cols.is_empty() {
                        primary_key = Some(cols);
                    }
                }
            }
            // 建表语句内的索引约束（017 D3）：普通列索引可完整表达；表达式
            // key part 或未建模形态按「无法表达」处理——完整性降为 false，
            // 不静默丢弃后仍标完整（catalog 规格）
            let mut indexes: Vec<IndexDefinition> = Vec::new();
            let mut index_complete = true;
            for constraint in &create.constraints {
                let (index_name, unique, cols) = match constraint {
                    TableConstraint::Unique(u) => (
                        u.name.as_ref().or(u.index_name.as_ref()),
                        true,
                        index_key_parts(&u.columns, column_mode),
                    ),
                    TableConstraint::Index(i) => (
                        i.name.as_ref(),
                        false,
                        index_key_parts(&i.columns, column_mode),
                    ),
                    _ => (None, false, Vec::new()),
                };
                if cols.is_empty() {
                    continue;
                }
                // 表达式 key part（函数索引）：能记下原文，但完整性降级
                let has_expression = cols
                    .iter()
                    .any(|p| matches!(p, IndexKeyPart::Expression { .. }));
                let name = match index_name {
                    Some(n) => crate::dialect::pack::identifier_key(
                        &n.value,
                        n.quote_style.is_some(),
                        table_mode,
                    ),
                    None => cols
                        .iter()
                        .map(|p| p.column_name().unwrap_or("expr").to_string())
                        .collect::<Vec<_>>()
                        .join("_"),
                };
                if has_expression {
                    index_complete = false;
                }
                indexes.push(IndexDefinition {
                    name,
                    unique,
                    method: None,
                    key_parts: cols,
                });
            }
            tables.push(Table {
                name,
                complete: true,
                tags: Vec::new(),
                primary_key,
                foreign_keys: Vec::new(),
                columns,
                comment: None,
                indexes,
                indexes_complete: index_complete,
            });
        }
    }
    // 建表之外的索引形态（CREATE INDEX / ALTER TABLE / DROP INDEX）未建模：
    // 出现即把同表标记降级为不完整，防止「DDL 有但目录没记」被当成完整清单
    for stmt in &parsed {
        let affected: Option<String> = match stmt {
            Statement::CreateIndex(create) => Some(
                crate::adapt::object_name_parts(&create.table_name)
                    .last()
                    .map(|i| crate::dialect::pack::identifier_key(&i.text, i.quoted, table_mode))
                    .unwrap_or_default(),
            ),
            Statement::AlterTable(alter) => Some(
                crate::adapt::object_name_parts(&alter.name)
                    .last()
                    .map(|i| crate::dialect::pack::identifier_key(&i.text, i.quoted, table_mode))
                    .unwrap_or_default(),
            ),
            Statement::Drop { names, .. } => names.first().map(|n| {
                crate::adapt::object_name_parts(n)
                    .last()
                    .map(|i| i.text.clone())
                    .unwrap_or_default()
            }),
            _ => None,
        };
        if let Some(target) = affected {
            if let Some(table) = tables.iter_mut().find(|t| {
                crate::dialect::pack::identifier_matches(&t.name, true, &target, true, table_mode)
            }) {
                table.indexes_complete = false;
            }
        }
    }
    if tables.is_empty() {
        return None;
    }
    Some(Catalog {
        version: 1,
        dialect: Some(dialect.to_string()),
        case_sensitive: false,
        default_schema: None,
        search_path: Vec::new(),
        schemas: vec![Schema {
            name: "public".to_string(),
            complete: true,
            tables,
        }],
    })
}

/// 索引列清单 → key parts：普通列记名与前缀；表达式记原文（完整性由调用方降级）。
fn index_key_parts(
    columns: &[sqlparser::ast::IndexColumn],
    column_mode: crate::dialect::pack::MatchMode,
) -> Vec<IndexKeyPart> {
    columns
        .iter()
        .map(|c| match &c.column.expr {
            sqlparser::ast::Expr::Identifier(id) => IndexKeyPart::Column {
                name: crate::dialect::pack::identifier_key(
                    &id.value,
                    id.quote_style.is_some(),
                    column_mode,
                ),
                prefix: None,
            },
            other => IndexKeyPart::Expression {
                text: other.to_string(),
            },
        })
        .collect()
}

/// 主键列名（表达式主键记空串，由调用方判空丢弃）。
fn index_column_names(
    columns: &[sqlparser::ast::IndexColumn],
    column_mode: crate::dialect::pack::MatchMode,
) -> Vec<String> {
    columns
        .iter()
        .map(|c| match &c.column.expr {
            sqlparser::ast::Expr::Identifier(id) => crate::dialect::pack::identifier_key(
                &id.value,
                id.quote_style.is_some(),
                column_mode,
            ),
            _ => String::new(),
        })
        .collect()
}

/// 简单的键值映射（BTreeMap 保序，供序列化确定性）。
pub type OrderedColumns = BTreeMap<String, Column>;

#[cfg(test)]
mod tests {
    use super::*;

    /// 旧目录 JSON 不带索引字段：可读，索引为空且 indexes_complete=false
    /// （017 任务 2.1）。
    #[test]
    fn legacy_catalog_json_defaults_to_incomplete_indexes() {
        let text = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "complete": true,
                "tables": [{
                    "name": "orders",
                    "complete": true,
                    "columns": [{"name": "id", "type": "integer", "nullable": false}]
                }]
            }]
        }"#;
        let catalog = Catalog::from_json(text).expect("legacy catalog parses");
        let table = catalog.schemas[0].tables[0].clone();
        assert!(table.indexes.is_empty());
        assert!(!table.indexes_complete);
    }

    /// 完整索引清单：key 顺序与唯一性可读、序列化确定（017 任务 2.2）。
    #[test]
    fn complete_index_list_round_trips() {
        let text = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "tables": [{
                    "name": "orders",
                    "columns": [{"name": "id", "nullable": false}],
                    "indexes_complete": true,
                    "indexes": [
                        {"name": "orders_pk", "unique": true,
                         "key_parts": [{"kind": "column", "name": "id"}]},
                        {"name": "orders_customer", "unique": false,
                         "key_parts": [{"kind": "column", "name": "customer_id", "prefix": 10}]}
                    ]
                }]
            }]
        }"#;
        let catalog = Catalog::from_json(text).expect("catalog parses");
        let table = &catalog.schemas[0].tables[0];
        assert!(table.indexes_complete);
        assert_eq!(table.indexes.len(), 2);
        assert!(table.indexes[0].unique);
        assert_eq!(table.indexes[0].key_parts[0].column_name(), Some("id"));
        match &table.indexes[1].key_parts[0] {
            IndexKeyPart::Column { name, prefix } => {
                assert_eq!(name, "customer_id");
                assert_eq!(*prefix, Some(10));
            }
            other => panic!("expected column key part, got {other:?}"),
        }
        // 序列化确定：字段顺序固定
        let a = serde_json::to_string(&catalog).expect("serialize");
        let b = serde_json::to_string(&catalog).expect("serialize");
        assert_eq!(a, b);
    }

    /// 文档级 JSON 重复键拒绝：serde 的 last-wins 会静默丢前值（两个 tables 只剩
    /// 第二个），歧义文档不进判定面（与外壳/模型输入同口径）。
    #[test]
    fn duplicate_json_keys_are_rejected() {
        let raw = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "tables": [{"name": "a", "columns": [{"name": "id"}]}],
                "tables": [{"name": "b", "columns": [{"name": "id"}]}]
            }]
        }"#;
        let err = Catalog::from_json(raw).expect_err("duplicate key rejected");
        assert!(err.message.contains("duplicate JSON object key"), "{err:?}");
    }

    /// 构造校验：重复索引名、空 key parts、前缀 0 拒绝（017 任务 2.3）。
    #[test]
    fn invalid_index_definitions_are_rejected() {
        let duplicate = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "tables": [{
                    "name": "t",
                    "columns": [{"name": "id"}],
                    "indexes": [
                        {"name": "idx", "key_parts": [{"kind": "column", "name": "id"}]},
                        {"name": "IDX", "key_parts": [{"kind": "column", "name": "id"}]}
                    ]
                }]
            }]
        }"#;
        let err = Catalog::from_json(duplicate).expect_err("duplicate index rejected");
        assert!(err.message.contains("duplicate index name"), "{err:?}");

        let empty_parts = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "tables": [{
                    "name": "t",
                    "columns": [{"name": "id"}],
                    "indexes": [{"name": "idx", "key_parts": []}]
                }]
            }]
        }"#;
        let err = Catalog::from_json(empty_parts).expect_err("empty key parts rejected");
        assert!(err.message.contains("no key parts"), "{err:?}");

        let zero_prefix = r#"{
            "version": 1,
            "schemas": [{
                "name": "public",
                "tables": [{
                    "name": "t",
                    "columns": [{"name": "id"}],
                    "indexes": [{"name": "idx", "key_parts": [{"kind": "column", "name": "id", "prefix": 0}]}]
                }]
            }]
        }"#;
        let err = Catalog::from_json(zero_prefix).expect_err("zero prefix rejected");
        assert!(err.message.contains("prefix length 0"), "{err:?}");
    }

    /// 分片合并：indexes_complete 取逻辑 AND；同名索引后者覆盖（017 任务 2.4）。
    #[test]
    fn merge_takes_conservative_index_completeness() {
        let base = Catalog::from_json(
            r#"{
                "version": 1,
                "schemas": [{
                    "name": "public",
                    "tables": [{
                        "name": "orders",
                        "columns": [{"name": "id"}],
                        "indexes_complete": true,
                        "indexes": [{"name": "orders_pk", "unique": true, "key_parts": [{"kind": "column", "name": "id"}]}]
                    }]
                }]
            }"#,
        )
        .expect("base");
        let shard = Catalog::from_json(
            r#"{
                "version": 1,
                "schemas": [{
                    "name": "public",
                    "tables": [{
                        "name": "orders",
                        "columns": [{"name": "id"}],
                        "indexes_complete": false
                    }]
                }]
            }"#,
        )
        .expect("shard");
        let merged = base.merge(shard);
        let table = &merged.schemas[0].tables[0];
        assert!(
            !table.indexes_complete,
            "完整分片与不完整分片合并后仍不完整"
        );
        // 同名覆盖：分片里没有索引清单 → 原清单保留
        assert_eq!(table.indexes.len(), 1);

        // 同名索引：后加入的定义覆盖
        let base = Catalog::from_json(
            r#"{
                "version": 1,
                "schemas": [{
                    "name": "public",
                    "tables": [{
                        "name": "orders",
                        "columns": [{"name": "id"}],
                        "indexes_complete": true,
                        "indexes": [{"name": "ix", "unique": false, "key_parts": [{"kind": "column", "name": "id"}]}]
                    }]
                }]
            }"#,
        )
        .expect("base");
        let shard = Catalog::from_json(
            r#"{
                "version": 1,
                "schemas": [{
                    "name": "public",
                    "tables": [{
                        "name": "orders",
                        "columns": [{"name": "id"}],
                        "indexes_complete": true,
                        "indexes": [{"name": "ix", "unique": true, "key_parts": [{"kind": "column", "name": "customer_id"}]}]
                    }]
                }]
            }"#,
        )
        .expect("shard");
        let merged = base.merge(shard);
        let table = &merged.schemas[0].tables[0];
        assert!(table.indexes_complete);
        assert_eq!(table.indexes.len(), 1);
        assert!(table.indexes[0].unique);
        assert_eq!(
            table.indexes[0].key_parts[0].column_name(),
            Some("customer_id")
        );
    }

    /// DDL 抽取：普通列索引入清单；表达式索引与未建模语句降完整性（017 任务 2.2/2.4）。
    #[test]
    fn ddl_extraction_captures_indexes_and_degrades_on_unmodeled() {
        let catalog = build_from_ddl(
            "CREATE TABLE orders (id INT PRIMARY KEY, customer_id INT, KEY idx_customer (customer_id), UNIQUE KEY uk_code (code))",
            "mysql",
        )
        .expect("catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert!(table.indexes_complete);
        assert_eq!(table.indexes.len(), 2);
        assert!(table.indexes.iter().any(|i| i.name == "idx_customer"));

        // 表达式索引：能记下但完整性降级
        let catalog = build_from_ddl("CREATE TABLE t (id INT, KEY idx_expr ((id + 1)))", "mysql")
            .expect("catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert!(!table.indexes_complete);
        assert!(matches!(
            table.indexes[0].key_parts[0],
            IndexKeyPart::Expression { .. }
        ));

        // CREATE INDEX 语句未建模：同表完整性降级
        let catalog = build_from_ddl(
            "CREATE TABLE t (id INT); CREATE INDEX idx_id ON t (id);",
            "mysql",
        )
        .expect("catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert!(!table.indexes_complete);
    }

    /// 023：DDL 登记名按方言规则先落成数据库 canonical 名；引号形态保留原文。
    #[test]
    fn ddl_registration_uses_dialect_canonical_names() {
        let postgres =
            build_from_ddl("CREATE TABLE Foo (Bar INT)", "postgres").expect("postgres catalog");
        assert_eq!(postgres.schemas[0].tables[0].name, "foo");
        assert_eq!(postgres.schemas[0].tables[0].columns[0].name, "bar");

        let oracle =
            build_from_ddl("CREATE TABLE Foo (Bar INT)", "oracle").expect("oracle catalog");
        assert_eq!(oracle.schemas[0].tables[0].name, "FOO");
        assert_eq!(oracle.schemas[0].tables[0].columns[0].name, "BAR");

        let clickhouse = build_from_ddl("CREATE TABLE Foo (Bar String)", "clickhouse")
            .expect("clickhouse catalog");
        assert_eq!(clickhouse.schemas[0].tables[0].name, "Foo");
        assert_eq!(clickhouse.schemas[0].tables[0].columns[0].name, "Bar");
    }

    /// 023：精确方言允许 canonical 拼写不同但同折叠拼写的对象共存；合并不得
    /// 再按 ASCII 小写把两个合法身份压成一个。
    #[test]
    fn postgres_canonical_identity_survives_validation_and_merge() {
        let json = r#"{
            "version": 1,
            "dialect": "postgres",
            "default_schema": "public",
            "schemas": [{
                "name": "public",
                "complete": true,
                "tables": [{
                    "name": "Foo",
                    "complete": true,
                    "columns": [{"name": "id", "type": "integer"}]
                }, {
                    "name": "foo",
                    "complete": true,
                    "columns": [{"name": "id", "type": "text"}]
                }]
            }]
        }"#;
        let catalog = Catalog::from_json(json).expect("canonical names are distinct");
        let mode = crate::dialect::Dialect::Postgres
            .pack()
            .identifier_matching
            .with_policy_stricter(catalog.case_sensitive)
            .table_mode();
        assert!(matches!(
            catalog.find_table(Some(("public", false)), ("Foo", true), mode),
            TableLookup::Found(_, _)
        ));
        assert!(matches!(
            catalog.find_table(Some(("public", false)), ("foo", true), mode),
            TableLookup::Found(_, _)
        ));

        let other = Catalog::from_json(json).expect("shard");
        let merged = catalog.merge(other);
        assert_eq!(merged.schemas[0].tables.len(), 2);
    }

    // ── 变异测试补漏（夜批 2026-12-20）──────────────────────────────
    // 以下三条覆盖 Table::column/Schema::table 直查、DDL 列选项与类型变体
    // 映射、表级 PK 与 DROP 完整性降级。删臂类变异落到 `_ =>` 兜底（Display
    // 小写）时纯形态（TEXT/DATE/BOOLEAN/裸 TIMESTAMP）与兜底逐字节同——
    // 每个类型都带变体参数，让「臂文本」与「Display 小写」必然分歧。

    #[test]
    fn table_and_schema_lookup_by_exact_name() {
        let table = Table {
            name: "orders".to_string(),
            complete: true,
            tags: Vec::new(),
            primary_key: None,
            foreign_keys: Vec::new(),
            columns: vec![Column {
                name: "id".to_string(),
                r#type: Some("integer".to_string()),
                nullable: false,
                tags: Vec::new(),
                comment: None,
            }],
            comment: None,
            indexes: Vec::new(),
            indexes_complete: false,
        };
        let found = table.column("id").expect("column lookup should hit");
        assert_eq!(found.name, "id");
        assert!(table.column("missing").is_none());

        let schema = Schema {
            name: "public".to_string(),
            complete: true,
            tables: vec![table],
        };
        assert_eq!(
            schema
                .table("orders")
                .expect("table lookup should hit")
                .name,
            "orders"
        );
        assert!(schema.table("missing").is_none());
    }

    #[test]
    fn ddl_column_options_and_type_variants_map_to_catalog() {
        let catalog = build_from_ddl(
            "CREATE TABLE t (pid INT PRIMARY KEY, note VARCHAR(10) NOT NULL COMMENT '备注', \
             price DECIMAL(10,2), fee FLOAT, seen TIMESTAMP(6), big BIGINT(20))",
            "mysql",
        )
        .expect("mysql catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert_eq!(table.name, "t");
        assert_eq!(table.columns.len(), 6);
        let col = |name: &str| {
            table
                .columns
                .iter()
                .find(|c| c.name == name)
                .unwrap_or_else(|| panic!("column {name} missing"))
        };
        // 行内 PRIMARY KEY：同时给 primary_key 与 nullable=false
        let pid = col("pid");
        assert_eq!(pid.r#type.as_deref(), Some("integer"));
        assert!(!pid.nullable);
        assert_eq!(table.primary_key, Some(vec!["pid".to_string()]));
        // NOT NULL 与 COMMENT
        let note = col("note");
        assert_eq!(note.r#type.as_deref(), Some("varchar(10)"));
        assert!(!note.nullable);
        assert_eq!(note.comment.as_deref(), Some("备注"));
        assert_eq!(col("price").r#type.as_deref(), Some("numeric"));
        assert_eq!(col("fee").r#type.as_deref(), Some("real"));
        assert_eq!(col("seen").r#type.as_deref(), Some("timestamp"));
        assert_eq!(col("big").r#type.as_deref(), Some("bigint"));

        // 带长度单位的字符类型：VARCHAR(20 CHARACTERS) 必须落内臂出
        // "varchar(20)"，兜底小写 Display 会给 "varchar(20 characters)"
        let pg = build_from_ddl("CREATE TABLE t (name VARCHAR(20 CHARACTERS))", "postgres")
            .expect("postgres catalog built");
        let col_pg = &pg.schemas[0].tables[0].columns[0];
        assert_eq!(col_pg.name, "name");
        assert_eq!(col_pg.r#type.as_deref(), Some("varchar(20)"));
    }

    #[test]
    fn ddl_table_level_pk_and_drop_degrade_completeness() {
        let catalog = build_from_ddl(
            "CREATE TABLE t (id INT, code INT, PRIMARY KEY (id))",
            "mysql",
        )
        .expect("catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert_eq!(table.primary_key, Some(vec!["id".to_string()]));

        // DROP TABLE 未建模 → 同表完整性降级，不得仍标完整
        let catalog = build_from_ddl("CREATE TABLE t (id INT); DROP TABLE t;", "mysql")
            .expect("catalog built");
        let table = &catalog.schemas[0].tables[0];
        assert!(!table.indexes_complete);
    }
}
