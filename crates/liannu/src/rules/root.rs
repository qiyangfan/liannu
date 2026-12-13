//! 防火墙——非只读根语句：根语句类型不是只读三类即拦（含 VALUES 语句与括号包裹
//! 的 VALUES；括号包裹的写语句由 `root_kind` 照实归类，只报根语句一项）。

use crate::model::StatementModel;
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, out: &mut Vec<Finding>) {
    if model.kind.readonly() {
        return;
    }
    let mut params: Params = Params::new();
    params.insert("kind".to_string(), model.kind.word().into());
    out.push(Finding::new(Code::BlockedRoot, 0, params));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapt::build_model;
    use crate::dialect::Dialect;
    use sqlparser::ast::Statement;
    use sqlparser::dialect::PostgreSqlDialect;
    use sqlparser::parser::Parser;

    fn dialect_pack() -> &'static crate::dialect::DialectPack {
        crate::dialect::Dialect::Postgres.pack()
    }

    fn first(sql: &str) -> Statement {
        Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement")
    }

    fn kind_of(sql: &str) -> crate::model::StmtKind {
        build_model(&first(sql), dialect_pack()).kind
    }

    #[test]
    fn readonly_kinds() {
        assert!(kind_of("SELECT 1").readonly());
        assert!(kind_of("SELECT 1 UNION SELECT 2").readonly());
        assert!(kind_of("(SELECT 1)").readonly());
        assert!(kind_of("(TABLE t)").readonly());
        assert!(kind_of("(SELECT 1 UNION SELECT 2)").readonly());
    }

    #[test]
    fn nonreadonly_kinds() {
        for sql in [
            "DELETE FROM t",
            "(DELETE FROM t RETURNING *)",
            "INSERT INTO t VALUES (1)",
            "UPDATE t SET a = 1",
            "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a",
            "VALUES (1), (2)",
            "(VALUES (1), (2))",
            "((VALUES (1)))",
            "CREATE TABLE t (a INT)",
            "DROP TABLE t",
            "SET a = 1",
            "GRANT SELECT ON t TO u",
            "TRUNCATE t",
        ] {
            assert!(!kind_of(sql).readonly(), "{sql}");
        }
    }

    #[test]
    fn parenthesized_write_has_exact_kind() {
        assert_eq!(
            kind_of("(DELETE FROM t RETURNING *)"),
            crate::model::StmtKind::Delete
        );
        assert_eq!(
            kind_of("((INSERT INTO t VALUES (1)))"),
            crate::model::StmtKind::Insert
        );
        assert_eq!(kind_of("(VALUES (1), (2))"), crate::model::StmtKind::Values);
    }

    #[test]
    fn finding_has_kind_param() {
        let model = build_model(&first("VALUES (1), (2)"), dialect_pack());
        let mut out = Vec::new();
        check(&model, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].code, Code::BlockedRoot);
        assert_eq!(
            out[0].params.get("kind"),
            Some(&crate::report::ParamValue::Str("values".to_string()))
        );
        let _ = Dialect::Postgres;
    }
}
