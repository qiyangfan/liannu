//! 命令行入口的行为测试（tasks.md 6.1–6.6）：退出码三态、方言必填、实验档开关、
//! guard 过滤解析、与库接口序列化逐字节一致、语料回放。

#![allow(clippy::disallowed_methods)]

use clap::Parser;
use liannu_cli::{parse_filter, run, Cli, CliInput, Command, DialectArg, FormatArg, PolicyAction};

enum TestInput {
    Command(Command),
    Args(Vec<String>),
}

impl From<Command> for TestInput {
    fn from(command: Command) -> Self {
        Self::Command(command)
    }
}

impl From<Vec<String>> for TestInput {
    fn from(args: Vec<String>) -> Self {
        Self::Args(args)
    }
}

fn run_cmd(input: impl Into<TestInput>, stdin: &str) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let input = match input.into() {
        TestInput::Command(command) => CliInput {
            command,
            stdin: stdin.to_string(),
        },
        TestInput::Args(args) => {
            let cli = Cli::try_parse_from(std::iter::once("liannu".to_string()).chain(args))
                .expect("valid full CLI test arguments");
            CliInput {
                command: cli.command,
                stdin: stdin.to_string(),
            }
        }
    };
    let code = run(&input, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("utf8"),
        String::from_utf8(err).expect("utf8"),
    )
}

fn lint_command(
    files: Vec<String>,
    dialect: Option<DialectArg>,
    fail_on: liannu_cli::LintFailLevel,
    profile: bool,
    json: bool,
) -> Vec<String> {
    let mut args = vec!["lint".to_string()];
    args.extend(files);
    if let Some(dialect) = dialect {
        args.extend([
            "--dialect".to_string(),
            format!("{dialect:?}").to_ascii_lowercase(),
        ]);
    }
    args.extend([
        "--fail-on".to_string(),
        match fail_on {
            liannu_cli::LintFailLevel::Error => "error",
            liannu_cli::LintFailLevel::Warning => "warning",
            liannu_cli::LintFailLevel::Hint => "hint",
        }
        .to_string(),
    ]);
    if profile {
        args.extend(["--profile".to_string(), "migration".to_string()]);
    }
    if json {
        args.push("--json".to_string());
    }
    args
}

#[test]
fn lint_reads_stdin_and_first_line_dialect_declaration() {
    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Warning,
            false,
            true,
        ),
        "SELECT * FROM t",
    );
    assert_eq!(code, 1);
    assert!(out.contains("PERF.001"), "{out}");

    let (code, out, _) = run_cmd(
        lint_command(vec![], None, liannu_cli::LintFailLevel::Error, false, true),
        "-- liannu:dialect=mysql\nSELECT `id` FROM `t`",
    );
    assert_eq!(code, 0);
    assert!(serde_json::from_str::<serde_json::Value>(out.trim()).is_ok());

    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Warning,
            false,
            true,
        ),
        "-- liannu:dialect=mysql\nSELECT `id` FROM `t`",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint JSON");
    assert_eq!(report["report"]["dialect"], "postgres", "code={code} {out}");
    assert_eq!(code, 1, "MySQL quoting must be parsed as PostgreSQL: {out}");

    let (code, out, err) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Warning,
            false,
            true,
        ),
        "-- liannu:dialect=unknown\nSELECT 1",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint JSON");
    assert_eq!(report["report"]["dialect"], "postgres", "code={code} {err}");
    assert_eq!(
        code, 0,
        "explicit dialect must bypass the lower priority declaration: {err}"
    );
}

#[test]
fn lint_mysql_delimiter_skips_routine_body_and_reports_location() {
    let sql = "-- liannu:dialect=mysql\nDELIMITER $$\nCREATE PROCEDURE p() BEGIN SELECT * FROM hidden; SELECT '$$' AS marker; END$$\nCREATE FUNCTION f() RETURNS INT BEGIN SELECT * FROM hidden_function; RETURN 1; END$$\nCREATE TRIGGER tr BEFORE INSERT ON visible FOR EACH ROW BEGIN SELECT * FROM hidden_trigger; END$$\nDELIMITER ;\nSELECT * FROM visible;";
    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Mysql),
            liannu_cli::LintFailLevel::Hint,
            false,
            true,
        ),
        sql,
    );
    assert_eq!(code, 1);
    let analysis: serde_json::Value = serde_json::from_str(out.trim()).expect("analysis JSON");
    let advisories = analysis["advisory"]["advisories"]
        .as_array()
        .expect("advisories");
    assert_eq!(
        advisories
            .iter()
            .filter(|advisory| advisory["rule"] == "LINT.001")
            .count(),
        3,
        "procedure, function, and trigger bodies each receive a notice"
    );
    let routine_notice = advisories
        .iter()
        .find(|advisory| advisory["rule"] == "LINT.001")
        .expect("procedure notice");
    assert_eq!(routine_notice["level"], "hint");
    assert_eq!(routine_notice["location"]["start"]["line"], 3);
    assert!(
        !out.contains("hidden"),
        "procedure body is not exposed: {out}"
    );
    assert!(
        out.contains("PERF.001"),
        "following SQL is still audited: {out}"
    );
}

