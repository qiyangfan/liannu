//! 防火墙——保留表：末段精确名、保留前缀、保留 schema、CTE 遮蔽、
//! 不带 schema 的系统表（前缀）。拒绝清单一律折叠小写比对（带引号也折叠）。

use crate::model::StatementModel;
use crate::policy::Policy;
use crate::report::{Code, Finding, Params};

pub(crate) fn check(model: &StatementModel, policy: &Policy, out: &mut Vec<Finding>) {
    for table in &model.tables {
        // CTE 遮蔽：建树时命中的 CTE 引用（kind=Cte，先定义后引用）不是表，
        // 保留表规则不适用。不能用语句级 CTE 名单兜底——深层定义的同名 CTE
        // 会把外层真表引用也豁免（对抗评审缺陷 1）。
        if table.schema.is_none() && table.kind == crate::model::TableKind::Cte {
            continue;
        }
        // 动态对象名（Snowflake 的 IDENTIFIER）：运行时才确定，静态策略无法
        // 证明归属——一律拒绝（评审发现 A-P0-2/B-P0-2 的 fail-closed 修复）
        if table.dynamic_name {
            let mut params: Params = Params::new();
            params.insert("table".to_string(), table.name.text.clone().into());
            let mut finding = Finding::new(Code::DynamicName, 0, params);
            if let Some(loc) = table.name.span {
                finding = finding.with_location(crate::rules::func::span_from(loc));
            }
            out.push(finding);
            continue;
        }
        // 远端引用标记（Oracle 的 FROM t@dblink）：访问远端库，保留表规则拒绝，
        // params 注明 remote（002 D2）
        if table.remote {
            let mut params: Params = Params::new();
            params.insert("table".to_string(), table.name.text.clone().into());
            params.insert("remote".to_string(), "dblink".into());
            let mut finding = Finding::new(Code::ReservedTable, 0, params);
            if let Some(loc) = table.name.span {
                finding = finding.with_location(crate::rules::func::span_from(loc));
            }
            out.push(finding);
            continue;
        }
        if let Some(hit) = policy.hit_reserved_table(table) {
            let mut params: Params = Params::new();
            params.insert("table".to_string(), hit.into());
            let mut finding = Finding::new(Code::ReservedTable, 0, params);
            if let Some(loc) = table.name.span {
                finding = finding.with_location(crate::rules::func::span_from(loc));
            }
            out.push(finding);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapt::build_model;
    use crate::dialect::Dialect;
    use crate::policy::{Policy, PolicyDoc};
    use sqlparser::parser::Parser;

    fn check_sql(sql: &str, doc: PolicyDoc, dialect: Dialect) -> Vec<String> {
        let dialect_parser = crate::parse::parser_for(dialect);
        let stmt = Parser::parse_sql(dialect_parser, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        let model = build_model(&stmt, dialect.pack());
        let policy = Policy::new(doc, dialect).expect("policy");
        let mut out = Vec::new();
        check(&model, &policy, &mut out);
        out.iter()
            .map(|f| {
                f.params
                    .get("table")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn cross_scope_cte_does_not_shadow_reserved_table() {
        // 回归（评审发现 A-P0-1/B-P0-1）：深层定义的同名 CTE 只在其自身作用域
        // 可见——外层真表引用必须照常拦截；此前语句级扁平清单会误豁免成 PASS
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_names: vec!["sys_user".to_string()],
            ..Default::default()
        };
        let sql = "SELECT * FROM (WITH sys_user AS (SELECT 1) SELECT 1) s, sys_user";
        assert_eq!(
            check_sql(sql, doc.clone(), Dialect::Postgres),
            vec!["sys_user"]
        );
        // 同作用域的合法遮蔽仍然豁免（先定义后引用）
        let legal = "WITH sys_user AS (SELECT 1) SELECT * FROM sys_user";
        assert!(check_sql(legal, doc, Dialect::Postgres).is_empty());
    }

    #[test]
    fn quoted_cte_alias_does_not_shadow_bare_reference() {
        // 回归（评审发现 A-P0-1 的引号折叠缺陷）：PG 语义里 "SYS_USER" 与裸名
        // sys_user 是不同对象——裸名引用是真表，引号折叠会误豁免（放行方向）
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_names: vec!["sys_user".to_string()],
            ..Default::default()
        };
        let sql = "WITH \"SYS_USER\" AS (SELECT 1) SELECT * FROM sys_user";
        assert_eq!(check_sql(sql, doc, Dialect::Postgres), vec!["sys_user"]);
    }

    #[test]
    fn dynamic_object_name_is_rejected() {
        // 回归（评审发现 A-P0-2/B-P0-2）：IDENTIFIER 动态名不再被静默丢弃成
        // 空表名（空名逃过保留表与 schema 规则），按 DYNAMIC_NAME 拒绝
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            ..Default::default()
        };
        let sql = "SELECT * FROM IDENTIFIER('sys_user')";
        assert_eq!(
            check_sql(sql, doc, Dialect::Snowflake),
            vec!["IDENTIFIER('sys_user')"]
        );
    }

    #[test]
    fn bare_and_prefixed_names() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_names: vec!["user_memory".to_string()],
            reserved_table_prefixes: vec!["chat_".to_string()],
            ..Default::default()
        };
        assert_eq!(
            check_sql("SELECT * FROM user_memory", doc.clone(), Dialect::Postgres),
            vec!["user_memory"]
        );
        assert_eq!(
            check_sql("SELECT * FROM chat_history", doc.clone(), Dialect::Postgres),
            vec!["chat_history"]
        );
        assert!(check_sql("SELECT * FROM orders", doc, Dialect::Postgres).is_empty());
    }

    #[test]
    fn cte_shadows_reserved_name() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_names: vec!["sys_user".to_string()],
            ..Default::default()
        };
        // CTE 别名遮蔽同名表：引用的是 CTE，不是表
        assert!(check_sql(
            "WITH sys_user AS (SELECT 1) SELECT * FROM sys_user",
            doc.clone(),
            Dialect::Postgres
        )
        .is_empty());
        // 带 schema 的引用不受 CTE 遮蔽：是真实的表，照样拦（params 带命中的表名）
        assert_eq!(
            check_sql(
                "WITH sys_user AS (SELECT 1) SELECT * FROM public.sys_user",
                doc,
                Dialect::Postgres
            ),
            vec!["sys_user"]
        );
    }

    #[test]
    fn reserved_schema_and_quoted_fold() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_schemas: vec!["rag".to_string()],
            ..Default::default()
        };
        assert_eq!(
            check_sql(
                "SELECT * FROM rag.query_history",
                doc.clone(),
                Dialect::Postgres
            ),
            vec!["rag.query_history"]
        );
        // 带引号也折叠（拒绝清单方向）
        assert_eq!(
            check_sql(
                "SELECT * FROM \"RAG\".\"QueryHistory\"",
                doc,
                Dialect::Postgres
            ),
            vec!["RAG.QueryHistory"]
        );
    }

    #[test]
    fn postgres_system_table_prefix_on_bare_names() {
        let doc = PolicyDoc::default();
        // 方言默认：pg_ 前缀（不带 schema 限定的系统表）
        assert_eq!(
            check_sql("SELECT * FROM pg_class", doc.clone(), Dialect::Postgres),
            vec!["pg_class"]
        );
        // pg_catalog 保留 schema（保留前缀对限定名的名字段同样生效，params 带名字段）
        assert_eq!(
            check_sql("SELECT * FROM pg_catalog.pg_class", doc, Dialect::Postgres),
            vec!["pg_class"]
        );
    }

    #[test]
    fn mysql_backtick_fold() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            reserved_table_names: vec!["user_memory".to_string()],
            ..Default::default()
        };
        assert_eq!(
            check_sql("SELECT * FROM `USER_MEMORY`", doc, Dialect::Mysql),
            vec!["USER_MEMORY"]
        );
    }
}
