// 只读探针：逐条解析语料，报告「完整解析 / 退化为未解析命令 / 报错」与语句类型。
// 支持解析器自带的全部 16 种方言。
use sqlparser::ast::Statement;
use sqlparser::dialect::*;
use sqlparser::parser::Parser;

fn kind(s: &Statement) -> String {
    match s {
        Statement::Query(_) => "query".to_string(),
        Statement::Insert(_) => "insert".to_string(),
        Statement::Update { .. } => "update".to_string(),
        Statement::Delete(_) => "delete".to_string(),
        Statement::CreateTable(_) => "create_table".to_string(),
        Statement::CreateIndex { .. } => "create_index".to_string(),
        Statement::CreateView { .. } => "create_view".to_string(),
        Statement::AlterTable { .. } => "alter_table".to_string(),
        Statement::Drop { .. } => "drop".to_string(),
        Statement::Truncate(_) => "truncate".to_string(),
        Statement::Set(_) => "set".to_string(),
        _ => format!("{s:?}")
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect::<String>()
            .to_lowercase(),
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let arg = argv.get(1).cloned().unwrap_or_default();
    let ast_mode = argv.get(2).map(|s| s == "ast").unwrap_or(false);
    let mut input = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).unwrap();
    let dialect: Box<dyn sqlparser::dialect::Dialect> = match arg.as_str() {
        "mysql" => Box::new(MySqlDialect {}),
        "postgres" | "postgresql" => Box::new(PostgreSqlDialect {}),
        "sqlite" => Box::new(SQLiteDialect {}),
        "oracle" => Box::new(OracleDialect),
        "mssql" => Box::new(MsSqlDialect {}),
        "clickhouse" => Box::new(ClickHouseDialect {}),
        "duckdb" => Box::new(DuckDbDialect),
        "snowflake" => Box::new(SnowflakeDialect),
        "bigquery" => Box::new(BigQueryDialect),
        "redshift" => Box::new(RedshiftSqlDialect {}),
        "hive" => Box::new(HiveDialect {}),
        "spark" => Box::new(SparkSqlDialect),
        "databricks" => Box::new(DatabricksDialect),
        "teradata" => Box::new(TeradataDialect {}),
        "ansi" => Box::new(AnsiDialect {}),
        "generic" => Box::new(GenericDialect),
        other => {
            eprintln!("unknown dialect {other}");
            std::process::exit(2);
        }
    };
    let lines: Vec<String> = input
        .split("\n<<<>>>\n")
        .enumerate()
        .map(|(i, sql)| match Parser::parse_sql(dialect.as_ref(), sql) {
            Ok(stmts) if stmts.is_empty() => format!("{i}\tEMPTY"),
            Ok(stmts) if ast_mode => {
                let rendered: Vec<String> = stmts.iter().map(|s| s.to_string()).collect();
                format!("{i}\tOK\t{}", rendered.join(" ;; "))
            }
            Ok(stmts) => {
                let kinds: Vec<String> = stmts.iter().map(kind).collect();
                if kinds.iter().any(|k| k == "command") {
                    format!("{i}\tCOMMAND\t{}", kinds.join(","))
                } else {
                    format!("{i}\tOK\t{}", kinds.join(","))
                }
            }
            Err(e) => {
                let msg: String = e.to_string().replace('\n', " ").chars().take(110).collect();
                format!("{i}\tERR\t{msg}")
            }
        })
        .collect();
    for line in lines {
        println!("{line}");
    }
}