#[test]
fn lint_mysql_quoted_procedure_word_does_not_hide_view() {
    let sql = "DELIMITER $$\nCREATE DEFINER='PROCEDURE'@'localhost' VIEW v AS SELECT * FROM t$$\nDELIMITER ;";
    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Mysql),
            liannu_cli::LintFailLevel::Hint,
            false,
            true,
        ),
        sql,
    );
    assert_eq!(code, 1);
    let analysis: serde_json::Value = serde_json::from_str(out.trim()).expect("analysis JSON");
    let advisories = analysis["advisory"]["advisories"]
        .as_array()
        .expect("advisories");
    assert!(!advisories
        .iter()
        .any(|advisory| advisory["rule"] == "LINT.001"));
    assert!(advisories
        .iter()
        .any(|advisory| advisory["rule"] == "PERF.001"));
}

#[test]
fn lint_non_mysql_delimiter_is_a_hint_and_is_removed_before_parsing() {
    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Hint,
            false,
            true,
        ),
        "DELIMITER $$\nSELECT * FROM t;",
    );
    assert_eq!(code, 1);
    let analysis: serde_json::Value = serde_json::from_str(out.trim()).expect("analysis JSON");
    let advisories = analysis["advisory"]["advisories"]
        .as_array()
        .expect("advisories");
    assert!(advisories.iter().any(|advisory| {
        advisory["rule"] == "LINT.002"
            && advisory["level"] == "hint"
            && advisory["message"].as_str().unwrap().contains("DELIMITER")
    }));
    assert!(advisories
        .iter()
        .any(|advisory| advisory["rule"] == "PERF.001"));
}

#[test]
fn lint_catalog_input_errors_use_usage_exit_code() {
    let path = std::env::temp_dir().join(format!(
        "liannu-lint-missing-catalog-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let command = vec![
        "lint".to_string(),
        "--dialect".to_string(),
        "postgres".to_string(),
        "--catalog".to_string(),
        path.display().to_string(),
        "--json".to_string(),
    ];
    let (code, _, err) = run_cmd(command, "SELECT 1");
    assert_eq!(code, 2);
    assert!(err.contains("catalog"), "{err}");
}

#[test]
fn lint_processes_sorted_files_after_read_error_and_uses_fail_line() {
    let base = std::env::temp_dir().join("liannu-lint-cli-test");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("mkdir");
    let a = base.join("a.sql");
    let z = base.join("z.sql");
    std::fs::write(&a, "SELECT * FROM t").expect("write a");
    std::fs::write(&z, "SELECT 1").expect("write z");
    let (code, out, err) = run_cmd(
        lint_command(
            vec![
                z.display().to_string(),
                base.join("missing.sql").display().to_string(),
                a.display().to_string(),
            ],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Error,
            false,
            false,
        ),
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains("missing.sql"), "{err}");
    assert!(
        out.find("a.sql").unwrap() < out.find("z.sql").unwrap(),
        "{out}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn lint_migration_profile_and_parse_error_drive_exit_code() {
    let sql = "DROP TABLE orders";
    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Hint,
            true,
            true,
        ),
        sql,
    );
    assert_eq!(code, 1);
    assert!(out.contains("MIG.001"), "{out}");

    let (code, out, _) = run_cmd(
        lint_command(
            vec![],
            Some(DialectArg::Postgres),
            liannu_cli::LintFailLevel::Hint,
            false,
            true,
        ),
        "SELECT FROM WHERE",
    );
    assert_eq!(code, 1);
    assert!(out.contains("PARSE_ERROR"), "{out}");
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
            principal: Vec::new(),
            principal_file: None,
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
        principal: Vec::new(),
        principal_file: None,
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
        principal: Vec::new(),
        principal_file: None,
    };
    let (code, out, _) = run_cmd(command, "");
    assert_eq!(code, 1);
    assert!(out.contains("SCOPE_NOT_APPLIED"));
    assert!(!out.starts_with("execute"));
}

