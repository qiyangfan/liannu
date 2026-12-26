//! 方言登记表与档位（ADR-0008）。
//!
//! 方言差异只进方言包（ADR-0009）：规则代码里出现方言分支即违规。14 种方言对应
//! 解析器 0.64.0 自带的 14 种真实数据库方言；通用与标准方言不是真实数据库，不登记。

pub mod data;
pub mod exec_syntax;
pub(crate) mod pack;

use serde::{Deserialize, Serialize};

pub use exec_syntax::{
    row_limit_clause, ExecutionSyntax, RowLimitCoexist, RowLimitForm, TimeoutSyntax,
};
pub use pack::{
    allow_key, DialectPack, IdentifierMatching, LexProfile, MatchMode, NameCase, QuotedMode,
    UnquotedMode,
};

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

    /// 解析器方言映射已归位 parse::parser_for（ADR-0072）：方言目录不认识解析器类型。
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

    /// 从输入首行读方言声明（cli 与 LSP 共用，规格确定顺序第 1 位）。
    /// 返回 `None` = 无声明；`Some(Err(名字))` = 有声明但名字不认识。
    pub fn from_first_line(text: &str) -> Option<Result<Dialect, String>> {
        let first_line = text.lines().next().unwrap_or("");
        first_line
            .trim()
            .strip_prefix("-- liannu:dialect=")
            .map(|declared| {
                let name = declared.trim();
                match Dialect::from_name(name) {
                    Some(dialect) => Ok(dialect),
                    // 对外文案带原始名字串；空声明按空名字报错。
                    None => Err(name.to_string()),
                }
            })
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

/// 方言清单的规范 JSON（命令行 `dialects --json`、Python 门面与 JS 绑定共用）。
/// 单一来源上移自 liannu-cli：三个入口不再各自实现；行限语法走 serde 的
/// snake_case（评审发现 E-P2-13 口径不变）。
pub fn dialects_json() -> String {
    #[derive(serde::Serialize)]
    struct Row<'a> {
        dialect: String,
        tier: String,
        evidence: String,
        default_enabled: bool,
        registry_version: &'static str,
        execution_syntax: &'a exec_syntax::ExecutionSyntax,
    }
    let rows: Vec<Row> = Dialect::all()
        .iter()
        .map(|d| Row {
            dialect: d.name().to_string(),
            tier: d.pack().tier.name().to_string(),
            evidence: d.evidence().name().to_string(),
            default_enabled: true,
            registry_version: d.registry().version,
            execution_syntax: exec_syntax::of(*d),
        })
        .collect();
    serde_json::to_string(&rows).expect("dialects serialization cannot fail")
}

/// 脱敏模板的类别（006）：策略侧的模板数据映射到这里的方言形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskTemplateKind {
    RedactAll,
    KeepEdges,
    FixedValue,
    Hash,
    Email,
}

/// 一个脱敏模板在某方言下的表达式形态：SQL 模板与它引用的函数名。
/// 形态里出现的函数必须在该方言登记表里为「纯粹」（运行时逐一核对，缺一即
/// fail-closed 拒绝——绝不放行未脱敏的列）。`{col}` 为原列引用文本（保留原
/// 引号形态），`{p}`/`{s}` 为保留位数，`{value}` 为固定值（已做引号转义）。
#[derive(Debug)]
pub struct MaskForm {
    pub sql: &'static str,
    pub functions: &'static [&'static str],
}

/// 脱敏形态（方言事实，006）：逐方言登记五模板的形态；形态里出现的函数
/// 必须在该方言登记表里为「纯粹」（运行时逐一核对 + 静态测试双保险），缺失
/// 即 None（fail-closed，宁可拒绝不放行未脱敏的列）。redshift 种子登记表
/// 尚无可用字符串函数，全模板 None——随 002-2.4 全量登记表补齐。
/// 词边界语义：`{col}` 由引擎按原列引用文本填入；{p}/{s} 为保留位数。
macro_rules! mask_forms {
    ($($kind:ident => $sql:expr, [$($fns:expr),* $(,)?]),* $(,)?) => {
        &[$((MaskTemplateKind::$kind, MaskForm { sql: $sql, functions: &[$($fns),*] })),*]
    };
}

const POSTGRES_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "left({col}, {p}) || '***' || right({col}, {s})", ["left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
    Email => "'***' || substr({col}, position('@' in {col}))", ["substr"],
];

