//! 生成计划分析语料（018 任务 4.1）：14 种方言各至少一份脱敏官方格式计划样例、
//! 版本元数据与规范预期；另含 ERROR/混格式对照样例。
//! 运行：`cargo run -p liannu --example gen_plan_corpus`（在仓库根目录执行）。
//! cases.jsonl 是冻结输入（样例即官方格式轮廓契约）；expected.jsonl 由内核生成
//! 入库，plan_corpus 回放测试逐字节比对（重新生成必须一致）。

// 构建期工具写文件；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use liannu::explain::{PlanInput, PlanOptions, PlanSourceKind};
use serde::Serialize;

#[derive(Serialize)]
struct PlanCase {
    id: &'static str,
    dialect: &'static str,
    format_id: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    product_version: Option<&'static str>,
    source_kind: &'static str,
    payload: String,
    /// PLAN.003 的最小偏差比例（None=未配置；规则停用并进 skipped_rules）。
    #[serde(skip_serializing_if = "Option::is_none")]
    plan003_ratio_min: Option<u64>,
}

fn case(
    id: &'static str,
    dialect: &'static str,
    format_id: &'static str,
    version: Option<&'static str>,
    source_kind: &'static str,
    payload: &str,
    ratio: Option<u64>,
) -> PlanCase {
    PlanCase {
        id,
        dialect,
        format_id,
        product_version: version,
        source_kind,
        payload: payload.to_string(),
        plan003_ratio_min: ratio,
    }
}

