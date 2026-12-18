//! 标识符匹配对抗语料生成（023 任务 3.1）：`corpus/identifiers/` 的共享一致性
//! 向量。矩阵=14 方言 ×（带引号定义×大小写不同引用；带引号引用×目录匹配）+
//! 折叠方向、策略合成、对象类分裂与列引号轴的代表组合；期望=统一分析（判定+
//! 语义+审核+血缘+画像）的规范 JSON。产出后逐案甄别（对照 023 research.md 的
//! 方言事实矩阵核对方向）再冻结；十契约入口回放同一份。

// 生成器写语料是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::catalog::Catalog;
use liannu::{Dialect, Engine, EngineOptions, Policy, PolicyDoc};

struct Case {
    id: &'static str,
    dialect: &'static str,
    sql: &'static str,
    catalog: &'static str,
}

/// 目录：public.foo(id)；schema 完整。
const CAT_FOO: &str = r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"foo","columns":[{"name":"id","nullable":false}]}]}]}"#;
/// 目录：PostgreSQL 的 mixed-case canonical 表名。
const CAT_FOO_MIXED: &str = r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"Foo","columns":[{"name":"id","nullable":false}]}]}]}"#;
/// 目录：public.EMP(id)——Oracle 折大写方向用。
const CAT_EMP: &str = r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"EMP","columns":[{"name":"id","nullable":false}]}]}]}"#;
/// 目录：case_sensitive=true 的 orders(id)——策略合成（更严格者）用。
const CAT_ORDERS_CS: &str = r#"{"version":1,"case_sensitive":true,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"orders","columns":[{"name":"id","nullable":false}]}]}]}"#;
/// 目录：BigQuery 表精确/列折叠的类内分裂——表 `Orders`、列 `ID`。
const CAT_BQ: &str = r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"Orders","columns":[{"name":"ID","nullable":false}]}]}]}"#;
/// 目录：public.t(id)——列引号轴用。
const CAT_T_ID: &str = r#"{"version":1,"default_schema":"public","schemas":[{"name":"public","tables":[{"name":"t","columns":[{"name":"id","nullable":false}]}]}]}"#;

