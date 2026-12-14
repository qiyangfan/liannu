//! 防火墙——schema 作用域：按方言的名字比较（PostgreSQL 折叠未加引号的名；
//! MySQL 与实验档一律原文）；空清单拒绝全部限定名；未配置不校验。

use crate::model::StatementModel;
use crate::policy::Policy;
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, policy: &Policy, out: &mut Vec<Finding>) {
    for table in &model.tables {
        if let Some(schema) = policy.cross_schema(table) {
            let mut params: Params = Params::new();
            params.insert("schema".to_string(), schema.into());
            let mut finding = Finding::new(Code::CrossSchema, 0, params);
            if let Some(loc) = table.schema.as_ref().and_then(|s| s.span) {
                finding = finding.with_location(crate::rules::func::span_from(loc));
            }
            out.push(finding);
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
    use crate::dialect::Dialect;
    use crate::policy::{Policy, PolicyDoc};
    use sqlparser::dialect::PostgreSqlDialect;
    use sqlparser::parser::Parser;

    fn check_sql(sql: &str, doc: PolicyDoc, dialect: Dialect) -> Vec<String> {
        let stmt = Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        let model = build_model(&stmt, dialect_pack());
        let policy = Policy::new(doc, dialect).expect("policy");
        let mut out = Vec::new();
        check(&model, &policy, &mut out);
        out.iter()
            .map(|f| {
                f.params
                    .get("schema")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn allowed_list_enforced() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec!["tenant_a".to_string()]),
            ..Default::default()
        };
        assert_eq!(
            check_sql(
                "SELECT * FROM tenant_b.goods",
                doc.clone(),
                Dialect::Postgres
            ),
            vec!["tenant_b"]
        );
        // 未加引号折叠小写后命中
        assert!(check_sql(
            "SELECT * FROM TENANT_A.goods",
            doc.clone(),
            Dialect::Postgres
        )
        .is_empty());
        // 加引号的按原文
        assert_eq!(
            check_sql("SELECT * FROM \"TENANT_A\".goods", doc, Dialect::Postgres),
            vec!["TENANT_A"]
        );
    }

    #[test]
    fn empty_list_rejects_all_qualified() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec![]),
            ..Default::default()
        };
        assert_eq!(
            check_sql("SELECT * FROM public.t", doc, Dialect::Postgres).len(),
            1
        );
    }

    #[test]
    fn unconfigured_not_checked() {
        let doc = PolicyDoc::default();
        assert!(check_sql("SELECT * FROM anything.t", doc, Dialect::Postgres).is_empty());
    }

    #[test]
    fn bare_names_not_checked() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            allowed_schemas: Some(vec![]),
            ..Default::default()
        };
        assert!(check_sql("SELECT * FROM t", doc, Dialect::Postgres).is_empty());
    }
}
