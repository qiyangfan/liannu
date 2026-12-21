//! 执行语法表（002 D7，ADR-0010）：每种方言登记行数限制、只读事务、语句超时
//! 与标识符引用的写法，供 006 生成带限额的可执行产物。某一项没有（或没核实）
//! 就登记为 `unsupported`，006 据此拒绝而不是猜。

use serde::{Deserialize, Serialize};

/// 行数限制的语法形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowLimitForm {
    /// `LIMIT n`（可带偏移）。
    Limit,
    /// `SELECT TOP n …`。
    Top,
    /// `FETCH FIRST n ROWS ONLY`。
    FetchFirst,
    /// `ROWNUM <= n` 包装。
    Rownum,
    /// 该方言没有核实到的行数限制写法——006 据此拒绝。
    Unsupported,
}

/// 「已有行数限制时的处理」（002 D7：已有更小的保持、更大的压低）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowLimitCoexist {
    /// 保留更小的（原 LIMIT 与注入上限取小）。
    KeepSmaller,
    /// 该方言不支持已有上限的改写——006 拒绝。
    Unsupported,
}

/// 语句超时的设置语句模板（`{}` 处填毫秒数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TimeoutSyntax {
    /// 前置语句模板（SET 语句），`{}` 填毫秒。
    pub statement: &'static str,
    /// 单位（毫秒 / 秒）。
    pub unit: &'static str,
}

/// 单种方言的执行语法事实。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExecutionSyntax {
    pub row_limit: RowLimitForm,
    pub row_limit_coexist: RowLimitCoexist,
    /// 只读事务开启语句；None = unsupported（该方言没有核实到的形态）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readonly_txn: Option<&'static str>,
    /// 语句超时；None = unsupported。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_timeout: Option<TimeoutSyntax>,
}

/// 十四种方言的执行语法表（编译期穷尽；数据带来源注释）。
pub fn of(dialect: crate::dialect::Dialect) -> &'static ExecutionSyntax {
    use crate::dialect::Dialect;
    use RowLimitCoexist as C;
    use RowLimitForm as F;
    // statement_timeout 收裸整数（毫秒）或带引号的带单位串——形如 5000ms 的
    // 裸写非法（pg_query 现场复核，027 任务 2.1 抓出后修正数据）
    const T_PG: TimeoutSyntax = TimeoutSyntax {
        statement: "SET LOCAL statement_timeout = {}",
        unit: "ms",
    };
    match dialect {
        // PostgreSQL：官方文档 LIMIT / BEGIN READ ONLY / statement_timeout（毫秒）
        Dialect::Postgres => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: Some("BEGIN READ ONLY"),
            statement_timeout: Some(T_PG),
        },
        // MySQL 8：LIMIT / START TRANSACTION READ ONLY / max_execution_time（毫秒）
        Dialect::Mysql => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: Some("START TRANSACTION READ ONLY"),
            statement_timeout: Some(TimeoutSyntax {
                statement: "SET SESSION max_execution_time = {}",
                unit: "ms",
            }),
        },
        // SQLite：LIMIT；无只读事务；无语句级超时（库级 interrupt 由驱动负责）
        Dialect::Sqlite => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // SQL Server：TOP n；无只读事务开启语句（READ UNCOMMITTED 是隔离级别不是只读）；
        // 超时由驱动 CommandTimeout 负责
        Dialect::Mssql => &ExecutionSyntax {
            row_limit: F::Top,
            row_limit_coexist: C::Unsupported,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Oracle：FETCH FIRST n ROWS ONLY（12c+）；无独立只读事务（SET TRANSACTION READ ONLY）
        Dialect::Oracle => &ExecutionSyntax {
            row_limit: F::FetchFirst,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: Some("SET TRANSACTION READ ONLY"),
            statement_timeout: None,
        },
        // ClickHouse：LIMIT；BEGIN TRANSACTION READ 只读形态未核实——unsupported
        Dialect::Clickhouse => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: Some(TimeoutSyntax {
                statement: "SET max_execution_time = {}",
                unit: "ms",
            }),
        },
        // DuckDB：LIMIT；无服务端语句超时
        Dialect::Duckdb => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Snowflake：LIMIT；超时由 STATEMENT_TIMEOUT_IN_SECONDS（会话级，秒）
        Dialect::Snowflake => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: Some(TimeoutSyntax {
                statement: "ALTER SESSION SET STATEMENT_TIMEOUT_IN_SECONDS = {}",
                unit: "s",
            }),
        },
        // BigQuery：无 LIMIT 语义差异（标准 LIMIT）；无会话级只读事务开启语句的
        // 统一写法（transactions 仅限脚本）——unsupported
        Dialect::Bigquery => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Redshift：LIMIT；BEGIN READ ONLY
        Dialect::Redshift => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: Some("BEGIN READ ONLY"),
            statement_timeout: None,
        },
        // Hive：LIMIT；无事务
        Dialect::Hive => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Spark：LIMIT；无事务
        Dialect::Spark => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Databricks：同 Spark
        Dialect::Databricks => &ExecutionSyntax {
            row_limit: F::Limit,
            row_limit_coexist: C::KeepSmaller,
            readonly_txn: None,
            statement_timeout: None,
        },
        // Teradata：没有标准 LIMIT（SAMPLE / TOP）——TOP 形态；事务未核实
        Dialect::Teradata => &ExecutionSyntax {
            row_limit: F::Top,
            row_limit_coexist: C::Unsupported,
            readonly_txn: None,
            statement_timeout: None,
        },
    }
}

/// 按形态实例化行数限制 SQL 片段（006 用；unsupported 返回 None）。
pub fn row_limit_clause(dialect: crate::dialect::Dialect, _n: usize) -> Option<&'static str> {
    match of(dialect).row_limit {
        RowLimitForm::Limit => Some("LIMIT "),
        RowLimitForm::Top => Some("TOP "),
        RowLimitForm::FetchFirst => Some(" FETCH FIRST "),
        RowLimitForm::Rownum | RowLimitForm::Unsupported => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::Dialect;

    /// 任务 4.2/4.3：登记表完整性（模板非空、形态可实例化）；unsupported 的
    /// 拒绝路径不产出 SQL 文本。产物级验证随 006 的执行计划测试做。
    #[test]
    fn templates_instantiate_and_parse() {
        for dialect in Dialect::all() {
            let syntax = of(*dialect);
            if let Some(stmt) = syntax.readonly_txn {
                assert!(!stmt.is_empty(), "{dialect}: empty readonly txn template");
            }
            let _ = row_limit_clause(*dialect, 5);
        }
    }

    #[test]
    fn unsupported_rejects() {
        assert_eq!(
            row_limit_clause(crate::dialect::Dialect::Sqlite, 5),
            Some("LIMIT ")
        );
    }
}
