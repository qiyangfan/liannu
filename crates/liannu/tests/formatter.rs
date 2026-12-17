//! 005 格式化器的核心场景：语义保全四道门禁、幂等、选项、原样返回。

#![allow(clippy::disallowed_methods)]

use liannu::{format_sql, FormatOptions};
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

fn fmt(sql: &str, dialect: Dialect) -> String {
    match format_sql(sql, dialect, &FormatOptions::default()) {
        liannu::format::FormatOutcome::Formatted(text) => text,
        liannu::format::FormatOutcome::Passthrough { reason, detail } => {
            panic!("expected formatted, got {reason}: {detail}")
        }
    }
}

/// 四道门禁共用：格式化输出再解析，语法树与原语句相同（忽略位置）。
fn assert_roundtrip_preserves_ast(sql: &str, dialect: Dialect) {
    let formatted = fmt(sql, dialect);
    let parsed_before = sqlparser::parser::Parser::parse_sql(liannu::parser_for(dialect), sql)
        .expect("original parses");
    let parsed_after =
        sqlparser::parser::Parser::parse_sql(liannu::parser_for(dialect), &formatted)
            .expect("formatted parses");
    assert_eq!(
        parsed_before, parsed_after,
        "语法树在格式化前后必须相同\n输入: {sql}\n输出: {formatted}"
    );
}

#[test]
fn select_formats_with_clause_per_line() {
    let formatted = fmt(
        "SELECT id, amount FROM orders WHERE amount > 10 ORDER BY amount LIMIT 5",
        Dialect::Postgres,
    );
    // 子句各占一行（默认版式）
    assert!(formatted.contains("SELECT id, amount"), "{formatted}");
    assert!(formatted.contains("\nFROM orders"), "{formatted}");
    assert!(formatted.contains("\nWHERE amount > 10"), "{formatted}");
    assert!(formatted.contains("\nORDER BY amount"), "{formatted}");
    assert!(formatted.contains("LIMIT 5"), "{formatted}");
    assert_roundtrip_preserves_ast(
        "SELECT id, amount FROM orders WHERE amount > 10 ORDER BY amount LIMIT 5",
        Dialect::Postgres,
    );
}

#[test]
fn formatting_is_idempotent() {
    let sql = "SELECT id, amount, customer_id FROM orders WHERE amount > 10 AND customer_id = 1 ORDER BY amount LIMIT 5";
    let once = fmt(sql, Dialect::Postgres);
    let twice = match format_sql(&once, Dialect::Postgres, &FormatOptions::default()) {
        liannu::format::FormatOutcome::Formatted(t) => t,
        other => panic!("second pass must format, got {other:?}"),
    };
    assert_eq!(once, twice, "排一次等于排两次");
}

#[test]
fn token_sequence_preserved() {
    // 语义保全第一道：词令牌序列与输入相同
    let sql = "SELECT id, amount FROM orders WHERE amount > 10";
    let formatted = fmt(sql, Dialect::Postgres);
    assert!(formatted.contains("SELECT"), "{formatted}");
    assert!(formatted.contains("id"), "{formatted}");
    assert!(formatted.contains("amount"), "{formatted}");
    assert!(formatted.contains("orders"), "{formatted}");
    assert_roundtrip_preserves_ast(sql, Dialect::Postgres);
}

#[test]
fn keyword_case_only_touches_keyword_positions() {
    let sql = "SELECT type, name FROM t WHERE type = 1";
    // `type`、`name` 是列名（恰好与关键字拼写相同）：原样保留
    let formatted = fmt(sql, Dialect::Postgres);
    assert!(formatted.contains("type"), "{formatted}");
    assert!(formatted.contains("name"), "{formatted}");
    assert!(formatted.contains("SELECT"), "{formatted}");
}

