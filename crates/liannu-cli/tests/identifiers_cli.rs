//! `liannu analyze` 标识符对抗语料集成测试（023 任务 3.3 CLI 侧）：43 案经
//! 命令行入口（--catalog 文件 + --format json）与冻结期望逐字节一致。

// 测试写临时样例文件是合法的文件访问；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu_cli::{run, Cli, CliInput};
use serde::Deserialize;

#[derive(Deserialize)]
struct IdentifiersCase {
    id: String,
    dialect: String,
    sql: String,
    catalog: serde_json::Value,
}

fn load_cases() -> Vec<IdentifiersCase> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/identifiers/cases.jsonl");
    std::fs::read_to_string(path)
        .expect("corpus/identifiers/cases.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("case json"))
        .collect()
}

fn load_expected() -> std::collections::BTreeMap<String, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/identifiers/expected.jsonl");
    let mut map = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path)
        .expect("expected.jsonl")
        .lines()
    {
        if line.trim().is_empty() {
            continue;
        }
        let row: serde_json::Value = serde_json::from_str(line).expect("expected json");
        map.insert(
            row["id"].as_str().expect("id").to_string(),
            row["expected"].as_str().expect("expected").to_string(),
        );
    }
    map
}

#[test]
fn analyze_corpus_replays_byte_identical_through_cli() {
    let cases = load_cases();
    let expected = load_expected();
    assert_eq!(cases.len(), expected.len());
    // 目录文件统一落一个临时目录（每案一个，文件名=id）
    let dir = std::env::temp_dir().join(format!("liannu-identifiers-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    for case in &cases {
        let cat_path = dir.join(&case.id);
        std::fs::write(&cat_path, case.catalog.to_string()).expect("write catalog");
        let cli = <Cli as clap::Parser>::try_parse_from(std::iter::once("liannu").chain([
            "analyze",
            "--dialect",
            case.dialect.as_str(),
            "--catalog",
            cat_path.to_str().expect("utf8 path"),
            "--format",
            "json",
            case.sql.as_str(),
        ]))
        .expect("cli args");
        let input = CliInput {
            command: cli.command,
            stdin: String::new(),
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(&input, &mut out, &mut err);
        let stdout = String::from_utf8(out).expect("stdout utf8");
        assert_eq!(
            code,
            0,
            "{}: analyze exit {code}, err={}",
            case.id,
            err.is_empty()
        );
        assert_eq!(
            stdout.trim_end(),
            expected[&case.id],
            "{} CLI 输出与冻结期望不一致",
            case.id
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
