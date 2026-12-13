//! 方言数据：每个方言一个文件，只有常量（code-design 1）。

pub mod bigquery;
pub mod clickhouse;
pub mod databricks;
pub mod duckdb;
pub mod hive;
pub mod mssql;
pub mod mysql;
pub mod oracle;
pub mod postgres;
pub mod redshift;
pub mod snowflake;
pub mod spark;
pub mod sqlite;
pub mod teradata;
