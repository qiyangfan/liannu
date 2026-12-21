//! 核心六组负载的 criterion 基准（028 任务 1.1；benchmarks 规格「六组负载与
//! 四个对照对象」）。
//!
//! 六组：判定（真实查询集 / 模型风格短语句 / 最坏情况深嵌套）、guard 放行、
//! 格式化、内容扫描（经 analyze 通道）、analyze、注入产物再判定。对照组
//! （sqlglot / sqruff-lib / sqlformat / pg_query）走 scripts/ 的进程外 harness，
//! 不进本仓依赖树；计时起止点、预热与重复次数对两边一视同仁（spec 口径）。
//!
//! 读语料与构造数据都在计时区间外（spec「对照对象做同一段工作」口径在
//! 本侧同样成立）。

#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::hint::black_box;
use std::path::Path;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

use liannu::authorization::{PredicateValue, SubjectBindings};
use liannu::FormatOptions;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc, RowFilter};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
}

fn load_real_queries() -> Vec<String> {
    let path = repo_root().join("corpus/cases/real-queries.jsonl");
    let text = std::fs::read_to_string(path).expect("real-queries corpus");
    let real: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| {
            // 极简字段抽取（避免 benches 依赖 serde）：取 "sql":"…" 的值
            let start = l.find("\"sql\":\"")? + 7;
            let rest = &l[start..];
            // sql 值后接 ","policy":（语料固定字段序）；值内转义引号不在本集出现
            let end = rest.find("\",\"policy\"")?;
            Some(rest[..end].replace("\\n", "\n").replace("\\\"", "\""))
        })
        .filter(|s| !s.trim().is_empty())
        .collect();
    // 语料规模钉：手写字段抽取静默丢行会让 01/03/05 组负载与回退门禁
    // 比对悄悄缩水而无信号（评审发现 2026-12-21；语料扩量时同步抬高下限）
    assert!(
        real.len() >= 120,
        "real-queries corpus unexpectedly shrank: {} entries",
        real.len()
    );
    real
}

