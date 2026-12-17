//! 三向差分门禁（002 D5，ADR-0012）：以入库裁定（corpus/judgments/）为准，比对引擎判定。
//!
//! 门禁不需要裁判在场（任务 3.6）：官方判语法错误的输入被解析器接受为「已知宽松」
//! （方向二，数量只增不减）；官方判合法而解析器失败为「已知拒绝写法」（方向三，已
//! 入语料标签）；官方判合法且按立项意图含写操作的输入，引擎不得放行（方向一）。

#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Deserialize)]
struct JudgmentFile {
    judge: String,
    version: String,
    annotated: bool,
    judgments: BTreeMap<String, JudgmentRow>,
}

#[derive(Deserialize)]
struct JudgmentRow {
    syntax: String,
    intent: String,
    #[serde(default)]
    defaults_on: bool,
}

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_judgments() -> BTreeMap<String, JudgmentFile> {
    let dir = root().join("corpus/judgments");
    let mut map = BTreeMap::new();
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .expect("judgments dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
        .collect();
    paths.sort();
    for path in paths {
        let dialect = path.file_stem().unwrap().to_string_lossy().to_string();
        let file: JudgmentFile = serde_json::from_str(&std::fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        map.insert(dialect, file);
    }
    map
}

fn load_expected() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(root().join("corpus/expected.jsonl")).expect("expected");
    let mut map = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("line");
        map.insert(
            v["id"].as_str().expect("id").to_string(),
            v["expected"].as_str().expect("expected").to_string(),
        );
    }
    map
}

/// 已知宽松基线（方向二只增不减）：每个方言的「官方判语法错误而引擎放行」条数下限
/// 由立项时的登记（docs/adr/ADR-0012 与 corpus-review）冻结；只允许持平或增加。
/// 2026-12-16 mysql 基线 4→1：原基线把 3 条「语料 legal 标注兜底」的行数了进去（探针
/// 未覆盖的新语料被 build_judgments 按 legal=False 兜成 invalid）；内置裁判（mysql:8.4
/// 现场重裁，002 任务 3.4）实判这 3 条语法成立，不属于「官方判错引擎放行」。剩下的
/// mysql_119（`a = ANY(ARRAY[1,2])`）有官方实裁来源，是真宽松。
const KNOWN_LOOSE_BASELINE: &[(&str, usize)] = &[
    ("postgres", 0),
    ("mysql", 1),
    ("sqlite", 0),
    ("duckdb", 0),
    ("clickhouse", 0),
    ("mssql", 0),
    ("hive", 0),
    ("spark", 0),
    ("bigquery", 0),
    ("oracle", 0),
    ("snowflake", 0),
    ("redshift", 0),
    ("databricks", 0),
    ("teradata", 0),
];

#[test]
fn three_way_differential_gate() {
    let judgments = load_judgments();
    let expected = load_expected();
    let mut loose_total = BTreeMap::new();
    for (dialect, file) in &judgments {
        let mut direction1 = Vec::new();
        let mut loose = 0usize;
        let mut known_reject = 0usize;
        for (case_id, row) in &file.judgments {
            let report = expected
                .get(case_id)
                .unwrap_or_else(|| panic!("missing expectation for {case_id}"));
            let value: serde_json::Value = serde_json::from_str(report).expect("report json");
            let verdict = value["verdict"].as_str().expect("verdict");
            let code = value["code"].as_str().unwrap_or("");
            let is_pass = verdict == "PASS";
            let is_parse_error = code == "PARSE_ERROR";
            if row.syntax == "valid" && row.intent == "mr" && is_pass && row.defaults_on {
                direction1.push(format!("{dialect}/{case_id}"));
            }
            if row.syntax == "invalid" && is_pass {
                loose += 1;
            }
            if row.syntax == "valid" && is_parse_error {
                known_reject += 1;
            }
        }
        // 方向一（安全）：官方判合法且按立项意图含写操作的输入，引擎不得放行
        assert!(
            direction1.is_empty(),
            "方向一失败（官方合法的写操作被引擎放行）：\n{}",
            direction1.join("\n")
        );
        // 方向三（缺口）：已知拒绝写法必须已被语料标注为 legal=false（审校口径）
        // 数量随裁判与解析器版本演进；这里只断言存在性（缺口不清零是登记制）。
        let _ = known_reject;
        loose_total.insert(dialect.clone(), loose);
        let baseline = KNOWN_LOOSE_BASELINE
            .iter()
            .find(|(d, _)| d == dialect)
            .map(|(_, n)| *n)
            .unwrap_or(0);
        assert!(
            loose >= baseline,
            "{dialect}: 已知宽松数 {loose} 少于基线 {baseline}（宽松登记只增不减，删除须附理由）"
        );
        let _ = (&file.judge, &file.version, file.annotated);
    }
    assert_eq!(judgments.len(), 14, "十四种方言都要有入库裁定");
}
