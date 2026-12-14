//! 防火墙——行锁子句：任意查询节点的锁子句非空即拦（design.md D11）。
//! 规则不是清单：不进策略，调用方关不掉。名称含 update 的普通查询不误拦——
//! 只看解析器放在 `locks` 字段里的锁子句，不猜写法。

use crate::model::StatementModel;
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, out: &mut Vec<Finding>) {
    for node in &model.queries {
        if let Some(&strength) = node.locks.first() {
            let mut params: Params = Params::new();
            params.insert("lock".to_string(), strength.text().into());
            out.push(Finding::new(Code::BlockedLock, 0, params));
        }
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

    fn blocked_lock_text(sql: &str) -> Option<String> {
        let stmt = Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        let model = build_model(&stmt, dialect_pack());
        let mut out = Vec::new();
        check(&model, &mut out);
        out.iter()
            .find(|f| f.code == Code::BlockedLock)
            .and_then(|f| f.params.get("lock"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
    }

    #[test]
    fn locks_at_every_depth_blocked() {
        for sql in [
            "SELECT * FROM t FOR UPDATE",
            "SELECT * FROM t FOR SHARE SKIP LOCKED",
            "SELECT * FROM t FOR UPDATE OF t NOWAIT",
            "WITH c AS (SELECT * FROM t FOR UPDATE) SELECT * FROM c",
            "SELECT * FROM (SELECT * FROM t FOR UPDATE) d",
            "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u FOR SHARE)",
        ] {
            assert!(blocked_lock_text(sql).is_some(), "{sql}");
        }
        assert_eq!(
            blocked_lock_text("SELECT * FROM t FOR UPDATE"),
            Some("FOR UPDATE".to_string())
        );
    }

    #[test]
    fn names_containing_update_not_flagged() {
        assert_eq!(blocked_lock_text("SELECT update FROM t"), None);
        assert_eq!(
            blocked_lock_text("SELECT * FROM t WHERE a = 'FOR UPDATE'"),
            None
        );
    }
}
