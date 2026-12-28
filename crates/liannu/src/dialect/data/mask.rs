//! 脱敏形态表（方言事实，006）：逐方言登记五模板的形态；形态里出现的函数
//! 必须在该方言登记表里为「纯粹」（运行时逐一核对 + 静态测试双保险），缺失
//! 即 None（fail-closed，宁可拒绝不放行未脱敏的列）。redshift 种子登记表
//! 尚无可用字符串函数，全模板 None——随 002-2.4 全量登记表补齐。
//! 词边界语义：`{col}` 由引擎按原列引用文本填入；{p}/{s} 为保留位数。
//! 落位：数据随 dialect/data/ 目录约定（评审 2026-12-27 C-5 迁址）。

use super::super::Dialect;
use super::super::MaskForm;
use super::super::MaskTemplateKind;

macro_rules! mask_forms {
    ($($kind:ident => $sql:expr, [$($fns:expr),* $(,)?]),* $(,)?) => {
        &[$((MaskTemplateKind::$kind, MaskForm { sql: $sql, functions: &[$($fns),*] })),*]
    };
}

pub(crate) const POSTGRES_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "left({col}, {p}) || '***' || right({col}, {s})", ["left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
    Email => "'***' || substr({col}, position('@' in {col}))", ["substr"],
];

pub(crate) const MYSQL_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(LEFT({col}, {p}), '***', RIGHT({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "MD5({col})", ["md5"],
    Email => "CONCAT('***', SUBSTRING({col}, LOCATE('@', {col})))", ["concat", "substring", "locate"],
];

pub(crate) const SQLITE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "substr({col}, 1, {p}) || '***' || substr({col}, -{s})", ["substr"],
    FixedValue => "'{value}'", [],
    Email => "'***' || substr({col}, instr({col}, '@'))", ["substr", "instr"],
];

pub(crate) const DUCKDB_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(left({col}, {p}), '***', right({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
    Email => "'***' || substring({col}, instr({col}, '@'))", ["substring", "instr"],
];

pub(crate) const CLICKHOUSE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

pub(crate) const ORACLE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "substr({col}, 1, {p}) || '***' || substr({col}, -{s})", ["substr"],
    FixedValue => "'{value}'", [],
    Email => "'***' || substr({col}, instr({col}, '@'))", ["substr", "instr"],
];

pub(crate) const MSSQL_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(LEFT({col}, {p}), '***', RIGHT({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Email => "CONCAT('***', SUBSTRING({col}, CHARINDEX('@', {col}), 255))", ["concat", "substring", "charindex"],
];

pub(crate) const SNOWFLAKE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(left({col}, {p}), '***', right({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

pub(crate) const BIGQUERY_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(SUBSTR({col}, 1, {p}), '***', SUBSTR({col}, -{s}))", ["concat", "substring"],
    FixedValue => "'{value}'", [],
    Hash => "MD5({col})", ["md5"],
];

pub(crate) const HIVE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substr({col}, 1, {p}), '***', substr({col}, length({col}) - {s} + 1))", ["concat", "substr", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

pub(crate) const SPARK_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

pub(crate) const DATABRICKS_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

pub(crate) const TERADATA_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "SUBSTR({col}, 1, {p}) || '***' || SUBSTR({col}, LENGTH({col}) - {s} + 1)", ["substr", "length"],
    FixedValue => "'{value}'", [],
    Hash => "MD5({col})", ["md5"],
    Email => "'***' || SUBSTR({col}, POSITION('@' IN {col}))", ["substr", "position"],
];
/// 方言的脱敏形态（按模板取）。方言没有登记可用形态时返回 None——调用方
/// fail-closed，不放行未脱敏的列。
pub fn mask_form(dialect: Dialect, kind: MaskTemplateKind) -> Option<&'static MaskForm> {
    let table: &[(MaskTemplateKind, MaskForm)] = match dialect {
        Dialect::Postgres => POSTGRES_MASK,
        Dialect::Mysql => MYSQL_MASK,
        Dialect::Sqlite => SQLITE_MASK,
        Dialect::Duckdb => DUCKDB_MASK,
        Dialect::Clickhouse => CLICKHOUSE_MASK,
        Dialect::Oracle => ORACLE_MASK,
        Dialect::Mssql => MSSQL_MASK,
        Dialect::Snowflake => SNOWFLAKE_MASK,
        Dialect::Bigquery => BIGQUERY_MASK,
        Dialect::Hive => HIVE_MASK,
        Dialect::Spark => SPARK_MASK,
        Dialect::Databricks => DATABRICKS_MASK,
        Dialect::Teradata => TERADATA_MASK,
        // redshift：种子登记表无可用纯粹函数，全模板 None（fail-closed）
        Dialect::Redshift => &[],
    };
    table.iter().find(|(k, _)| *k == kind).map(|(_, form)| form)
}
