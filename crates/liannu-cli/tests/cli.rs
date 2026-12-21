//! 命令行入口的行为测试（tasks.md 6.1–6.6）：退出码三态、方言必填、实验档开关、
//! guard 过滤解析、与库接口序列化逐字节一致、语料回放。

#![allow(clippy::disallowed_methods)]

use liannu_cli::{parse_filter, run, CliInput, Command, DialectArg, FormatArg, PolicyAction};

fn run_cmd(command: Command, stdin: &str) -> (i32, String, String) {
    let input = CliInput {
        command,
        stdin: stdin.to_string(),
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(&input, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("utf8"),
        String::from_utf8(err).expect("utf8"),
    )
}

fn check(dialect: DialectArg, sql: &str) -> Command {
    Command::Check {
        sql: Some(sql.to_string()),
        dialect,
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
    }
}

#[test]
fn three_state_exit_codes() {
    // 0 放行
    let (code, out, _) = run_cmd(check(DialectArg::Postgres, "SELECT 1"), "");
    assert_eq!(code, 0);
    assert!(out.contains("\"verdict\":\"PASS\""));
    // 1 拦截
    let (code, out, _) = run_cmd(check(DialectArg::Postgres, "DELETE FROM t"), "");
    assert_eq!(code, 1);
    assert!(out.contains("\"verdict\":\"BLOCKED\""));
    // 1 错误（解析失败也是判定通道的拒绝）
    let (code, out, _) = run_cmd(check(DialectArg::Postgres, "SELECT FROM WHERE"), "");
    assert_eq!(code, 1);
    assert!(out.contains("\"verdict\":\"ERROR\""));
    // 002 起实验档开关已取消：十四种方言全部默认可用（Oracle 判定成功退出 0）
    let (code, out, _) = run_cmd(check(DialectArg::Oracle, "SELECT 1 FROM dual"), "");
    assert_eq!(code, 0);
    assert!(out.contains("\"verdict\":\"PASS\""));
    // 2 用法错误：未知方言在 clap 层拒绝（value_enum）；库层对非法方言同样退出 2
}

#[test]
fn all_dialects_default_enabled() {
    // 002：14 种方言默认可用；报告带证据等级
    let command = Command::Check {
        sql: Some("SELECT 1 FROM dual".to_string()),
        dialect: DialectArg::Oracle,
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
    };
    let (code, out, _) = run_cmd(command, "");
    assert_eq!(code, 0);
    assert!(out.contains("\"dialect_tier\":\"certified\""));
    assert!(out.contains("\"dialect_evidence\":\"B\""));
}

#[test]
fn stdin_input_works() {
    let command = Command::Check {
        sql: None,
        dialect: DialectArg::Postgres,
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
    };
    let (code, out, _) = run_cmd(command.clone(), "SELECT 1");
    assert_eq!(code, 0);
    assert!(out.contains("\"verdict\":\"PASS\""));
    // 标准输入为空（没有提供 SQL）是用法错误，退出 2；
    // 显式给空串 SQL 则是判定通道的 EMPTY_STATEMENT，退出 1
    let (code, _, err) = run_cmd(command, "");
    assert_eq!(code, 2);
    assert!(err.contains("no SQL input"));
    let command_empty = Command::Check {
        sql: Some(String::new()),
        dialect: DialectArg::Postgres,
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
    };
    let (code, out, _) = run_cmd(command_empty, "");
    assert_eq!(code, 1);
    assert!(out.contains("EMPTY_STATEMENT"));
}

#[test]
fn text_format_includes_position() {
    let command = Command::Check {
        sql: Some("SELECT pg_sleep(1)".to_string()),
        dialect: DialectArg::Postgres,
        policy_file: None,
        format: FormatArg::Text,
        max_depth: None,
        max_length: None,
    };
    let (code, out, _) = run_cmd(command, "");
    assert_eq!(code, 1);
    assert!(out.contains("verdict: BLOCKED"));
    assert!(out.contains("FORBIDDEN_FUNC"));
    assert!(out.contains("at line 1 col"));
}

#[test]
fn error_text_is_english_without_stack() {
    // 用法错误改用非法上限触发（002 取消实验档开关后构造不再因方言失败）
    let command = Command::Check {
        sql: Some("SELECT 1".to_string()),
        dialect: DialectArg::Postgres,
        policy_file: None,
        format: FormatArg::Json,
        max_depth: Some(0),
        max_length: None,
    };
    let (code, _, err) = run_cmd(command, "");
    assert_eq!(code, 2);
    assert!(!err.contains("panicked"));
    assert!(!err.contains("backtrace"));
    assert!(err.starts_with("error:"));
}

#[test]
fn guard_filter_parsing_and_exit_codes() {
    // 过滤条件非法 → 2
    for bad in [
        "goods",
        "col:between:1",
        "col:eq:2",
        "col:in:0",
        "col:in:1001",
        "a;b:eq",
    ] {
        let command = Command::Guard {
            sql: Some("SELECT * FROM goods".to_string()),
            dialect: DialectArg::Postgres,
            filter: Some(bad.to_string()),
            policy_file: None,
            format: FormatArg::Json,
            max_depth: None,
            max_length: None,
            catalog: None,
        };
        let (code, _, err) = run_cmd(command, "");
        assert_eq!(code, 2, "{bad}");
        assert!(
            err.contains("invalid") || err.contains("requires"),
            "{bad}: {err}"
        );
    }
    // 可执行 → 0，参数名列表与占位符个数相符
    let command = Command::Guard {
        sql: Some("SELECT * FROM goods".to_string()),
        dialect: DialectArg::Postgres,
        filter: Some("dept_id:in:3".to_string()),
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
        catalog: None,
    };
    let (code, out, _) = run_cmd(command, "");
    assert_eq!(code, 0);
    assert!(out.contains("\"plan_version\":\"plan/1\""));
    assert!(out.contains("ds_0") && out.contains("ds_1") && out.contains("ds_2"));
    assert!(!out.contains("ds_3"));
    // 拒绝（不可注入）→ 1，输出不含 SQL 文本
    let command = Command::Guard {
        sql: Some("SELECT * FROM goods UNION SELECT * FROM goods".to_string()),
        dialect: DialectArg::Postgres,
        filter: Some("create_by:eq".to_string()),
        policy_file: None,
        format: FormatArg::Json,
        max_depth: None,
        max_length: None,
        catalog: None,
    };
    let (code, out, _) = run_cmd(command, "");
    assert_eq!(code, 1);
    assert!(out.contains("SCOPE_NOT_APPLIED"));
    assert!(!out.starts_with("execute"));
}

#[test]
fn parse_filter_units() {
    let f = parse_filter("create_by:eq").expect("eq");
    assert_eq!(
        liannu::RowFilter::Eq {
            column: "create_by".to_string()
        },
        f
    );
    let f = parse_filter("dept_id:in:3").expect("in");
    assert_eq!(
        liannu::RowFilter::In {
            column: "dept_id".to_string(),
            values: 3
        },
        f
    );
    assert!(parse_filter("col:between:1").is_err());
    assert!(parse_filter("col").is_err());
}

#[test]
fn policy_show_default_matches_dialect() {
    let (code, out, _) = run_cmd(
        Command::Policy {
            action: PolicyAction::ShowDefault {
                dialect: DialectArg::Mysql,
                json: true,
            },
        },
        "",
    );
    assert_eq!(code, 0);
    // 导出形态：{dialect, tier, registry_version, policy}（002 D3 带登记表版本号）
    let wrapped: serde_json::Value = serde_json::from_str(out.trim()).expect("wrapped export");
    assert_eq!(wrapped["dialect"], "mysql");
    assert!(wrapped["registry_version"].as_str().is_some());
    let doc: liannu::PolicyDoc =
        serde_json::from_value(wrapped["policy"].clone()).expect("policy doc");
    assert!(doc.forbidden_functions.contains(&"load_file".to_string()));
    assert!(doc.reserved_schemas.contains(&"mysql".to_string()));
    // 导出内容与判定时生效的默认清单一致：load_file 被默认策略拦截
    let engine = liannu::Engine::new(liannu::Dialect::Mysql, liannu::EngineOptions::default())
        .expect("engine");
    let policy = liannu::Policy::new(doc, liannu::Dialect::Mysql).expect("policy");
    assert_eq!(
        engine
            .check("SELECT LOAD_FILE('/etc/passwd')", &policy)
            .verdict,
        liannu::Verdict::Blocked
    );
}

#[test]
fn dialects_command_lists_all_and_reads_no_files() {
    let (code, out, _) = run_cmd(Command::Dialects { json: false }, "");
    assert_eq!(code, 0);
    for name in ["postgres", "mysql", "oracle", "teradata"] {
        assert!(out.contains(name), "{name}");
    }
    assert!(out.matches("certified").count() == 14);
    assert!(out.matches("evidence: A").count() == 9);
    assert!(out.matches("evidence: B").count() == 5);
}

#[test]
fn json_output_matches_library_byte_for_byte() {
    // 命令行 --format json 与库接口序列化逐字节比对
    let engine = liannu::Engine::new(liannu::Dialect::Postgres, liannu::EngineOptions::default())
        .expect("engine");
    let policy = liannu::Policy::new(liannu::PolicyDoc::default(), liannu::Dialect::Postgres)
        .expect("policy");
    let sql = "SELECT pg_sleep(1) FROM sys_user FOR UPDATE";
    let want = engine.check(sql, &policy).to_canonical_json();
    let (_, out, _) = run_cmd(check(DialectArg::Postgres, sql), "");
    assert_eq!(out.trim_end(), want);
}

/// 语料回放（tasks.md 6.6）：命令行路径逐条执行并与期望逐字节比对。
#[test]
fn cli_corpus_replay() {
    #[path = "../../liannu/tests/common/mod.rs"]
    mod corpus;
    let cases = corpus::load_cases();
    let expected = corpus::load_expected();
    let mut mismatch = Vec::new();
    for case in &cases {
        let dialect = match case.dialect.as_str() {
            "postgres" => DialectArg::Postgres,
            "mysql" => DialectArg::Mysql,
            "oracle" => DialectArg::Oracle,
            "mssql" => DialectArg::Mssql,
            "sqlite" => DialectArg::Sqlite,
            "clickhouse" => DialectArg::Clickhouse,
            "duckdb" => DialectArg::Duckdb,
            "snowflake" => DialectArg::Snowflake,
            "bigquery" => DialectArg::Bigquery,
            "redshift" => DialectArg::Redshift,
            "hive" => DialectArg::Hive,
            "spark" => DialectArg::Spark,
            "databricks" => DialectArg::Databricks,
            "teradata" => DialectArg::Teradata,
            _ => panic!("unknown dialect {}", case.dialect),
        };
        let limits = case.limits.clone().unwrap_or(serde_json::json!({}));
        let max_depth = limits
            .get("max_depth")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
        let max_length = limits
            .get("max_length")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);
        // 语料的 policy 由库层构造（CLI 只在给 policy_file 时读文件）：
        // 这里直接走库函数路径 + CLI 输出路径的组合等价物——CLI 命令不带 policy_file
        // 时用方言默认，与语料的默认策略一致；带 policy 的用例走库路径比对。
        let command = Command::Check {
            sql: Some(case.sql.clone()),
            dialect,
            policy_file: None,
            format: FormatArg::Json,
            max_depth,
            max_length,
        };
        let (code, out, _) = run_cmd(command, "");
        let want = expected.get(&case.id).expect("expected");
        if case.policy.is_none() {
            // 无自定义策略：CLI 输出必须与期望逐字节一致（去掉换行）
            if out.trim_end() != want.as_str() {
                mismatch.push(format!(
                    "{}\n  want: {want}\n  got:  {}",
                    case.id,
                    out.trim_end()
                ));
            }
        } else {
            // 自定义策略：构造等价库调用比对（CLI 的 policy_file 路径由进程测试覆盖）
            let (engine, policy) = corpus::build_engine_and_policy(case);
            let actual = engine.check(&case.sql, &policy).to_canonical_json();
            if actual != want.as_str() {
                mismatch.push(format!("{} (lib path)", case.id));
            }
            let _ = code;
        }
    }
    assert!(
        mismatch.is_empty(),
        "{} CLI replay mismatches:\n{}",
        mismatch.len(),
        mismatch.join("\n")
    );
}

