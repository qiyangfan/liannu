//! mapper 语料期望生成器（014 任务 8.1）：对 corpus/mapper/cases/*.xml 逐条跑
//! 分析器，把 MapperReport 规范序列化写进 corpus/mapper/expected.jsonl，并在
//! stdout 打印每案的判定摘要供人工甄别（判定纪律：先审后冻）。
//! 运行：cargo run -p liannu-mapper --example gen_mapper_corpus（仓库根目录）。

#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use liannu::dialect::Dialect;
use liannu::Policy;

/// 每案的方言（与 docs/corpus-review.md mapper 节的判定记录一致）。
fn dialect_for(id: &str) -> Dialect {
    match id {
        "no_namespace" | "select_key" => Dialect::Postgres,
        _ => Dialect::Mysql,
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/mapper");
    let cases = root.join("cases");
    // 用例枚举与 mapper_replay 同构：单文件 `*.xml` + 多文件目录用例（文件按路径
    // 字典序为 file 序）。
    let mut entries: Vec<(String, Vec<PathBuf>)> = Vec::new();
    for e in std::fs::read_dir(&cases).expect("cases dir") {
        let path = e.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        if let Some(id) = name.strip_suffix(".xml") {
            entries.push((id.to_string(), vec![path]));
        } else if path.is_dir() {
            let mut files: Vec<PathBuf> = std::fs::read_dir(&path)
                .expect("case dir")
                .filter_map(|e| {
                    let p = e.expect("entry").path();
                    (p.extension().and_then(|x| x.to_str()) == Some("xml")).then_some(p)
                })
                .collect();
            files.sort();
            assert!(!files.is_empty(), "case dir {} has no xml", name);
            entries.push((name, files));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut lines = Vec::new();
    for (id, files) in &entries {
        let mut srcs = Vec::new();
        for f in files {
            srcs.push(std::fs::read_to_string(f).expect("read case file"));
        }
        let refs: Vec<&str> = srcs.iter().map(String::as_str).collect();
        let dialect = dialect_for(id);
        let policy = Policy::new(liannu::PolicyDoc::default(), dialect).expect("policy");
        let report = liannu_mapper::analyze(dialect, &policy, &refs);
        println!(
            "== {id} dialect={} verdict={} stmts={} findings={}",
            dialect.name(),
            report.verdict.word(),
            report.statement_count,
            report.findings.len()
        );
        for f in &report.findings {
            println!(
                "   [{}] {} stmt={:?} loc={:?} params={:?}",
                f.severity.word(),
                f.code.word(),
                f.statement,
                f.location.as_ref().map(|l| (l.start.offset, l.end.offset)),
                f.params
            );
        }
        for st in &report.statements {
            println!(
                "   stmt {} id={} kind={:?} analyzed={} skeletons={}",
                st.index, st.id, st.kind, st.analyzed, st.skeleton_count
            );
            for sk in &st.skeletons {
                println!(
                    "     skeleton verdict={} findings={}",
                    sk.verdict.word(),
                    sk.findings.len()
                );
            }
        }
        let line = serde_json::json!({ "id": id, "dialect": dialect.name(), "expected": report.to_canonical_json() });
        lines.push(line.to_string());
    }
    let out = root.join("expected.jsonl");
    std::fs::write(&out, lines.join("\n") + "\n").expect("write expected");
    println!("wrote {} cases -> {}", entries.len(), out.display());
}
