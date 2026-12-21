#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use liannu_cli::{run, CliInput, Command, PolicyAction};
use std::io::Write;

fn run_cases(path: &std::path::Path) -> (i32, String, String) {
    let input = CliInput {
        command: Command::Policy {
            action: PolicyAction::Test {
                path: path.display().to_string(),
            },
        },
        stdin: String::new(),
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run(&input, &mut stdout, &mut stderr);
    (
        code,
        String::from_utf8(stdout).expect("stdout"),
        String::from_utf8(stderr).expect("stderr"),
    )
}

fn fixture(name: &str, contents: &str) -> std::path::PathBuf {
    let root =
        std::env::temp_dir().join(format!("liannu-policy-test-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&root).expect("fixture directory");
    let mut file = std::fs::File::create(root.join("cases.json")).expect("fixture");
    file.write_all(contents.as_bytes()).expect("write fixture");
    root
}

#[test]
fn policy_test_runs_cases_with_stable_output() {
    let path = fixture(
        "stable",
        r#"{"cases":[{"name":"tenant guard","dialect":"postgres","sql":"SELECT * FROM goods","filter":"tenant_id:eq","expect":{"kind":"execute","sql_contains":["tenant_id"],"params":["ds_0"],"max_rows":null,"timeout_ms":null}}]}"#,
    );
    let first = run_cases(&path);
    let second = run_cases(&path);
    assert_eq!(first, second);
    assert_eq!(first.0, 0, "{}", first.2);
    assert!(first.1.contains("1 passed"));
    let _ = std::fs::remove_dir_all(path);
}

#[test]
fn policy_test_reports_mismatch_and_invalid_format() {
    let mismatch = fixture(
        "mismatch",
        r#"{"cases":[{"name":"wrong expectation","dialect":"postgres","sql":"SELECT 1","expect":{"kind":"blocked","code":"RESERVED_TABLE"}}]}"#,
    );
    let (code, out, _) = run_cases(&mismatch);
    assert_eq!(code, 1);
    assert!(out.contains("wrong expectation"));
    assert!(out.contains("RESERVED_TABLE"));
    let _ = std::fs::remove_dir_all(mismatch);

    let malformed = fixture(
        "malformed",
        r#"{"cases":[{"name":"missing sql","dialect":"postgres","expect":{"kind":"pass"}}]}"#,
    );
    let (code, out, _) = run_cases(&malformed);
    assert_eq!(code, 2);
    assert!(out.contains("sql"));
    let _ = std::fs::remove_dir_all(malformed);
}