const MYSQL_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(LEFT({col}, {p}), '***', RIGHT({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "MD5({col})", ["md5"],
    Email => "CONCAT('***', SUBSTRING({col}, LOCATE('@', {col})))", ["concat", "substring", "locate"],
];

const SQLITE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "substr({col}, 1, {p}) || '***' || substr({col}, -{s})", ["substr"],
    FixedValue => "'{value}'", [],
    Email => "'***' || substr({col}, instr({col}, '@'))", ["substr", "instr"],
];

const DUCKDB_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(left({col}, {p}), '***', right({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
    Email => "'***' || substring({col}, instr({col}, '@'))", ["substring", "instr"],
];

const CLICKHOUSE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

const ORACLE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "substr({col}, 1, {p}) || '***' || substr({col}, -{s})", ["substr"],
    FixedValue => "'{value}'", [],
    Email => "'***' || substr({col}, instr({col}, '@'))", ["substr", "instr"],
];

const MSSQL_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(LEFT({col}, {p}), '***', RIGHT({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Email => "CONCAT('***', SUBSTRING({col}, CHARINDEX('@', {col}), 255))", ["concat", "substring", "charindex"],
];

const SNOWFLAKE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(left({col}, {p}), '***', right({col}, {s}))", ["concat", "left", "right"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

const BIGQUERY_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "CONCAT(SUBSTR({col}, 1, {p}), '***', SUBSTR({col}, -{s}))", ["concat", "substring"],
    FixedValue => "'{value}'", [],
    Hash => "MD5({col})", ["md5"],
];

const HIVE_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substr({col}, 1, {p}), '***', substr({col}, length({col}) - {s} + 1))", ["concat", "substr", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

const SPARK_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

const DATABRICKS_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
    RedactAll => "***", [],
    KeepEdges => "concat(substring({col}, 1, {p}), '***', substring({col}, length({col}) - {s} + 1))", ["concat", "substring", "length"],
    FixedValue => "'{value}'", [],
    Hash => "md5({col})", ["md5"],
];

const TERADATA_MASK: &[(MaskTemplateKind, MaskForm)] = mask_forms![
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

// 变异补漏（夜批 2026-12-20）：Display / Tier / Evidence 词表与 dialects_json
// 此前零直测（消费出口在命令行与三语言门面，不在本仓测试里）。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialect_display_uses_registered_name() {
        // 杀 dialect/mod.rs:151:9（Display::fmt → Ok(Default::default())，输出空串）。
        // Display 是公开 API（错误文案/列表输出用 `{}`），from_name 亦消费 name()。
        assert_eq!(Dialect::Mysql.to_string(), "mysql");
        assert_eq!(Dialect::Postgres.to_string(), "postgres");
        assert_eq!(Dialect::Teradata.to_string(), "teradata");
        assert_eq!(Dialect::from_name("MYSQL"), Some(Dialect::Mysql));
    }

    #[test]
    fn from_first_line_parses_declaration_and_reports_unknown_name() {
        // 有声明：两个入口（cli/LSP）共用这一个解析点（评审 ② 去重）。
        assert_eq!(
            Dialect::from_first_line("-- liannu:dialect=postgres\nSELECT 1"),
            Some(Ok(Dialect::Postgres))
        );
        // 行首空白容忍（原 LSP 行为；cli 原实现 trim 行后同样接受）。
        assert_eq!(
            Dialect::from_first_line("  -- liannu:dialect=mysql\nSELECT 1"),
            Some(Ok(Dialect::Mysql))
        );
        // 名字不认识：Err 带原始名字串（对外文案由调用方拼装）。
        assert_eq!(
            Dialect::from_first_line("-- liannu:dialect=xyzzy\nSELECT 1"),
            Some(Err("xyzzy".to_string()))
        );
        // 空声明按空名字报错（cli 原实现视同无声明，评审须知项：统一为报错）。
        assert_eq!(
            Dialect::from_first_line("-- liannu:dialect=\nSELECT 1"),
            Some(Err(String::new()))
        );
        // 无声明：None（不占用确定顺序第 1 位）。
        assert_eq!(Dialect::from_first_line("SELECT 1"), None);
        assert_eq!(Dialect::from_first_line(""), None);
    }

    #[test]
    fn tier_and_evidence_words_match_registry_json() {
        // 兼杀 dialect/mod.rs:166:9 两个变体（Tier::name → "" / "xyzzy"）与
        // 182:9（Evidence::name → ""）：直接词断言 + dialects_json 逐行字段断言
        // （tier/evidence 字段是 name() 的消费出口；JSON 断言兼杀 193:5 两个变体）。
        assert_eq!(Tier::Certified.name(), "certified");
        assert_eq!(Tier::Experimental.name(), "experimental");
        assert_eq!(Evidence::A.name(), "A");
        assert_eq!(Evidence::B.name(), "B");
        let parsed: serde_json::Value =
            serde_json::from_str(&dialects_json()).expect("dialects_json 是规范 JSON");
        let rows = parsed.as_array().expect("行数组");
        assert_eq!(rows.len(), Dialect::all().len(), "行数与登记表一致");
        for (i, d) in Dialect::all().iter().enumerate() {
            let row = &rows[i];
            assert_eq!(
                row["dialect"],
                serde_json::Value::String(d.name().to_string()),
                "行序与 Dialect::all() 逐一对应"
            );
            assert_eq!(
                row["tier"],
                serde_json::Value::String("certified".to_string()),
                "登记表 14 方言全 certified（002 口径）"
            );
            assert_eq!(
                row["evidence"],
                serde_json::Value::String(d.evidence().name().to_string()),
                "evidence 与登记一致且 ∈ {{A,B}}"
            );
        }
    }

    #[test]
    fn dialects_json_is_canonical_and_complete() {
        // 杀 dialect/mod.rs:193:5 两个变体（dialects_json → "xyzzy".into() /
        // String::new()）：解析即炸。三语言入口共用的规范 JSON：行数 14、dialect
        // 名与 all() 逐一相等、tier/default_enabled/registry_version/
        // execution_syntax 字段齐全（tier 字面量断言兼杀 166:9）。
        let parsed: serde_json::Value =
            serde_json::from_str(&dialects_json()).expect("dialects_json 解析失败");
        let rows = parsed.as_array().expect("行数组");
        assert_eq!(rows.len(), Dialect::all().len());
        for (i, d) in Dialect::all().iter().enumerate() {
            let row = &rows[i];
            assert_eq!(
                row["dialect"],
                serde_json::Value::String(d.name().to_string())
            );
            assert_eq!(
                row["tier"],
                serde_json::Value::String("certified".to_string()),
                "登记表 14 方言全 certified（002 口径；字面量对照，兼杀 Tier::name 变异）"
            );
            assert_eq!(row["default_enabled"], serde_json::Value::Bool(true));
            assert!(
                !row["registry_version"]
                    .as_str()
                    .unwrap_or_default()
                    .is_empty(),
                "registry_version 非空"
            );
            assert!(
                row.get("execution_syntax").is_some(),
                "execution_syntax 字段在"
            );
        }
    }
}
