//! `liannu fix` 集成测试（021 任务 3.2）：dry-run 不改文件、`--fix` 写回、
//! 不安全修法需要 `--unsafe`。退出码与用法错误口径同 explain_cli。

// 测试写临时样例文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

fn run_args(args: &[&str], stdin: &str) -> (i32, String, String) {
    // 与 explain_cli 同口径：用法错误退出 2、说明进标准错误，不 panic。
    let cli = match <liannu_cli::Cli as clap::Parser>::try_parse_from(
        std::iter::once("liannu").chain(args.iter().copied()),
    ) {
        Ok(cli) => cli,
        Err(e) => {
            return match e.kind() {
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                    (0, e.to_string(), String::new())
                }
                _ => (2, String::new(), e.to_string()),
            };
        }
    };
    let input = liannu_cli::CliInput {
        command: cli.command,
        stdin: stdin.to_string(),
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = liannu_cli::run(&input, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("stdout utf8"),
        String::from_utf8(err).expect("stderr utf8"),
    )
}

fn temp_sql(name: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("liannu-fix-cli-{}-{name}", std::process::id()));
    std::fs::write(&path, content).expect("write temp file");
    path
}

#[test]
fn dry_run_reports_diff_without_writing() {
    let path = temp_sql("dry.sql", "SELECT COUNT(1) FROM orders\n");
    let arg = path.to_str().expect("path").to_string();
    let (code, out, err) = run_args(
        &[
            "fix",
            "--dialect",
            "postgres",
            "--file",
            &arg,
            "--fix-dry-run",
        ],
        "",
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("---"), "应有差异输出: {out}");
    assert!(out.contains("+SELECT COUNT(*) FROM orders"), "{out}");
    assert!(out.contains("applied=1"), "{out}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "SELECT COUNT(1) FROM orders\n"
    );
    std::fs::remove_file(&path).expect("cleanup");
}

#[test]
fn fix_writes_changed_files_only() {
    let changed = temp_sql("changed.sql", "SELECT COUNT(1) FROM orders\n");
    let untouched = temp_sql("untouched.sql", "SELECT 1\n");
    let (code, out, err) = run_args(
        &[
            "fix",
            "--dialect",
            "postgres",
            "--file",
            changed.to_str().expect("path"),
            "--file",
            untouched.to_str().expect("path"),
            "--fix",
        ],
        "",
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        std::fs::read_to_string(&changed).expect("read"),
        "SELECT COUNT(*) FROM orders\n"
    );
    assert_eq!(
        std::fs::read_to_string(&untouched).expect("read"),
        "SELECT 1\n"
    );
    assert!(out.contains("untouched.sql: applied=0"), "{out}");
    std::fs::remove_file(&changed).expect("cleanup");
    std::fs::remove_file(&untouched).expect("cleanup");
}

#[test]
fn unsafe_fix_requires_flag_and_reports() {
    let path = temp_sql("unsafe.sql", "SELECT DISTINCT a FROM t ORDER BY b\n");
    let arg = path.to_str().expect("path").to_string();
    // 默认：不动文件，报告需要 --unsafe。
    let (code, out, err) = run_args(
        &["fix", "--dialect", "postgres", "--file", &arg, "--fix"],
        "",
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("SEM.005 needs --unsafe"), "{out}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "SELECT DISTINCT a FROM t ORDER BY b\n"
    );
    // 显式 --unsafe：应用。
    let (code2, out2, err2) = run_args(
        &[
            "fix",
            "--dialect",
            "postgres",
            "--file",
            &arg,
            "--fix",
            "--unsafe-fixes",
        ],
        "",
    );
    assert_eq!(code2, 0, "stderr: {err2}");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "SELECT DISTINCT a FROM t\n"
    );
    assert!(out2.contains("applied=1"), "{out2}");
    std::fs::remove_file(&path).expect("cleanup");
}

#[test]
fn no_input_files_is_usage_error() {
    let (code, _out, err) = run_args(&["fix", "--dialect", "postgres"], "");
    assert_eq!(code, 2);
    assert!(err.contains("no input files"), "{err}");
}
