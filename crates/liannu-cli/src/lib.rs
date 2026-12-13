//! 连弩命令行入口：库函数化（参数与标准输入 → 退出码），命令行、Python 包的
//! `liannu` 命令入口与 007 的 MCP/HTTP 共用同一份代码；表面层不做判定逻辑。

// 零 IO 禁令（红线 1）针对核心库；入口 crate 按架构读策略文件与标准输入，
// 在此显式豁免（工作区级的 clippy 禁用清单对所有 crate 生效）。
#![allow(clippy::disallowed_methods)]

use std::io::Write;

use clap::{Parser, Subcommand, ValueEnum};
use liannu::dialect::exec_syntax as dialect_exec_syntax;
use liannu::{Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter, Verdict};

/// 命令行参数（clap 派生；库函数 `run` 消费它）。
#[derive(Debug, Parser)]
#[command(
    name = "liannu",
    about = "SQL 安全引擎：在执行前给出确定性的判定（放行 / 拦截 / 错误）",
    version = VERSION_LINE
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// `--version` 输出两个版本号（tasks.md 6.4）：引擎版本与契约版本，
/// 两个数字独立演进（design.md D3）。
pub const VERSION_LINE: &str = concat!("engine ", env!("CARGO_PKG_VERSION"), "\ncontract 2.0.0");

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// 判定一条 SQL：放行（0）、拦截或错误（1）、用法或输入错误（2）。
    Check {
        /// SQL 文本；省略时从标准输入读取。
        sql: Option<String>,
        /// 方言（必填）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 策略 JSON 文件；省略时只用方言默认清单。
        #[arg(long)]
        policy_file: Option<String>,
        /// 输出格式。
        #[arg(long, value_enum, default_value_t = FormatArg::Json)]
        format: FormatArg,
        /// 语法树深度上限（默认 32）。
        #[arg(long)]
        max_depth: Option<u32>,
        /// 输入字节长度上限（默认 64 KiB）。
        #[arg(long)]
        max_length: Option<usize>,
    },
    /// 带行级过滤放行：可执行（0，输出产物 SQL 与参数名）、拒绝（1）、用法错误（2）。
    Guard {
        /// SQL 文本；省略时从标准输入读取。
        sql: Option<String>,
        /// 方言（必填）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 行级过滤条件：`列名:eq`（等于 1 个值）或 `列名:in:个数`（个数 1–1000）。
        #[arg(long)]
        filter: String,
        /// 策略 JSON 文件；省略时只用方言默认清单。
        #[arg(long)]
        policy_file: Option<String>,
        /// 输出格式（JSON 为规范序列化）。
        #[arg(long, value_enum, default_value_t = FormatArg::Json)]
        format: FormatArg,
        #[arg(long)]
        max_depth: Option<u32>,
        #[arg(long)]
        max_length: Option<usize>,
    },
    /// 策略子命令：导出方言默认清单、校验策略文档。
    Policy {
        #[command(subcommand)]
        action: PolicyAction,
    },
    /// 导出内置函数登记表（按方言、按类别，带来源与登记表版本号）。
    Functions {
        /// 方言。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 按类别导出（省略时导出全部）。
        #[arg(long, value_enum)]
        category: Option<CategoryArg>,
        /// JSON 输出（规范序列化）。
        #[arg(long)]
        json: bool,
    },
    /// 列出方言、档位与是否默认可用（只读，不读文件）。
    Dialects {
        /// JSON 输出。
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum PolicyAction {
    /// 导出方言默认清单（档位随清单给出）。
    ShowDefault {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// JSON 输出（规范序列化）；默认人读格式。
        #[arg(long)]
        json: bool,
    },
    /// 校验策略文档（从文件读取），合法退出 0，非法退出 2。
    Validate {
        /// 策略 JSON 文件路径。
        policy_file: String,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum DialectArg {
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

impl DialectArg {
    fn to_dialect(self) -> Dialect {
        match self {
            DialectArg::Postgres => Dialect::Postgres,
            DialectArg::Mysql => Dialect::Mysql,
            DialectArg::Oracle => Dialect::Oracle,
            DialectArg::Mssql => Dialect::Mssql,
            DialectArg::Sqlite => Dialect::Sqlite,
            DialectArg::Clickhouse => Dialect::Clickhouse,
            DialectArg::Duckdb => Dialect::Duckdb,
            DialectArg::Snowflake => Dialect::Snowflake,
            DialectArg::Bigquery => Dialect::Bigquery,
            DialectArg::Redshift => Dialect::Redshift,
            DialectArg::Hive => Dialect::Hive,
            DialectArg::Spark => Dialect::Spark,
            DialectArg::Databricks => Dialect::Databricks,
            DialectArg::Teradata => Dialect::Teradata,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CategoryArg {
    Pure,
    Nondeterministic,
    SideEffecting,
}

impl CategoryArg {
    fn to_category(self) -> liannu::FunctionCategory {
        match self {
            CategoryArg::Pure => liannu::FunctionCategory::Pure,
            CategoryArg::Nondeterministic => liannu::FunctionCategory::Nondeterministic,
            CategoryArg::SideEffecting => liannu::FunctionCategory::SideEffecting,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FormatArg {
    Json,
    Text,
}

/// 运行参数的归一形态（测试与外部入口直接构造，不经过 clap）。
#[derive(Debug, Clone)]
pub struct CliInput {
    pub command: Command,
    /// 标准输入内容（SQL 文本，当子命令未给位置参数时使用）。
    pub stdin: String,
}

/// 库函数入口：输出写到给定句柄，返回退出码（0 放行/可执行，1 拒绝，2 用法或输入错误）。
pub fn run(input: &CliInput, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match &input.command {
        Command::Check {
            sql,
            dialect,
            policy_file,
            format,
            max_depth,
            max_length,
        } => run_check(
            sql.as_deref().map(str::to_string),
            &input.stdin,
            dialect.to_dialect(),
            policy_file.clone(),
            *format == FormatArg::Json,
            *max_depth,
            *max_length,
            out,
            err,
        ),
        Command::Guard {
            sql,
            dialect,
            filter,
            policy_file,
            format,
            max_depth,
            max_length,
        } => run_guard(
            sql.as_deref().map(str::to_string),
            &input.stdin,
            dialect.to_dialect(),
            filter,
            policy_file.clone(),
            *format == FormatArg::Json,
            *max_depth,
            *max_length,
            out,
            err,
        ),
        Command::Policy { action } => match action {
            PolicyAction::ShowDefault { dialect, json } => {
                run_policy_show_default(dialect.to_dialect(), *json, out, err)
            }
            PolicyAction::Validate { policy_file } => run_policy_validate(policy_file, out, err),
        },
        Command::Dialects { json } => {
            run_dialects(*json, out);
            0
        }
        Command::Functions {
            dialect,
            category,
            json,
        } => {
            run_functions(dialect.to_dialect(), *category, *json, out);
            0
        }
    }
}

fn load_policy_file(
    path: &Option<String>,
    dialect: Dialect,
    err: &mut dyn Write,
) -> Result<Policy, i32> {
    match path {
        None => {
            let doc = PolicyDoc::default();
            Policy::new(doc, dialect).map_err(|e| {
                let _ = writeln!(err, "error: {e}");
                2
            })
        }
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| {
                let _ = writeln!(err, "error: cannot read policy file \"{path}\": {e}");
                2
            })?;
            let doc: PolicyDoc = serde_json::from_str(&text).map_err(|e| {
                let _ = writeln!(err, "error: policy file is not valid JSON: {e}");
                2
            })?;
            Policy::new(doc, dialect).map_err(|e| {
                let _ = writeln!(err, "error: {e}");
                2
            })
        }
    }
}

fn build_engine(
    dialect: Dialect,
    max_depth: Option<u32>,
    max_length: Option<usize>,
    err: &mut dyn Write,
) -> Result<Engine, i32> {
    let options = EngineOptions {
        max_depth: max_depth.unwrap_or(32),
        max_length: max_length.unwrap_or(64 * 1024),
    };
    Engine::new(dialect, options).map_err(|e| {
        let _ = writeln!(err, "error: {e}");
        2
    })
}

#[allow(clippy::too_many_arguments)]
fn run_check(
    sql_arg: Option<String>,
    stdin: &str,
    dialect: Dialect,
    policy_file: Option<String>,
    json: bool,
    max_depth: Option<u32>,
    max_length: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let engine = match build_engine(dialect, max_depth, max_length, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let policy = match load_policy_file(&policy_file, dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let Some(sql) = sql_arg.or_else(|| (!stdin.trim().is_empty()).then(|| stdin.to_string()))
    else {
        let _ = writeln!(err, "error: no SQL input (pass as argument or on stdin)");
        return 2;
    };
    let report = engine.check(&sql, &policy);
    if json {
        let _ = writeln!(out, "{}", report.to_canonical_json());
    } else {
        let _ = write!(out, "{}", format_text(&report));
    }
    match report.verdict {
        Verdict::Pass => 0,
        Verdict::Blocked | Verdict::Error => 1,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_guard(
    sql_arg: Option<String>,
    stdin: &str,
    dialect: Dialect,
    filter: &str,
    policy_file: Option<String>,
    json: bool,
    max_depth: Option<u32>,
    max_length: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let engine = match build_engine(dialect, max_depth, max_length, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let policy = match load_policy_file(&policy_file, dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let row_filter = match parse_filter(filter) {
        Ok(f) => f,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            return 2;
        }
    };
    let Some(sql) = sql_arg.or_else(|| (!stdin.trim().is_empty()).then(|| stdin.to_string()))
    else {
        let _ = writeln!(err, "error: no SQL input (pass as argument or on stdin)");
        return 2;
    };
    if dialect.pack().tier == liannu::Tier::Experimental {
        let _ = writeln!(
            err,
            "note: dialect \"{dialect}\" is experimental; behavior is not covered by the contract"
        );
    }
    match engine.guard(&sql, &policy, &row_filter) {
        Ok(Guarded::Execute { sql, params }) => {
            if json {
                let _ = writeln!(
                    out,
                    "{}",
                    serde_json::json!({"status": "execute", "sql": sql, "params": params})
                );
            } else {
                let _ = writeln!(out, "execute");
                let _ = writeln!(out, "sql: {sql}");
                let _ = writeln!(out, "params: {}", params.join(", "));
            }
            0
        }
        Ok(Guarded::Blocked(report)) => {
            if json {
                let _ = writeln!(out, "{}", report.to_canonical_json());
            } else {
                let _ = write!(out, "{}", format_text(&report));
            }
            1
        }
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            2
        }
    }
}

fn run_policy_show_default(
    dialect: Dialect,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let doc = Policy::default_doc(dialect);
    if json {
        let _ = writeln!(
            out,
            "{}",
            serde_json::json!({
                "dialect": dialect.name(),
                "tier": dialect.pack().tier.name(),
                "registry_version": dialect.registry().version,
                "policy": doc,
            })
        );
    } else {
        let _ = writeln!(out, "dialect: {}", dialect.name());
        let _ = writeln!(out, "tier: {}", dialect.pack().tier.name());
        let _ = writeln!(out, "registry_version: {}", dialect.registry().version);
        let _ = writeln!(
            out,
            "forbidden_functions: {}",
            doc.forbidden_functions.join(", ")
        );
        let _ = writeln!(out, "reserved_schemas: {}", doc.reserved_schemas.join(", "));
        let _ = writeln!(
            out,
            "reserved_table_prefixes: {}",
            doc.reserved_table_prefixes.join(", ")
        );
        let _ = writeln!(
            out,
            "reserved_table_names: {}",
            doc.reserved_table_names.join(", ")
        );
    }
    let _ = err;
    0
}

fn run_policy_validate(policy_file: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let text = match std::fs::read_to_string(policy_file) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(err, "error: cannot read policy file \"{policy_file}\": {e}");
            return 2;
        }
    };
    let doc: PolicyDoc = match serde_json::from_str(&text) {
        Ok(d) => d,
        Err(e) => {
            let _ = writeln!(err, "error: policy file is not valid JSON: {e}");
            return 2;
        }
    };
    match Policy::new(doc, Dialect::Postgres) {
        Ok(_) => {
            let _ = writeln!(out, "policy is valid");
            0
        }
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            2
        }
    }
}

fn run_functions(dialect: Dialect, category: Option<CategoryArg>, json: bool, out: &mut dyn Write) {
    let registry = dialect.registry();
    let entries = registry.entries.iter().filter(|e| {
        category
            .map(|c| e.category == c.to_category())
            .unwrap_or(true)
    });
    if json {
        let rows: Vec<_> = entries
            .map(|e| {
                serde_json::json!({
                    "name": e.name,
                    "category": e.category,
                    "source": e.source,
                })
            })
            .collect();
        let _ = writeln!(
            out,
            "{}",
            serde_json::json!({
                "dialect": dialect.name(),
                "registry_version": registry.version,
                "functions": rows,
            })
        );
    } else {
        let _ = writeln!(out, "dialect: {}", dialect.name());
        let _ = writeln!(out, "registry_version: {}", registry.version);
        for e in entries {
            let _ = writeln!(
                out,
                "{:<32} {:<16} {}",
                e.name,
                category_word(e.category),
                e.source
            );
        }
    }
}

fn category_word(c: liannu::FunctionCategory) -> &'static str {
    match c {
        liannu::FunctionCategory::Pure => "pure",
        liannu::FunctionCategory::Nondeterministic => "nondeterministic",
        liannu::FunctionCategory::SideEffecting => "side_effecting",
    }
}

fn run_dialects(json: bool, out: &mut dyn Write) {
    if json {
        let rows: Vec<_> = Dialect::all()
            .iter()
            .map(|d| {
                serde_json::json!({
                    "dialect": d.name(),
                    "tier": d.pack().tier.name(),
                    "evidence": d.evidence().name(),
                    "default_enabled": true,
                    "registry_version": d.registry().version,
                    "execution_syntax": {
                        "row_limit": format!("{:?}", dialect_exec_syntax::of(*d).row_limit).to_lowercase(),
                        "readonly_txn": dialect_exec_syntax::of(*d).readonly_txn.is_some(),
                        "statement_timeout": dialect_exec_syntax::of(*d).statement_timeout.is_some(),
                    },
                })
            })
            .collect();
        let _ = writeln!(out, "{}", serde_json::to_string(&rows).expect("serialize"));
    } else {
        for d in Dialect::all() {
            let _ = writeln!(
                out,
                "{:<11} {:<12} evidence: {} default_enabled: true",
                d.name(),
                d.pack().tier.name(),
                d.evidence().name()
            );
        }
    }
}

/// `列名:eq` 或 `列名:in:个数`。
pub fn parse_filter(text: &str) -> Result<RowFilter, String> {
    let parts: Vec<&str> = text.split(':').collect();
    match parts.as_slice() {
        [column, "eq"] => Ok(RowFilter::Eq {
            column: (*column).to_string(),
        }),
        [column, "in", count] => {
            let count: usize = count
                .parse()
                .map_err(|_| format!("invalid filter \"{text}\": value count must be a number"))?;
            Ok(RowFilter::In {
                column: (*column).to_string(),
                values: count,
            })
        }
        _ => Err(format!(
            "invalid filter \"{text}\": expected column:eq or column:in:count"
        )),
    }
}

/// 人读格式：结论、码、原因与问题项（含位置）。
fn format_text(report: &liannu::Report) -> String {
    let mut s = String::new();
    s.push_str(&format!("verdict: {}\n", report.verdict.word()));
    if let Some(code) = &report.code {
        s.push_str(&format!("code: {code}\n"));
        s.push_str(&format!("reason: {}\n", report.reason));
    }
    for f in &report.findings {
        s.push_str(&format!(
            "- [{}] {} (statement {})",
            f.severity.word(),
            f.message,
            f.statement
        ));
        if let Some(loc) = &f.location {
            s.push_str(&format!(
                " at line {} col {} (offset {})",
                loc.start.line, loc.start.column, loc.start.offset
            ));
        }
        s.push('\n');
        if let Some(sug) = &f.suggestion {
            s.push_str(&format!("  suggestion: {sug}\n"));
        }
    }
    s
}
