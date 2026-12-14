//! 防火墙——禁止函数：末段匹配、带点号的限定名匹配、前缀匹配；带引号与带限定名
//! 同样参与（折叠小写比对，design.md D5/D10）。固定顺序由 rules::judge 保证。

use crate::model::StatementModel;
use crate::policy::Policy;
use crate::report::{Code, Finding, Params, Position, Span};

pub(crate) fn check(model: &StatementModel, policy: &Policy, out: &mut Vec<Finding>) {
    for func in &model.funcs {
        if policy.forbid_func(&func.path) {
            let name = func
                .path
                .iter()
                .map(|i| i.text.as_str())
                .collect::<Vec<_>>()
                .join(".");
            let mut params: Params = Params::new();
            params.insert("function".to_string(), name.into());
            // 严格模式下不在登记表的函数：params 标记 unknown，建议文本给出
            // 「在策略里按名或按 schema 允许」的做法（002 specs/function-registry）
            if policy.is_unknown_function(&func.path) {
                params.insert("unknown".to_string(), "true".into());
            }
            let mut finding = Finding::new(Code::ForbiddenFunc, 0, params);
            // 位置：末段的 span（取不到就省略，绝不给错位置；字节偏移由 engine 回填）
            if let Some(loc) = func.last().span {
                finding = finding.with_location(span_from(loc));
            }
            out.push(finding);
        }
    }
}

/// 由解析器位置构造 Span（行列从 1 计）；字节偏移由 engine 统一回填。
pub(crate) fn span_from(loc: (u64, u64, u64, u64)) -> Span {
    let (l1, c1, l2, c2) = loc;
    Span {
        start: Position {
            line: l1 as usize,
            column: c1 as usize,
            offset: 0,
        },
        end: Position {
            line: l2 as usize,
            column: c2 as usize,
            offset: 0,
        },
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

    fn check_sql(sql: &str, doc: PolicyDoc) -> Vec<String> {
        let stmt = Parser::parse_sql(&PostgreSqlDialect {}, sql)
            .expect("parses")
            .into_iter()
            .next()
            .expect("one statement");
        let model = build_model(&stmt, dialect_pack());
        let policy = Policy::new(doc, Dialect::Postgres).expect("policy");
        let mut out = Vec::new();
        check(&model, &policy, &mut out);
        out.iter()
            .map(|f| {
                f.params
                    .get("function")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn expression_and_table_function_positions_both_caught() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec!["dblink".to_string(), "pg_sleep".to_string()],
            ..Default::default()
        };
        // 表达式位置
        assert_eq!(
            check_sql("SELECT pg_sleep(10)", doc.clone()),
            vec!["pg_sleep"]
        );
        // FROM 表函数位置（表达式钩子看不到它，表引用钩子补记）
        assert_eq!(
            check_sql("SELECT * FROM dblink('dbname=x', 'SELECT 1') AS t(x)", doc),
            vec!["dblink"]
        );
    }

    #[test]
    fn quoted_and_qualified_names_fold() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec!["utl_http.request".to_string(), "pg_ls_*".to_string()],
            ..Default::default()
        };
        // 带引号的末段折叠比对
        assert_eq!(
            check_sql("SELECT \"PG_SLEEP\"() ", doc.clone()),
            Vec::<String>::new()
        );
        let doc2 = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec!["pg_sleep".to_string()],
            ..Default::default()
        };
        assert_eq!(check_sql("SELECT \"PG_SLEEP\"()", doc2), vec!["PG_SLEEP"]);
        // 限定名整段折叠比对（params 保留输入原样大小写，供文案渲染）
        assert_eq!(
            check_sql("SELECT UTL_HTTP.REQUEST('http://x') FROM dual", doc),
            vec!["UTL_HTTP.REQUEST"]
        );
    }

    #[test]
    fn prefix_rule_family() {
        let doc = PolicyDoc {
            use_dialect_defaults: false,
            forbidden_functions: vec!["pg_ls_*".to_string()],
            ..Default::default()
        };
        assert_eq!(
            check_sql("SELECT pg_ls_tmpdir()", doc.clone()),
            vec!["pg_ls_tmpdir"]
        );
        assert!(check_sql("SELECT pg_ls_dir('x')", doc.clone()).contains(&"pg_ls_dir".to_string()));
        assert!(check_sql("SELECT pg_read_file('x')", doc).is_empty());
    }
}