#[test]
fn format_write_skips_unchanged_passthrough_files() {
    let path = std::env::temp_dir().join(format!(
        "liannu-format-write-unchanged-{}.sql",
        std::process::id()
    ));
    let sql = "SELECT FROM WHERE";
    std::fs::write(&path, sql).expect("write fixture");
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(&path).expect("metadata").permissions();
    #[cfg(unix)]
    let original_mode = permissions.mode();
    permissions.set_readonly(true);
    std::fs::set_permissions(&path, permissions).expect("make fixture read-only");

    let command = Command::Format {
        dialect: DialectArg::Postgres,
        sql_file: Some(path.display().to_string()),
        write: true,
        check: false,
        json: false,
        range_start: None,
        range_end: None,
        root: None,
    };
    let (code, out, err) = run_cmd(command, "");
    let mut permissions = std::fs::metadata(&path).expect("metadata").permissions();
    #[cfg(unix)]
    permissions.set_mode(original_mode);
    #[cfg(not(unix))]
    permissions.set_readonly(false);
    std::fs::set_permissions(&path, permissions).expect("restore fixture permissions");
    let saved = std::fs::read_to_string(&path).expect("read fixture");
    let _ = std::fs::remove_file(path);

    assert_eq!(code, 2, "parse errors still return an error: {err}");
    assert_eq!(out, sql);
    assert_eq!(saved, sql);
}

#[test]
fn format_passthroughs_preserve_input_and_report_reason() {
    for (sql, expected_reason) in [
        (" ".repeat(2 * 1024 * 1024), "input_too_large"),
        (
            format!("{}1{}", "(".repeat(256), ")".repeat(256)),
            "depth_exceeded",
        ),
    ] {
        let command = Command::Format {
            dialect: DialectArg::Postgres,
            sql_file: None,
            write: false,
            check: false,
            json: true,
            range_start: None,
            range_end: None,
            root: None,
        };
        let (code, out, err) = run_cmd(command, &sql);
        assert_eq!(code, 0, "{expected_reason}: {err}");
        let report: serde_json::Value = serde_json::from_str(out.trim()).expect("format JSON");
        let statement = &report["statements"][0];
        assert_eq!(statement["status"], "passthrough");
        assert_eq!(statement["reason"], expected_reason);
        assert_eq!(statement["text"], sql);
    }

    let sql = " ".repeat(2 * 1024 * 1024);
    let command = Command::Format {
        dialect: DialectArg::Postgres,
        sql_file: None,
        write: false,
        check: false,
        json: false,
        range_start: None,
        range_end: None,
        root: None,
    };
    let (code, out, err) = run_cmd(command, &sql);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, sql);
}

#[test]
fn format_cli_preserves_statement_json_contract_and_range_bytes() {
    let sql = "select 1;  select '中文' from t;";
    let start = sql.find("select '中文'").expect("second statement");
    let end = start + "select '中文'".len();
    let command = vec![
        "format".to_string(),
        "--dialect".to_string(),
        "postgres".to_string(),
        "--json".to_string(),
        "--range-start".to_string(),
        start.to_string(),
        "--range-end".to_string(),
        end.to_string(),
    ];
    let (code, out, _) = run_cmd(command, sql);
    assert_eq!(code, 0);
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("statement JSON");
    let statements = report["statements"].as_array().expect("statements");
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0]["index"], 1);
    assert_eq!(statements[0]["status"], "formatted");
    assert_eq!(statements[0]["start_byte"], start);
    assert_eq!(statements[0]["end_byte"], sql.len());
    assert!(statements[0]["text"].as_str().unwrap().contains("FROM t"));
    assert!(statements[0]["text"].as_str().unwrap().ends_with('\n'));

    let mixed = Command::Format {
        dialect: DialectArg::Postgres,
        sql_file: None,
        write: false,
        check: false,
        json: true,
        range_start: None,
        range_end: None,
        root: None,
    };
    let (_, mixed_json, _) = run_cmd(mixed.clone(), "select 1; CREATE TABLE t (id INT)\n");
    let (_, repeated_json, _) = run_cmd(mixed, "select 1; CREATE TABLE t (id INT)\n");
    assert_eq!(mixed_json, repeated_json);
    let mixed_report: serde_json::Value =
        serde_json::from_str(mixed_json.trim()).expect("mixed JSON");
    assert_eq!(mixed_report["statements"][0]["status"], "formatted");
    assert_eq!(mixed_report["statements"][1]["status"], "passthrough");

    let invalid = vec![
        "format".to_string(),
        "--dialect".to_string(),
        "postgres".to_string(),
        "--json".to_string(),
        "--range-start".to_string(),
        (start + "select '".len() + 1).to_string(),
        "--range-end".to_string(),
        end.to_string(),
    ];
    let (code, out, _) = run_cmd(invalid, sql);
    assert_eq!(code, 2);
    assert!(out.is_empty());

    let malformed = Command::Format {
        dialect: DialectArg::Postgres,
        sql_file: None,
        write: false,
        check: false,
        json: true,
        range_start: None,
        range_end: None,
        root: None,
    };
    let (code, out, _) = run_cmd(malformed, "SELECT FROM WHERE");
    assert_eq!(code, 2);
    assert!(out.contains("SELECT FROM WHERE"));
}