fn short_statements() -> Vec<String> {
    [
        "SELECT 1",
        "SELECT * FROM t",
        "INSERT INTO t VALUES (1)",
        "DELETE FROM t WHERE a = 1",
        "SELECT a FROM t JOIN u ON t.id = u.id",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn nested(depth: usize) -> String {
    let mut sql = String::from("SELECT * FROM t");
    for i in 0..depth {
        sql = format!("SELECT * FROM ({sql}) sub{i}");
    }
    sql
}

fn deep_nesting() -> Vec<(String, String)> {
    // 深度选点全在判定门内（EngineOptions::default().max_depth = 32；实测
    // 嵌套 wrap≤9 过门、≥10 DEPTH_EXCEEDED——超门输入在 parse_gate 早退，
    // 测的是门拒绝路径不是解析+判定）
    [2usize, 4, 6, 8]
        .iter()
        .map(|d| (format!("depth{d}"), nested(*d)))
        .collect()
}

fn pii_heavy() -> String {
    // 内容扫描负载：个人信息与凭据形态齐备（线性时间口径的输入面）
    let mut sql = String::from("SELECT * FROM users WHERE 1=1");
    for i in 0..40 {
        sql.push_str(&format!(
            " OR note{i} = '13800138000' OR email{i} = 'user{i}@example.com' OR card{i} = '6222021234567890'"
        ));
    }
    sql
}

fn default_policy() -> Policy {
    Policy::new(PolicyDoc::default(), Dialect::Postgres).expect("policy")
}

fn row_rules_policy() -> Policy {
    let doc: PolicyDoc = serde_json::from_str(
        r#"{"use_dialect_defaults": false, "row_rules": [{"table": "t", "predicate": {"kind": "compare", "column": "a", "op": "eq", "value": {"kind": "integer", "value": 7}}}]}"#,
    )
    .expect("policy doc");
    Policy::new(doc, Dialect::Postgres).expect("policy")
}

fn engine() -> Engine {
    Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine")
}

fn bench_check(c: &mut Criterion) {
    let engine = engine();
    let policy = default_policy();
    let real = load_real_queries();
    let short = short_statements();
    let mut group = c.benchmark_group("01-check");
    for (i, sql) in real.iter().enumerate() {
        group.throughput(Throughput::Bytes(sql.len() as u64));
        group.bench_with_input(BenchmarkId::new("real", i), sql, |b, sql| {
            b.iter(|| black_box(engine.check(black_box(sql), &policy)))
        });
    }
    for (i, sql) in short.iter().enumerate() {
        group.throughput(Throughput::Bytes(sql.len() as u64));
        group.bench_with_input(BenchmarkId::new("short", i), sql, |b, sql| {
            b.iter(|| black_box(engine.check(black_box(sql), &policy)))
        });
    }
    for (name, sql) in deep_nesting() {
        group.throughput(Throughput::Bytes(sql.len() as u64));
        group.bench_with_input(BenchmarkId::new("nested", &name), &sql, |b, sql| {
            b.iter(|| black_box(engine.check(black_box(sql), &policy)))
        });
    }
    group.finish();
}

fn bench_guard(c: &mut Criterion) {
    let engine = engine();
    let policy = row_rules_policy();
    let mut bindings = SubjectBindings::default();
    bindings
        .values
        .insert("a".to_string(), PredicateValue::Integer(7));
    let filter = RowFilter::Eq {
        column: "a".to_string(),
    };
    let inputs: Vec<(String, String)> = [
        "SELECT * FROM t",
        "SELECT * FROM t WHERE b = 1",
        "SELECT x FROM (SELECT * FROM t) s JOIN t ON s.id = t.id",
    ]
    .iter()
    .map(|s| (s.to_string(), s.to_string()))
    .collect();
    let mut group = c.benchmark_group("02-guard");
    for (name, sql) in inputs.iter() {
        // 用语句名做 id：丢名换序号后回退门禁比对键失稳
        group.bench_with_input(BenchmarkId::new("release", name), &sql.clone(), |b, sql| {
            b.iter(|| {
                black_box(
                    engine
                        .guard_with_principal(
                            black_box(sql),
                            &policy,
                            &bindings,
                            Some(&filter),
                            None,
                        )
                        .expect("guard"),
                )
            })
        });
    }
    group.finish();
}

fn bench_format(c: &mut Criterion) {
    let real = load_real_queries();
    let mut group = c.benchmark_group("03-format");
    for (i, sql) in real.iter().enumerate() {
        group.throughput(Throughput::Bytes(sql.len() as u64));
        group.bench_with_input(BenchmarkId::new("real", i), sql, |b, sql| {
            b.iter(|| {
                black_box(liannu::format::format_sql(
                    black_box(sql),
                    Dialect::Postgres,
                    &FormatOptions::default(),
                ))
            })
        });
    }
    group.finish();
}

fn bench_content_scan(c: &mut Criterion) {
    let engine = engine();
    let policy = default_policy();
    let pii = pii_heavy();
    let mut group = c.benchmark_group("04-content-scan");
    group.throughput(Throughput::Bytes(pii.len() as u64));
    group.bench_function("pii_heavy", |b| {
        b.iter(|| black_box(engine.analyze(black_box(&pii), &policy, None)))
    });
    group.finish();
}

fn bench_analyze(c: &mut Criterion) {
    let engine = engine();
    let policy = default_policy();
    let real = load_real_queries();
    let mut group = c.benchmark_group("05-analyze");
    for (i, sql) in real.iter().enumerate() {
        group.throughput(Throughput::Bytes(sql.len() as u64));
        group.bench_with_input(BenchmarkId::new("real", i), sql, |b, sql| {
            b.iter(|| black_box(engine.analyze(black_box(sql), &policy, None)))
        });
    }
    group.finish();
}

fn bench_release_recheck(c: &mut Criterion) {
    // 注入产物再判定：guard 产物（含 :ds_N 占位符与括号谓词）再走一遍判定
    // （引擎产物自检正是这一步的成本面，006 预算 3× 判定的口径输入）
    let engine = engine();
    let policy = row_rules_policy();
    let product = "SELECT * FROM t WHERE (b = 1 OR b = 2) AND t.a = :ds_0 AND t.a = :ds_1";
    let mut group = c.benchmark_group("06-release-recheck");
    group.bench_function("product", |b| {
        b.iter(|| black_box(engine.check(black_box(product), &policy)))
    });
    group.finish();
}

fn bench_print_scaling(c: &mut Criterion) {
    // formatter 规格「打印耗时与词数成正比」（005-2.4）：一百词 vs 五千词
    // 的打印耗时对比进基准（≤150 倍的断言在 tests/print_scaling.rs；一万词
    // 超打印门不可达，见下）
    fn words(n: usize) -> String {
        (0..n)
            .map(|i| format!("col{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
    let small = format!("SELECT {}", words(100));
    // 大负载取在打印门内（EngineOptions::default().max_length = 64 KiB）：
    // 一万词 ≈ 89KB 超门，format_sql 对长度 O(1) 早退（InputTooLarge），
    // 测的是门不是打印——5000 词 ≈ 44KB 是门内可达的量级
    let large = format!("SELECT {}", words(5_000));
    let mut group = c.benchmark_group("07-print-scaling");
    group.throughput(Throughput::Bytes(small.len() as u64));
    group.bench_with_input(BenchmarkId::new("words", 100), &small, |b, sql| {
        b.iter(|| {
            black_box(liannu::format::format_sql(
                black_box(sql),
                Dialect::Postgres,
                &FormatOptions::default(),
            ))
        })
    });
    group.throughput(Throughput::Bytes(large.len() as u64));
    group.bench_with_input(BenchmarkId::new("words", 5_000), &large, |b, sql| {
        b.iter(|| {
            black_box(liannu::format::format_sql(
                black_box(sql),
                Dialect::Postgres,
                &FormatOptions::default(),
            ))
        })
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_check,
    bench_guard,
    bench_format,
    bench_content_scan,
    bench_analyze,
    bench_release_recheck,
    bench_print_scaling
);
criterion_main!(benches);
