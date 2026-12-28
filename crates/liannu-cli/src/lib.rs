//! 连弩命令行入口：库函数化（参数与标准输入 → 退出码），命令行、Python 包的
//! `liannu` 命令入口与 007 的 MCP/HTTP 共用同一份代码；表面层不做判定逻辑。

// 零 IO 禁令（红线 1）针对核心库；入口 crate 按架构读策略文件与标准输入，
// 在此显式豁免（工作区级的 clippy 禁用清单对所有 crate 生效）。
#![allow(clippy::disallowed_methods)]

use std::borrow::Cow;
use std::io::{Read, Write};

pub mod mcp;

use clap::{Parser, Subcommand, ValueEnum};
use liannu::{Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc, RowFilter, Verdict};
use serde::Deserialize;

/// 完整命令行参数结构，供二进制、Python 门面与库调用共用。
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

/// `--version` 输出引擎、契约与 C ABI 版本，三个数字独立演进（009 design.md D3）。
pub const VERSION_LINE: &str = concat!(
    "engine ",
    env!("CARGO_PKG_VERSION"),
    "\ncontract 3.0.0\nc_abi 2"
);

/// 完整命令集合，由 `Cli` 解析并由 `run` 执行。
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
    /// SQL 审核：问题项达到失败线时退出 1，输入或用法错误退出 2。
    Lint {
        /// SQL 文件（可多次给定）；省略时从标准输入读取。
        #[arg(value_name = "PATH")]
        files: Vec<String>,
        /// 方言；可省略并从输入首行的 liannu:dialect 声明或配置文件读取。
        #[arg(long, value_enum)]
        dialect: Option<DialectArg>,
        /// 工作区根（009 就近发现的上界；缺省按 Git 仓库根/主目录推定）。
        #[arg(long)]
        root: Option<String>,
        /// 触发失败的最低级别（默认 warning）。
        #[arg(long, value_enum, default_value = "warning")]
        fail_on: LintFailLevel,
        /// 启用迁移文件审核包。
        #[arg(long, value_enum)]
        profile: Option<LintProfileArg>,
        /// 目录 JSON 文件。
        #[arg(long)]
        catalog: Option<String>,
        /// 输出规范 JSON 报告。
        #[arg(long)]
        json: bool,
    },
    /// 带行级过滤放行：可执行（0，输出产物 SQL 与参数名）、拒绝（1）、用法错误（2）。
    Guard {
        /// SQL 文本；省略时从标准输入读取。
        sql: Option<String>,
        /// 方言（必填）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 行级过滤条件：`列名:eq`（等于 1 个值）或 `列名:in:个数`（个数 1–1000）。
        /// 省略时走列级放行通道（无行级过滤；列级权限与脱敏照常生效）。
        #[arg(long)]
        filter: Option<String>,
        /// 策略 JSON 文件；省略时只用方言默认清单。
        #[arg(long)]
        policy_file: Option<String>,
        /// 目录 JSON 文件（列级权限需要：策略含列级规则而未给目录即拒绝）。
        #[arg(long)]
        catalog: Option<String>,
        /// 主体属性 name=value（可重复；value 先按 JSON 解析）。
        #[arg(long)]
        principal: Vec<String>,
        /// 主体属性 JSON 文件，与 --principal 互斥。
        #[arg(long)]
        principal_file: Option<String>,
        /// 输出格式（JSON 为规范序列化）。
        #[arg(long, value_enum, default_value_t = FormatArg::Json)]
        format: FormatArg,
        #[arg(long)]
        max_depth: Option<u32>,
        #[arg(long)]
        max_length: Option<usize>,
    },
    /// 自动修正（021）：把审核问题项携带的修法应用回文件。缺省只报告不改
    /// 文件；`--fix` 只应用安全修法并写回；`--unsafe` 才应用不安全修法；
    /// `--fix-dry-run` 只输出改动差异。文件读写只在 CLI 边界。
    Fix {
        /// 方言（必填）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// SQL 文件（可多次给定）。
        #[arg(long)]
        file: Vec<String>,
        /// 策略 JSON 文件；省略时只用方言默认清单。
        #[arg(long)]
        policy_file: Option<String>,
        /// 应用不安全修法（会改变执行结果）。
        #[arg(long)]
        unsafe_fixes: bool,
        /// 只输出改动差异，不写文件。
        #[arg(long)]
        fix_dry_run: bool,
        /// 实际写回发生了变化的文件。
        #[arg(long)]
        fix: bool,
        #[arg(long)]
        max_depth: Option<u32>,
        #[arg(long)]
        max_length: Option<usize>,
    },
    /// 工作负载分析（019）：分析调用方导入的执行样本与聚合观测（JSON 文件
    /// 或标准输入）。不连接数据库；`--collect` 的采集开关默认关闭，开启但
    /// 无已配置适配器时返回稳定配置错误。退出码：PASS 0 / BLOCKED 1 / 错误 2。
    Workload {
        /// 规范化工作负载输入 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 宿主采集开关（默认关闭；开启需要已配置的外部适配器）。
        #[arg(long)]
        collect: bool,
    },
    /// 策略子命令：导出方言默认清单、校验策略文档。
    Policy {
        #[command(subcommand)]
        action: PolicyAction,
    },
    /// 统一分析（003）：判定 + 语义 + 血缘 + 画像，一次解析；`--catalog` 给目录 JSON。
    Analyze {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        sql: Option<String>,
        #[arg(long)]
        policy_file: Option<String>,
        /// 目录 JSON 文件（可选）。
        #[arg(long)]
        catalog: Option<String>,
        /// 输出形态：json / text / markdown / mermaid。
        #[arg(long, value_enum, default_value_t = ExplainFormatArg::Json)]
        format: ExplainFormatArg,
    },
    /// 血缘（003）：`--dialect` 与 SQL；输出三种形态。
    Lineage {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        sql: Option<String>,
        /// 目录 JSON 文件（可选）。
        #[arg(long)]
        catalog: Option<String>,
        #[arg(long, value_enum, default_value_t = ExplainFormatArg::Json)]
        format: ExplainFormatArg,
    },
    /// 语义解释报告（003；018 迁移：旧 `explain` 改名）：汇成说明
    /// （文字 / JSON / Markdown / Mermaid），契约 `interpretation/1`。
    Interpret {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        sql: Option<String>,
        #[arg(long)]
        policy_file: Option<String>,
        #[arg(long)]
        catalog: Option<String>,
        #[arg(long, value_enum, default_value_t = ExplainFormatArg::Text)]
        format: ExplainFormatArg,
    },
    /// 查询计划分析（018）：解析调用方提供的数据库计划产物，契约
    /// `query-plan-analysis/1`；不连接数据库、不执行 SQL。
    Explain {
        /// 方言（必填）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 计划格式标识（必填；如 postgres-json、mysql-tree）。
        #[arg(long)]
        plan_format: String,
        /// 计划文件路径（必填；文件读取只在 CLI 边界）。
        #[arg(long)]
        plan_file: String,
        /// 产品/格式版本（SQLite 与文本轮廓必填）。
        #[arg(long)]
        plan_version: Option<String>,
        /// 计划来源类别（缺省 estimated）。
        #[arg(long, value_enum, default_value_t = PlanSourceArg::Estimated)]
        source_kind: PlanSourceArg,
        /// 输出格式（json 为规范形态；text 打印状态与发现摘要）。
        #[arg(long, value_enum, default_value_t = FormatArg::Json)]
        format: FormatArg,
        /// 载荷字节上限（默认 16 MiB，硬上限内）。
        #[arg(long)]
        max_payload_bytes: Option<usize>,
        /// PLAN.003 的最小估算/实际行数偏差比例（未给则停用该规则）。
        #[arg(long)]
        plan003_ratio_min: Option<u32>,
    },
    /// 配置文件驱动的判定（009）：`.liannu.yaml`/`.liannu.json` 的就近发现与合并。
    Config {
        /// 显式配置文件（缺省时按就近发现收集配置链）。
        #[arg(long)]
        config: Option<String>,
        /// 工作区根（缺省按 Git 仓库根/主目录推定）。
        #[arg(long)]
        root: Option<String>,
        /// 打印解析并合并后的生效配置。
        #[arg(long)]
        show: bool,
    },
    /// 导出结构定义（009）：配置文件的 JSON Schema，编辑器用它做补全与校验。
    Schema {
        /// 导出目标。
        #[arg(value_enum)]
        target: SchemaTarget,
    },
    /// 格式化 SQL（005）：标准输入或文件参数；`--write` 写回文件。
    Format {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// SQL 文件；省略时读标准输入。
        sql_file: Option<String>,
        /// 工作区根（009 就近发现的上界；缺省按 Git 仓库根/主目录推定）。
        #[arg(long)]
        root: Option<String>,
        /// 写回文件（与 sql_file 配合）。
        #[arg(long)]
        write: bool,
        /// 只检查是否需要格式化（需要时退出 1）。
        #[arg(long)]
        check: bool,
        /// 输出形态（默认人读；json 为逐语句规范形态）。
        #[arg(long)]
        json: bool,
        /// 格式化范围起点（UTF-8 字节偏移，含）。
        #[arg(long, requires = "range_end")]
        range_start: Option<usize>,
        /// 格式化范围终点（UTF-8 字节偏移，排他）。
        #[arg(long, requires = "range_start")]
        range_end: Option<usize>,
    },
    /// 从建表语句生成目录（003 任务 2.6）；解析不了的语句如实报出。
    Catalog {
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// SQL 文件（CREATE TABLE / ALTER TABLE），省略时读标准输入。
        sql_file: Option<String>,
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
    /// 内置规则清单导出（017 任务 1.3）：与 docs/rules.md 逐条一致。
    Rules {
        /// JSON 输出（元数据逐条导出）。
        #[arg(long)]
        json: bool,
    },
    /// MCP 服务（016）：18 个只检查不执行的工具；stdio 默认，--http 显式才对外。
    Mcp {
        /// Streamable HTTP 绑定地址（缺省只跑 stdio；对外必须显式给出）。
        #[arg(long)]
        http: Option<String>,
        /// 允许的浏览器来源（HTTP 传输的 Origin 校验白名单；可多次）。
        #[arg(long)]
        allow_origin: Vec<String>,
    },
    /// mapper 面扫描调用方提供的 MyBatis mapper XML（014）：目录递归 `*.xml`（按路径
    /// 字典序）。运行时 `${}` 替换按 `DOLLAR` 保守拦截（来源未验证的潜在注入面），
    /// `#{}` 值绑定放行。`PASS` 仅表示本次提交且完成分析的 XML 无 block/error
    /// finding——注解、Provider 与其他源码拼接不在扫描范围内，不代表应用级注入安全。
    Mapper {
        /// mapper 文件或目录（可多个；目录递归收集 `*.xml`）。
        #[arg(value_name = "PATH")]
        paths: Vec<String>,
        /// 方言（必填，用于骨架的内核判定）。
        #[arg(long, value_enum)]
        dialect: DialectArg,
        /// 策略 JSON 文件；省略时只用方言默认清单。
        #[arg(long)]
        policy_file: Option<String>,
        /// 输出格式（JSON 为规范序列化，与库接口逐字节一致）。
        #[arg(long, value_enum, default_value_t = FormatArg::Json)]
        format: FormatArg,
    },
    /// MongoDB 请求静态分析（032）：解析 wire 命令文档（Extended JSON v2）并
    /// 输出 model-envelope/1 外壳报告。不连接数据库。退出码：PASS 0 /
    /// BLOCKED 或 ERROR 1 / 用法错误 2。
    Mongo {
        /// 命令文档 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 产品声明（外壳来源身份；必填）。
        #[arg(long)]
        product: String,
        /// 版本声明（外壳来源身份；必填）。
        #[arg(long)]
        declared_version: String,
        /// 输入字节上限（默认 64 KiB）。
        #[arg(long)]
        max_input_bytes: Option<usize>,
    },
    /// Elasticsearch 查询静态分析（033）：解析 `_search` 请求体（字段面冻结
    /// 9.6）并输出 model-envelope/1 外壳报告。索引目标清单是纯 inventory
    /// （调用方从 URL 填入）。退出码同上。
    Es {
        /// 请求体 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 产品声明（外壳来源身份；必填）。
        #[arg(long)]
        product: String,
        /// 版本声明（外壳来源身份；必填）。
        #[arg(long)]
        declared_version: String,
        /// 索引目标清单（inventory；可多次给定）。
        #[arg(long)]
        target: Vec<String>,
        /// 输入字节上限（默认 64 KiB）。
        #[arg(long)]
        max_input_bytes: Option<usize>,
    },
    /// Redis 命令静态分析（034）：命令名 + 参数数组（RESP 数组文本形式），
    /// 输出 model-envelope/1 外壳报告。退出码同上。
    Redis {
        /// 命令数组 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 产品声明（外壳来源身份；必填）。
        #[arg(long)]
        product: String,
        /// 版本声明（外壳来源身份；必填）。
        #[arg(long)]
        declared_version: String,
        /// 输入字节上限（默认 64 KiB）。
        #[arg(long)]
        max_input_bytes: Option<usize>,
    },
    /// Milvus 向量检索静态分析（035）：RESTful v2 请求体（camelCase 字段面，
    /// 冻结 3.0）按端点分派，输出 model-envelope/1 外壳报告。退出码同上。
    Milvus {
        /// 端点身份（search/query/hybrid_search/get/insert/upsert/delete/
        /// collections/*、index/*）。
        #[arg(long)]
        endpoint: String,
        /// 请求体 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 产品声明（外壳来源身份；必填）。
        #[arg(long)]
        product: String,
        /// 版本声明（外壳来源身份；必填）。
        #[arg(long)]
        declared_version: String,
        /// 输入字节上限（默认 64 KiB）。
        #[arg(long)]
        max_input_bytes: Option<usize>,
    },
    /// Memcached 命令静态分析（043）：文本与 meta 协议命令数组，输出 model-envelope/1。
    Memcached {
        /// 命令数组 JSON 文件；省略时从标准输入读取。
        #[arg(long)]
        file: Option<String>,
        /// 产品声明（外壳来源身份；必填）。
        #[arg(long)]
        product: String,
        /// 版本声明（外壳来源身份；必填）。
        #[arg(long)]
        declared_version: String,
        /// 输入字节上限（默认 64 KiB）。
        #[arg(long)]
        max_input_bytes: Option<usize>,
    },
}