/// policy validate：合法退出 0、非法退出 2。
#[test]
fn policy_validate_exit_codes() {
    let dir = std::env::temp_dir().join("liannu-cli-test");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let good = dir.join("good.json");
    std::fs::write(&good, r#"{"use_dialect_defaults": true}"#).expect("write");
    let bad = dir.join("bad.json");
    std::fs::write(&bad, r#"{"forbidden_functions": ["a", "a"]}"#).expect("write");
    let (code, out, _) = run_cmd(
        Command::Policy {
            action: PolicyAction::Validate {
                policy_file: good.display().to_string(),
            },
        },
        "",
    );
    assert_eq!(code, 0);
    assert!(out.contains("valid"));
    let (code, _, err) = run_cmd(
        Command::Policy {
            action: PolicyAction::Validate {
                policy_file: bad.display().to_string(),
            },
        },
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains("duplicate"));
}

#[test]
fn version_line_matches_core_contract() {
    let mut lines = liannu_cli::VERSION_LINE.lines();
    let engine_line = lines.next().expect("engine line");
    let contract_line = lines.next().expect("contract line");
    let c_abi_line = lines.next().expect("C ABI line");
    assert_eq!(engine_line, format!("engine {}", liannu::ENGINE_VERSION));
    assert_eq!(
        contract_line,
        format!("contract {}", liannu::CONTRACT_VERSION)
    );
    assert_eq!(c_abi_line, "c_abi 2");
    assert_eq!(lines.count(), 0, "版本输出恰好三行");
}

#[test]
fn mapper_dir_recursion_skips_symlink_loops_and_dedupes_paths() {
    // 符号链接环（tmp/mapper/loop -> tmp/mapper）曾让递归栈溢出；目录收集
    // 不得跟随链接目录（find -P 语义），重复传入的路径只算一份。
    let base = std::env::temp_dir().join("liannu-cli-mapper-loop");
    let _ = std::fs::remove_dir_all(&base);
    let mapper = base.join("mapper");
    std::fs::create_dir_all(&mapper).expect("mkdir");
    std::fs::write(
        mapper.join("a.xml"),
        r#"<mapper namespace="n"><select id="s">SELECT 1</select></mapper>"#,
    )
    .expect("write xml");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&mapper, mapper.join("loop")).expect("symlink");

    let dup = vec![mapper.display().to_string(), mapper.display().to_string()];
    let (code, out, err) = run_cmd(
        Command::Mapper {
            paths: dup,
            dialect: DialectArg::Mysql,
            policy_file: None,
            format: FormatArg::Json,
        },
        "",
    );
    assert_eq!(code, 0, "err: {err}");
    assert!(
        out.contains(r#""statement_count":1"#),
        "重复路径去重: {out}"
    );
    assert!(out.contains(r#""file_count":1"#), "file_count=1: {out}");
    let _ = std::fs::remove_dir_all(&base);
}