#[test]
fn lineage_catalog_expands_known_columns_and_keeps_unknown_without_catalog() {
    let base = std::env::temp_dir().join("liannu-lineage-catalog-test.json");
    std::fs::write(
        &base,
        r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"goods","columns":[{"name":"id"},{"name":"user_id"}]}]}]}"#,
    )
    .expect("catalog");
    let command = |catalog: Option<String>| {
        let mut args = vec![
            "lineage".to_string(),
            "--dialect".to_string(),
            "postgres".to_string(),
            "--format".to_string(),
            "json".to_string(),
            "SELECT id FROM goods".to_string(),
        ];
        if let Some(catalog) = catalog {
            args.extend(["--catalog".to_string(), catalog]);
        }
        args
    };
    let (without_code, without, _) = run_cmd(command(None), "");
    let (with_code, with, _) = run_cmd(command(Some(base.display().to_string())), "");
    assert_eq!((without_code, with_code), (0, 0));
    assert!(without.contains("unknown"), "{without}");
    assert!(
        with.contains("\"source_table\":\"goods\"") && with.contains("\"source_column\":\"id\""),
        "{with}"
    );
    assert_ne!(without, with, "目录输入必须影响血缘解析");
    let _ = std::fs::remove_file(base);
}

#[test]
fn guard_principal_values_parse_and_reject_invalid_bindings() {
    let bindings =
        liannu::SubjectBindings::from_json(r#"{"integer":7,"boolean":true,"string":"tenant-a"}"#)
            .expect("supported JSON primitive bindings");
    assert_eq!(
        bindings.values["integer"],
        liannu::PredicateValue::Integer(7)
    );
    assert_eq!(
        bindings.values["boolean"],
        liannu::PredicateValue::Boolean(true)
    );
    assert_eq!(
        bindings.values["string"],
        liannu::PredicateValue::Text("tenant-a".into())
    );
    let base = std::env::temp_dir().join("liannu-principal-cli-test");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("mkdir");
    let policy_path = base.join("policy.json");
    let principal_path = base.join("principal.json");
    std::fs::write(
        &policy_path,
        r#"{"use_dialect_defaults":false,"row_rules":[{"table":"goods","predicate":{"kind":"compare","column":"user_id","op":"eq","value":{"kind":"subject","name":"user"}}}]}"#,
    )
    .expect("policy");
    let command = |principal: Vec<String>, principal_file: Option<String>| {
        let mut args = vec![
            "guard".to_string(),
            "--dialect".to_string(),
            "postgres".to_string(),
            "--policy-file".to_string(),
            policy_path.display().to_string(),
            "--format".to_string(),
            "json".to_string(),
        ];
        for entry in principal {
            args.extend(["--principal".to_string(), entry]);
        }
        if let Some(path) = principal_file {
            args.extend(["--principal-file".to_string(), path]);
        }
        args.push("SELECT * FROM goods".to_string());
        args
    };
    let (code, out, _) = run_cmd(command(vec!["user=7".into()], None), "");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ds_0"), "{out}");
    let (code, out, _) = run_cmd(command(vec!["user=true".into()], None), "");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ds_0"), "{out}");
    let (code, _, _) = run_cmd(command(vec!["user=tenant-a".into()], None), "");
    assert_eq!(code, 0);

    std::fs::write(&principal_path, r#"{"user":true}"#).expect("principal");
    let (code, _, _) = run_cmd(
        command(vec![], Some(principal_path.display().to_string())),
        "",
    );
    assert_eq!(code, 0);
    let (code, _, err) = run_cmd(command(vec!["user=[1,2]".into()], None), "");
    assert_eq!(code, 2);
    assert!(
        err.contains("unsupported type") || err.contains("invalid"),
        "{err}"
    );
    let (code, _, err) = run_cmd(command(vec![], None), "");
    assert_eq!(code, 2);
    assert!(err.contains("user"), "{err}");
    let (code, _, err) = run_cmd(
        command(
            vec!["user=7".into()],
            Some(principal_path.display().to_string()),
        ),
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains("exclusive") || err.contains("both"), "{err}");
    let _ = std::fs::remove_dir_all(&base);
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
fn memcached_cli_matches_core_and_preserves_exit_codes() {
    let declaration = liannu::memcached::MemcachedDeclaration {
        product: "Memcached".to_string(),
        declared_version: "1.6.47".to_string(),
    };
    let command_args = || {
        vec![
            "memcached".to_string(),
            "--product".to_string(),
            "Memcached".to_string(),
            "--declared-version".to_string(),
            "1.6.47".to_string(),
        ]
    };

    for (raw, expected_code) in [
        (r#"["get","k"]"#, 0),
        (r#"["flush_all"]"#, 1),
        (r#"{"command":"get"}"#, 1),
    ] {
        let core_input = liannu::memcached::parse_input(
            raw,
            declaration.clone(),
            &liannu::memcached::MemcachedOptions::default(),
        )
        .expect("parse core input");
        let expected = liannu::memcached::analyze(&core_input).to_canonical_json();
        let (code, output, error) = run_cmd(command_args(), raw);
        assert_eq!(code, expected_code, "input: {raw}");
        assert_eq!(output.trim_end_matches('\n'), expected, "input: {raw}");
        assert!(error.is_empty(), "{error}");
    }

    let (code, output, error) = run_cmd(command_args(), "");
    assert_eq!(code, 2);
    assert!(output.is_empty());
    assert!(error.contains("no command array"), "{error}");
}

#[test]
fn memcached_cli_reads_file_and_help_lists_options() {
    let path =
        std::env::temp_dir().join(format!("liannu-memcached-cli-{}.json", std::process::id()));
    std::fs::write(&path, r#"["get","from-file"]"#).expect("write command file");
    let args = vec![
        "memcached".to_string(),
        "--file".to_string(),
        path.display().to_string(),
        "--product".to_string(),
        "Memcached".to_string(),
        "--declared-version".to_string(),
        "1.6.47".to_string(),
    ];
    let (code, output, error) = run_cmd(args, "ignored stdin");
    let _ = std::fs::remove_file(&path);
    let core_input = liannu::memcached::parse_input(
        r#"["get","from-file"]"#,
        liannu::memcached::MemcachedDeclaration {
            product: "Memcached".to_string(),
            declared_version: "1.6.47".to_string(),
        },
        &liannu::memcached::MemcachedOptions::default(),
    )
    .expect("parse core input");
    assert_eq!(code, 0);
    assert_eq!(
        output.trim_end_matches('\n'),
        liannu::memcached::analyze(&core_input).to_canonical_json()
    );
    assert!(error.is_empty(), "{error}");

    let help = Cli::try_parse_from(["liannu", "memcached", "--help"])
        .expect_err("--help prints help")
        .to_string();
    for option in [
        "--file",
        "--product",
        "--declared-version",
        "--max-input-bytes",
    ] {
        assert!(help.contains(option), "missing {option} in help:\n{help}");
    }
}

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

/// 文档级 JSON 重复键拒绝（serde last-wins 会静默用 false 覆盖 true）。
#[test]
fn policy_validate_rejects_duplicate_json_keys() {
    let dir = std::env::temp_dir().join("liannu-cli-test");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let dup = dir.join("dup-key.json");
    std::fs::write(
        &dup,
        r#"{"use_dialect_defaults": true, "use_dialect_defaults": false}"#,
    )
    .expect("write");
    let (code, _, err) = run_cmd(
        Command::Policy {
            action: PolicyAction::Validate {
                policy_file: dup.display().to_string(),
            },
        },
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains("duplicate JSON object key"), "{err}");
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

// ===== 配置文件（009 规格场景；评审 2026-12-27 E-1 / change 047）：就近发现、
// 级联合并、方言与审核设置消费、结构定义公开。=====

/// 每个测试独占的临时工作区（进程号区分，先清后建）。
fn config_workspace(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("liannu-config-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write_fixture(path: &std::path::Path, text: &str) -> std::path::PathBuf {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("mkdir");
    }
    std::fs::write(path, text).expect("write fixture");
    path.to_path_buf()
}

fn lint_args_with_root(files: Vec<String>, root: &std::path::Path, json: bool) -> Vec<String> {
    let mut args = vec!["lint".to_string()];
    args.extend(files);
    args.extend(["--root".to_string(), root.display().to_string()]);
    if json {
        args.push("--json".to_string());
    }
    args
}

/// 反引号引用只有 MySQL 收：postgres 下解析失败。用「能否解析」当方言探针。
const MYSQL_PROBE: &str = "SELECT `id` FROM `t`";

#[test]
fn config_child_directory_overrides_parent_dialect() {
    // 规格场景「子目录覆盖父目录」：根 postgres、子目录 mysql。
    let root = config_workspace("override");
    write_fixture(&root.join(".liannu.yaml"), "dialect: postgres\n");
    let file = write_fixture(&root.join("db/x.sql"), MYSQL_PROBE);
    // 控制：只有父配置时按 postgres，反引号解析失败。
    let (code, out, _) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    assert_eq!(code, 1, "postgres must reject backticks: {out}");
    assert!(out.contains("PARSE_ERROR"), "{out}");
    // 子目录配置 mysql：探针语句按 mysql 解析放行（审核告警不影响判定观察）。
    write_fixture(&root.join("db/.liannu.yaml"), "dialect: mysql\n");
    let (code, out, err) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint json");
    assert_eq!(
        report["report"]["dialect"], "mysql",
        "code={code} err={err}"
    );
    assert_eq!(report["report"]["verdict"], "PASS");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_discovery_stops_at_workspace_root() {
    // 规格场景「不越过工作区根」：根之上还有一份配置也不参与合并。
    let base = config_workspace("cap");
    let root = base.join("wk");
    write_fixture(&base.join(".liannu.yaml"), "dialect: mysql\n");
    write_fixture(&root.join(".liannu.yaml"), "dialect: postgres\n");
    let file = write_fixture(&root.join("db/x.sql"), MYSQL_PROBE);
    let (code, out, err) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    assert_eq!(
        code, 1,
        "config above the root must not leak in: out={out} err={err}"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn config_thresholds_merge_per_key_and_lists_replace() {
    // 规格场景「映射逐键合并」与「列表整体替换」一并验证。
    let root = config_workspace("merge");
    write_fixture(
        &root.join(".liannu.yaml"),
        "dialect: postgres\nlint:\n  disable: [PERF.005]\n  thresholds:\n    PERF.005: 100\n    PERF.010: 5000\n",
    );
    write_fixture(
        &root.join("sub/.liannu.yaml"),
        "lint:\n  disable: [PERF.010]\n  thresholds:\n    PERF.005: 200\n",
    );
    let big_in = format!(
        "SELECT * FROM t WHERE x IN ({})",
        (1..=150)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let offset_sql = "SELECT * FROM t OFFSET 6000";
    let sub_in = write_fixture(&root.join("sub/in.sql"), &big_in);
    let sub_off = write_fixture(&root.join("sub/off.sql"), offset_sql);
    // 子目录：PERF.005 阈值被覆盖为 200（150 元素不触发）；停用清单整体替换为
    // [PERF.010]（继承的 5000 阈值让 OFFSET 6000 本会触发，被停用拦下）。
    let (code, out, err) = run_cmd(
        lint_args_with_root(
            vec![sub_in.display().to_string(), sub_off.display().to_string()],
            &root,
            true,
        ),
        "",
    );
    assert_ne!(code, 2, "config must supply the dialect: err={err}");
    assert!(
        !out.contains("PERF.005") && !out.contains("PERF.010"),
        "{out}"
    );
    // 根目录层：停用 [PERF.005] 生效，PERF.010 用继承的 5000 阈值触发。
    let root_in = write_fixture(&root.join("in.sql"), &big_in);
    let root_off = write_fixture(&root.join("off.sql"), offset_sql);
    let (code, out, err) = run_cmd(
        lint_args_with_root(
            vec![
                root_in.display().to_string(),
                root_off.display().to_string(),
            ],
            &root,
            true,
        ),
        "",
    );
    assert_eq!(code, 1, "out={out} err={err}");
    assert!(out.contains("PERF.010"), "{out}");
    assert!(!out.contains("PERF.005"), "{out}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_unknown_key_is_rejected_with_file_and_key() {
    // 规格场景「拼错的键被拦下」：报用法错误并指明文件与键。
    let root = config_workspace("unknown-key");
    write_fixture(
        &root.join(".liannu.yaml"),
        "lint:\n  disable_rules: [PERF.001]\n",
    );
    let file = write_fixture(&root.join("x.sql"), "SELECT 1");
    let (code, _, err) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains(".liannu.yaml"), "{err}");
    assert!(err.contains("disable_rules"), "{err}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_unknown_dialect_is_usage_error() {
    let root = config_workspace("unknown-dialect");
    write_fixture(&root.join(".liannu.yaml"), "dialect: db2\n");
    let file = write_fixture(&root.join("x.sql"), "SELECT 1");
    let (code, _, err) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    assert_eq!(code, 2);
    assert!(err.contains("unknown dialect"), "{err}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_policy_file_does_not_change_check_verdict() {
    // 规格场景「配置里有策略路径也不影响判定」：check 不因配置里的
    // policy_file 自动装载策略。
    let root = config_workspace("policy");
    let policy = write_fixture(
        &root.join("p.json"),
        r#"{"forbidden_functions":["call_only_custom"]}"#,
    );
    write_fixture(&root.join(".liannu.yaml"), "policy_file: p.json\n");
    let (code, out, err) = run_cmd(
        Command::Check {
            sql: Some("SELECT call_only_custom(1)".to_string()),
            dialect: DialectArg::Postgres,
            policy_file: None,
            format: FormatArg::Json,
            max_depth: None,
            max_length: None,
        },
        "",
    );
    assert_eq!(
        code, 0,
        "config policy_file must not auto-load: out={out} err={err}"
    );
    // 控制：显式给同一份策略文件才会拦截——证明策略文件本身语义有效。
    let (code, _, _) = run_cmd(
        Command::Check {
            sql: Some("SELECT call_only_custom(1)".to_string()),
            dialect: DialectArg::Postgres,
            policy_file: Some(policy.display().to_string()),
            format: FormatArg::Json,
            max_depth: None,
            max_length: None,
        },
        "",
    );
    assert_eq!(code, 1, "explicit policy must block");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_dialect_resolution_flag_beats_first_line_beats_config() {
    // 规格场景「按路径匹配方言」+ 优先级顺序：旗标 > 首行声明 > 路径规则 >
    // 默认方言。
    let root = config_workspace("order");
    write_fixture(
        &root.join(".liannu.yaml"),
        "dialect: postgres\ndialects:\n  db/: mysql\n",
    );
    let by_path = write_fixture(&root.join("db/x.sql"), MYSQL_PROBE);
    let (code, out, err) = run_cmd(
        lint_args_with_root(vec![by_path.display().to_string()], &root, true),
        "",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint json");
    assert_eq!(
        report["report"]["dialect"], "mysql",
        "path rule picks mysql: code={code} err={err}"
    );
    // 首行声明优先于路径规则。
    let declared = write_fixture(
        &root.join("db/y.sql"),
        "-- liannu:dialect=postgres\nSELECT 1",
    );
    let (code, out, err) = run_cmd(
        lint_args_with_root(vec![declared.display().to_string()], &root, true),
        "",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint json");
    assert_eq!(
        report["report"]["dialect"], "postgres",
        "first-line declaration wins: code={code} err={err}"
    );
    // 旗标优先于配置：旗标 postgres 下反引号解析失败（此时仍在 db/ 下）。
    let mut args = lint_args_with_root(vec![by_path.display().to_string()], &root, true);
    args.extend(["--dialect".to_string(), "postgres".to_string()]);
    let (code, out, _) = run_cmd(args, "");
    assert!(
        out.contains("PARSE_ERROR"),
        "flag must win over config: code={code} {out}"
    );
    // stdin 没有路径：默认方言兜底（stdin 按 cwd 取配置链，cwd 须在工作区内）。
    let _guard = CONFIG_CHDIR_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let previous = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&root).expect("chdir");
    let (code, out, err) = run_cmd(lint_args_with_root(vec![], &root, true), "SELECT 1");
    std::env::set_current_dir(previous).expect("restore cwd");
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint json");
    assert_eq!(
        report["report"]["dialect"], "postgres",
        "config default dialect covers stdin: code={code} err={err}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_reads_keep_output_deterministic() {
    // 规格场景「重复执行一致」：带配置连续审核两次输出逐字节相同。
    let root = config_workspace("determinism");
    write_fixture(
        &root.join(".liannu.yaml"),
        "dialect: postgres\nlint:\n  thresholds:\n    PERF.001: 0\n",
    );
    let file = write_fixture(&root.join("x.sql"), "SELECT * FROM t");
    let args = lint_args_with_root(vec![file.display().to_string()], &root, true);
    let (c1, o1, _) = run_cmd(args.clone(), "");
    let (c2, o2, _) = run_cmd(args, "");
    assert_eq!(c1, c2);
    assert_eq!(o1, o2);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn config_yaml_form_wins_and_json_form_still_accepted() {
    let root = config_workspace("both-forms");
    write_fixture(&root.join(".liannu.json"), r#"{"dialect":"postgres"}"#);
    write_fixture(&root.join(".liannu.yaml"), "dialect: mysql\n");
    let file = write_fixture(&root.join("x.sql"), MYSQL_PROBE);
    // 两种形态并存：规格主形态 .liannu.yaml 胜（探针按 mysql 解析放行）。
    let (code, out, err) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    let report: serde_json::Value = serde_json::from_str(out.trim()).expect("lint json");
    assert_eq!(
        report["report"]["dialect"], "mysql",
        "yaml must win: code={code} err={err}"
    );
    // 只留 json：009 初版留存的等价形态照常被发现。
    std::fs::remove_file(root.join(".liannu.yaml")).expect("remove yaml");
    let (code, out, _) = run_cmd(
        lint_args_with_root(vec![file.display().to_string()], &root, true),
        "",
    );
    assert!(
        out.contains("PARSE_ERROR"),
        "json form (postgres) discovered: code={code} {out}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn schema_config_exports_the_eight_format_options() {
    // 规格场景「导出配置的结构定义」：format 一节下恰有 005 约定的八个排版选项。
    let (code, out, err) = run_cmd(vec!["schema".to_string(), "config".to_string()], "");
    assert_eq!(code, 0, "{err}");
    let schema: serde_json::Value = serde_json::from_str(out.trim()).expect("valid JSON Schema");
    let mut keys: Vec<&str> = schema["properties"]["format"]["properties"]
        .as_object()
        .expect("format section inlined")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "comma_position",
            "indent",
            "indent_style",
            "keyword_case",
            "layout",
            "line_width",
            "lines_between_statements",
            "newline",
        ]
    );
    assert_eq!(
        schema["properties"]["format"]["additionalProperties"],
        false
    );
}

static CONFIG_CHDIR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn config_command_shows_merged_effective_config() {
    // config 子命令按当前目录就近发现：子目录的 dialect 覆盖、父层的
    // lint.disable 继承（映射逐键、标量近者优先的合并结果一次看全）。
    let _guard = CONFIG_CHDIR_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let root = config_workspace("show");
    write_fixture(
        &root.join(".liannu.yaml"),
        "dialect: postgres\nlint:\n  disable: [STY.017]\n",
    );
    write_fixture(&root.join("sub/.liannu.yaml"), "dialect: mysql\n");
    let previous = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(root.join("sub")).expect("chdir");
    let (code, out, err) = run_cmd(
        vec![
            "config".to_string(),
            "--root".to_string(),
            root.display().to_string(),
            "--show".to_string(),
        ],
        "",
    );
    std::env::set_current_dir(previous).expect("restore cwd");
    assert_eq!(code, 0, "{err}");
    let cfg: serde_json::Value = serde_json::from_str(out.trim()).expect("merged json");
    assert_eq!(cfg["dialect"], "mysql");
    assert_eq!(cfg["lint"]["disable"][0], "STY.017");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn format_command_consumes_config_format_section() {
    let root = config_workspace("fmt");
    write_fixture(
        &root.join(".liannu.yaml"),
        "format:\n  keyword_case: lower\n  line_width: 40\n",
    );
    let sql = "SELECT some_long_column_name FROM some_table_name WHERE some_column = 12345";
    let file = write_fixture(&root.join("x.sql"), sql);
    let (code, out, err) = run_cmd(
        vec![
            "format".to_string(),
            "--dialect".to_string(),
            "postgres".to_string(),
            "--root".to_string(),
            root.display().to_string(),
            file.display().to_string(),
        ],
        "",
    );
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("select"),
        "config keyword_case must apply: {out}"
    );
    assert!(
        out.lines().all(|line| line.chars().count() <= 40),
        "config line_width must apply: {out}"
    );
    // 控制：没有配置时回落 005 默认值（关键字大写、行宽 80）。
    let bare = config_workspace("fmt-bare");
    let bare_file = write_fixture(&bare.join("x.sql"), sql);
    let (code, out, err) = run_cmd(
        vec![
            "format".to_string(),
            "--dialect".to_string(),
            "postgres".to_string(),
            "--root".to_string(),
            bare.display().to_string(),
            bare_file.display().to_string(),
        ],
        "",
    );
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("SELECT"),
        "default keyword_case is upper: {out}"
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&bare);
}

#[test]
fn config_outside_home_without_git_or_root_is_not_read() {
    // 规格场景「不在 Git 仓库里」+「任何情况下 SHALL NOT 越过用户的主目录」：
    // 文件在主目录之外（临时目录）、无 Git 根、无 --root 时，向上走查不得越过
    // 主目录读主目录之外的配置——该目录树上的 .liannu.yaml 不参与，方言解析
    // 不出 → 用法错误。前提：标准环境下 TMPDIR 不在 $HOME 之内且其祖先无 .git。
    let base = config_workspace("outside-home");
    write_fixture(&base.join(".liannu.yaml"), "dialect: mysql\n");
    let file = write_fixture(&base.join("x.sql"), MYSQL_PROBE);
    let (code, out, err) = run_cmd(
        vec![
            "lint".to_string(),
            file.display().to_string(),
            "--json".to_string(),
        ],
        "",
    );
    assert_eq!(
        code, 2,
        "outside-home config must not be read: out={out} err={err}"
    );
    assert!(err.contains("pass --dialect"), "{err}");
    let _ = std::fs::remove_dir_all(&base);
}
