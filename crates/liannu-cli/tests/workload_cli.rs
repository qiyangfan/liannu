//! `liannu workload` 集成测试（019 任务 5.2/5.10）：三态退出码、采集开关
//! 默认关闭与失败关闭、规范输出与内核一致。

// 测试写临时样例文件与环境变量是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use liannu_cli::{run, Cli, CliInput};

fn run_args(args: &[&str], stdin: &str) -> (i32, String, String) {
    let cli = match <Cli as clap::Parser>::try_parse_from(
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
    let input = CliInput {
        command: cli.command,
        stdin: stdin.to_string(),
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(&input, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("stdout utf8"),
        String::from_utf8(err).expect("stderr utf8"),
    )
}

fn temp_json(name: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("liannu-workload-{}-{name}", std::process::id()));
    std::fs::write(&path, content).expect("write temp");
    path
}

const PASS_INPUT: &str = r#"{"dialect":"postgres","observations":[{"kind":"execution_sample","identity":{"namespace":"pg","scope":{},"native_id":"q1"},"metrics":[]}]}"#;
const BLOCKED_INPUT: &str = r#"{"dialect":"postgres","observations":[{"kind":"execution_sample","identity":{"namespace":"pg","scope":{},"native_id":"q1"},"metrics":[{"metric_id":"duration.execution","value":{"coefficient":1200,"scale":0},"unit":"ms","statistic":"sample","temporality":"single","source_field":"x"}]}],"policy":{"thresholds":[{"metric_id":"duration.execution","statistic":"sample","temporality":"single","unit":"ms","op":">","value":{"coefficient":1000,"scale":0}}]}}"#;

#[test]
fn pass_blocked_error_exit_codes() {
    // PASS → 0。
    let (code, out, err) = run_args(&["workload"], PASS_INPUT);
    assert_eq!(code, 0, "err: {err}");
    assert!(out.contains("workload-analysis/1"), "{out}");
    assert!(out.contains("\"status\":\"PASS\""), "{out}");
    // BLOCKED（阈值命中）→ 1。
    let (code, out, err) = run_args(&["workload"], BLOCKED_INPUT);
    assert_eq!(code, 1, "err: {err}");
    assert!(out.contains("\"status\":\"BLOCKED\""), "{out}");
    assert!(out.contains("duration.execution"), "{out}");
    // 畸形输入 → 2。
    let (code, _out, err) = run_args(&["workload"], "{oops");
    assert_eq!(code, 2);
    assert!(err.contains("error:"), "{err}");
}

#[test]
fn collect_switch_fails_closed_without_adapter() {
    let (code, _out, err) = run_args(&["workload", "--collect"], PASS_INPUT);
    assert_eq!(code, 2);
    assert!(
        err.contains("requires a configured external adapter"),
        "{err}"
    );
    // 环境里即便有数据库地址（场景：环境变量不隐式启用），默认路径也不采集：
    unsafe {
        std::env::set_var("DATABASE_URL", "postgres://someone:pw@host/db");
    }
    let (code, _out, err) = run_args(&["workload"], PASS_INPUT);
    assert_eq!(code, 0, "默认关闭不应受环境影响: {err}");
    unsafe {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
fn file_input_matches_stdin_bytes() {
    let path = temp_json("in.json", BLOCKED_INPUT);
    let arg = path.to_str().expect("path").to_string();
    let (code_file, out_file, err_file) = run_args(&["workload", "--file", &arg], "");
    assert_eq!(code_file, 1, "err: {err_file}"); // BLOCKED 输入 → 1
    let (code_stdin, out_stdin, err_stdin) = run_args(&["workload"], BLOCKED_INPUT);
    assert_eq!(code_stdin, 1, "err: {err_stdin}");
    assert_eq!(out_file, out_stdin, "文件与标准输入的规范输出应逐字节一致");
    std::fs::remove_file(&path).expect("cleanup");
}
