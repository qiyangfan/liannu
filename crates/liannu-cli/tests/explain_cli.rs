//! `liannu explain`（计划分析）与 `liannu interpret`（语义解释迁移）的 CLI 门禁
//! （018 任务 3.3）：文件读取、三态退出码、旧名不保留语义别名、与内核输出一致。
//!
//! 测试走真实 clap 参数解析 → `liannu_cli::run`（与 cli.rs 的既有测试同口径，
//! 不起进程边界）。

// 测试写临时计划文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use clap::Parser;
use liannu_cli::{run, Cli, CliInput};

/// 临时计划文件（测试结束即删）。
struct PlanFixture {
    path: PathBuf,
}

impl PlanFixture {
    fn write(payload: &str) -> Self {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "liannu-explain-cli-{}-{:p}.json",
            std::process::id(),
            payload.as_ptr()
        ));
        std::fs::write(&path, payload).expect("write plan fixture");
        Self { path }
    }
}

impl Drop for PlanFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn run_args(args: &[&str], stdin: &str) -> (i32, String, String) {
    // 用法错误（缺参数、未知参数）与 Python 门面 cli_main 同口径：退出 2，
    // 说明文本进标准错误——这里不 panic，走真实退出码。
    let cli = match Cli::try_parse_from(std::iter::once("liannu").chain(args.iter().copied())) {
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
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

#[test]
fn explain_pass_blocked_error_exit_codes() {
    // PASS：合法估算计划、无发现 → 退出 0，规范报告输出。
    let fixture = PlanFixture::write(
        r#"[{"Plan":{"Node Type":"Index Only Scan","Plan Rows":3,"Total Cost":0.3,"Plans":[]}}]"#,
    );
    let (code, out, _) = run_args(
        &[
            "explain",
            "--dialect",
            "postgres",
            "--plan-format",
            "postgres-json",
            "--plan-file",
            fixture.path.to_str().unwrap(),
            "--plan-version",
            "16.4",
        ],
        "",
    );
    assert_eq!(code, 0);
    assert!(out.contains("\"status\":\"PASS\""), "{out}");
    assert!(out.contains("\"query-plan-analysis/1\""), "{out}");
    // 与内核规范序列化逐字节一致（CLI 只做输入转换与输出）。
    let expected = {
        let payload = std::fs::read_to_string(fixture.path.clone()).expect("payload");
        let input = liannu::explain::PlanInput {
            dialect: "postgres".into(),
            format_id: "postgres-json".into(),
            product_version: Some("16.4".into()),
            source_kind: liannu::explain::PlanSourceKind::Estimated,
            payload,
            sql: None,
            plan003_ratio_min: None,
        };
        liannu::explain::explain(&input, &liannu::explain::PlanOptions::default())
            .to_canonical_json()
    };
    assert_eq!(
        out.trim_end(),
        expected,
        "CLI 输出与内核规范 JSON 逐字节一致"
    );

    // BLOCKED：合法计划命中全表扫描 → 退出 1。
    let fixture = PlanFixture::write(
        r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"t","Plan Rows":100,"Total Cost":10.0}}]"#,
    );
    let (code, out, _) = run_args(
        &[
            "explain",
            "--dialect",
            "postgres",
            "--plan-format",
            "postgres-json",
            "--plan-file",
            fixture.path.to_str().unwrap(),
            "--plan-version",
            "16.4",
        ],
        "",
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("\"status\":\"BLOCKED\"") && out.contains("PLAN.001"),
        "{out}"
    );

    // ERROR：损坏载荷 → 规范 ERROR 报告照常输出，退出 2。
    let fixture = PlanFixture::write("{oops");
    let (code, out, _) = run_args(
        &[
            "explain",
            "--dialect",
            "postgres",
            "--plan-format",
            "postgres-json",
            "--plan-file",
            fixture.path.to_str().unwrap(),
            "--plan-version",
            "16.4",
        ],
        "",
    );
    assert_eq!(code, 2);
    assert!(
        out.contains("\"status\":\"ERROR\"") && out.contains("PLAN_INPUT_MALFORMED"),
        "{out}"
    );
}

#[test]
fn explain_cli_passes_plan003_threshold_to_the_plan_input() {
    let fixture = PlanFixture::write(
        r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"big","Plan Rows":10,"Total Cost":1.0,"Actual Rows":200,"Actual Loops":1,"Plans":[]}}]"#,
    );
    let (code, out, _) = run_args(
        &[
            "explain",
            "--dialect",
            "postgres",
            "--plan-format",
            "postgres-json",
            "--plan-file",
            fixture.path.to_str().unwrap(),
            "--plan-version",
            "16.4",
            "--source-kind",
            "actual",
            "--plan003-ratio-min",
            "10",
        ],
        "",
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("\"rule\":\"PLAN.003\"") && out.contains("\"threshold\":10"),
        "{out}"
    );
}

#[test]
fn explain_missing_format_or_unreadable_file_is_usage_error() {
    // 格式参数缺失：退出 2，标准输出为空，标准错误给英文用法说明（规格场景）。
    let (code, out, err) = run_args(&["explain", "--dialect", "postgres"], "");
    assert_eq!(code, 2);
    assert!(out.is_empty(), "标准输出必须为空: {out}");
    assert!(!err.is_empty());
    // 计划文件不可读：退出 2、英文输入错误、不输出伪造 PASS（规格场景）。
    let (code, out, err) = run_args(
        &[
            "explain",
            "--dialect",
            "postgres",
            "--plan-format",
            "postgres-json",
            "--plan-file",
            "/nonexistent/liannu-plan.json",
        ],
        "",
    );
    assert_eq!(code, 2);
    assert!(out.is_empty());
    assert!(err.contains("cannot read plan file"), "{err}");
}

#[test]
fn old_semantic_explain_name_is_not_preserved() {
    // 旧语义调用（把 SQL 直接传给 explain）按计划输入参数校验失败 → 退出 2，
    // 迁移目标是 `liannu interpret`（规格场景：旧语义调用不兼容）。
    let (code, out, _) = run_args(&["explain", "--dialect", "postgres", "SELECT 1"], "");
    assert_eq!(code, 2);
    assert!(out.is_empty(), "不接受 SQL 位置参数: {out}");
    // interpret 生成原语义报告（interpretation/1），内容与迁移前一致。
    let (code, out, _) = run_args(
        &[
            "interpret",
            "--dialect",
            "postgres",
            "SELECT pg_sleep(1)",
            "--format",
            "json",
        ],
        "",
    );
    assert_eq!(code, 1, "pg_sleep 被默认策略拦截");
    assert!(out.contains("\"interpretation/1\""), "{out}");
    assert!(out.contains("FORBIDDEN_FUNC"), "{out}");
}
