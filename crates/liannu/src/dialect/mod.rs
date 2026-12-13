//! 方言登记表与档位（ADR-0008）。
//!
//! 方言差异只进方言包（ADR-0009）：规则代码里出现方言分支即违规。14 种方言对应
//! 解析器 0.64.0 自带的 14 种真实数据库方言；通用与标准方言不是真实数据库，不登记。

pub mod data;
pub mod exec_syntax;
pub(crate) mod pack;

use serde::{Deserialize, Serialize};
use sqlparser::dialect::{
    BigQueryDialect, ClickHouseDialect, DatabricksDialect, DuckDbDialect, GenericDialect,
    HiveDialect, MsSqlDialect, MySqlDialect, OracleDialect, PostgreSqlDialect, RedshiftSqlDialect,
    SQLiteDialect, SnowflakeDialect, SparkSqlDialect, TeradataDialect,
};

pub use exec_syntax::{
    row_limit_clause, ExecutionSyntax, RowLimitCoexist, RowLimitForm, TimeoutSyntax,
};
pub use pack::{allow_key, DialectPack, LexProfile, NameCase};

/// 14 种方言。认证档两个（PostgreSQL、MySQL），实验档十二个。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    Postgres,
    Mysql,
    Oracle,
    Mssql,
    Sqlite,
    Clickhouse,
    Duckdb,
    Snowflake,
    Bigquery,
    Redshift,
    Hive,
    Spark,
    Databricks,
    Teradata,
}