impl Cli {
    /// 当前命令是否可能从标准输入取得业务输入。
    pub fn needs_stdin(&self) -> bool {
        match &self.command {
            Command::Check { sql, .. } | Command::Guard { sql, .. } => sql.is_none(),
            Command::Lint { files, .. } => files.is_empty(),
            Command::Analyze { sql, .. }
            | Command::Lineage { sql, .. }
            | Command::Interpret { sql, .. } => sql.is_none(),
            Command::Format { sql_file, .. } | Command::Catalog { sql_file, .. } => {
                sql_file.is_none()
            }
            Command::Workload { file, .. }
            | Command::Mongo { file, .. }
            | Command::Es { file, .. }
            | Command::Redis { file, .. }
            | Command::Milvus { file, .. }
            | Command::Memcached { file, .. } => file.is_none(),
            _ => false,
        }
    }

    /// 标准输入读取上限；`None` 表示该命令的输入契约没有此字节上限。
    pub fn stdin_limit(&self) -> Option<usize> {
        match &self.command {
            Command::Check { max_length, .. } | Command::Guard { max_length, .. } => {
                Some(max_length.unwrap_or(liannu::EngineOptions::DEFAULT_MAX_LENGTH))
            }
            Command::Analyze { .. }
            | Command::Lineage { .. }
            | Command::Interpret { .. }
            | Command::Format { .. }
            | Command::Lint { .. } => Some(liannu::EngineOptions::DEFAULT_MAX_LENGTH),
            Command::Mongo {
                max_input_bytes, ..
            } => Some((*max_input_bytes).unwrap_or(liannu::mongo::DEFAULT_MAX_INPUT_BYTES)),
            Command::Es {
                max_input_bytes, ..
            } => Some((*max_input_bytes).unwrap_or(liannu::es::DEFAULT_MAX_INPUT_BYTES)),
            Command::Redis {
                max_input_bytes, ..
            } => Some((*max_input_bytes).unwrap_or(liannu::redis::DEFAULT_MAX_INPUT_BYTES)),
            Command::Milvus {
                max_input_bytes, ..
            } => Some((*max_input_bytes).unwrap_or(liannu::milvus::DEFAULT_MAX_INPUT_BYTES)),
            Command::Memcached {
                max_input_bytes, ..
            } => Some((*max_input_bytes).unwrap_or(liannu::memcached::DEFAULT_MAX_INPUT_BYTES)),
            _ => None,
        }
    }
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
    /// 执行策略回归用例（JSON 文件或包含 JSON 文件的目录）。
    Test {
        /// 用例文件或目录路径。
        path: String,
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
pub enum ExplainFormatArg {
    Json,
    Text,
    Markdown,
    Mermaid,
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
pub enum LintFailLevel {
    Error,
    Warning,
    Hint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LintProfileArg {
    Migration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FormatArg {
    Json,
    Text,
}

/// 计划来源类别（018）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PlanSourceArg {
    Estimated,
    Actual,
}

impl PlanSourceArg {
    fn to_source_kind(self) -> liannu::explain::PlanSourceKind {
        match self {
            PlanSourceArg::Estimated => liannu::explain::PlanSourceKind::Estimated,
            PlanSourceArg::Actual => liannu::explain::PlanSourceKind::Actual,
        }
    }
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
    run_parsed(&input.command, &input.stdin, out, err)
}

fn run_parsed(command: &Command, stdin: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match command {
        Command::Check {
            sql,
            dialect,
            policy_file,
            format,
            max_depth,
            max_length,
        } => run_check(
            sql.as_deref().map(str::to_string),
            stdin,
            dialect.to_dialect(),
            policy_file.clone(),
            *format == FormatArg::Json,
            *max_depth,
            *max_length,
            out,
            err,
        ),
        Command::Lint {
            files,
            dialect,
            root,
            fail_on,
            profile,
            catalog,
            json,
        } => run_lint(
            files,
            *dialect,
            root.as_deref(),
            *fail_on,
            *profile == Some(LintProfileArg::Migration),
            catalog.as_deref(),
            *json,
            stdin,
            out,
            err,
        ),
        Command::Guard {
            sql,
            dialect,
            filter,
            policy_file,
            catalog,
            principal,
            principal_file,
            format,
            max_depth,
            max_length,
        } => run_guard(
            sql.as_deref().map(str::to_string),
            stdin,
            dialect.to_dialect(),
            filter.as_deref(),
            policy_file.clone(),
            catalog.clone(),
            principal,
            principal_file.as_deref(),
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
            PolicyAction::Test { path } => run_policy_test(path, out, err),
        },
        Command::Dialects { json } => {
            run_dialects(*json, out);
            0
        }
        Command::Rules { json } => {
            run_rules(*json, out);
            0
        }
        Command::Analyze {
            dialect,
            sql,
            policy_file,
            catalog,
            format,
        } => run_analyze(
            dialect.to_dialect(),
            sql.as_deref().map(str::to_string),
            stdin,
            policy_file.clone(),
            catalog.clone(),
            *format,
            out,
            err,
        ),
        Command::Lineage {
            dialect,
            sql,
            catalog,
            format,
        } => run_lineage(
            dialect.to_dialect(),
            sql.as_deref().map(str::to_string),
            catalog.as_deref(),
            stdin,
            *format,
            out,
            err,
        ),
        Command::Interpret {
            dialect,
            sql,
            policy_file,
            catalog,
            format,
        } => run_interpret(
            dialect.to_dialect(),
            sql.as_deref().map(str::to_string),
            stdin,
            policy_file.clone(),
            catalog.clone(),
            *format,
            out,
            err,
        ),
        Command::Explain {
            dialect,
            plan_format,
            plan_file,
            plan_version,
            source_kind,
            format,
            max_payload_bytes,
            plan003_ratio_min,
        } => run_explain_plan(
            dialect.to_dialect(),
            plan_format,
            plan_file,
            plan_version.as_deref(),
            source_kind.to_source_kind(),
            *format == FormatArg::Json,
            *max_payload_bytes,
            *plan003_ratio_min,
            out,
            err,
        ),
        Command::Config { config, root, show } => {
            run_config(config.clone(), root.as_deref(), *show, out, err)
        }
        Command::Schema { target } => run_schema(target, out, err),
        Command::Workload { file, collect } => {
            run_workload(file.as_deref(), *collect, stdin, out, err)
        }
        Command::Mongo {
            file,
            product,
            declared_version,
            max_input_bytes,
        } => run_mongo(
            file.as_deref(),
            product,
            declared_version,
            *max_input_bytes,
            stdin,
            out,
            err,
        ),
        Command::Es {
            file,
            product,
            declared_version,
            target,
            max_input_bytes,
        } => run_es(
            file.as_deref(),
            product,
            declared_version,
            target.clone(),
            *max_input_bytes,
            stdin,
            out,
            err,
        ),
        Command::Redis {
            file,
            product,
            declared_version,
            max_input_bytes,
        } => run_redis(
            file.as_deref(),
            product,
            declared_version,
            *max_input_bytes,
            stdin,
            out,
            err,
        ),
        Command::Milvus {
            endpoint,
            file,
            product,
            declared_version,
            max_input_bytes,
        } => run_milvus(
            endpoint,
            file.as_deref(),
            product,
            declared_version,
            *max_input_bytes,
            stdin,
            out,
            err,
        ),
        Command::Memcached {
            file,
            product,
            declared_version,
            max_input_bytes,
        } => run_memcached(
            file.as_deref(),
            product,
            declared_version,
            *max_input_bytes,
            stdin,
            out,
            err,
        ),
        Command::Fix {
            dialect,
            file,
            policy_file,
            unsafe_fixes,
            fix_dry_run,
            fix,
            max_depth,
            max_length,
        } => run_fix(
            dialect.to_dialect(),
            file,
            policy_file.as_deref(),
            *unsafe_fixes,
            *fix_dry_run,
            *fix,
            *max_depth,
            *max_length,
            out,
            err,
        ),
        Command::Format {
            dialect,
            sql_file,
            root,
            write,
            check,
            json,
            range_start,
            range_end,
        } => run_format(
            dialect.to_dialect(),
            sql_file.clone(),
            root.as_deref(),
            stdin,
            *write,
            *check,
            *json,
            *range_start,
            *range_end,
            out,
            err,
        ),
        Command::Catalog { dialect, sql_file } => {
            run_catalog_build(dialect.to_dialect(), sql_file.clone(), stdin, out, err)
        }
        Command::Functions {
            dialect,
            category,
            json,
        } => {
            run_functions(dialect.to_dialect(), *category, *json, out);
            0
        }
        Command::Mcp { http, allow_origin } => mcp::serve(http.clone(), allow_origin.clone()),
        Command::Mapper {
            paths,
            dialect,
            policy_file,
            format,
        } => run_mapper(
            paths,
            dialect.to_dialect(),
            policy_file.clone(),
            *format == FormatArg::Json,
            out,
            err,
        ),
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
            let doc: PolicyDoc = PolicyDoc::from_json(&text).map_err(|e| {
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
    // 默认档单点取自内核 EngineOptions::default()——曾经这里抄的是字面量，
    // 与同文件 stdin_limit 的常量口径并存；内核默认档调整时 CLI 必须跟随。
    let o = EngineOptions::default();
    let options = EngineOptions {
        max_depth: max_depth.unwrap_or(o.max_depth),
        max_length: max_length.unwrap_or(o.max_length),
    };
    Engine::new(dialect, options).map_err(|e| {
        let _ = writeln!(err, "error: {e}");
        2
    })
}

/// mapper 面（014）：收集文件（目录递归 `*.xml`、路径字典序）→ 库接口 →
/// 输出与三态退出码。JSON 与库接口的规范序列化逐字节一致。
fn run_mapper(
    paths: &[String],
    dialect: Dialect,
    policy_file: Option<String>,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if paths.is_empty() {
        let _ = writeln!(
            err,
            "error: no mapper path given (pass files or directories)"
        );
        return 2;
    }
    let mut file_paths: Vec<String> = Vec::new();
    for p in paths {
        let meta = match std::fs::metadata(p) {
            Ok(m) => m,
            Err(e) => {
                let _ = writeln!(err, "error: cannot read path \"{p}\": {e}");
                return 2;
            }
        };
        if meta.is_dir() {
            if let Err(e) = collect_xml_files(std::path::Path::new(p), &mut file_paths) {
                let _ = writeln!(err, "error: cannot walk directory \"{p}\": {e}");
                return 2;
            }
        } else {
            file_paths.push(p.clone());
        }
    }
    if file_paths.is_empty() {
        let _ = writeln!(err, "error: no *.xml file found under the given paths");
        return 2;
    }
    // 目录递归结果与多路径输入都按字典序固定，报告里的文件序号因此确定；
    // 重复传入的路径去重（同一文件按两个文件号分析只会产出双份噪声）。
    file_paths.sort();
    file_paths.dedup();
    let mut contents = Vec::with_capacity(file_paths.len());
    for p in &file_paths {
        match std::fs::read_to_string(p) {
            Ok(s) => contents.push(s),
            Err(e) => {
                let _ = writeln!(err, "error: cannot read file \"{p}\": {e}");
                return 2;
            }
        }
    }
    let policy = match load_policy_file(&policy_file, dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let refs: Vec<&str> = contents.iter().map(String::as_str).collect();
    let report = liannu_mapper::analyze(dialect, &policy, &refs);
    if json {
        let _ = writeln!(out, "{}", report.to_canonical_json());
    } else {
        let _ = write!(out, "{}", format_mapper_text(&report, &file_paths));
    }
    match report.verdict {
        liannu::Verdict::Pass => 0,
        liannu::Verdict::Blocked | liannu::Verdict::Error => 1,
    }
}

fn collect_xml_files(dir: &std::path::Path, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // 目录用 DirEntry::file_type 判断（不跟随符号链接）：链接环会让递归
        // 栈溢出；符号链接目录按 find -P 语义跳过，链接的 xml 文件照常收。
        if entry.file_type()?.is_dir() {
            collect_xml_files(&path, out)?;
        } else if path.is_file()
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
        {
            out.push(path.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

fn format_mapper_text(report: &liannu::MapperReport, paths: &[String]) -> String {
    let mut s = String::new();
    s.push_str(&format!("verdict: {}\n", report.verdict.word()));
    s.push_str(&format!(
        "files: {} (analyzed {}), statements: {}\n",
        report.file_count,
        report.files.iter().filter(|f| f.analyzed).count(),
        report.statement_count
    ));
    for f in &report.findings {
        let file = paths
            .get(f.file as usize)
            .map(String::as_str)
            .unwrap_or("<file>");
        match &f.location {
            Some(loc) => {
                s.push_str(&format!(
                    "- [{}] {} {}:{}:{} {}\n",
                    f.severity.word(),
                    f.code.word(),
                    file,
                    loc.start.line,
                    loc.start.column,
                    f.message
                ));
            }
            None => {
                s.push_str(&format!(
                    "- [{}] {} {file} {}\n",
                    f.severity.word(),
                    f.code.word(),
                    f.message
                ));
            }
        }
    }
    s
}

/// 自动修正（021）：逐文件读入 → 内核 `apply_fixes` → 按旗标输出差异或
/// 写回；只写发生了变化的文件。退出码：成功 0；用法或读盘失败 2。
/// 工作负载分析（019）：读取规范化输入 → 内核 parse_input/analyze →
/// 规范 JSON 输出；退出码按状态三态。采集开关默认关闭（规格：宿主控制）。
fn run_workload(
    file: Option<&str>,
    collect: bool,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if collect {
        // 规格「启用但未配置适配器时失败关闭」：稳定配置错误，不尝试连接。
        let _ = writeln!(
            err,
            "error: workload collection requires a configured external adapter; \
             the collection switch is disabled by default"
        );
        return 2;
    }
    let raw = match file {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                let _ = writeln!(err, "error: cannot read {path}: {e}");
                return 2;
            }
        },
        _ => stdin.to_string(),
    };
    if raw.trim().is_empty() {
        let _ = writeln!(err, "error: no workload input (pass --file or stdin)");
        return 2;
    }
    let options = liannu::workload::WorkloadOptions::default();
    let input = match liannu::workload::parse_input(&raw, &options) {
        Ok(i) => i,
        Err(e) => {
            let _ = writeln!(err, "error: {}", e);
            return 2;
        }
    };
    let engine = match build_engine(input.dialect, None, None, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let report =
        liannu::workload::analyze(&input, &|sql, dialect| engine.sql_fingerprint(dialect, sql));
    let _ = writeln!(out, "{}", report.to_canonical_json());
    match report.status {
        liannu::workload::WorkloadStatus::Pass => 0,
        liannu::workload::WorkloadStatus::Blocked => 1,
        liannu::workload::WorkloadStatus::Error => 2,
    }
}

/// 有界读入文本：超过 `max_input_bytes` 返回截断文本（from_utf8_lossy），
/// 未超限但非 UTF-8 报 InvalidData。bin 的 stdin 读取与 lib 内部共用。
pub fn read_bounded_bytes<R: Read>(reader: R, max_input_bytes: usize) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    reader
        .take(max_input_bytes.saturating_add(1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_input_bytes {
        return Ok(String::from_utf8_lossy(&bytes).into_owned());
    }
    String::from_utf8(bytes)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

// 有界读取需要 File 的 take；File 类型不在 crate 级豁免清单（disallowed_methods）
// 内，按入口 crate 的同一豁免理由在此单点放开。
#[allow(clippy::disallowed_types)]
fn read_bounded_file(path: &str, max_input_bytes: usize) -> std::io::Result<String> {
    read_bounded_bytes(std::fs::File::open(path)?, max_input_bytes)
}

/// 多模型证据外壳管线（031/032/033/034/035/043）：读文档 → 空输入检查 →
/// 各模块 parse_input → analyze → 规范 JSON 输出 → 按结论定退出码。五个
/// NoSQL 模块的 CLI 入口除模块路径与空输入文案外完全同构，流程只收敛在这一处。
#[allow(clippy::too_many_arguments)]
fn run_envelope_pipeline(
    file: Option<&str>,
    default_max_input_bytes: usize,
    empty_input_message: &str,
    stdin: &str,
    max_input_bytes: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
    parse_and_analyze: impl FnOnce(
        &str,
        usize,
    )
        -> Result<liannu::ModelEnvelope, liannu::envelope::EnvelopeError>,
) -> i32 {
    let max_input_bytes = max_input_bytes.unwrap_or(default_max_input_bytes);
    let raw = match file {
        Some(path) => match read_bounded_file(path, max_input_bytes) {
            Ok(s) => Cow::Owned(s),
            Err(e) => {
                let _ = writeln!(err, "error: cannot read {path}: {e}");
                return 2;
            }
        },
        _ => Cow::Borrowed(stdin),
    };
    if raw.trim().is_empty() {
        let _ = writeln!(
            err,
            "error: no {empty_input_message} (pass --file or stdin)"
        );
        return 2;
    }
    let input = match parse_and_analyze(&raw, max_input_bytes) {
        Ok(i) => i,
        Err(e) => {
            // 来源声明缺失是调用方用法错误（对齐「方言未登记」语义），退出码 2。
            let _ = writeln!(err, "error: {e}");
            return 2;
        }
    };
    let _ = writeln!(out, "{}", input.to_canonical_json());
    match input.verdict() {
        liannu::Verdict::Pass => 0,
        liannu::Verdict::Blocked | liannu::Verdict::Error => 1,
    }
}

/// `liannu mongo`（032）：读命令文档 → 分析 → 外壳规范 JSON；退出码按结论。
fn run_mongo(
    file: Option<&str>,
    product: &str,
    declared_version: &str,
    max_input_bytes: Option<usize>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let declaration = liannu::mongo::MongoDeclaration {
        product: product.to_string(),
        declared_version: declared_version.to_string(),
    };
    run_envelope_pipeline(
        file,
        liannu::mongo::DEFAULT_MAX_INPUT_BYTES,
        "request document",
        stdin,
        max_input_bytes,
        out,
        err,
        |raw, max_input_bytes| {
            liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Mongodb(
                liannu::ModelAnalysisInput {
                    raw,
                    product: &declaration.product,
                    declared_version: &declaration.declared_version,
                    max_input_bytes,
                },
            ))
        },
    )
}

/// `liannu es`（033）：读 search body → 分析 → 外壳规范 JSON；退出码按结论。
#[allow(clippy::too_many_arguments)]
fn run_es(
    file: Option<&str>,
    product: &str,
    declared_version: &str,
    targets: Vec<String>,
    max_input_bytes: Option<usize>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let declaration = liannu::es::EsDeclaration {
        product: product.to_string(),
        declared_version: declared_version.to_string(),
    };
    run_envelope_pipeline(
        file,
        liannu::es::DEFAULT_MAX_INPUT_BYTES,
        "search body",
        stdin,
        max_input_bytes,
        out,
        err,
        |raw, max_input_bytes| {
            liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Elasticsearch {
                input: liannu::ModelAnalysisInput {
                    raw,
                    product: &declaration.product,
                    declared_version: &declaration.declared_version,
                    max_input_bytes,
                },
                targets: &targets,
            })
        },
    )
}

/// `liannu redis`（034）：读命令数组 → 分析 → 外壳规范 JSON；退出码按结论。
fn run_redis(
    file: Option<&str>,
    product: &str,
    declared_version: &str,
    max_input_bytes: Option<usize>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let declaration = liannu::redis::RedisDeclaration {
        product: product.to_string(),
        declared_version: declared_version.to_string(),
    };
    run_envelope_pipeline(
        file,
        liannu::redis::DEFAULT_MAX_INPUT_BYTES,
        "command array",
        stdin,
        max_input_bytes,
        out,
        err,
        |raw, max_input_bytes| {
            liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Redis(
                liannu::ModelAnalysisInput {
                    raw,
                    product: &declaration.product,
                    declared_version: &declaration.declared_version,
                    max_input_bytes,
                },
            ))
        },
    )
}

/// `liannu milvus`（035）：读请求体 → 按端点分析 → 外壳规范 JSON。
#[allow(clippy::too_many_arguments)]
fn run_milvus(
    endpoint: &str,
    file: Option<&str>,
    product: &str,
    declared_version: &str,
    max_input_bytes: Option<usize>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let declaration = liannu::milvus::MilvusDeclaration {
        product: product.to_string(),
        declared_version: declared_version.to_string(),
    };
    run_envelope_pipeline(
        file,
        liannu::milvus::DEFAULT_MAX_INPUT_BYTES,
        "request body",
        stdin,
        max_input_bytes,
        out,
        err,
        |raw, max_input_bytes| {
            liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Milvus {
                input: liannu::ModelAnalysisInput {
                    raw,
                    product: &declaration.product,
                    declared_version: &declaration.declared_version,
                    max_input_bytes,
                },
                endpoint,
            })
        },
    )
}

/// `liannu memcached`（043）：读命令数组 → 分析 → 外壳规范 JSON。
fn run_memcached(
    file: Option<&str>,
    product: &str,
    declared_version: &str,
    max_input_bytes: Option<usize>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let declaration = liannu::memcached::MemcachedDeclaration {
        product: product.to_string(),
        declared_version: declared_version.to_string(),
    };
    run_envelope_pipeline(
        file,
        liannu::memcached::DEFAULT_MAX_INPUT_BYTES,
        "command array",
        stdin,
        max_input_bytes,
        out,
        err,
        |raw, max_input_bytes| {
            liannu::envelope::analyze_model_request(liannu::ModelAnalysisRequest::Memcached(
                liannu::ModelAnalysisInput {
                    raw,
                    product: &declaration.product,
                    declared_version: &declaration.declared_version,
                    max_input_bytes,
                },
            ))
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn run_fix(
    dialect: Dialect,
    files: &[String],
    policy_file: Option<&str>,
    unsafe_fixes: bool,
    dry_run: bool,
    write: bool,
    max_depth: Option<u32>,
    max_length: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if files.is_empty() {
        let _ = writeln!(err, "error: no input files (pass --file)");
        return 2;
    }
    let engine = match build_engine(dialect, max_depth, max_length, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let policy = match load_policy_file(&policy_file.map(str::to_string), dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    for path in files {
        let original = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                let _ = writeln!(err, "error: cannot read {path}: {e}");
                return 2;
            }
        };
        let outcome = liannu::autofix::apply_fixes(&engine, &policy, &original, unsafe_fixes);
        if outcome.changed {
            if dry_run {
                // 最小统一 diff：整文件原/新（fix 面向语句文本，行数少）。
                let _ = writeln!(out, "--- {path}");
                let _ = writeln!(out, "+++ {path}");
                for line in original.lines() {
                    let _ = writeln!(out, "-{line}");
                }
                for line in outcome.text.lines() {
                    let _ = writeln!(out, "+{line}");
                }
            } else if write && std::fs::write(path, &outcome.text).is_err() {
                let _ = writeln!(err, "error: cannot write {path}");
                return 2;
            }
        }
        let _ = writeln!(
            out,
            "{path}: applied={} rolled_back={} abandoned={} skipped_unsafe={}",
            outcome.applied.len(),
            outcome.rolled_back.len(),
            outcome.abandoned.len(),
            outcome.skipped_unsafe.len(),
        );
        for rb in &outcome.rolled_back {
            let _ = writeln!(
                out,
                "  rolled back {}: {} ({})",
                rb.statement,
                rb.rules.join("+"),
                rb.reason
            );
        }
        for ab in &outcome.abandoned {
            let _ = writeln!(
                out,
                "  abandoned {}: {} ({})",
                ab.statement,
                ab.rules.join("+"),
                ab.reason
            );
        }
        for su in &outcome.skipped_unsafe {
            let _ = writeln!(out, "  {} needs --unsafe", su.rule);
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
fn run_lint(
    files: &[String],
    explicit_dialect: Option<DialectArg>,
    root: Option<&str>,
    fail_on: LintFailLevel,
    migration_profile: bool,
    catalog_path: Option<&str>,
    json: bool,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut inputs = Vec::new();
    let mut usage_error = false;
    if files.is_empty() {
        if stdin.is_empty() {
            let _ = writeln!(err, "error: no SQL input (pass files or use stdin)");
            return 2;
        }
        inputs.push((String::new(), stdin.to_string()));
    } else {
        let mut paths = files.to_vec();
        paths.sort();
        // 语句输入吃引擎 max_length 门（catalog build 的 DDL 摄入不走该门，不在此限）：
        // 有界读取只把注定被拒的超限输入拦在读取层，对外输出逐字节不变。
        let sql_limit = liannu::EngineOptions::DEFAULT_MAX_LENGTH;
        for path in paths {
            match read_bounded_file(&path, sql_limit) {
                Ok(sql) => inputs.push((path, sql)),
                Err(error) => {
                    let _ = writeln!(err, "error: cannot read SQL file \"{path}\": {error}");
                    usage_error = true;
                }
            }
        }
    }

    let mut failed = false;
    for (path, sql) in inputs {
        // 配置链（009 就近发现）：按文件所在目录向上收集并级联合并；stdin
        // 输入没有路径，按当前目录取链。配置装载失败按用法错误退出。
        let file_dir = if path.is_empty() {
            std::env::current_dir().unwrap_or_default()
        } else {
            std::path::Path::new(&path)
                .parent()
                .map(std::path::Path::to_path_buf)
                .unwrap_or_default()
        };
        let config = match effective_config(None, root, &file_dir) {
            Ok((_, config)) => config,
            Err(e) => {
                let _ = writeln!(err, "error: {e}");
                usage_error = true;
                continue;
            }
        };
        // 显式旗标优先；低优先级的首行声明不应改变或阻止旗标选择。
        let selected = if let Some(cli) = explicit_dialect {
            Some(cli.to_dialect())
        } else {
            match Dialect::from_first_line(&sql) {
                Some(Ok(dialect)) => Some(dialect),
                Some(Err(name)) => {
                    let _ = writeln!(
                        err,
                        "error: unknown dialect in input declaration \"{name}\""
                    );
                    usage_error = true;
                    continue;
                }
                None => None,
            }
        };
        // 方言确定顺序（009/015 同口径）：旗标 > 首行声明 > 配置路径规则 >
        // 配置默认方言；都没有才是用法错误。
        let dialect = match selected {
            Some(d) => d,
            None => match configured_dialect(&config, &path) {
                Ok(Some(d)) => d,
                Ok(None) => {
                    let _ = writeln!(
                        err,
                        "error: pass --dialect, declare it on the first line, or set it in the config file"
                    );
                    usage_error = true;
                    continue;
                }
                Err(e) => {
                    let _ = writeln!(err, "error: {e}");
                    usage_error = true;
                    continue;
                }
            },
        };
        let engine = match build_engine(dialect, None, None, err) {
            Ok(engine) => engine,
            Err(_) => {
                failed = true;
                continue;
            }
        };
        let policy = match Policy::new(PolicyDoc::default(), dialect) {
            Ok(policy) => policy,
            Err(error) => {
                let _ = writeln!(err, "error: {}", error.message);
                failed = true;
                continue;
            }
        };
        let catalog = match catalog_path {
            Some(path) => match load_catalog(&Some(path.to_string()), err) {
                Ok(catalog) => catalog,
                Err(()) => {
                    usage_error = true;
                    continue;
                }
            },
            None => None,
        };
        // 审核设置（009 lint 段）：停用清单与性能阈值覆盖来自配置链的合并
        // 结果；`--profile` 只控迁移包视角（规格未给配置键，保持旗标）。
        let lint_config = config.lint.clone().unwrap_or_default();
        let options = liannu::advisory::AdvisoryOptions {
            disabled_rules: lint_config.disable.clone().unwrap_or_default(),
            perf_thresholds: lint_config.thresholds.clone(),
            migration_profile,
            ..Default::default()
        };
        let analysis = engine.analyze_lint_with_options(&sql, &policy, catalog.as_ref(), &options);
        if json {
            let _ = writeln!(out, "{}", analysis.to_canonical_json());
        } else {
            if !path.is_empty() {
                let _ = writeln!(out, "{path}:");
            }
            let _ = write!(out, "{}", format_text(&analysis.report));
            for advisory in &analysis.advisory.advisories {
                let _ = writeln!(
                    out,
                    "- [{}] {} (statement {}) {}",
                    match advisory.level {
                        liannu::advisory::AdvisoryLevel::Error => "error",
                        liannu::advisory::AdvisoryLevel::Warning => "warning",
                        liannu::advisory::AdvisoryLevel::Hint => "hint",
                    },
                    advisory.rule,
                    advisory.statement,
                    advisory.message
                );
            }
        }
        let level_fails = |level| match fail_on {
            LintFailLevel::Error => level == liannu::advisory::AdvisoryLevel::Error,
            LintFailLevel::Warning => matches!(
                level,
                liannu::advisory::AdvisoryLevel::Error | liannu::advisory::AdvisoryLevel::Warning
            ),
            LintFailLevel::Hint => true,
        };
        failed |= analysis.report.verdict == Verdict::Error
            || analysis
                .advisory
                .advisories
                .iter()
                .any(|advisory| level_fails(advisory.level));
    }
    if usage_error {
        2
    } else if failed {
        1
    } else {
        0
    }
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

fn load_principal(
    entries: &[String],
    principal_file: Option<&str>,
    err: &mut dyn Write,
) -> Result<liannu::SubjectBindings, i32> {
    if principal_file.is_some() && !entries.is_empty() {
        let _ = writeln!(
            err,
            "error: --principal and --principal-file are mutually exclusive"
        );
        return Err(2);
    }
    if let Some(path) = principal_file {
        let text = std::fs::read_to_string(path).map_err(|error| {
            let _ = writeln!(err, "error: cannot read principal file \"{path}\": {error}");
            2
        })?;
        return liannu::SubjectBindings::from_json(&text).map_err(|error| {
            let _ = writeln!(err, "error: {error}");
            2
        });
    }
    let mut values = serde_json::Map::new();
    for entry in entries {
        let Some((name, raw)) = entry.split_once('=') else {
            let _ = writeln!(err, "error: principal must use name=value syntax");
            return Err(2);
        };
        if name.trim().is_empty() {
            let _ = writeln!(err, "error: principal name must not be empty");
            return Err(2);
        }
        let value = serde_json::from_str(raw)
            .unwrap_or_else(|_| serde_json::Value::String(raw.to_string()));
        values.insert(name.to_string(), value);
    }
    let text = serde_json::Value::Object(values).to_string();
    liannu::SubjectBindings::from_json(&text).map_err(|error| {
        let _ = writeln!(err, "error: {error}");
        2
    })
}

#[allow(clippy::too_many_arguments)]
fn run_guard(
    sql_arg: Option<String>,
    stdin: &str,
    dialect: Dialect,
    filter: Option<&str>,
    policy_file: Option<String>,
    catalog_path: Option<String>,
    principal: &[String],
    principal_file: Option<&str>,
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
    let bindings = match load_principal(principal, principal_file, err) {
        Ok(bindings) => bindings,
        Err(code) => return code,
    };
    let row_filter = match filter {
        Some(f) => match parse_filter(f) {
            Ok(rf) => Some(rf),
            Err(e) => {
                let _ = writeln!(err, "error: {e}");
                return 2;
            }
        },
        None => None,
    };
    let Some(sql) = sql_arg.or_else(|| (!stdin.trim().is_empty()).then(|| stdin.to_string()))
    else {
        let _ = writeln!(err, "error: no SQL input (pass as argument or on stdin)");
        return 2;
    };
    let catalog = match load_catalog(&catalog_path, err) {
        Ok(c) => c,
        Err(()) => return 2,
    };
    // 三通道分派收敛到内核统一入口：含行级规则的策略走逐表注入路径
    // （guard_with_principal 的过滤条件可选）——无 --filter 时静默 release
    // 会把显式传入的行级规则整个跳过（fail-open），分派语义与内核同源。
    let guarded = engine.guard_dispatch(
        &sql,
        &policy,
        &bindings,
        row_filter.as_ref(),
        catalog.as_ref(),
    );
    match guarded {
        Ok(guarded) => {
            if json {
                // 产物规范序列化单一来源（红线 5；评审发现 E-P2-15：CLI 与 Python
                // 各自手拼 JSON 的形态废除）
                let _ = writeln!(out, "{}", guarded.to_canonical_json());
            } else {
                match &guarded {
                    Guarded::Execute { sql, params, .. } => {
                        let _ = writeln!(out, "execute");
                        let _ = writeln!(out, "sql: {sql}");
                        let _ = writeln!(out, "params: {}", params.join(", "));
                    }
                    Guarded::Blocked(report) => {
                        let _ = write!(out, "{}", format_text(report));
                    }
                }
            }
            match guarded {
                Guarded::Execute { .. } => 0,
                Guarded::Blocked(_) => 1,
            }
        }
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            2
        }
    }
}

/// 方言默认清单的规范 JSON（CLI `policy show-default --json` 与 Python 门面
/// 共用——评审发现 E-P3-17：两端形状一致不再是注释声明）。
pub fn default_policy_json(dialect: Dialect) -> String {
    // 默认清单序列化单一来源在内核（上移后 CLI 委托）
    liannu::default_policy_json(dialect)
}

/// 方言清单的规范 JSON（CLI `dialects --json` 与 Python 门面共用；行限语法
/// 走 serde 的 snake_case，不再 Debug 小写化——评审发现 E-P2-13）。
pub fn dialects_json() -> String {
    // 方言清单序列化单一来源在内核（上移后 CLI 委托）
    liannu::dialects_json()
}

fn run_policy_show_default(
    dialect: Dialect,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if json {
        let _ = writeln!(out, "{}", default_policy_json(dialect));
    } else {
        let doc = Policy::default_doc(dialect);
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
    let doc: PolicyDoc = match PolicyDoc::from_json(&text) {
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyTestFile {
    cases: Vec<PolicyTestCase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyTestCase {
    name: String,
    dialect: String,
    sql: String,
    #[serde(default)]
    policy: PolicyDoc,
    #[serde(default)]
    overlays: Vec<PolicyDoc>,
    #[serde(default)]
    locked: Vec<liannu::PolicySection>,
    filter: Option<String>,
    catalog: Option<serde_json::Value>,
    expect: PolicyTestExpectation,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum PolicyTestExpectation {
    Pass,
    Blocked {
        code: Option<String>,
    },
    Error {
        code: Option<String>,
    },
    Execute {
        #[serde(default)]
        sql_contains: Vec<String>,
        params: Option<Vec<String>>,
        max_rows: Option<u64>,
        timeout_ms: Option<u64>,
    },
}

/// Runs sorted JSON policy fixtures and reports stable per-case results.
fn run_policy_test(path: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let paths = match policy_test_paths(path) {
        Ok(paths) => paths,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 2;
        }
    };
    let mut cases = Vec::new();
    for case_path in &paths {
        let text = match std::fs::read_to_string(case_path) {
            Ok(text) => text,
            Err(error) => {
                let _ = writeln!(
                    err,
                    "error: cannot read policy test file \"{}\": {error}",
                    case_path.display()
                );
                return 2;
            }
        };
        let file: PolicyTestFile = match serde_json::from_str(&text) {
            Ok(file) => file,
            Err(error) => {
                let _ = writeln!(out, "ERROR {}: {error}", case_path.display());
                return 2;
            }
        };
        if file.cases.is_empty() {
            let _ = writeln!(
                out,
                "ERROR {}: field \"cases\" must contain at least one case",
                case_path.display()
            );
            return 2;
        }
        for case in &file.cases {
            if let Err(field) = validate_policy_test_case(case) {
                let _ = writeln!(
                    out,
                    "ERROR {}:{}: invalid field \"{field}\"",
                    case_path.display(),
                    case.name
                );
                return 2;
            }
        }
        cases.extend(file.cases.into_iter().map(|case| (case_path.clone(), case)));
    }

    let mut passed = 0usize;
    let mut failed = 0usize;
    for (case_path, case) in cases {
        let label = format!("{}:{}", case_path.display(), case.name);
        let result = run_policy_test_case(&case);
        match result {
            Ok(()) => {
                passed += 1;
                let _ = writeln!(out, "PASS {label}");
            }
            Err(difference) => {
                failed += 1;
                let _ = writeln!(out, "FAIL {label}: {difference}");
            }
        }
    }
    let _ = writeln!(out, "{passed} passed; {failed} failed");
    if failed == 0 {
        0
    } else {
        1
    }
}

/// Validates all input-only case fields before any test case is executed.
fn validate_policy_test_case(case: &PolicyTestCase) -> Result<(), &'static str> {
    if case.name.trim().is_empty() {
        return Err("name");
    }
    if case.sql.trim().is_empty() {
        return Err("sql");
    }
    if Dialect::from_name(&case.dialect).is_none() {
        return Err("dialect");
    }
    if let Some(filter) = &case.filter {
        if parse_filter(filter).is_err() {
            return Err("filter");
        }
    }
    if parse_policy_test_catalog(&case.catalog).is_err() {
        return Err("catalog");
    }
    if matches!(case.expect, PolicyTestExpectation::Execute { .. }) && case.filter.is_none() {
        return Err("filter");
    }
    Ok(())
}

/// Resolves one file or a directory's direct JSON children in lexical order.
fn policy_test_paths(path: &str) -> Result<Vec<std::path::PathBuf>, String> {
    let root = std::path::Path::new(path);
    if root.is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    let entries = std::fs::read_dir(root)
        .map_err(|error| format!("cannot read policy test path \"{path}\": {error}"))?;
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read policy test directory \"{path}\": {error}"))?;
    paths.retain(|entry| {
        entry
            .extension()
            .is_some_and(|extension| extension == "json")
    });
    paths.sort();
    if paths.is_empty() {
        return Err(format!(
            "policy test directory \"{path}\" has no JSON files"
        ));
    }
    Ok(paths)
}

/// Executes one case using only the in-process analysis and guard APIs.
/// 输入字段校验在装载循环的 `validate_policy_test_case` 单点完成——本函数
/// 曾经把 name/sql/dialect 再校验一遍（先校验后执行的收敛只做了一半，
/// 评审 2026-12-27 D-3）。
fn run_policy_test_case(case: &PolicyTestCase) -> Result<(), String> {
    let dialect = Dialect::from_name(&case.dialect).ok_or_else(|| {
        format!(
            "invalid field \"dialect\": unknown dialect \"{}\"",
            case.dialect
        )
    })?;
    let merged = PolicyDoc::merge_layers(&case.policy, &case.overlays, &case.locked)
        .map_err(|error| format!("policy construction failed: {}", error.message))?;
    let policy = Policy::new(merged, dialect)
        .map_err(|error| format!("policy construction failed: {}", error.message))?;
    let engine = Engine::new(dialect, EngineOptions::default())
        .map_err(|error| format!("engine construction failed: {}", error.message))?;

    match &case.expect {
        PolicyTestExpectation::Execute {
            sql_contains,
            params,
            max_rows,
            timeout_ms,
        } => {
            let filter = case.filter.as_deref().ok_or_else(|| {
                "field \"filter\" is required for execute expectation".to_string()
            })?;
            let filter = parse_filter(filter)?;
            let catalog = parse_policy_test_catalog(&case.catalog)?;
            let guarded = engine
                .guard_with_catalog(&case.sql, &policy, &filter, catalog.as_ref())
                .map_err(|error| error.to_string())?;
            let plan: serde_json::Value = serde_json::from_str(&guarded.to_canonical_json())
                .map_err(|error| format!("cannot decode generated plan: {error}"))?;
            let Guarded::Execute {
                sql,
                params: actual_params,
                ..
            } = guarded
            else {
                return Err("expected execute plan; actual verdict was blocked".to_string());
            };
            for fragment in sql_contains {
                if !sql.contains(fragment) {
                    return Err(format!(
                        "expected SQL to contain {fragment:?}; actual SQL was {sql:?}"
                    ));
                }
            }
            if params
                .as_ref()
                .is_some_and(|expected| expected != &actual_params)
            {
                return Err(format!(
                    "expected params {:?}; actual params {:?}",
                    params.as_ref().expect("checked"),
                    actual_params
                ));
            }
            if max_rows.is_some_and(|expected| plan["max_rows"] != expected) {
                return Err(format!(
                    "expected max_rows {}; actual {}",
                    max_rows.expect("checked"),
                    plan["max_rows"]
                ));
            }
            if timeout_ms.is_some_and(|expected| plan["timeout_ms"] != expected) {
                return Err(format!(
                    "expected timeout_ms {}; actual {}",
                    timeout_ms.expect("checked"),
                    plan["timeout_ms"]
                ));
            }
            Ok(())
        }
        expected => {
            let (actual, actual_code) = if matches!(expected, PolicyTestExpectation::Blocked { .. })
                && case.filter.is_some()
            {
                let filter = parse_filter(case.filter.as_deref().expect("checked"))?;
                let catalog = parse_policy_test_catalog(&case.catalog)?;
                match engine
                    .guard_with_catalog(&case.sql, &policy, &filter, catalog.as_ref())
                    .map_err(|error| error.to_string())?
                {
                    Guarded::Execute { .. } => ("execute".to_string(), None),
                    Guarded::Blocked(report) => (
                        report.verdict.word().to_ascii_lowercase(),
                        report.code.map(|code| code.to_string()),
                    ),
                }
            } else {
                let report = engine.check(&case.sql, &policy);
                (
                    report.verdict.word().to_ascii_lowercase(),
                    report.code.map(|code| code.to_string()),
                )
            };
            let expected_kind = match expected {
                PolicyTestExpectation::Pass => "pass",
                PolicyTestExpectation::Blocked { .. } => "blocked",
                PolicyTestExpectation::Error { .. } => "error",
                PolicyTestExpectation::Execute { .. } => unreachable!(),
            };
            if actual != expected_kind {
                let code = match expected {
                    PolicyTestExpectation::Blocked { code }
                    | PolicyTestExpectation::Error { code } => code
                        .as_deref()
                        .map(|code| format!(" with code {code}"))
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                let actual_code = actual_code
                    .as_deref()
                    .map(|code| format!(" with code {code}"))
                    .unwrap_or_default();
                return Err(format!(
                    "expected {expected_kind}{code}; actual {actual}{actual_code}"
                ));
            }
            let expected_code = match expected {
                PolicyTestExpectation::Blocked { code } | PolicyTestExpectation::Error { code } => {
                    code.as_deref()
                }
                _ => None,
            };
            if let Some(expected_code) = expected_code {
                if actual_code.as_deref() != Some(expected_code) {
                    return Err(format!(
                        "expected code {expected_code}; actual {}",
                        actual_code.as_deref().unwrap_or("none")
                    ));
                }
            }
            Ok(())
        }
    }
}

/// Parses the optional catalog included in a case.
fn parse_policy_test_catalog(
    value: &Option<serde_json::Value>,
) -> Result<Option<liannu::catalog::Catalog>, String> {
    value
        .as_ref()
        .map(|catalog| {
            let text = serde_json::to_string(catalog)
                .map_err(|error| format!("invalid catalog: {error}"))?;
            liannu::catalog::Catalog::from_json(&text)
                .map_err(|error| format!("invalid catalog: {error}"))
        })
        .transpose()
}

fn load_sql(sql_arg: Option<String>, stdin: &str, err: &mut dyn Write) -> Option<String> {
    sql_arg
        .or_else(|| (!stdin.trim().is_empty()).then(|| stdin.to_string()))
        .or_else(|| {
            let _ = writeln!(err, "error: no SQL input (pass as argument or on stdin)");
            None
        })
}

/// 目录加载：None=未提供（可选第二输入缺席）；Err=显式提供的目录读不了或
/// 解析不了——显式输入缺席即失败退出 2，不静默当「无目录」继续判定
/// （评审发现 E-P2-12，红线 2 fail-closed）。
fn load_catalog(
    path: &Option<String>,
    err: &mut dyn Write,
) -> Result<Option<liannu::catalog::Catalog>, ()> {
    let Some(path) = path else {
        return Ok(None);
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(err, "error: cannot read catalog file \"{path}\": {e}");
            return Err(());
        }
    };
    match liannu::catalog::Catalog::from_json(&text) {
        Ok(c) => Ok(Some(c)),
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            Err(())
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// 内置规则清单导出：`--json` 逐条导出元数据（与 `liannu rules --json` 契约
/// 一致）；默认输出按包的条数汇总。
fn run_rules(json: bool, out: &mut dyn Write) {
    let rules = liannu::advisory::builtin_rules();
    if json {
        let text = serde_json::to_string(rules).expect("rules serialization");
        let _ = writeln!(out, "{text}");
        return;
    }
    let mut packs: std::collections::BTreeMap<&'static str, usize> = Default::default();
    for rule in rules {
        *packs.entry(rule.pack.prefix()).or_default() += 1;
    }
    let _ = writeln!(out, "total: {}", rules.len());
    for (pack, count) in &packs {
        let _ = writeln!(out, "{pack}: {count}");
    }
}

#[allow(clippy::too_many_arguments)]
fn run_analyze(
    dialect: Dialect,
    sql_arg: Option<String>,
    stdin: &str,
    policy_file: Option<String>,
    catalog_path: Option<String>,
    format: ExplainFormatArg,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let engine = match build_engine(dialect, None, None, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let policy = match load_policy_file(&policy_file, dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let Some(sql) = load_sql(sql_arg, stdin, err) else {
        return 2;
    };
    let catalog = match load_catalog(&catalog_path, err) {
        Ok(c) => c,
        Err(()) => return 2,
    };
    let analysis = engine.analyze(&sql, &policy, catalog.as_ref());
    match format {
        ExplainFormatArg::Json => {
            // 规范序列化单一来源：字段声明序、含 advisory 段（评审发现 E-P2-10；
            // lint-cli 规格要求 analyze 输出含 advisories）
            let _ = writeln!(out, "{}", analysis.to_canonical_json());
        }
        ExplainFormatArg::Text => {
            let report = liannu::interpret::interpret(&analysis);
            let _ = write!(out, "{}", liannu::interpret::render_text(&report));
        }
        ExplainFormatArg::Markdown => {
            let report = liannu::interpret::interpret(&analysis);
            let _ = write!(out, "{}", liannu::interpret::render_markdown(&report));
        }
        ExplainFormatArg::Mermaid => {
            let _ = writeln!(out, "{}", analysis.lineage.mermaid);
        }
    }
    match analysis.report.verdict {
        liannu::Verdict::Pass => 0,
        liannu::Verdict::Blocked | liannu::Verdict::Error => 1,
    }
}

fn run_lineage(
    dialect: Dialect,
    sql_arg: Option<String>,
    catalog_path: Option<&str>,
    stdin: &str,
    format: ExplainFormatArg,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let analysis = match analysis_only(dialect, sql_arg, catalog_path, stdin, err) {
        Some(a) => a,
        None => return 2,
    };
    match format {
        ExplainFormatArg::Json => {
            let _ = writeln!(
                out,
                "{}",
                serde_json::to_string(&analysis.lineage).expect("serialize")
            );
        }
        ExplainFormatArg::Mermaid | ExplainFormatArg::Text => {
            let _ = writeln!(out, "{}", analysis.lineage.mermaid);
        }
        ExplainFormatArg::Markdown => {
            let _ = writeln!(out, "```mermaid\n{}```", analysis.lineage.mermaid);
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
/// 语义解释（018 迁移）：`liannu interpret` 生成 `interpretation/1`；
/// 旧 `explain` 子命令不再保留语义别名。
fn run_interpret(
    dialect: Dialect,
    sql_arg: Option<String>,
    stdin: &str,
    policy_file: Option<String>,
    catalog_path: Option<String>,
    format: ExplainFormatArg,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let engine = match build_engine(dialect, None, None, err) {
        Ok(e) => e,
        Err(code) => return code,
    };
    let policy = match load_policy_file(&policy_file, dialect, err) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let Some(sql) = load_sql(sql_arg, stdin, err) else {
        return 2;
    };
    let catalog = match load_catalog(&catalog_path, err) {
        Ok(c) => c,
        Err(()) => return 2,
    };
    let analysis = engine.analyze(&sql, &policy, catalog.as_ref());
    let report = liannu::interpret::interpret(&analysis);
    match format {
        ExplainFormatArg::Json => {
            let _ = writeln!(
                out,
                "{}",
                serde_json::to_string(&report).expect("serialize")
            );
        }
        ExplainFormatArg::Text => {
            let _ = write!(out, "{}", liannu::interpret::render_text(&report));
        }
        ExplainFormatArg::Markdown => {
            let _ = write!(out, "{}", liannu::interpret::render_markdown(&report));
        }
        ExplainFormatArg::Mermaid => {
            let _ = writeln!(out, "{}", report.lineage_mermaid);
        }
    }
    match analysis.report.verdict {
        liannu::Verdict::Pass => 0,
        liannu::Verdict::Blocked | liannu::Verdict::Error => 1,
    }
}

#[allow(clippy::too_many_arguments)]
/// 计划分析（018）：读计划文件 → 内核 `explain` → 规范报告；退出码
/// PASS=0 / BLOCKED=1 / 用法或输入错误（含 ERROR 状态报告）=2。
fn run_explain_plan(
    dialect: Dialect,
    plan_format: &str,
    plan_file: &str,
    plan_version: Option<&str>,
    source_kind: liannu::explain::PlanSourceKind,
    json: bool,
    max_payload_bytes: Option<usize>,
    plan003_ratio_min: Option<u32>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let payload = match std::fs::read_to_string(plan_file) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(err, "error: cannot read plan file \"{plan_file}\": {e}");
            return 2;
        }
    };
    let input = liannu::explain::PlanInput {
        dialect: dialect.name().to_string(),
        format_id: plan_format.to_string(),
        product_version: plan_version.map(String::from),
        source_kind,
        payload,
        sql: None,
        plan003_ratio_min,
    };
    let defaults = liannu::explain::PlanOptions::default();
    let limits = match max_payload_bytes {
        Some(n) => liannu::explain::PlanLimits::new(
            n,
            defaults.limits.max_depth,
            defaults.limits.max_nodes,
        ),
        None => defaults.limits,
    };
    let options = liannu::explain::PlanOptions { limits };
    let report = liannu::explain::explain(&input, &options);
    if json {
        let _ = writeln!(out, "{}", report.to_canonical_json());
    } else {
        // 人读形态：状态、完整度与发现摘要（规范 JSON 才是契约形态）。
        let _ = writeln!(out, "status: {}", report.status.word());
        let _ = writeln!(out, "dialect: {}", report.dialect);
        let _ = writeln!(out, "format: {}", report.format_id);
        for f in &report.findings {
            let _ = writeln!(out, "- {} {}", f.rule, f.message);
        }
        if let Some(e) = &report.error {
            let _ = writeln!(
                out,
                "error: {} {}",
                serde_json::to_string(&e.code).unwrap_or_default(),
                e.message
            );
        }
    }
    match report.status {
        liannu::explain::PlanStatus::Pass => 0,
        liannu::explain::PlanStatus::Blocked => 1,
        // ERROR 是输入/用法错误：规范报告照常输出（json 形态），退出码 2。
        liannu::explain::PlanStatus::Error => 2,
    }
}

fn analysis_only(
    dialect: Dialect,
    sql_arg: Option<String>,
    catalog_path: Option<&str>,
    stdin: &str,
    err: &mut dyn Write,
) -> Option<liannu::Analysis> {
    let engine = build_engine(dialect, None, None, err).ok()?;
    let policy = load_policy_file(&None, dialect, err).ok()?;
    let sql = load_sql(sql_arg, stdin, err)?;
    let catalog = load_catalog(&catalog_path.map(str::to_string), err).ok()?;
    Some(engine.analyze(&sql, &policy, catalog.as_ref()))
}

/// 从建表语句生成目录（003 任务 2.6）：解析 CREATE TABLE / ALTER TABLE 的列与主键。
fn run_catalog_build(
    dialect: Dialect,
    sql_file: Option<String>,
    stdin: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // 未给文件时用传入的标准输入（评审发现 E-P1-4：绕过 CliInput.stdin 会让
    // Python 门面等入口的管道输入失效）
    let sql = match sql_file {
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                let _ = writeln!(err, "error: cannot read SQL file \"{path}\": {e}");
                return 2;
            }
        },
        None => stdin.to_string(),
    };
    let catalog = liannu::catalog::build_from_ddl(&sql, dialect.name());
    match catalog {
        Some(c) => {
            let _ = writeln!(out, "{}", liannu::catalog::to_canonical_json(&c));
            0
        }
        None => {
            let _ = writeln!(
                err,
                "error: no catalog could be built (statements unparseable are reported, not guessed)"
            );
            1
        }
    }
}

/// `.liannu.yaml`（009 规格主形态）与 `.liannu.json`（009 初版实现留存的等价
/// 形态）的共用结构。解析、合并与键集的单点在核心库 `liannu::config::
/// WorkspaceConfig`（评审 2026-12-27 B-7：曾经 CLI 与 LSP 各持一份手写平行定义
/// 且已实质漂移）；本 crate 只做文件发现、读取与级联的驱动。
pub use liannu::config::WorkspaceConfig as Config;

/// 结构定义导出目标（009「结构定义公开」）。
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum SchemaTarget {
    /// 配置文件的结构定义（JSON Schema，与 contracts/config.schema.json 同源）。
    Config,
}

/// 工作区根（009）：`--root` 指定的目录 > 文件所在 Git 仓库的根目录 > 用户
/// 主目录。`.git`（目录或 worktree 文件）只在主目录及其下层找——根的选取
/// 不越过用户主目录。
fn workspace_root(explicit_root: Option<&str>, start: &std::path::Path) -> std::path::PathBuf {
    if let Some(r) = explicit_root {
        return std::path::PathBuf::from(r);
    }
    let home = std::env::home_dir();
    let mut dir = Some(start.to_path_buf());
    while let Some(d) = dir {
        if d.join(".git").exists() {
            return d;
        }
        if Some(&d) == home.as_ref() {
            break;
        }
        dir = d.parent().map(std::path::Path::to_path_buf);
    }
    home.unwrap_or_else(|| start.to_path_buf())
}

/// 逐目录配置文件（009 就近发现）：`.liannu.yaml` 优先，同目录并存时
/// `.liannu.json` 不再参与；每层至多取一份。
fn config_file_for_dir(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let yaml = dir.join(".liannu.yaml");
    if yaml.exists() {
        return Some(yaml);
    }
    let json = dir.join(".liannu.json");
    json.exists().then_some(json)
}

fn config_root_bounded_by_home(
    root: &std::path::Path,
    home: Option<&std::path::Path>,
) -> std::path::PathBuf {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let Some(home) = home else {
        return root;
    };
    let home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    if home.starts_with(&root) {
        home
    } else {
        root
    }
}

#[cfg(test)]
mod config_root_tests {
    use super::config_root_bounded_by_home;
    use std::path::{Path, PathBuf};

    #[test]
    fn explicit_ancestor_root_is_clamped_to_home() {
        assert_eq!(
            config_root_bounded_by_home(Path::new("/"), Some(Path::new("/home/alice"))),
            PathBuf::from("/home/alice")
        );
    }

    #[test]
    fn explicit_root_inside_home_is_preserved() {
        assert_eq!(
            config_root_bounded_by_home(
                Path::new("/home/alice/project"),
                Some(Path::new("/home/alice"))
            ),
            PathBuf::from("/home/alice/project")
        );
    }
}

fn load_one_config(path: &std::path::Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read config \"{}\": {e}", path.display()))?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    Config::parse(&text, name)
        .map_err(|e| format!("config \"{}\" is not valid: {e}", path.display()))
}

/// 就近发现与级联合并（009）：显式路径只读那一份；否则从 file_dir 向上收集
/// 配置链到工作区根，远者先并、近者覆盖（`WorkspaceConfig::merged_over`）。
/// 返回生效配置与决定它的文件（目录链上没有任何配置文件时为 `None`——
/// 缺配置是常态，不是错误）。
pub fn effective_config(
    explicit: Option<&str>,
    root: Option<&str>,
    file_dir: &std::path::Path,
) -> Result<(Option<std::path::PathBuf>, Config), String> {
    if let Some(p) = explicit {
        let path = std::path::PathBuf::from(p);
        let config = load_one_config(&path)?;
        return Ok((Some(path), config));
    }
    let root_dir = workspace_root(root, file_dir);
    // 比较与走查统一在规范化路径上进行：macOS 的 /var → /private/var 一类软链
    // 会让 temp_dir() 与 current_dir() 给出同地不同名的前缀，组件级 starts_with
    // 失配把用户声明的根静默判成「无关」。任一侧不存在（如显式根拼错）时保留
    // 原路径，由 starts_with 判无关。
    let file_dir = file_dir
        .canonicalize()
        .unwrap_or_else(|_| file_dir.to_path_buf());
    let root_dir = config_root_bounded_by_home(&root_dir, std::env::home_dir().as_deref());
    // 主目录封顶（规格「任何情况下 SHALL NOT 越过用户的主目录」/「不读主目录
    // 之外的配置」）：工作区根不在 file_dir 的祖先链上——文件在主目录之外且
    // 没有 Git 根/显式根（root 退到 home），或显式根与文件无关——向上走会越过
    // 主目录直抵文件系统根；此时不读任何配置，按缺省档生效。
    if !file_dir.starts_with(&root_dir) {
        return Ok((None, Config::default()));
    }
    let mut files = Vec::new();
    let mut dir = Some(file_dir.to_path_buf());
    while let Some(d) = dir {
        if let Some(f) = config_file_for_dir(&d) {
            files.push(f);
        }
        if d == root_dir {
            break;
        }
        dir = d.parent().map(std::path::Path::to_path_buf);
    }
    let mut effective = Config::default();
    let mut source = None;
    // files 是近→远收集的；折叠时反过来（远者先并，近者覆盖）。
    for f in files.into_iter().rev() {
        effective = load_one_config(&f)?.merged_over(effective);
        source = Some(f);
    }
    Ok((source, effective))
}

/// 按路径取配置方言（009「方言按路径匹配」）：路径规则位先于默认方言位；
/// 方言名未登记按配置错误处理（审核命令的用法错误，退出 2）。
fn configured_dialect(config: &Config, path: &str) -> Result<Option<Dialect>, String> {
    let name = match config
        .dialect_for_path(path)
        .or_else(|| config.dialect.clone())
    {
        Some(n) => n,
        None => return Ok(None),
    };
    match Dialect::from_name(&name) {
        Some(d) => Ok(Some(d)),
        None => Err(format!("config names unknown dialect \"{name}\"")),
    }
}

fn run_config(
    config_path: Option<String>,
    root: Option<&str>,
    show: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_default();
    let (source, config) = match effective_config(config_path.as_deref(), root, &cwd) {
        Ok(found) => found,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            return 2;
        }
    };
    if show {
        let _ = writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&config).expect("serialize")
        );
    } else {
        match &source {
            Some(p) => {
                let _ = writeln!(out, "config: {}", p.display());
                if let Some(d) = &config.dialect {
                    let _ = writeln!(out, "dialect: {d}");
                }
            }
            None => {
                let _ = writeln!(out, "config: (none found — defaults apply)");
            }
        }
    }
    0
}

fn run_schema(target: &SchemaTarget, out: &mut dyn Write, _err: &mut dyn Write) -> i32 {
    match target {
        SchemaTarget::Config => {
            // 生成口径单点在核心库（contracts/config.schema.json 由
            // gen_contracts 写入、contracts_sync 逐字节守卫同一份文本）。
            let _ = write!(out, "{}", liannu::config::schema_text());
            0
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_format(
    dialect: Dialect,
    sql_file: Option<String>,
    root: Option<&str>,
    stdin: &str,
    write: bool,
    check: bool,
    json: bool,
    range_start: Option<usize>,
    range_end: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let sql_file_clone = sql_file.clone();
    // 未给文件时用传入的标准输入（评审发现 E-P1-4）；文件读取与引擎 max_length
    // 门对齐有界化（超限输出逐字节不变）。
    let sql = match sql_file {
        Some(path) => match read_bounded_file(&path, liannu::EngineOptions::DEFAULT_MAX_LENGTH) {
            Ok(t) => t,
            Err(e) => {
                let _ = writeln!(err, "error: cannot read SQL file \"{path}\": {e}");
                return 2;
            }
        },
        None => stdin.to_string(),
    };
    if range_start.is_some() != range_end.is_some() {
        let _ = writeln!(
            err,
            "error: --range-start and --range-end must be given together"
        );
        return 2;
    }
    // 排版选项（009）：配置 `format` 段为基座（clone 下来就生效），未声明的
    // 键回落 005 契约默认值；配置装载失败按用法错误退出。
    let file_dir = sql_file_clone
        .as_deref()
        .and_then(|p| {
            std::path::Path::new(p)
                .parent()
                .map(std::path::Path::to_path_buf)
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let config = match effective_config(None, root, &file_dir) {
        Ok((_, config)) => config,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            return 2;
        }
    };
    let options = config.format.map(|f| f.resolve()).unwrap_or_default();
    let range = range_start.zip(range_end);
    let ranged_text = match range {
        Some((start, end)) => {
            match liannu::format::format_sql_range(&sql, dialect, &options, start, end) {
                Ok(text) => Some(text),
                Err(error) => {
                    let _ = writeln!(err, "error: invalid format range: {error}");
                    return 2;
                }
            }
        }
        None => None,
    };
    let overall = liannu::format_sql(&sql, dialect, &options);
    let parse_error = match &overall {
        liannu::FormatOutcome::Passthrough { reason, .. } => {
            *reason == liannu::PassthroughReason::ParseError
        }
        liannu::FormatOutcome::Formatted(_) => false,
    };
    let text = match overall {
        liannu::FormatOutcome::Passthrough { .. } => sql.clone(),
        liannu::FormatOutcome::Formatted(text) => ranged_text.unwrap_or(text),
    };
    let changed = text != sql;
    if check {
        if parse_error {
            let _ = write!(out, "{sql}");
            let _ = writeln!(err, "error: parse_error: SQL input could not be parsed");
            return 2;
        }
        if changed {
            let _ = writeln!(err, "file would be reformatted");
            return 1;
        }
        return 0;
    }
    if write && changed {
        if let Some(path) = &sql_file_clone {
            if let Err(error) = std::fs::write(path, &text) {
                let _ = writeln!(err, "error: cannot write \"{path}\": {error}");
                return 2;
            }
        }
    }
    if json {
        match liannu::format::format_cli_json(&sql, dialect, &options, range) {
            Ok(report) => {
                let _ = writeln!(out, "{report}");
            }
            Err(error) => {
                let _ = writeln!(err, "error: invalid format range: {error}");
                return 2;
            }
        }
    } else {
        let _ = write!(out, "{text}");
    }
    if parse_error {
        let _ = writeln!(err, "error: parse_error: SQL input could not be parsed");
        2
    } else {
        0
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
        // 结构体直出：字段顺序=声明顺序（评审发现 E-P2-10 的 json! 字母序废除）
        #[derive(serde::Serialize)]
        struct FunctionRow {
            name: &'static str,
            category: liannu::FunctionCategory,
            source: &'static str,
        }
        #[derive(serde::Serialize)]
        struct FunctionsDoc {
            dialect: String,
            registry_version: &'static str,
            functions: Vec<FunctionRow>,
        }
        let doc = FunctionsDoc {
            dialect: dialect.name().to_string(),
            registry_version: registry.version,
            functions: entries
                .map(|e| FunctionRow {
                    name: e.name,
                    category: e.category,
                    source: e.source,
                })
                .collect(),
        };
        let _ = writeln!(out, "{}", serde_json::to_string(&doc).expect("serialize"));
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
        let _ = writeln!(out, "{}", dialects_json());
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
    // 过滤条件解析单一来源在内核（上移后 CLI 委托；评审发现 E-P3-19 口径不变）
    liannu::parse_filter(text)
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

#[cfg(test)]
mod bounded_input_tests {
    use super::{read_bounded_bytes, run, Cli, CliInput};
    use clap::Parser;
    use std::io::Cursor;

    #[test]
    fn model_file_read_stops_at_limit_plus_one() {
        assert_eq!(read_bounded_bytes(Cursor::new(b"abc"), 3).unwrap(), "abc");
        assert_eq!(
            read_bounded_bytes(Cursor::new(b"abcdef"), 3).unwrap(),
            "abcd"
        );
    }

    #[test]
    fn oversized_invalid_utf8_still_reaches_size_check() {
        let input = read_bounded_bytes(Cursor::new([0xff, 0xfe, 0xfd]), 2).unwrap();
        assert!(input.len() > 2);
        assert!(read_bounded_bytes(Cursor::new([0xff]), 2).is_err());
    }

    /// 超限 stdin 仍由引擎产出同一条长度错误——有界读取只省内存，不改输出。
    #[test]
    fn oversized_sql_stdin_reports_engine_length_error() {
        let cli = Cli::try_parse_from(["liannu", "check", "--dialect", "postgres"]).expect("parse");
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(
            &CliInput {
                command: cli.command,
                stdin: "x".repeat(liannu::EngineOptions::DEFAULT_MAX_LENGTH + 1),
            },
            &mut out,
            &mut err,
        );
        assert_eq!(code, 1);
        let text = String::from_utf8(out).expect("utf8 report");
        assert!(
            text.contains("Input exceeds the maximum length of 65536 bytes"),
            "{text}"
        );
    }
}
