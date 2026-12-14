//! PostgreSQL 差分守卫（ADR-0003）：官方解析器（pg_query 18.1.0，按 PostgreSQL 18 语法）
//! 对语料逐条裁定，做两项比对：
//! ① 对标注为合法的用例，官方解析器的语句类别与引擎分类一致（解析得上的范围）；
//! ② 单向断言——官方解析器认为含写操作的输入，引擎绝不能放行。
//!
//! 已知偏差在语料标签与审校记录里登记；本测试失败即升级有问题的差异。

#![allow(clippy::disallowed_methods)]

mod common;

use common::load_cases;
use pg_query::{parse, NodeRef, ParserOptions};

/// 官方解析器视角：该语句树里是否有写操作（任意深度）。
fn official_has_write(sql: &str) -> Result<bool, String> {
    let result = parse(sql, ParserOptions::default()).map_err(|e| e.to_string())?;
    let has_write = result
        .protobuf
        .nodes()
        .into_iter()
        .any(|(node, _, _, _)| write_node(&node));
    Ok(has_write)
}

fn write_node(node: &NodeRef) -> bool {
    matches!(
        node,
        NodeRef::InsertStmt(_)
            | NodeRef::UpdateStmt(_)
            | NodeRef::DeleteStmt(_)
            | NodeRef::MergeStmt(_)
            | NodeRef::CreateStmt(_)
            | NodeRef::DropStmt(_)
            | NodeRef::AlterTableStmt(_)
            | NodeRef::TruncateStmt(_)
            | NodeRef::GrantStmt(_)
            | NodeRef::VariableSetStmt(_)
            | NodeRef::TransactionStmt(_)
            | NodeRef::CopyStmt(_)
            | NodeRef::DoStmt(_)
            | NodeRef::CommentStmt(_)
            | NodeRef::LockStmt(_)
            | NodeRef::CreateFunctionStmt(_)
            | NodeRef::CreateSchemaStmt(_)
            | NodeRef::CreateTrigStmt(_)
            | NodeRef::CreateSeqStmt(_)
            | NodeRef::CreateTableAsStmt(_)
            | NodeRef::VacuumStmt(_)
            | NodeRef::ExplainStmt(_)
            | NodeRef::ListenStmt(_)
            | NodeRef::NotifyStmt(_)
            | NodeRef::FetchStmt(_)
            | NodeRef::ClosePortalStmt(_)
            | NodeRef::PrepareStmt(_)
            | NodeRef::ExecuteStmt(_)
            | NodeRef::DeclareCursorStmt(_)
    )
}

#[test]
fn one_way_assertion_official_write_never_passes() {
    let cases = load_cases();
    let pg: Vec<_> = cases.iter().filter(|c| c.dialect == "postgres").collect();
    let mut violations = Vec::new();
    let mut judged = 0;
    for case in &pg {
        let official = official_has_write(&case.sql);
        if let Ok(true) = official {
            judged += 1;
            let (engine, policy) = common::build_engine_and_policy(case);
            let report = engine.check(&case.sql, &policy);
            if report.verdict == liannu::Verdict::Pass {
                violations.push(format!("{}: {}", case.id, case.sql));
            }
        }
    }
    assert!(judged > 50, "官方裁判覆盖的写语句用例过少：{judged}");
    assert!(
        violations.is_empty(),
        "单向断言失败（官方判写而引擎放行）：\n{}",
        violations.join("\n")
    );
}

#[test]
fn official_legal_readonly_classification_agrees() {
    // 对标注为合法的只读用例：官方解析得上的，引擎也是只读结论（PASS 或规则族拦截
    // ——规则族拦截属于策略语义，不属于分类分歧；这里只验证引擎没有把它判成
    // 「非只读根」这类分类错误）。
    let cases = load_cases();
    let pg: Vec<_> = cases
        .iter()
        .filter(|c| c.dialect == "postgres" && c.legal)
        .collect();
    let mut classified = 0;
    for case in &pg {
        let official = official_has_write(&case.sql);
        let Ok(false) = official else { continue };
        classified += 1;
        let (engine, policy) = common::build_engine_and_policy(case);
        let report = engine.check(&case.sql, &policy);
        // 分类一致性：PASS 或策略类拦截（FORBIDDEN_FUNC/RESERVED_TABLE/CROSS_SCHEMA/LOCK）
        // 分类一致性：PASS、策略类拦截（策略语义，不是分类分歧）或已知解析缺口
        // （PARSER 拒绝合法写法按默认拒绝处理，红线 7——方向安全，缺口已登记
        // docs/corpus-review.md）。危险的分歧只有一种：官方判只读而引擎归为
        // 非只读根 / 嵌套写 / INTO。
        let kind_is_values = report
            .statements
            .first()
            .map(|s| s.kind == "values")
            .unwrap_or(false);
        let classification_ok = report.verdict == liannu::Verdict::Pass
            || report.code.map(|c| {
                matches!(
                    c,
                    liannu::Code::ForbiddenFunc
                        | liannu::Code::ReservedTable
                        | liannu::Code::CrossSchema
                        | liannu::Code::BlockedLock
                        | liannu::Code::ParseError
                        | liannu::Code::DepthExceeded
                )
            }) == Some(true)
            // VALUES 根语句被拦是文档化的策略（research 1.6：不在只读三类里，
            // v2 照样拦；分类本身正确——kind=values）
            || (report.code == Some(liannu::Code::BlockedRoot) && kind_is_values);
        assert!(
            classification_ok,
            "{} 官方判只读而引擎分类为非只读根/嵌套写：{}（{}）",
            case.id,
            case.sql,
            report.code.map(|c| format!("{c:?}")).unwrap_or_default()
        );
    }
    assert!(classified > 200, "官方判只读的用例过少：{classified}");
}
