//! 005 格式化器的核心场景：语义保全四道门禁、幂等、选项、原样返回。

#![allow(clippy::disallowed_methods)]

use liannu::{format_sql, FormatOptions};
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

fn fmt(sql: &str, dialect: Dialect) -> String {
    fmt_with_options(sql, dialect, &FormatOptions::default())
}

fn fmt_with_options(sql: &str, dialect: Dialect, options: &FormatOptions) -> String {
    match format_sql(sql, dialect, options) {
        liannu::format::FormatOutcome::Formatted(text) => text,
        liannu::format::FormatOutcome::Passthrough { reason, detail } => {
            panic!("expected formatted, got {reason}: {detail}")
        }
    }
}

/// 四道门禁共用：格式化输出再解析，语法树与原语句相同（忽略位置）。
fn assert_roundtrip_preserves_ast(sql: &str, dialect: Dialect) {
    assert_roundtrip_preserves_ast_with_options(sql, dialect, &FormatOptions::default());
}

fn assert_roundtrip_preserves_ast_with_options(
    sql: &str,
    dialect: Dialect,
    options: &FormatOptions,
) {
    let formatted = fmt_with_options(sql, dialect, options);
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

/// 行为发现 6（注释一条不丢）：行首注释原属语句前区域，切片起点必须扩到注释，
/// 译文带不动注释 → 语句连注释一起 passthrough 保真。
#[test]
fn leading_line_comment_is_preserved_verbatim() {
    assert_eq!(
        fmt("-- header\nSELECT 1", Dialect::Mysql),
        "-- header\nSELECT 1\n"
    );
}

/// 同上：行首块注释。
#[test]
fn leading_block_comment_is_preserved_verbatim() {
    assert_eq!(
        fmt("/* blk */ SELECT 1", Dialect::Postgres),
        "/* blk */ SELECT 1\n"
    );
}

/// 首令牌之前的每条注释都保留：切片起点取第一条（杀 gap_comment 守卫翻转）。
#[test]
fn multiple_leading_comments_all_preserved() {
    let out = fmt("-- a\n-- b\nSELECT 1", Dialect::Postgres);
    assert!(out.contains("-- a"), "{out}");
    assert!(out.contains("-- b"), "{out}");
}

/// 语句间注释并入下一条语句的切片（杀每语句 gap 重置缺失）。
#[test]
fn comment_between_statements_is_preserved() {
    assert_eq!(
        fmt("SELECT 1; -- why\nSELECT 2;", Dialect::Postgres),
        "SELECT 1;\n\n-- why\nSELECT 2;\n"
    );
}

/// 末尾分号后的尾注没有可依附语句，由信封兜底追加（杀尾注分支删除）。
#[test]
fn trailing_comment_after_last_semicolon_is_preserved() {
    assert_eq!(
        fmt("SELECT 1; -- tail", Dialect::Postgres),
        "SELECT 1;\n\n-- tail\n"
    );
}

/// 全文只有注释：信封兜底通道独立成立（杀兜底分支删除）。
#[test]
fn comment_only_input_is_preserved() {
    assert_eq!(fmt("-- header", Dialect::Postgres), "-- header\n");
}

/// 对抗用例（变异 179:24，认证 #4）：回溯起点 (begin+2)-3 只许在首令牌之前找
/// 未闭合 `/*!`。起点算错（begin*2）会越过首令牌劫持语句中段的 `/*!`，把前半句
/// 切出语句切片。计时型测试（print_cost）对它是脆弱杀伤（争抢态会翻转），
/// 此处钉确定性字节。
#[test]
fn exec_comment_scan_start_does_not_hijack_mid_statement_marker() {
    let formatted = fmt("SELECT 12345678; SELECT /*! 1 */;", Dialect::Mysql);
    assert!(
        formatted.contains("SELECT /*! 1 */;"),
        "语句中段可执行注释的切片必须从语句首词起：{formatted}"
    );
}

/// 对抗用例（变异 182:51，认证 #4）：回溯窗 [p+3, begin) 判「已闭合」必须覆盖
/// 注释自身之后的全部字节。窗起点算错（p*3）会把已闭合的 `/*!` 字样误判成
/// 未闭合，劫持起切点把上一条语句的后半并进下一条切片。用 `/*! x, */` 是为了让
/// 重切内容与后文拼成合法 SQL（SELECT x, 1）——解析失败会走 fail-closed 早退，
/// 变异根本到不了切片逻辑。
#[test]
fn exec_comment_closure_window_ignores_closed_inner_marker() {
    assert_eq!(
        fmt("SELECT /*! x, */ 1; SELECT 2", Dialect::Mysql),
        "SELECT /*! x, */ 1;\n\nSELECT 2\n"
    );
}

/// 行为钉：语句以重切开始（前一条语句后紧跟 `/*!`）。内容令牌的假 span 落在
/// `/*!` 前缀字节里，与上一令牌之间的缺口由 comment_bearing 判定兜住（令牌臂）；
/// 门禁对重切形态失明（分词同样重切，内容与译文对齐），缺失判定即注释被静默
/// 丢弃。内容须构成合法语句（`SELECT 1`），否则解析失败走 fail-closed 早退。
#[test]
fn exec_comment_gap_adjacent_to_semicolon_is_seen() {
    assert_eq!(
        fmt("SELECT 0; /*! SELECT 1 */;", Dialect::Mysql),
        "SELECT 0;\n\n/*! SELECT 1 */;\n"
    );
}

/// 对抗钉（增量评审轮四缺陷，全部 CLI 实证复现后修复）：
#[test]
fn exec_comment_without_spaces_is_preserved() {
    // 缺陷 1：无空白紧跟 `SELECT/*!x*/`——重切令牌的伪 span 恰覆盖定界字节，
    // 缺口判定不触发；由区域 `/*!` 字面判定兜住。
    assert_eq!(fmt("SELECT/*!x*/;", Dialect::Mysql), "SELECT/*!x*/;\n");
}

#[test]
fn pure_version_comment_is_preserved() {
    // 缺陷 2：`/*!50110 */` 被分词器整体吞成空白令牌（sqlparser 把版本门控
    // 注释当空白消费），三个通道全盲——区域起点定界（回退跳空白 + `/*!` 头
    // 收编）把注释字节带回切片，字面判定触发原样返回。
    assert_eq!(
        fmt("SELECT 1; /*!50110 */ SELECT 2", Dialect::Mysql),
        "SELECT 1;\n\n/*!50110 */ SELECT 2\n"
    );
    // 同形态落在末分号之后：尾注兜底通道
    assert_eq!(
        fmt("SELECT 1; /*!50110 */", Dialect::Mysql),
        "SELECT 1;\n\n/*!50110 */\n"
    );
}

#[test]
fn exec_comment_hijack_across_statements_is_bounded() {
    // 缺陷 3：`/*!` 落在前一语句的字符串字面量内——exec_comment_start 无下界
    // 时回扫劫持下一语句切片起点（实证输出 `/*! b'; SELECT 2` 残片）。floor
    // 限定回扫不越上一语句结束字节。
    assert_eq!(
        fmt("SELECT 'a /*! b'; SELECT 2", Dialect::Postgres),
        "SELECT 'a /*! b';\n\nSELECT 2\n"
    );
}

#[test]
fn multibyte_string_does_not_panic_in_comment_scan() {
    // 缺陷 4：回扫逐字节 `p -= 1` 在多字节字符内部切片 panic（exit 101；wasm
    // 侧为 trap）——信封无 catch_unwind，fail-closed 红线破口。回退对齐到
    // 字符边界。
    assert_eq!(
        fmt("SELECT '中文'; SELECT 2", Dialect::Postgres),
        "SELECT '中文';\n\nSELECT 2\n"
    );
    // 对齐循环的变异钉：多字节字符紧跟重切形态，回溯初值落在字符内部——
    // 对齐条件翻转（>→==/<）即原样 panic。
    assert_eq!(
        fmt("SELECT '中文'/*!x*/;", Dialect::Mysql),
        "SELECT '中文'/*!x*/;\n"
    );
}

#[test]
fn exec_comment_window_and_step_variants_are_pinned() {
    // 双可执行注释单语句：region_begin 收编**最早**的 `/*!` 头（find——多重集
    // 语义要求区域内全部注释保真；收编最右会丢首条），整段原样返回。
    assert_eq!(
        fmt("SELECT /*! 1, */ /*! 2 */", Dialect::Mysql),
        "SELECT /*! 1, */ /*! 2 */\n"
    );
    // 回溯步进 `p-1` 变异钉：真注释落在区域起点后两字节（floor+2）——回溯
    // 初值非 floor、递减臂可达；步进翻转（-→+）使 p 增长越过 len 越界 panic。
    assert_eq!(
        fmt("SELECT 1;  /* c */ SELECT 2", Dialect::Postgres),
        "SELECT 1;\n\n/* c */ SELECT 2\n"
    );
}

/// 对抗钉（增量评审轮二次复审）：`;;` 悬空分号使 statement_slices 的
/// `start.take()?` 走 None → 全文原样返回——fail-closed 语义钉死，防未来
/// 重构成 `unwrap_or` 类改动时静默吞掉悬空分号后的语句。
#[test]
fn dangling_semicolons_fail_closed_to_passthrough() {
    let outcome = format_sql(
        "SELECT 1;; SELECT 2",
        Dialect::Postgres,
        &FormatOptions::default(),
    );
    match outcome {
        liannu::format::FormatOutcome::Passthrough { .. } => {}
        other => panic!("悬空分号必须整体原样返回，不得部分格式化：{other:?}"),
    }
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

fn options_with_newline(value: &str) -> FormatOptions {
    serde_json::from_str(&format!(r#"{{"newline":"{value}"}}"#))
        .unwrap_or_else(|error| panic!("newline option {value:?} must deserialize: {error}"))
}

#[test]
fn newline_options_normalize_generated_text_and_preserve_passthrough() {
    assert_eq!(
        serde_json::to_value(FormatOptions::default()).expect("default options")["newline"],
        "lf"
    );
    assert_eq!(
        fmt_with_options("select 1", Dialect::Postgres, &options_with_newline("lf")),
        "SELECT 1\n"
    );
    let crlf = options_with_newline("crlf");
    assert_eq!(
        serde_json::to_value(&crlf).expect("CRLF options")["newline"],
        "crlf"
    );
    assert_eq!(
        fmt_with_options("select 1", Dialect::Postgres, &crlf),
        "SELECT 1\r\n"
    );
    let auto = options_with_newline("auto");
    assert_eq!(
        serde_json::to_value(&auto).expect("auto options")["newline"],
        "auto"
    );
    assert!(serde_json::from_str::<FormatOptions>(r#"{"newline":"cr_lf"}"#).is_err());
    assert_eq!(
        fmt_with_options(
            "select 1;\r\nselect 2;\nselect 3",
            Dialect::Postgres,
            &options_with_newline("auto")
        ),
        "SELECT 1;\r\n\r\nSELECT 2;\r\n\r\nSELECT 3\r\n"
    );
    assert_eq!(
        fmt_with_options(
            "select 1;\nselect 2;\r\nselect 3",
            Dialect::Postgres,
            &options_with_newline("auto")
        ),
        "SELECT 1;\n\nSELECT 2;\n\nSELECT 3\n"
    );
    assert_eq!(
        fmt_with_options("select 1", Dialect::Postgres, &options_with_newline("auto")),
        "SELECT 1\n"
    );

    let sql = "select 1;\nCREATE TABLE t (\r\n  id INT\r\n);\nselect 2";
    let options = options_with_newline("auto");
    let formatted = fmt_with_options(sql, Dialect::Postgres, &options);
    assert!(
        formatted.contains("CREATE TABLE t (\r\n  id INT\r\n);"),
        "{formatted:?}"
    );
    assert!(formatted.starts_with("SELECT 1;\n\n"), "{formatted:?}");
    assert!(formatted.ends_with(";\n\nSELECT 2\n"), "{formatted:?}");
    assert_eq!(
        fmt_with_options(&formatted, Dialect::Postgres, &options),
        formatted
    );
}

#[test]
fn cte_layout_adapts_to_width_and_preserves_ast_and_order() {
    let short =
        "WITH recent_orders AS (SELECT order_id FROM orders) SELECT order_id FROM recent_orders";
    let short_text = match format_sql(short, Dialect::Postgres, &FormatOptions::default()) {
        liannu::format::FormatOutcome::Formatted(text) => text,
        other => panic!("short CTE should format: {other:?}"),
    };
    assert!(
        short_text.contains("WITH recent_orders AS (SELECT order_id FROM orders)"),
        "{short_text}"
    );
    assert_roundtrip_preserves_ast(short, Dialect::Postgres);

    let grouped = "WITH c AS (SELECT id FROM t GROUP BY id) SELECT id FROM c";
    let grouped_text = fmt_with_options(grouped, Dialect::Postgres, &FormatOptions::default());
    assert!(
        grouped_text.contains("WITH c AS (SELECT id FROM t GROUP BY id)"),
        "{grouped_text}"
    );
    assert_roundtrip_preserves_ast(grouped, Dialect::Postgres);

    let sql = "WITH c AS (SELECT order_id, customer_id, total FROM orders WHERE status = 'active') SELECT order_id FROM c";
    let options = FormatOptions {
        line_width: 40,
        ..FormatOptions::default()
    };
    let formatted = match format_sql(sql, Dialect::Postgres, &options) {
        liannu::format::FormatOutcome::Formatted(text) => text,
        other => panic!("long CTE should format: {other:?}"),
    };
    assert!(formatted.contains("\n  FROM orders"), "{formatted}");
    assert!(
        formatted.contains("\n  WHERE status = 'active'"),
        "{formatted}"
    );
    assert!(
        formatted
            .lines()
            .all(|line| line.chars().count() <= options.line_width),
        "line wider than {}: {formatted}",
        options.line_width
    );
    assert_roundtrip_preserves_ast_with_options(sql, Dialect::Postgres, &options);
    assert_eq!(
        fmt_with_options(&formatted, Dialect::Postgres, &options),
        formatted
    );
}

#[test]
fn with_list_breaks_by_comma_position_and_keeps_cte_order() {
    let sql = "WITH a AS (SELECT 1), b AS (SELECT 2) SELECT 1";
    for (position, expected) in [
        (liannu::format::doc::CommaPosition::Leading, "\n,b AS"),
        (liannu::format::doc::CommaPosition::Trailing, ",\n"),
    ] {
        let options = FormatOptions {
            line_width: 30,
            comma_position: position,
            ..FormatOptions::default()
        };
        let formatted = fmt_with_options(sql, Dialect::Postgres, &options);
        assert!(formatted.contains(expected), "{position:?}: {formatted}");
        let a = formatted.find("a AS").expect("first CTE");
        let b = formatted.find("b AS").expect("second CTE");
        assert!(a < b, "CTE order changed: {formatted}");
        assert_eq!(
            fmt_with_options(&formatted, Dialect::Postgres, &options),
            formatted
        );
        assert_roundtrip_preserves_ast_with_options(sql, Dialect::Postgres, &options);
    }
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

/// 杀 mod.rs:106:5（token_sequences_equal -> bool with true）、
/// mod.rs:107:9（tokens -> Some(vec![String::new()])）、
/// mod.rs:107:9（tokens -> Some(vec![])）。
/// 词流门禁存在的原始理由（评审 D-1）回归：INSERT 列清单被翻译器丢弃
/// （原文 14 令牌 vs 译文 9 令牌），门禁必须拦下译文、passthrough 保原文
/// （小写紧排输入 → 产物就是原文小写，非信封重排）。门禁恒真/恒等变异
/// 会让译文「INSERT INTO t VALUES (1, 2)」直出。
/// 注意：分诊原稿给的期望是大写重排串，与其自身「passthrough 保原文」的
/// 论据矛盾——passthrough 产物 = 原文字节，期望必须是小写原文。
#[test]
fn insert_column_list_gate_keeps_source_bytes() {
    // 小写紧排输入：passthrough 产物（原文）与格式化产物（重排）字节必异
    let formatted = fmt("insert into t (a, b) values (1, 2)", Dialect::Postgres);
    assert_eq!(
        formatted, "insert into t (a, b) values (1, 2)\n",
        "列清单被翻译器丢弃时词流门禁必须拦下译文、保原文：{formatted:?}"
    );
}

/// 杀 mod.rs:85:5（canonical_token -> String with "xyzzy".into()）、
/// mod.rs:85:5（canonical_token -> String with String::new()）。
/// REPLACE 在 MySQL 下解析成 Insert{replace_into:true}（parser 0.64
/// parse_replace），翻译器静默换成 INSERT——两侧同为 5 个词令牌，只有
/// 令牌**内容**比较能区分；令牌归一退化为「个数相等/恒值」时译文直出。
#[test]
fn replace_into_keyword_gate_keeps_source_bytes() {
    let formatted = fmt("REPLACE INTO t SELECT 1", Dialect::Mysql);
    assert_eq!(
        formatted, "REPLACE INTO t SELECT 1\n",
        "replace≠insert 必须由令牌内容比较拦下，保原文：{formatted:?}"
    );
}

/// 杀 mod.rs:198:9（delete match arm Statement::Insert in translate_statement）。
/// 臂被删 → `_ => None` → 语句 passthrough 保原文小写；活臂产出大写重排。
/// 现有测试无 INSERT 格式化面，contains+规范化输入拦不住。
#[test]
fn insert_arm_formats_lowercase_input_byte_exact() {
    let formatted = fmt("insert into t select a from b", Dialect::Postgres);
    // FROM 子句独立成行（默认版式，translate_select 的 HardLine）
    assert_eq!(
        formatted, "INSERT INTO t SELECT a\nFROM b\n",
        "{formatted:?}"
    );
}

/// 杀 mod.rs:211:9（delete match arm Statement::Update in translate_statement）。
/// 行为发现 5 修复后 UPDATE 全形态可格式化：门禁按规格忽略空白，紧排小写
/// 输入与译文词流相等；臂被删 → `_ => None` → passthrough 原文小写，字节断言必炸。
#[test]
fn update_arm_formats_lowercase_input_byte_exact() {
    let formatted = fmt("update t set a=1 where x=1", Dialect::Postgres);
    assert_eq!(
        formatted, "UPDATE t SET a = 1 WHERE x = 1\n",
        "{formatted:?}"
    );
    // 规格幂等：产物再排一次逐字节相同
    assert_eq!(fmt(&formatted, Dialect::Postgres), formatted, "幂等");
}

/// 杀 mod.rs:221:22（> with < ：赋值间逗号永不输出 → 缺令牌 → 门禁拦 →
/// passthrough 原文小写）、mod.rs:221:22（> with >= ：首个赋值前多逗号 →
/// 多令牌 → 同拦）。两种变异产物都与断言字节不符（行为发现 5 修复后
/// UPDATE 可格式化，逗号变异从等价登记转可杀）。
#[test]
fn update_assignment_comma_positions_byte_exact() {
    let formatted = fmt("update t set a=1, b=2", Dialect::Postgres);
    assert_eq!(formatted, "UPDATE t SET a = 1, b = 2\n", "{formatted:?}");
}

/// 杀 mod.rs:235:9（delete match arm Statement::Delete in translate_statement）
/// 的 format_sql 面：臂被删 → passthrough 原文小写，与规范译文字节必异
/// （行为发现 5 修复后 DELETE 标准形态可格式化，FROM 只出一次）。
#[test]
fn delete_statement_formats_byte_exact() {
    let formatted = fmt("delete from t where x=1", Dialect::Postgres);
    assert_eq!(formatted, "DELETE FROM t WHERE x = 1\n", "{formatted:?}");
}

/// 行为发现 5 修复回归：DELETE 多表（MySQL）与 USING（Snowflake/Postgres）
/// 形态全量回排（此前 tables/from 首项 + USING 丢弃，恒 passthrough）。
#[test]
fn delete_multi_table_mysql_formats_byte_exact() {
    let formatted = fmt("DELETE t1, t2 FROM t1, t2 WHERE x=1", Dialect::Mysql);
    assert_eq!(
        formatted, "DELETE t1, t2 FROM t1, t2 WHERE x = 1\n",
        "{formatted:?}"
    );
}

#[test]
fn delete_using_formats_byte_exact() {
    let formatted = fmt("DELETE FROM a, b USING c", Dialect::Postgres);
    assert_eq!(formatted, "DELETE FROM a, b USING c\n", "{formatted:?}");
}

/// 杀 translate_table_with_joins join 循环变异（relation → 整体）+ 行为发现 5
/// 修复回归：JoinOperator/JoinConstraint（JOIN/ON）必须整体渲染——此前只渲染
/// join.relation 丢掉 JOIN/ON 令牌，带连接查询恒 passthrough。
#[test]
fn join_query_formats_with_operator_and_constraint() {
    let formatted = fmt("select t.a from t join u on t.id=u.id", Dialect::Postgres);
    assert_eq!(
        formatted, "SELECT t.a\nFROM t JOIN u ON t.id = u.id\n",
        "{formatted:?}"
    );
}

/// 规格「子句各占一行」的紧排场景（行为发现 5 修复后达成）：门禁按规格
/// 忽略空白后，紧排输入（a=1 / a,b）不再被空白位次差误拦。
#[test]
fn tight_input_formats_clause_per_line() {
    let formatted = fmt("select a,b from t where a=1", Dialect::Postgres);
    assert_eq!(
        formatted, "SELECT a, b\nFROM t\nWHERE a = 1\n",
        "{formatted:?}"
    );
}

/// 钉行为：翻译器不携带注释，含注释语句的译文必缺注释令牌 → 门禁拦 →
/// passthrough 保原文逐字节（「注释一条不丢」的保守实现；注释重排属
/// 后续立项，未实现前此契约必须钉死）。
#[test]
fn comment_bearing_statement_passthrough_keeps_source_bytes() {
    let sql = "select a, -- 第一列\nb from t";
    let formatted = fmt(sql, Dialect::Postgres);
    assert_eq!(formatted, format!("{sql}\n"), "{formatted:?}");
}

/// 杀 mod.rs:283:24（WithoutKeyword 臂 `!items.is_empty()` 的 ! 删除）：FROM
/// 关键字在 BigQuery 可省（parse_delete 的 BigQuery/Oracle/Generic 分支
/// tables 恒空、from 落 WithoutKeyword 非空），变异把该臂倒置成「非空跳过」
/// → 译文缺目标表令牌 → 门禁拦 → passthrough。输入必须紧排小写（产物与
/// passthrough 字节才异，规范形输入两路同字节杀不掉——认证 3 实证）。
#[test]
fn bigquery_delete_without_from_formats_byte_exact() {
    let formatted = fmt("delete a, b where x=1", Dialect::Bigquery);
    assert_eq!(formatted, "DELETE a, b WHERE x = 1\n", "{formatted:?}");
}

/// 杀 mod.rs:376:32（SetOperation 臂 set_quantifier != None 的 != → ==）：
/// NONE 形态变异多出 `None` 词、ALL 形态变异丢 `ALL` 词，两种译文的词流都
/// 与原文不符 → 门禁拦 → passthrough 原文小写，字节断言必炸。（夜批争抢态
/// 曾误判 caught，行为发现 5 轮干净批还原为漏抓后补钉。）
#[test]
fn set_operation_quantifier_formats_byte_exact() {
    let all = fmt("select 1 union all select 2", Dialect::Postgres);
    assert_eq!(all, "SELECT 1\nUNION ALL\nSELECT 2\n", "{all:?}");
    let plain = fmt("select 1 union select 2", Dialect::Postgres);
    assert_eq!(plain, "SELECT 1\nUNION\nSELECT 2\n", "{plain:?}");
}

/// 钉行为：多语句输入的后段语句内含已闭合可执行注释时，语句切片不得
/// 错位（exec_comment_start 的回溯窗口语义）。注：本条不杀 179:24
/// （begin+2 → begin*2）——该变异在「回溯向下收敛到 0」的语义下对可达
/// 输入等价（起点只有越过语句中段的已闭合 /*! 才分歧，此类输入受 span
/// 语义与解析合法性双约束），已按分析级等价登记；本条钉的是可见契约。
#[test]
fn multi_statement_closed_exec_comment_slice_exact() {
    let formatted = fmt("SELECT 1; SELECT 2 /*! done */", Dialect::Mysql);
    assert_eq!(
        formatted, "SELECT 1;\n\nSELECT 2 /*! done */\n",
        "{formatted:?}"
    );
}

/// 杀 mod.rs:320:9（delete match arm SetExpr::Query in translate_body）。
/// 裸括号语句体（parser 0.64 parse_query_body 的 LParen 臂 → SetExpr::Query）
/// 括号是语法性的，翻译器必须补回；臂被删 → passthrough 保原文小写。
/// （若日后 sqlparser 升级拒收裸括号语句体，备用草案同杀：
///   fmt("select 1 union (select 2)") 断言 == "SELECT 1\nUNION\n(SELECT 2)\n"。）
#[test]
fn parenthesized_query_body_formats_byte_exact() {
    let formatted = fmt("(select 1)", Dialect::Postgres);
    assert_eq!(formatted, "(SELECT 1)\n", "{formatted:?}");
}

/// 杀 mod.rs:343:9（delete match arm SetExpr::Values in translate_body）。
/// row_injection 的 VALUES 用例走判定通道，不经过翻译器；此处走格式化面。
/// 行为发现 5 修复后：紧排逗号输入与译文词流相等（门禁忽略空白）→ 可格式化；
/// 臂被删 → passthrough 原文小写必炸。
#[test]
fn values_body_formats_byte_exact() {
    let formatted = fmt("values (1),(2)", Dialect::Postgres);
    assert_eq!(formatted, "VALUES (1), (2)\n", "{formatted:?}");
}

/// 杀 mod.rs:277:18（> with < ：CTE 间逗号永不输出）、
/// mod.rs:277:18（> with == ：首 CTE 前多逗号）。
/// 两种变异都缺/多令牌 → 门禁拦 → passthrough 原文小写，与规范译文
/// 字节必异（行为发现 5 修复后多 CTE 可格式化：CTE 尾括号与 body 之间
/// 补回分隔空格）。
#[test]
fn multiple_ctes_keep_separating_commas() {
    let formatted = fmt(
        "with a as (select 1), b as (select 2) select 1",
        Dialect::Postgres,
    );
    assert_eq!(
        formatted, "WITH a AS (SELECT 1), b AS (SELECT 2) SELECT 1\n",
        "{formatted:?}"
    );
}

/// 杀 mod.rs:391:18（> with < ：多 FROM 项逗号丢失 → 缺令牌 → 门禁拦）。
/// 行为发现 5 修复后紧排多 FROM 输入可格式化；逗号变异产物为原文小写。
#[test]
fn multiple_from_items_keep_comma_byte_exact() {
    let formatted = fmt("select 1 from a,b", Dialect::Postgres);
    assert_eq!(formatted, "SELECT 1\nFROM a, b\n", "{formatted:?}");
}

/// 钉引号保真行为：CTE 别名经 Ident Display 回排（行为发现 5 轮修复——
/// 此前按 Ident.value 裸值回排丢引号，靠门禁 passthrough 兜底），双引号
/// 逐字节保留进产物。注：本条不再承担 quote 分支变异的杀伤——别名修复后
/// 译文同样带引号，门禁两侧规范化对称化，该批变异转分析级等价登记；
/// quote 分支的 tripwire 契约钉在 format/mod.rs 单测
/// canonical_token_quote_forms_are_distinct_from_bare。
#[test]
fn quoted_cte_alias_formats_with_quote_preserved() {
    let sql = r#"with "x" as (select 1) select 1 from x"#;
    let formatted = fmt(sql, Dialect::Postgres);
    assert_eq!(
        formatted, "WITH \"x\" AS (SELECT 1) SELECT 1\nFROM x\n",
        "带引号 CTE 别名的引号不得被静默剥掉：{formatted:?}"
    );
}

/// 钉引号保真行为（反引号，MySQL）：同上，反引号逐字节保留。
/// quote 分支变异的杀伤已移至 mod.rs 单测（两侧对称化后本条不再杀伤）。
#[test]
fn quoted_cte_alias_formats_with_backtick_preserved() {
    let formatted = fmt("with `x` as (select 1) select 1 from x", Dialect::Mysql);
    assert_eq!(
        formatted, "WITH `x` AS (SELECT 1) SELECT 1\nFROM x\n",
        "反引号 CTE 别名的引号不得被静默剥掉：{formatted:?}"
    );
}

/// 钉行为（不杀 mod.rs:88:50，见该登记论证）：MSSQL 方括号 CTE 别名经
/// Ident Display 回排后可格式化，方括号逐字节保留。mod.rs:88:50（第二个
/// == → !=）按分析级等效登记——门禁两侧都用 GenericDialect 分词，
/// quote_style Some('[') 的词令牌不可能出现，本测试在原版与变异下同过。
#[test]
fn bracket_quoted_cte_alias_formats() {
    let formatted = fmt("WITH [x] AS (SELECT 1) SELECT 1 FROM x", Dialect::Mssql);
    assert_eq!(
        formatted, "WITH [x] AS (SELECT 1) SELECT 1\nFROM x\n",
        "方括号 CTE 别名必须逐字节保留：{formatted:?}"
    );
}

/// 杀 mod.rs:480:18（> with >= in format_sql）。
/// 输入恰等 max_length（65536）应格式化；变异把恰等拒成 input_too_large。
/// 现有测试只测 64KiB+ 超界侧。
#[test]
fn input_length_exact_boundary_formats() {
    // "SELECT " 7 字节 + 65529 个 '1' = 65536 == EngineOptions::default().max_length
    let long = format!("SELECT {}", "1".repeat(65_529));
    assert_eq!(long.len(), 65_536, "边界自检：输入必须恰等上限");
    match format_sql(&long, Dialect::Postgres, &FormatOptions::default()) {
        liannu::format::FormatOutcome::Formatted(text) => {
            assert!(text.starts_with("SELECT 1"), "{text:?}");
            assert!(text.ends_with('\n'), "{text:?}");
        }
        other => panic!("恰等边界的输入必须格式化，got {other:?}"),
    }
}

/// 杀 mod.rs:487:36（> with >= in format_sql）。
/// 括号深度恰等 max_depth（32）应格式化（format_sql 只有预扫描一道深度门，
/// 无模型深度二道门，边界可达）；变异把恰等拒成 depth_exceeded。
/// 现有测试只测 64 层超界侧。
#[test]
fn paren_depth_exact_boundary_formats() {
    let deep = format!("SELECT {}1{}", "(".repeat(32), ")".repeat(32));
    match format_sql(&deep, Dialect::Postgres, &FormatOptions::default()) {
        liannu::format::FormatOutcome::Formatted(text) => {
            // 译文括号是 Display 原样回排，整串与原文仅差信封尾换行
            assert_eq!(text, format!("{deep}\n"), "{text:?}");
        }
        other => panic!("恰等深度的输入必须格式化，got {other:?}"),
    }
}

/// 杀 mod.rs:541:29（&& → || in format_sql）。
/// 纯空白输入 → 0 条语句、无尾注 → 输出为空；变异给空串补尾换行 → "\n"。
/// 非空输出两侧行为相同（补或不补都由同分支决定），唯一可观察面是空输出。
/// （2026-12-21 裁决轮翻转：纯注释输入原钉空输出，行为发现 6 修复后注释经尾注
/// 兜底通道保留，空输出钉面移到纯空白输入。）
#[test]
fn empty_output_stays_empty() {
    let outcome = format_sql("  \n\t ", Dialect::Postgres, &FormatOptions::default());
    assert_eq!(
        outcome,
        liannu::format::FormatOutcome::Formatted(String::new()),
        "纯空白输入的产物必须为空串，不得补尾换行：{outcome:?}"
    );
}

/// 杀 mod.rs:571:43（!= → == in format_report）。
/// changed 旗标反转：小写输入被改写（changed 必真）、已规范输入（必假），
/// 两个方向一次锁死。现库内测试无 format_report 面（wasm/node 不进基线）。
#[test]
fn range_formatter_rewrites_only_overlapping_statement_and_validates_byte_boundaries() {
    let sql = "SELECT 1;\nselect '中文' from t;  SELECT 3";
    let start = sql.find("select '中文'").expect("second statement");
    let end = start + "select '中文'".len();
    let output = liannu::format::format_sql_range(
        sql,
        Dialect::Postgres,
        &FormatOptions::default(),
        start,
        end,
    )
    .expect("valid range");
    assert!(output.starts_with("SELECT 1;\n"), "{output:?}");
    assert!(output.contains("SELECT '中文'\nFROM t"), "{output:?}");
    assert!(output.ends_with("\n\nSELECT 3"), "{output:?}");

    assert!(liannu::format::format_sql_range(
        sql,
        Dialect::Postgres,
        &FormatOptions::default(),
        end,
        start,
    )
    .is_err());
    assert!(liannu::format::format_sql_range(
        sql,
        Dialect::Postgres,
        &FormatOptions::default(),
        start + "select '".len() + 1,
        end,
    )
    .is_err());
    assert!(liannu::format::format_sql_range(
        sql,
        Dialect::Postgres,
        &FormatOptions::default(),
        0,
        sql.len() + 1,
    )
    .is_err());
}

#[test]
fn statement_edits_apply_to_the_full_formatted_text_and_skip_passthrough() {
    let sql = "select 1; CREATE TABLE t (id INT)\n";
    let expected = fmt(sql, Dialect::Postgres);
    let edits = liannu::format::format_edits(sql, Dialect::Postgres, &FormatOptions::default())
        .expect("statement edits");
    assert_eq!(edits.len(), 1, "passthrough statement must not get an edit");
    assert_eq!(edits[0].start_byte, 0);
    assert_eq!(
        liannu::format::apply_format_edits(sql, &edits).expect("apply edits"),
        expected
    );
    assert!(liannu::format::apply_format_edits(
        sql,
        &[liannu::format::FormatEdit {
            start_byte: sql.len(),
            end_byte: 0,
            replacement: String::new(),
        }]
    )
    .is_err());
}

#[test]
fn trailing_comment_keeps_final_newline_in_all_formatter_outputs() {
    let sql = "select 1; -- tail";
    let expected = fmt(sql, Dialect::Postgres);
    assert!(expected.ends_with('\n'), "{expected:?}");

    let edits = liannu::format::format_edits(sql, Dialect::Postgres, &FormatOptions::default())
        .expect("statement edits");
    let applied = liannu::format::apply_format_edits(sql, &edits).expect("apply edits");
    assert_eq!(applied, expected);

    let json =
        liannu::format::format_cli_json(sql, Dialect::Postgres, &FormatOptions::default(), None)
            .expect("CLI formatter JSON");
    let report: serde_json::Value = serde_json::from_str(&json).expect("JSON report");
    let text = report["statements"][0]["text"]
        .as_str()
        .expect("formatted statement text");
    assert!(text.ends_with('\n'), "{text:?}");
    assert_eq!(text, expected);
}

#[test]
fn format_report_changed_flag() {
    let rewritten = liannu::format_report("select 1", Dialect::Postgres, &FormatOptions::default());
    match rewritten {
        liannu::format::FormatReport::Formatted { text, changed } => {
            assert_eq!(text, "SELECT 1\n", "{text:?}");
            assert!(changed, "小写输入被改写，changed 必须为真");
        }
        other => panic!("expected formatted report, got {other:?}"),
    }
    let identical = liannu::format_report("SELECT 1", Dialect::Postgres, &FormatOptions::default());
    match identical {
        liannu::format::FormatReport::Formatted { changed, .. } => {
            assert!(!changed, "已规范输入未改动，changed 必须为假");
        }
        other => panic!("expected formatted report, got {other:?}"),
    }
}