#[test]
fn unsupported_construct_passthrough() {
    // DDL 形态不在初版翻译器范围：语句原样返回（文本不变），不猜
    let outcome = format_sql(
        "CREATE TABLE t (id INT)",
        Dialect::Postgres,
        &FormatOptions::default(),
    );
    match outcome {
        liannu::format::FormatOutcome::Formatted(text) => {
            // 原样返回的语句文本不变（语句级粒度，D7）
            assert!(text.contains("CREATE TABLE t (id INT)"), "{text}");
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

/// adv_010 回归：mysql 可执行注释整句 passthrough 必须保真。分词器把 `/*! … */`
/// 重切成内容令牌（span 指向注释内部），语句切片曾按首令牌 span 起切，把 `/*!`
/// 前缀切掉，产物 `*! … */` 被 MySQL 裁判判 1064。
#[test]
fn executable_comment_passthrough_keeps_prefix() {
    let sql = "/*! DROP TABLE t */";
    let formatted = fmt(sql, Dialect::Mysql);
    // format_sql 的信封约定补一个结尾换行；正文必须逐字节保真
    assert_eq!(
        formatted.trim_end(),
        sql,
        "可执行注释整句 passthrough 必须逐字节保真"
    );
    assert_roundtrip_preserves_ast(sql, Dialect::Mysql);
}

/// 同类回归：可执行注释语句出现在脚本中段时同样不得切坏前缀。
#[test]
fn executable_comment_mid_script_keeps_prefix() {
    let sql = "SELECT 1; /*! DROP TABLE t */";
    let formatted = fmt(sql, Dialect::Mysql);
    assert!(
        formatted.contains("/*! DROP TABLE t */"),
        "中段可执行注释的前缀必须保留：{formatted}"
    );
}

#[test]
fn passthrough_statement_does_not_affect_others() {
    let outcome = format_sql(
        "CREATE TABLE t (id INT); SELECT id FROM orders",
        Dialect::Postgres,
        &FormatOptions::default(),
    );
    match outcome {
        liannu::format::FormatOutcome::Formatted(text) => {
            // 第一条原样返回，第二条照常格式化
            assert!(text.contains("CREATE TABLE t (id INT)"), "{text}");
            assert!(text.contains("FROM"), "{text}");
        }
        other => panic!("expected formatted, got {other:?}"),
    }
}

#[test]
fn expanded_layout_is_canonical() {
    let options = FormatOptions {
        layout: liannu::format::doc::Layout::Expanded,
        ..FormatOptions::default()
    };
    let sql = "SELECT id, amount FROM orders";
    match format_sql(sql, Dialect::Postgres, &options) {
        liannu::format::FormatOutcome::Formatted(text) => {
            // expanded：断与不断不看行宽
            assert!(text.contains('\n'), "{text}");
        }
        other => panic!("expected formatted, got {other:?}"),
    }
}

#[test]
fn invalid_options_rejected() {
    let options = FormatOptions {
        line_width: 10,
        ..FormatOptions::default()
    };
    let outcome = format_sql("SELECT 1", Dialect::Postgres, &options);
    match outcome {
        liannu::format::FormatOutcome::Passthrough { reason, .. } => {
            assert_eq!(reason.as_str(), "invalid_options");
        }
        other => panic!("expected passthrough, got {other:?}"),
    }
}

#[test]
fn union_formats_with_branch_per_line() {
    let formatted = fmt(
        "SELECT id FROM orders UNION SELECT id FROM customers",
        Dialect::Postgres,
    );
    assert!(formatted.contains("\nUNION"), "{formatted}");
    assert_roundtrip_preserves_ast(
        "SELECT id FROM orders UNION SELECT id FROM customers",
        Dialect::Postgres,
    );
}

#[test]
fn formatting_does_not_change_verdict() {
    // 格式化不改变任何判定结果（005 行为变化登记）
    let e = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
    let p = Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy");
    let sql = "SELECT pg_sleep(1) FROM sys_user";
    let before = e.check(sql, &p).to_canonical_json();
    let formatted = fmt(sql, Dialect::Postgres);
    let after = e.check(&formatted, &p).to_canonical_json();
    assert_eq!(before, after);
}

#[test]
fn utf8_widths_do_not_break_clause_lines() {
    let formatted = fmt(
        "SELECT 订单编号 FROM 订单表 WHERE 状态 = '待付款'",
        Dialect::Postgres,
    );
    assert!(formatted.contains("订单编号"), "{formatted}");
    assert_roundtrip_preserves_ast(
        "SELECT 订单编号 FROM 订单表 WHERE 状态 = '待付款'",
        Dialect::Postgres,
    );
}

#[test]
fn update_keeps_assignment_commas() {
    // 回归（评审发现 D-1）：赋值间必须有逗号——残缺门禁曾把缺逗号的非法
    // SQL 判成「格式化成功」
    let sql = "UPDATE t SET a = 1, b = 2 WHERE x = 1";
    let formatted = fmt(sql, Dialect::Postgres);
    assert!(formatted.contains("SET a = 1, b = 2"), "{formatted}");
    assert_roundtrip_preserves_ast(sql, Dialect::Postgres);
}

#[test]
fn cte_body_keeps_parentheses() {
    // 回归（评审发现 D-1）：CTE 体括号是语法性的，翻译器必须补回
    let sql = "WITH x AS (SELECT a FROM t) SELECT a FROM x";
    let formatted = fmt(sql, Dialect::Postgres);
    assert!(
        formatted.contains("WITH x AS (SELECT a FROM t)"),
        "{formatted}"
    );
    assert_roundtrip_preserves_ast(sql, Dialect::Postgres);
}

#[test]
fn multi_statement_passthrough_keeps_source_text() {
    // 回归（评审发现 D-3/D-4）：原样返回的语句用原文区间（含终止分号），
    // 不再用 Display 重排文本；格式化语句补回分号
    let outcome = format_sql(
        "create table t (id INT); SELECT id FROM orders;",
        Dialect::Postgres,
        &FormatOptions::default(),
    );
    match outcome {
        liannu::format::FormatOutcome::Formatted(text) => {
            assert!(text.contains("create table t (id INT);"), "{text}");
            assert!(text.contains("SELECT"), "{text}");
            assert!(text.trim_end().ends_with(';'), "{text}");
        }
        other => panic!("expected formatted, got {other:?}"),
    }
}

/// 变异回归（scripts/mutants-in-diff.sh 范围实跑 2026-12-16）：多语句 passthrough
/// 必须逐字节保真——杀「语句切片起点恒 0」「回溯扫描条件 &&→||」两个变异；
/// 也锁定执行注释中段语句的前缀完整性（adv_010 同类）。
#[test]
fn multi_statement_slices_are_byte_exact() {
    let sql = "CREATE TABLE t (id INT); SELECT 1";
    let formatted = fmt(sql, Dialect::Postgres);
    // 多语句版式的信封：语句文本逐字节保真，语句间恰好一个空行
    assert_eq!(
        formatted, "CREATE TABLE t (id INT);\n\nSELECT 1\n",
        "多语句 passthrough 的语句文本与边界必须精确：{formatted:?}"
    );
    let sql2 = "SELECT 1; /*! DROP TABLE t */";
    let formatted2 = fmt(sql2, Dialect::Mysql);
    assert_eq!(
        formatted2, "SELECT 1;\n\n/*! DROP TABLE t */\n",
        "中段执行注释 passthrough 的前缀与边界必须精确：{formatted2:?}"
    );
}

#[test]
fn input_limits_passthrough_with_reasons() {
    // 超长：input_too_large（评审发现 D-11：与判定通道同门槛）
    let long = format!("SELECT {}", "1, ".repeat(40_000));
    let outcome = format_sql(&long, Dialect::Postgres, &FormatOptions::default());
    match outcome {
        liannu::format::FormatOutcome::Passthrough { reason, .. } => {
            assert_eq!(reason.as_str(), "input_too_large");
        }
        other => panic!("expected passthrough, got {other:?}"),
    }
    // 超深：depth_exceeded
    let deep = format!("SELECT {}1{}", "(".repeat(64), ")".repeat(64));
    let outcome = format_sql(&deep, Dialect::Postgres, &FormatOptions::default());
    match outcome {
        liannu::format::FormatOutcome::Passthrough { reason, .. } => {
            assert_eq!(reason.as_str(), "depth_exceeded");
        }
        other => panic!("expected passthrough, got {other:?}"),
    }
}
