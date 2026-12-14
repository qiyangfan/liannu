//! 解析门与深度防护（认识解析器类型的两个模块之一；另一个是 adapt.rs）。

pub(crate) mod depth;
pub(crate) mod gate;
pub(crate) mod render;

use crate::dialect::Dialect;

/// Dialect → 解析器方言。通用与标准方言不在这里（code-design 1：禁用通用方言）。
/// 原为 `Dialect::parser()`，归位到 parse/（ADR-0072）：方言目录不再认识解析器类型。
pub fn parser_for(dialect: Dialect) -> &'static dyn sqlparser::dialect::Dialect {
    match dialect {
        Dialect::Postgres => &sqlparser::dialect::PostgreSqlDialect {},
        Dialect::Mysql => &sqlparser::dialect::MySqlDialect {},
        Dialect::Oracle => &sqlparser::dialect::OracleDialect {},
        Dialect::Mssql => &sqlparser::dialect::MsSqlDialect {},
        Dialect::Sqlite => &sqlparser::dialect::SQLiteDialect {},
        Dialect::Clickhouse => &sqlparser::dialect::ClickHouseDialect {},
        Dialect::Duckdb => &sqlparser::dialect::DuckDbDialect {},
        Dialect::Snowflake => &sqlparser::dialect::SnowflakeDialect {},
        Dialect::Bigquery => &sqlparser::dialect::BigQueryDialect {},
        Dialect::Redshift => &sqlparser::dialect::RedshiftSqlDialect {},
        Dialect::Hive => &sqlparser::dialect::HiveDialect {},
        Dialect::Spark => &sqlparser::dialect::SparkSqlDialect {},
        Dialect::Databricks => &sqlparser::dialect::DatabricksDialect {},
        Dialect::Teradata => &sqlparser::dialect::TeradataDialect {},
    }
}

// 保留对 GenericDialect 的引用：文档说明「通用方言不登记」的对照物，避免误删。
const _: fn() = || {
    let _ = std::any::TypeId::of::<sqlparser::dialect::GenericDialect>();
};
