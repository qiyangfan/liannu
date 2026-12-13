//! 防火墙——嵌套写节点按取反分类：只读查询里任意位置的数据修改——数据修改 CTE、
//! 派生表、集合运算分支、表达式子查询（含 EXISTS 与 IN 位置），含合并语句的全部
//! 形态。根语句本身是写语句时只报根语句一项（噪音豁免在 rules::judge 的前提里）。

use crate::model::{BodyKind, StatementModel};
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, out: &mut Vec<Finding>) {
    // 前提是根语句只读；根语句本身就是写语句时由 root 报一项就够了
    if !model.kind.readonly() {
        return;
    }
    for node in &model.queries {
        if let BodyKind::Write(kind) = node.body {
            let mut params: Params = Params::new();
            params.insert("kind".to_string(), kind.word().into());
            out.push(Finding::new(Code::BlockedNode, 0, params));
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

    fn model_of(sql: &str) -> StatementModel {
        let stmt = Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        build_model(&stmt, dialect_pack())
    }

    fn nested_write_kind(sql: &str) -> Option<String> {
        let model = model_of(sql);
        let mut out = Vec::new();
        check(&model, &mut out);
        let finding = out.iter().find(|f| f.code == Code::BlockedNode)?;
        let value = finding.params.get("kind").cloned()?;
        match value {
            crate::report::ParamValue::Str(s) => Some(s),
            crate::report::ParamValue::Int(_) => None,
        }
    }

    /// 第 1 代缺陷的 11 种形态（research.md 1.10），全部应拦，kind 照实写。
    #[test]
    fn gen1_defect_forms_all_blocked() {
        let cases = [
            ("WITH c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a) SELECT * FROM c", "merge"),
            ("WITH a AS (SELECT 1), c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a) SELECT * FROM c", "merge"),
            ("SELECT * FROM (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *) m", "merge"),
            ("SELECT * FROM t WHERE EXISTS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *)", "merge"),
            ("SELECT coalesce((WITH c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *) SELECT * FROM c), 1)", "merge"),
            ("WITH c AS (INSERT INTO u VALUES (1) RETURNING *) SELECT * FROM c", "insert"),
            ("WITH c AS (UPDATE u SET a = 1 RETURNING *) SELECT * FROM c", "update"),
            ("WITH c AS (DELETE FROM u RETURNING *) SELECT * FROM c", "delete"),
            ("SELECT * FROM t WHERE EXISTS (DELETE FROM u RETURNING *)", "delete"),
            ("SELECT * FROM t WHERE 1 IN (SELECT id FROM (INSERT INTO u VALUES (1) RETURNING id) x)", "insert"),
            ("SELECT * FROM (DELETE FROM u RETURNING *) d", "delete"),
        ];
        for (sql, kind) in cases {
            assert_eq!(nested_write_kind(sql).as_deref(), Some(kind), "{sql}");
        }
    }

    #[test]
    fn readonly_position_kinds_not_flagged() {
        for sql in [
            "SELECT * FROM (SELECT 1) s",
            "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u)",
            "SELECT * FROM t WHERE id IN (SELECT id FROM u)",
            "WITH c AS (SELECT 1) SELECT * FROM c",
            "SELECT 1 UNION SELECT 2",
        ] {
            assert_eq!(nested_write_kind(sql), None, "{sql}");
        }
    }
}