fn main() {
    let fold_quoted = [
        "sqlite",
        "duckdb",
        "redshift",
        "hive",
        "spark",
        "databricks",
        "teradata",
        "mssql",
        "mysql",
    ];
    let exact_quoted = ["postgres", "oracle", "snowflake", "clickhouse", "bigquery"];

    let mut cases: Vec<Case> = Vec::new();

    // ── 方向一（A 型）：带引号 CTE 定义 × 大小写不同的非引号引用。
    // 引号也折叠的方言：foo 归 CTE（读集合空）；引号精确的方言：foo 不是
    // CTE，落目录表 foo。resolve 与画像同口径——读集合两边一致。
    // CTE 体与投影都用列名 id：折叠侧从 CTE 体继承、精确侧落目录列——
    // 避开 SEM.013 的通配符形态（其「引用集」只数列级引用，登记项）。
    for d in fold_quoted {
        cases.push(Case {
            id: Box::leak(format!("idn-{d}-quoted-cte-def-folds").into_boxed_str()),
            dialect: d,

            sql: r#"WITH "Foo" AS (SELECT 1 AS id) SELECT id FROM foo"#,
            catalog: CAT_FOO,
        });
    }
    for d in exact_quoted {
        cases.push(Case {
            id: Box::leak(format!("idn-{d}-quoted-cte-def-exact").into_boxed_str()),
            dialect: d,

            sql: r#"WITH "Foo" AS (SELECT 1 AS id) SELECT id FROM foo"#,
            catalog: CAT_FOO,
        });
    }

    // ── 方向二（B 型）：带引号引用 × 目录匹配。引号精确的方言报「表不在
    // 目录里」（SEM.001，真实引擎同样报错）；引号折叠的方言命中目录。
    for d in exact_quoted {
        cases.push(Case {
            id: Box::leak(format!("idn-{d}-quoted-ref-miss").into_boxed_str()),
            dialect: d,

            sql: r#"SELECT * FROM "FOO""#,
            catalog: CAT_FOO,
        });
    }
    for d in fold_quoted {
        cases.push(Case {
            id: Box::leak(format!("idn-{d}-quoted-ref-hit").into_boxed_str()),
            dialect: d,

            sql: r#"SELECT * FROM "FOO""#,
            catalog: CAT_FOO,
        });
    }

    // ── 方向三：resolve 与画像不再打架（A 型已覆盖）；这里补规格场景的
    // 限定带引号引用与「带引号 CTE 引用」两向。
    cases.push(Case {
        id: "idn-postgres-qualified-quoted-ref-miss",
        dialect: "postgres",
        sql: r#"SELECT * FROM public."FOO""#,
        catalog: CAT_FOO,
    });
    // 带引号引用是否归 CTE：SQLite 折叠归 CTE；PG 精确不归、落目录又不命中。
    // 投影用列名避开 SEM.013 通配符形态（同 A 型）。
    cases.push(Case {
        id: "idn-sqlite-quoted-ref-folds-to-cte",
        dialect: "sqlite",
        sql: r#"WITH foo AS (SELECT 1 AS x) SELECT x FROM "FOO""#,
        catalog: CAT_FOO,
    });
    cases.push(Case {
        id: "idn-postgres-quoted-ref-exact-to-cte",
        dialect: "postgres",
        sql: r#"WITH foo AS (SELECT 1 AS x) SELECT x FROM "FOO""#,
        catalog: CAT_FOO,
    });
    cases.push(Case {
        id: "idn-postgres-unquoted-uppercase-cte-to-quoted-lower-reference",
        dialect: "postgres",
        sql: r#"WITH FOO AS (SELECT 1 AS id) SELECT id FROM "foo""#,
        catalog: CAT_FOO,
    });
    cases.push(Case {
        id: "idn-postgres-quoted-uppercase-cte-to-unquoted-reference",
        dialect: "postgres",
        sql: r#"WITH "FOO" AS (SELECT 1 AS id) SELECT id FROM FOO"#,
        catalog: CAT_FOO,
    });
    cases.push(Case {
        id: "idn-postgres-policy-does-not-change-cte-matching",
        dialect: "postgres",
        sql: "WITH foo AS (SELECT 1 AS id) SELECT ID FROM FOO",
        catalog: CAT_ORDERS_CS,
    });
    cases.push(Case {
        id: "idn-postgres-canonical-quoted-table-hit",
        dialect: "postgres",
        sql: r#"SELECT id FROM public."Foo""#,
        catalog: CAT_FOO_MIXED,
    });
    cases.push(Case {
        id: "idn-postgres-canonical-unquoted-table-miss",
        dialect: "postgres",
        sql: "SELECT id FROM public.foo",
        catalog: CAT_FOO_MIXED,
    });

    // ── 折叠方向：Oracle 未引号折大写（emp → 目录 EMP）；带引号仍精确。
    cases.push(Case {
        id: "idn-oracle-unquoted-folds-upper",
        dialect: "oracle",
        sql: "SELECT * FROM emp",
        catalog: CAT_EMP,
    });
    cases.push(Case {
        id: "idn-oracle-quoted-ref-exact-case",
        dialect: "oracle",
        sql: r#"SELECT * FROM "emp""#,
        catalog: CAT_EMP,
    });

    // ── 策略合成（023 D2）：MySQL 目录声明 case_sensitive=true——方言折叠
    // 让位于更严格者，未引号 ORDERS 也不再命中 orders（不因方言放松）。
    cases.push(Case {
        id: "idn-mysql-policy-stricter-wins",
        dialect: "mysql",
        sql: "SELECT ID FROM ORDERS",
        catalog: CAT_ORDERS_CS,
    });

    // ── 对象类分裂：BigQuery 表精确（Orders 命中、orders 不命中）而列折叠
    // （id 对目录 ID 命中）。
    cases.push(Case {
        id: "idn-bigquery-table-exact-column-folds",
        dialect: "bigquery",
        sql: "SELECT id FROM Orders",
        catalog: CAT_BQ,
    });
    cases.push(Case {
        id: "idn-bigquery-table-exact-miss",
        dialect: "bigquery",
        sql: "SELECT id FROM orders",
        catalog: CAT_BQ,
    });

    // ── 列引号轴：ClickHouse 列精确（"ID" 对目录 id 不命中 → SEM.002）；
    // SQLite 列折叠（"ID" 命中）。
    cases.push(Case {
        id: "idn-clickhouse-quoted-column-exact-miss",
        dialect: "clickhouse",
        sql: r#"SELECT "ID" FROM t"#,
        catalog: CAT_T_ID,
    });
    cases.push(Case {
        id: "idn-sqlite-quoted-column-folds",
        dialect: "sqlite",
        sql: r#"SELECT "ID" FROM t"#,
        catalog: CAT_T_ID,
    });

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus/identifiers");
    std::fs::create_dir_all(dir).expect("mkdir");
    let mut cases_out = String::new();
    let mut expected_out = String::new();
    for case in &cases {
        cases_out.push_str(&format!(
            "{{\"id\":\"{}\",\"dialect\":\"{}\",\"sql\":{},\"catalog\":{}}}\n",
            case.id,
            case.dialect,
            serde_json::to_string(case.sql).expect("sql json"),
            case.catalog,
        ));
        let dialect = Dialect::from_name(case.dialect).expect("dialect");
        let engine = Engine::new(dialect, EngineOptions::default()).expect("engine");
        let policy = Policy::new(PolicyDoc::default(), dialect).expect("policy");
        let catalog = Catalog::from_json(case.catalog).expect("catalog");
        let analysis = engine.analyze(case.sql, &policy, Some(&catalog));
        expected_out.push_str(&format!(
            "{{\"id\":\"{}\",\"expected\":{}}}\n",
            case.id,
            serde_json::to_string(&analysis.to_canonical_json()).expect("expected json"),
        ));
    }
    std::fs::write(format!("{dir}/cases.jsonl"), cases_out).expect("write cases");
    std::fs::write(format!("{dir}/expected.jsonl"), expected_out).expect("write expected");
    println!(
        "wrote {dir}/{{cases,expected}}.jsonl ({} cases)",
        cases.len()
    );
}
