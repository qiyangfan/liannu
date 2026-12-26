//! ClickHouse方言包（认证档）。
//!
//! 002 起全方言 certified（ADR-0010：两档已被证据等级取代）。清单按 002 research 1.5 核实稿（初版 + 对抗评审漏项）；逐条来源与核实日期的登记持续补全。

use crate::dialect::pack::{
    Defaults, DialectPack, IdentifierMatching, LexProfile, NameCase, EXACT_EXACT,
};
use crate::dialect::{Dialect, Tier};

pub static PACK: DialectPack = DialectPack {
    dialect: Dialect::Clickhouse,
    tier: Tier::Certified,
    lex: LexProfile {
        hash_line_comment: true,
        dash_dash_needs_space: false,
        nested_block_comments: false,
        exec_comments_count_code: false,
        backslash_escapes: true,
        backtick_region: true,
        bracket_region: false,
        dollar_regions: false,
        oracle_q_quote: false,
    },
    name_case: NameCase::Exact,
    // 标识符匹配语义（023 D1）：ClickHouse：官方语法文档未显式陈述标识符大小写，按探针实测全精确登记（探针口径；官方后续明确时以官方为准，023 research.md）
    identifier_matching: IdentifierMatching {
        table: EXACT_EXACT,
        column: EXACT_EXACT,
    },
    ident_quote: '`',
    placeholders: &[":name", "?"],
    defaults: Defaults {
        forbidden_functions: &[
            "file",
            "url",
            "s3",
            "hdfs",
            "mysql",
            "postgresql",
            // remote/cluster 族的全部变体（remoteSecure、clusterAllReplicas 等）
            // 都是要紧的跨节点表函数——Bare 精确匹配会漏掉变体（评审发现 B-P2-6）
            "remote*",
            "cluster*",
            "jdbc",
            "odbc",
            "mongodb",
            "redis",
            "kafka",
            "rabbitmq",
            "executable",
            "sleep",
        ],
        reserved_schemas: &["system", "information_schema"],
        reserved_table_prefixes: &[],
        reserved_table_names: &[],
    },
    sequence_pseudo_columns: &[],
    remote_marker: false,
    lock_hints: false,
    client_delimiter_directive: false,
    dml_limit_supported: false,
    // 该方言语法能解析的不可包装形态（026 实测探针）
};
