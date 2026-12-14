//! 防火墙——任意深度的 SELECT INTO（含 MySQL 的 `SELECT … INTO @变量`）。

use crate::model::StatementModel;
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, out: &mut Vec<Finding>) {
    if model.queries.iter().any(|q| q.into) {
        out.push(Finding::new(Code::BlockedInto, 0, Params::new()));
    }
}

#[cfg(test)]
mod tests {
    fn dialect_pack() -> &'static crate::dialect::DialectPack {
        crate::dialect::Dialect::Postgres.pack()
    }

    use super::*;
    use crate::adapt::build_model;
    use sqlparser::dialect::PostgreSqlDialect;
    use sqlparser::parser::Parser;

    fn model_of(sql: &str) -> StatementModel {
        let stmt = Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        build_model(&stmt, dialect_pack())
    }

    fn has_into(sql: &str) -> bool {
        let mut out = Vec::new();
        check(&model_of(sql), &mut out);
        out.iter().any(|f| f.code == Code::BlockedInto)
    }

    #[test]
    fn into_at_every_depth_is_blocked() {
        for sql in [
            "SELECT * INTO new_t FROM t",
            "SELECT a, b INTO TEMP TABLE tmp FROM t",
            "WITH c AS (SELECT * INTO tmp FROM t) SELECT * FROM c",
            "SELECT 1 UNION SELECT * INTO tmp FROM t",
            "SELECT * FROM (SELECT * INTO tmp FROM t) d",
            "SELECT (SELECT 1 INTO x) + 1",
            "SELECT * FROM t WHERE EXISTS (SELECT 1 INTO tmp FROM t)",
        ] {
            assert!(has_into(sql), "{sql}");
        }
    }

    #[test]
    fn mysql_session_variable_assignment_is_into() {
        let mut out = Vec::new();
        check(&model_of("SELECT a INTO @va FROM t"), &mut out);
        assert!(out.iter().any(|f| f.code == Code::BlockedInto));
    }

    #[test]
    fn plain_select_not_blocked() {
        let mut out = Vec::new();
        check(&model_of("SELECT * FROM t"), &mut out);
        assert!(out.is_empty());
    }
}