fn main() {
    let cases: Vec<PlanCase> = vec![
        // ── PostgreSQL：估算计划（Seq Scan → PLAN.001）；索引访问放行 ──
        case(
            "plan-postgres-estimated-seqscan",
            "postgres",
            "postgres-json",
            Some("16.4"),
            "estimated",
            r#"[{"Plan":{"Node Type":"Seq Scan","Parallel Aware":false,"Relation Name":"orders","Alias":"orders","Startup Cost":0.0,"Total Cost":1234.56,"Plan Rows":847,"Plan Width":64,"Plans":[]},"Planning Time":0.281}]"#,
            None,
        ),
        case(
            "plan-postgres-analyze-deviation",
            "postgres",
            "postgres-json",
            Some("16.4"),
            "actual",
            r#"[{"Plan":{"Node Type":"Seq Scan","Relation Name":"big","Plan Rows":10,"Total Cost":1.0,"Actual Rows":200,"Actual Loops":1,"Actual Total Time":0.53,"Plans":[]},"Planning Time":0.1,"Execution Time":0.6}]"#,
            Some(10),
        ),
        case(
            "plan-postgres-index-pass",
            "postgres",
            "postgres-json",
            Some("16.4"),
            "estimated",
            r#"[{"Plan":{"Node Type":"Index Only Scan","Relation Name":"orders_pkey","Total Cost":0.3,"Plan Rows":3,"Plans":[]}}]"#,
            None,
        ),
        // ── MySQL：v1（ALL + 候选未选）、v2、TREE（实测） ──
        case(
            "plan-mysql-v1-candidates-unused",
            "mysql",
            "mysql-json-v1",
            Some("8.0.34"),
            "estimated",
            r#"{"query_block":{"select_id":1,"cost_info":{"query_cost":"1.10"},"table":{"table_name":"t","access_type":"ALL","possible_keys":["k1","k2"],"key":null,"rows":100,"filtered":10.0,"cost_info":{"read_cost":"1.0","eval_cost":"0.1","prefix_cost":"1.1","data_read_per_join":"1K"}}}}"#,
            None,
        ),
        case(
            "plan-mysql-v2-full-access",
            "mysql",
            "mysql-json-v2",
            Some("8.4.0"),
            "estimated",
            r#"{"query_block":{"select_id":1,"table":{"table_name":"t","access_type":"ALL","possible_keys":[],"key":null,"rows_examined_per_scan":55,"rows_produced_per_join":5,"cost_info":{"read_cost":"2.05","eval_cost":"0.05","prefix_cost":"2.10","data_read_per_join":"512"}}}}"#,
            None,
        ),
        case(
            "plan-mysql-tree-actual",
            "mysql",
            "mysql-tree",
            Some("8.4.0"),
            "actual",
            "-> Limit: 10 row(s)  (actual rows=10 loops=1)\n    -> Table scan on t  (cost=1.1 rows=100) (actual time=0.5..1.2 rows=100 loops=1)\n",
            Some(10),
        ),
        // ── SQLite：原始 EQP 行（SCAN/SEARCH 区分） ──
        case(
            "plan-sqlite-eqp-scan-search",
            "sqlite",
            "sqlite-eqp-rows",
            Some("3.45.0"),
            "estimated",
            r#"[{"id":4,"parent":0,"notused":0,"detail":"SCAN customers"},{"id":8,"parent":4,"notused":0,"detail":"SEARCH orders USING INDEX idx_cust (customer_id=?)"},{"id":10,"parent":4,"notused":0,"detail":"SCAN logs USING COVERING INDEX idx_logs"}]"#,
            None,
        ),
        // ── DuckDB：三种独立轮廓 ──
        case(
            "plan-duckdb-explain-seqscan",
            "duckdb",
            "duckdb-explain-json",
            Some("1.1.0"),
            "estimated",
            r#"[{"name":"PROJECTION","children":[{"name":"SEQ_SCAN","extra_info":{"Estimated Cardinality":"1000","Table":"orders"}}]}]"#,
            None,
        ),
        case(
            "plan-duckdb-analyze-actual",
            "duckdb",
            "duckdb-analyze-json",
            Some("1.1.0"),
            "actual",
            r#"[{"name":"SEQ_SCAN","cardinality":"1000","timing":"0.002","children":[]}]"#,
            None,
        ),
        case(
            "plan-duckdb-profiling-tree",
            "duckdb",
            "duckdb-profiling-json",
            Some("1.1.0"),
            "actual",
            r#"{"root":{"operator":"HASH_GROUP_BY","cardinality":"10","timing":"0.01","children":[{"operator":"SEQ_SCAN","cardinality":"1000","timing":"0.02","children":[]}]}}"#,
            None,
        ),
        // ── ClickHouse：估算、索引分析（声明采集设置）、ANALYZE ──
        case(
            "plan-clickhouse-plan-read",
            "clickhouse",
            "clickhouse-plan-json",
            Some("24.3"),
            "estimated",
            r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"ReadFromMergeTree_1","Plans":[{"Node Type":"Filter","Node Id":"Filter_2","Plans":[]}]}}"#,
            None,
        ),
        case(
            "plan-clickhouse-indexes-bound",
            "clickhouse",
            "clickhouse-plan-json-indexes",
            Some("25.9"),
            "estimated",
            r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Indexes":[{"Type":"Partition","Granules":"11/12"},{"Type":"Skip","Name":"idx","Granules":"2/11"}],"Plans":[]}}"#,
            None,
        ),
        case(
            "plan-clickhouse-analyze-actual",
            "clickhouse",
            "clickhouse-analyze-json",
            Some("26.7"),
            "actual",
            r#"{"Plan":{"Node Type":"ReadFromMergeTree","Node Id":"Read_1","Read Rows":500,"Elapsed Time":"27.18","Plans":[]}}"#,
            None,
        ),
        // ── Oracle：文本表格与结构化行投影 ──
        case(
            "plan-oracle-xplan-full",
            "oracle",
            "oracle-dbms-xplan-text",
            Some("19.22"),
            "estimated",
            "Plan hash value: 3717422920\n--------------------------------------------------------------------------\n| Id  | Operation         | Name     | Rows  | Bytes | Cost (%CPU)| Time     |\n--------------------------------------------------------------------------\n|   0 | SELECT STATEMENT  |          |     1 |    13 |     3   (0)| 00:00:01 |\n|*  1 |  TABLE ACCESS FULL| ORDERS   |     1 |    13 |     3   (0)| 00:00:01 |\n--------------------------------------------------------------------------\n",
            None,
        ),
        case(
            "plan-oracle-rows-projection",
            "oracle",
            "oracle-plan-rows",
            Some("19.22"),
            "estimated",
            r#"{"rows":[{"id":0,"parent_id":null,"operation":"SELECT STATEMENT","object_name":null,"estimated_rows":1,"cost":3},{"id":1,"parent_id":0,"operation":"TABLE ACCESS FULL","object_name":"ORDERS","estimated_rows":1,"cost":3}]}"#,
            None,
        ),
        // ── SQL Server：估算（Table Scan + MissingIndexes）与实际（spill + 偏差） ──
        case(
            "plan-mssql-estimated-hint",
            "mssql",
            "mssql-showplan-xml",
            Some("16.0"),
            "estimated",
            r#"<ShowPlanXML xmlns="http://schemas.microsoft.com/sqlserver/2004/07/showplan" Version="1.561" Build="16.0.1000.6"><BatchSequence><Batch><Statements><StmtSimple StatementText="SELECT 1" StatementEstRows="100"><QueryPlan DegreeOfParallelism="1"><RelOp NodeId="0" PhysicalOp="Table Scan" LogicalOp="Table Scan" EstimateRows="100" EstimatedTotalSubtreeCost="0.0326"><TableScan /></RelOp><MissingIndexes><MissingIndexGroup Impact="91.64"><MissingIndex Database="[db]" Schema="[s]" Table="[t]"><ColumnGroup Usage="EQUALITY"><Column Name="[a]" /></ColumnGroup><ColumnGroup Usage="INCLUDE"><Column Name="[b]" /></ColumnGroup></MissingIndex></MissingIndexGroup></MissingIndexes></QueryPlan></StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>"#,
            None,
        ),
        case(
            "plan-mssql-actual-spill-deviation",
            "mssql",
            "mssql-showplan-xml",
            Some("16.0"),
            "actual",
            r#"<ShowPlanXML Version="1.561" Build="16.0.1000.6"><BatchSequence><Batch><Statements><StmtSimple StatementText="SELECT 3" StatementEstRows="10"><QueryPlan><RelOp NodeId="0" PhysicalOp="Sort" LogicalOp="Sort" EstimateRows="10" EstimatedTotalSubtreeCost="0.5"><RunTimeInformation><RunTimeCountersPerThread ActualRows="200" ActualElapsedms="12" ActualEndOfScans="1" /></RunTimeInformation><Warnings><SpillToTempDb SpillOccurred="true" SpillMemoryLevel="1" /></Warnings></RelOp></QueryPlan></StmtSimple></Statements></Batch></BatchSequence></ShowPlanXML>"#,
            Some(10),
        ),
        // ── Snowflake：编译期分区上界 ──
        case(
            "plan-snowflake-unpruned",
            "snowflake",
            "snowflake-explain-json",
            None,
            "estimated",
            r#"{"GlobalStats":{"partitionsTotal":8,"partitionsAssigned":8,"bytesAssigned":1048576},"Operations":[{"id":0,"operation":"TableScan","objects":["DB.SC.T"],"estimates":{"records":100,"cost":10}},{"id":1,"operation":"Aggregate","parentOperators":[0],"estimates":{"records":1,"cost":12}}]}"#,
            None,
        ),
        // ── BigQuery：运行后作业计划（READ 阶段不推 PLAN.001） ──
        case(
            "plan-bigquery-queryplan",
            "bigquery",
            "bigquery-jobs-queryplan",
            None,
            "actual",
            r#"[{"id":"s1","status":"COMPLETE","recordsRead":123,"waitMs":5,"steps":[{"kind":"READ","substeps":[]},{"kind":"OUTPUT","substeps":[]}]},{"id":"s2","status":"COMPLETE","recordsRead":7,"steps":[{"kind":"COMPUTE","substeps":[]}]}]"#,
            None,
        ),
        // ── Redshift：相对成本保真 ──
        case(
            "plan-redshift-seqscan",
            "redshift",
            "redshift-explain-text",
            Some("1.0.12345"),
            "estimated",
            "Gather Merge  (cost=1000000.85..1000002.03 rows=8 width=30)\n  ->  Sort  (cost=1000000.83..1000000.85 rows=8 width=30)\n        ->  XN Seq Scan on listing  (cost=1000000.00..1000000.01 rows=100 width=30)\n",
            None,
        ),
        // ── Hive：普通 / ANALYZE / CBO ──
        case(
            "plan-hive-tablescan",
            "hive",
            "hive-explain-text",
            Some("3.1.3"),
            "estimated",
            "STAGE PLANS:\n  Stage: Stage-1\n    Map Reduce\n      Map Operator Tree:\n          TableScan\n            alias: orders\n            Statistics: Num rows: 100 Data size: 80 Basic stats: COMPLETE\n            Filter Operator\n      Reduce Operator Tree:\n        Group By Operator\n",
            None,
        ),
        case(
            "plan-hive-analyze-pair",
            "hive",
            "hive-explain-analyze-text",
            Some("4.0.0"),
            "actual",
            "STAGE PLANS:\n  Stage: Stage-1\n      TableScan\n        Statistics: Num rows: 10/5 Data size: 80\n",
            Some(1),
        ),
        case(
            "plan-hive-cbo-cost",
            "hive",
            "hive-explain-cbo-text",
            Some("4.0.0"),
            "estimated",
            "CBO PLAN\n  cost: 12.5\n\nSTAGE PLANS:\n  Stage: Stage-1\n      TableScan\n",
            None,
        ),
        // ── Spark：只有物理计划的扫描产生事实 ──
        case(
            "plan-spark-physical-filescan",
            "spark",
            "spark-explain-text",
            Some("4.0.0"),
            "estimated",
            "== Parsed Logical Plan ==\n'Project [*]\n+- 'Filter ('id > 1)\n   +- 'UnresolvedRelation [t], [], false\n\n== Analyzed Logical Plan ==\nid: int\nFilter (id > 1)\n+- Relation t[id] parquet\n\n== Optimized Logical Plan ==\nProject [id]\n+- Filter (isnotnull(id#0) AND (id#0 > 1))\n   +- Relation t[id] parquet\n\n== Physical Plan ==\n*(1) Project [id]\n+- *(1) Filter (isnotnull(id#0) AND (id#0 > 1))\n   +- *(1) ColumnarToRow\n      +- FileScan parquet [id] Batched: true, PartitionFilters: [], PushedFilters: [], ReadSchema: struct<id:int>\n",
            None,
        ),
        // ── Databricks：独立轮廓（Photon） ──
        case(
            "plan-databricks-photon",
            "databricks",
            "databricks-explain-text",
            Some("16.4"),
            "estimated",
            "== Physical Plan ==\nAdaptiveSparkPlan isFinalPhase=false\n+- Sort [id ASC NULLS FIRST], true, 0\n   +- Exchange rangepartitioning(id ASC NULLS FIRST, 200), ENSURE_REQUIREMENTS\n      +- PhotonScan parquet [id] Batched: true\n",
            None,
        ),
        // ── Teradata：文本与 XML ──
        case(
            "plan-teradata-text-allrows",
            "teradata",
            "teradata-explain-text",
            Some("17.20"),
            "estimated",
            "Explanation\n---------------------------------------------------------------------------\n   1) First, we do an all-AMPs RETRIEVE step from gdw.orders by way of an\n   all-rows scan with no residual conditions into Spool 1.\n   2) Next, we do a SUM step to aggregate Spool 1.\n   -> The contents of Spool 1 are sent back to the user.\n",
            None,
        ),
        case(
            "plan-teradata-xml-estimated",
            "teradata",
            "teradata-explain-xml",
            Some("17.20"),
            "estimated",
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Plan>\n  <Operation Sequence=\"1\" EstimatedRowCount=\"100\">\n    <OperationDetail>1) First, we do an all-AMPs RETRIEVE step from gdw.orders by way of an all-rows scan with no residual conditions into Spool 1.</OperationDetail>\n  </Operation>\n</Plan>",
            None,
        ),
        // ── ERROR 与隔离对照样例 ──
        case(
            "plan-error-malformed-payload",
            "postgres",
            "postgres-json",
            Some("16.4"),
            "estimated",
            "{oops",
            None,
        ),
        case(
            "plan-error-unknown-format",
            "postgres",
            "no-such-format",
            Some("16.4"),
            "estimated",
            r#"[{"Plan":{"Node Type":"Seq Scan","Plan Rows":1,"Total Cost":1.0}}]"#,
            None,
        ),
        case(
            "plan-error-unknown-version",
            "mysql",
            "mysql-json-v1",
            Some("5.6.40"),
            "estimated",
            r#"{"query_block":{"table":{"access_type":"ALL","rows":1}}}"#,
            None,
        ),
        case(
            "plan-error-hive-authorization-json",
            "hive",
            "hive-explain-text",
            Some("3.1.3"),
            "estimated",
            r#"{"authMethod":"NONE","authorization":[]}"#,
            None,
        ),
    ];

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/plans");
    std::fs::create_dir_all(&root).expect("corpus/plans dir");

    // cases.jsonl：冻结输入（样例即官方格式轮廓契约）。
    let mut cases_text = String::new();
    for c in &cases {
        cases_text.push_str(&serde_json::to_string(c).expect("case serialization"));
        cases_text.push('\n');
    }
    std::fs::write(root.join("cases.jsonl"), cases_text).expect("write cases");

    // expected.jsonl：内核规范序列化（id + expected）。
    #[derive(Serialize)]
    struct Expected {
        id: &'static str,
        expected: String,
    }
    let mut expected_text = String::new();
    for c in &cases {
        let input = PlanInput {
            dialect: c.dialect.to_string(),
            format_id: c.format_id.to_string(),
            product_version: c.product_version.map(String::from),
            source_kind: match c.source_kind {
                "actual" => PlanSourceKind::Actual,
                _ => PlanSourceKind::Estimated,
            },
            payload: c.payload.clone(),
            sql: None,
        };
        let options = PlanOptions {
            plan003_ratio_min: c.plan003_ratio_min,
            ..PlanOptions::default()
        };
        let report = liannu::explain::explain(&input, &options);
        let row = Expected {
            id: c.id,
            expected: report.to_canonical_json(),
        };
        expected_text.push_str(&serde_json::to_string(&row).expect("expected serialization"));
        expected_text.push('\n');
    }
    std::fs::write(root.join("expected.jsonl"), expected_text).expect("write expected");
    println!("wrote {} cases to {}", cases.len(), root.display());
}
