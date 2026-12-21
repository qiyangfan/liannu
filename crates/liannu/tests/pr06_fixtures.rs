#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

//! PR-06「注入语义等价」对拍夹具生成（026 任务 6.1/6.2，010 归档 3.3 落地）。
//!
//! 对样例集逐条放行（策略行级规则 goods/category：create_by = 主体属性 user=7），
//! 产出 `corpus/judges/inputs/pr06.jsonl`：原查询 + 产物 + 参数值 + 预过滤视图
//! 定义。运行 `corpus/judges/pr06_duckdb.py` 做两套 schema 的多集合相等对拍
//! （产物跑原表 vs 原查询跑预过滤视图）。
//!
//! 默认只做内存验证（每次放行必须成功、产物含注入条件）；`LIANNU_GEN_PR06=1`
//! 时把夹具写回 corpus/（重生成后人工甄别再入库，与 gen_mapper_corpus 同纪律）。

use liannu::authorization::{PredicateValue, SubjectBindings};
use liannu::{Dialect, Engine, EngineOptions, Guarded, Policy, PolicyDoc};
use serde_json::json;

/// 样例集：单表 / 连接 / 派生表 / 集合分支（026 任务 6.2 的覆盖口径）。
const SAMPLES: &[(&str, &str)] = &[
    ("single_table", "SELECT * FROM goods"),
    (
        "single_table_literal",
        "SELECT g.name FROM goods g WHERE g.name LIKE 'a%'",
    ),
    (
        "join_both_sides",
        "SELECT g.name FROM goods g JOIN category c ON g.category_id = c.id",
    ),
    (
        "left_join_nullable_side",
        "SELECT o.id, g.name FROM orders o LEFT JOIN goods g ON o.goods_id = g.id",
    ),
    (
        "full_join_both_sides",
        "SELECT * FROM goods a FULL JOIN goods b ON a.id = b.id",
    ),
    (
        "exists_subquery",
        "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM goods g WHERE g.id = o.goods_id)",
    ),
    (
        "in_subquery",
        "SELECT * FROM orders o WHERE o.goods_id IN (SELECT id FROM goods)",
    ),
    (
        "cte_body",
        "WITH t AS (SELECT * FROM goods) SELECT * FROM t",
    ),
    ("derived_table", "SELECT * FROM (SELECT * FROM goods) s"),
    (
        "set_operation_branches",
        "SELECT * FROM goods UNION SELECT * FROM goods",
    ),
];

const POLICY_JSON: &str = r#"{
    "use_dialect_defaults": false,
    "row_rules": [
        {"table": "goods", "predicate": {"kind": "compare", "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}},
        {"table": "category", "predicate": {"kind": "compare", "column": "create_by", "op": "eq", "value": {"kind": "subject", "name": "user"}}}
    ]
}"#;

/// 主体属性 user = 7：预过滤视图与参数绑定同源（夹具口径）。
const RULE_VALUE: i64 = 7;

fn bindings() -> SubjectBindings {
    let mut b = SubjectBindings::default();
    b.values
        .insert("user".to_string(), PredicateValue::Integer(RULE_VALUE));
    b
}

/// 受保护表的预过滤视图（语义等价的真值来源，人工甄别后冻结）。
fn view_for(table: &str) -> serde_json::Value {
    json!({
        "name": table,
        "sql": format!(
            "CREATE VIEW {table} AS SELECT * FROM {table}_base WHERE create_by = {RULE_VALUE}"
        ),
    })
}

#[test]
fn pr06_fixtures_release_and_match_frozen_file() {
    let engine = Engine::new(Dialect::Postgres, EngineOptions::default()).expect("engine");
    let doc: PolicyDoc = serde_json::from_str(POLICY_JSON).expect("policy doc");
    let policy = Policy::new(doc, Dialect::Postgres).expect("policy");

    let mut lines = Vec::new();
    for (id, sql) in SAMPLES {
        let guarded = engine
            .guard_with_principal(sql, &policy, &bindings(), None, None)
            .expect("guard call");
        let Guarded::Execute {
            sql: product,
            params,
            ..
        } = guarded
        else {
            panic!("sample must release: {id}");
        };
        assert!(
            product.contains(":ds_"),
            "sample must carry injection: {id}"
        );
        // pr06_duckdb.py 的替换前提（:ds_N→$ds_N）：样例 SQL 不得自带 :ds_，
        // 否则裁判侧的参数名替换会误伤样例文本——生成侧落死断言
        assert!(!sql.contains(":ds_"), "sample must not carry :ds_: {id}");
        // 参数值：夹具口径下全部绑定 RULE_VALUE（规则的比较值只有一个）
        let values: Vec<i64> = params.iter().map(|_| RULE_VALUE).collect();
        // 预过滤视图：本样例语句涉及的受保护表（goods / category 按规则清单）。
        // 词边界匹配——子串 contains 会把 goods_id 误判成 goods 表引用
        // （评审发现 2026-12-21；冻结夹具实证零受影响，仅生成器收口）
        let mentions = |text: &str, table: &str| {
            text.split(['.', ' ', '(', ')', ',', ';'])
                .any(|w| w == table)
        };
        let views: Vec<serde_json::Value> = ["goods", "category"]
            .iter()
            .filter(|t| mentions(sql, t) || mentions(&product, t))
            .map(|t| view_for(t))
            .collect();
        lines.push(json!({
            "id": id,
            "dialect": "postgres",
            "sql": sql,
            "guarded_sql": product,
            "param_names": params,
            "param_values": values,
            "views": views,
        }));
    }

    let rendered: Vec<String> = lines
        .iter()
        .map(|l| serde_json::to_string(l).expect("serialize"))
        .collect();
    let frozen_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/judges/inputs/pr06.jsonl");
    if std::env::var("LIANNU_GEN_PR06").is_ok() {
        std::fs::write(&frozen_path, rendered.join("\n") + "\n").expect("write fixtures");
        println!("wrote {}", frozen_path.display());
        return;
    }
    // 冻结件在库时逐字节对账（生成物入库纪律；整串相等，尾部换行与行尾
    // 空白的漂移同样红）；不在库时仅内存验证
    if let Ok(frozen) = std::fs::read_to_string(&frozen_path) {
        let rendered_text = rendered.join("\n") + "\n";
        assert_eq!(
            frozen, rendered_text,
            "pr06 fixtures drifted from the frozen file; rerun with LIANNU_GEN_PR06=1 and re-review"
        );
    }
}
