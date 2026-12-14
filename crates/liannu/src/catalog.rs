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

/// 表定义（完整性标记在表级：`complete` 为假时不判「列不存在」）。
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
    pub fn from_json(text: &str) -> Result<Catalog, InputError> {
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
        for schema in &self.schemas {
            if schema.name.trim().is_empty() {
                return Err(InputError::new("catalog.schemas[] contains an empty name"));
            }
            if !seen.insert(schema.name.to_lowercase()) {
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
                if !tables_seen.insert(table.name.to_lowercase()) {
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
                    if !columns_seen.insert(column.name.to_lowercase()) {
                        return Err(InputError::new(format!(
                            "catalog.schemas[{}].tables[{}] contains duplicate column \"{}\"",
                            schema.name, table.name, column.name
                        )));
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
        for oschema in other.schemas {
            // 同名判定与 find_table 同口径：折叠键（评审发现 C-P3-1）
            match merged
                .schemas
                .iter_mut()
                .find(|s| Self::schema_key(&s.name) == Self::schema_key(&oschema.name))
            {
                Some(schema) => {
                    schema.complete = schema.complete && oschema.complete;
                    for otable in oschema.tables {
                        match schema
                            .tables
                            .iter_mut()
                            .find(|t| t.name.to_lowercase() == otable.name.to_lowercase())
                        {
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

    /// 归一化的 schema 名键（折叠小写；调用方按方言语义决定是否已折）。
    fn schema_key(name: &str) -> String {
        name.to_lowercase()
    }

    /// 找表：带 schema 限定名在指定 schema 找；未限定名按搜索路径（缺省 default_schema）。
    /// 返回 None 表示「所在 schema 完整且没有该表」；Some(schema_not_complete) 表示
    /// 「schema 不完整，不能判不存在」——两者由调用方区分。
    pub fn find_table(&self, schema: Option<&str>, table: &str) -> TableLookup {
        let table_folded = table.to_lowercase();
        let candidates: Vec<&Schema> = match schema {
            Some(s) => self
                .schemas
                .iter()
                .filter(|sc| Self::schema_key(&sc.name) == Self::schema_key(s))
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
                        path.iter()
                            .any(|p| Self::schema_key(p) == Self::schema_key(&sc.name))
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
            if let Some(t) = sc
                .tables
                .iter()
                .find(|t| t.name.to_lowercase() == table_folded)
            {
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
    use sqlparser::ast::{CharacterLength, ColumnOption, DataType, Statement};
    let parsed = sqlparser::parser::Parser::parse_sql(
        crate::parse::parser_for(crate::dialect::Dialect::from_name(dialect)?),
        sql,
    )
    .ok()?;
    let mut tables: Vec<Table> = Vec::new();
    for stmt in &parsed {
        if let Statement::CreateTable(create) = stmt {
            let name = crate::adapt::object_name_parts(&create.name)
                .last()
                .map(|i| i.text.clone())
                .unwrap_or_default();
            let mut columns: Vec<Column> = Vec::new();
            let mut primary_key: Option<Vec<String>> = None;
            for column_def in &create.columns {
                let col_name = column_def.name.value.clone();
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
                    _ => column_def.data_type.to_string().to_lowercase(),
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
                if let sqlparser::ast::TableConstraint::PrimaryKey(pk) = constraint {
                    let cols: Vec<String> = pk
                        .columns
                        .iter()
                        .map(|c| match &c.column.expr {
                            sqlparser::ast::Expr::Identifier(id) => id.value.clone(),
                            _ => String::new(),
                        })
                        .collect();
                    if !cols.is_empty() {
                        primary_key = Some(cols);
                    }
                }
            }
            tables.push(Table {
                name,
                complete: true,
                tags: Vec::new(),
                primary_key,
                foreign_keys: Vec::new(),
                columns,
                comment: None,
            });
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

/// 简单的键值映射（BTreeMap 保序，供序列化确定性）。
pub type OrderedColumns = BTreeMap<String, Column>;