impl Dialect {
    /// 对外名称（报告、命令行、语料里的方言标识）。
    pub fn name(self) -> &'static str {
        match self {
            Dialect::Postgres => "postgres",
            Dialect::Mysql => "mysql",
            Dialect::Oracle => "oracle",
            Dialect::Mssql => "mssql",
            Dialect::Sqlite => "sqlite",
            Dialect::Clickhouse => "clickhouse",
            Dialect::Duckdb => "duckdb",
            Dialect::Snowflake => "snowflake",
            Dialect::Bigquery => "bigquery",
            Dialect::Redshift => "redshift",
            Dialect::Hive => "hive",
            Dialect::Spark => "spark",
            Dialect::Databricks => "databricks",
            Dialect::Teradata => "teradata",
        }
    }

    /// 解析器方言。通用与标准方言不在这里（code-design 1：禁用通用方言）。
    pub(crate) fn parser(self) -> &'static dyn sqlparser::dialect::Dialect {
        match self {
            Dialect::Postgres => &PostgreSqlDialect {},
            Dialect::Mysql => &MySqlDialect {},
            Dialect::Oracle => &OracleDialect {},
            Dialect::Mssql => &MsSqlDialect {},
            Dialect::Sqlite => &SQLiteDialect {},
            Dialect::Clickhouse => &ClickHouseDialect {},
            Dialect::Duckdb => &DuckDbDialect {},
            Dialect::Snowflake => &SnowflakeDialect {},
            Dialect::Bigquery => &BigQueryDialect {},
            Dialect::Redshift => &RedshiftSqlDialect {},
            Dialect::Hive => &HiveDialect {},
            Dialect::Spark => &SparkSqlDialect {},
            Dialect::Databricks => &DatabricksDialect {},
            Dialect::Teradata => &TeradataDialect {},
        }
    }

    /// 证据等级：九种有官方裁判的方言为 A，五种 B 级（ADR-0010）。
    pub fn evidence(self) -> Evidence {
        match self {
            Dialect::Postgres
            | Dialect::Mysql
            | Dialect::Sqlite
            | Dialect::Duckdb
            | Dialect::Clickhouse
            | Dialect::Mssql
            | Dialect::Hive
            | Dialect::Spark
            | Dialect::Bigquery => Evidence::A,
            Dialect::Oracle
            | Dialect::Snowflake
            | Dialect::Redshift
            | Dialect::Databricks
            | Dialect::Teradata => Evidence::B,
        }
    }

    /// 内置函数登记表（002 D3）。编译期穷尽：加了方言不登记，这里就编译失败。
    pub fn registry(self) -> &'static crate::registry::Registry {
        match self {
            Dialect::Postgres => &data::registry_pg::REGISTRY,
            Dialect::Mysql => &data::registry_mysql::REGISTRY,
            Dialect::Oracle => &data::registry_oracle::REGISTRY,
            Dialect::Mssql => &data::registry_mssql::REGISTRY,
            Dialect::Sqlite => &data::registry_sqlite::REGISTRY,
            Dialect::Clickhouse => &data::registry_clickhouse::REGISTRY,
            Dialect::Duckdb => &data::registry_duckdb::REGISTRY,
            Dialect::Snowflake => &data::registry_snowflake::REGISTRY,
            Dialect::Bigquery => &data::registry_bigquery::REGISTRY,
            Dialect::Redshift => &data::registry_redshift_seed::REGISTRY,
            Dialect::Hive => &data::registry_hive::REGISTRY,
            Dialect::Spark => &data::registry_spark::REGISTRY,
            Dialect::Databricks => &data::registry_databricks::REGISTRY,
            Dialect::Teradata => &data::registry_teradata::REGISTRY,
        }
    }

    /// 方言登记表。编译期穷尽：加了方言不登记，这里就编译失败。
    pub fn pack(self) -> &'static DialectPack {
        match self {
            Dialect::Postgres => &data::postgres::PACK,
            Dialect::Mysql => &data::mysql::PACK,
            Dialect::Oracle => &data::oracle::PACK,
            Dialect::Mssql => &data::mssql::PACK,
            Dialect::Sqlite => &data::sqlite::PACK,
            Dialect::Clickhouse => &data::clickhouse::PACK,
            Dialect::Duckdb => &data::duckdb::PACK,
            Dialect::Snowflake => &data::snowflake::PACK,
            Dialect::Bigquery => &data::bigquery::PACK,
            Dialect::Redshift => &data::redshift::PACK,
            Dialect::Hive => &data::hive::PACK,
            Dialect::Spark => &data::spark::PACK,
            Dialect::Databricks => &data::databricks::PACK,
            Dialect::Teradata => &data::teradata::PACK,
        }
    }

    /// 全部方言（命令行 `dialects` 子命令与导出用，顺序固定）。
    pub fn all() -> &'static [Dialect] {
        &[
            Dialect::Postgres,
            Dialect::Mysql,
            Dialect::Oracle,
            Dialect::Mssql,
            Dialect::Sqlite,
            Dialect::Clickhouse,
            Dialect::Duckdb,
            Dialect::Snowflake,
            Dialect::Bigquery,
            Dialect::Redshift,
            Dialect::Hive,
            Dialect::Spark,
            Dialect::Databricks,
            Dialect::Teradata,
        ]
    }

    /// 按名称反查（命令行 `--dialect` 参数）。
    pub fn from_name(name: &str) -> Option<Dialect> {
        let folded = name.to_lowercase();
        Dialect::all().iter().copied().find(|d| d.name() == folded)
    }
}

impl std::fmt::Display for Dialect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// 方言档位（报告字段；002 起十四种方言一律为 certified——两档已被证据等级
/// 取代，ADR-0010；字段按 011 的弃用政策保留两个次版本后废弃）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Certified,
    Experimental,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::Certified => "certified",
            Tier::Experimental => "experimental",
        }
    }
}

/// 证据等级（ADR-0010）：A 级有官方裁判做差分，B 级靠对照解析器与官方文档。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Evidence {
    A,
    B,
}

impl Evidence {
    pub fn name(self) -> &'static str {
        match self {
            Evidence::A => "A",
            Evidence::B => "B",
        }
    }
}

// 保留对 GenericDialect 的引用：文档说明「通用方言不登记」的对照物，避免误删。
const _: fn() = || {
    let _ = std::any::TypeId::of::<GenericDialect>();
};
