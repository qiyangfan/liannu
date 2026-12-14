//! 行级谓词表达式树（ADR-0034）：策略里的行级规则、渲染与绑定参数。
//!
//! 谓词 ::= 比较 | 属于 | 为空 | 与 | 或 | 非；值 ::= 常量 | 主体属性。
//! 结构上限在构造时即拒；列名必须是合法标识符；值永远走绑定参数（ds_N）；
//! 渲染确定，括号按优先级补全，不化简。小数常量是十进制文本（契约里没有浮点数）。

use serde::{Deserialize, Serialize};

use crate::error::PolicyError;

/// 结构上限（004 D1：防一份策略生成超长 SQL）。
pub const MAX_PREDICATE_NODES: usize = 128;
pub const MAX_PREDICATE_DEPTH: usize = 8;
pub const MAX_IN_LIST_LENGTH: usize = 1000;

/// 比较运算符。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompareOp {
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Like,
}

impl CompareOp {
    pub fn sql(self) -> &'static str {
        match self {
            CompareOp::Eq => "=",
            CompareOp::NotEq => "<>",
            CompareOp::Lt => "<",
            CompareOp::LtEq => "<=",
            CompareOp::Gt => ">",
            CompareOp::GtEq => ">=",
            CompareOp::Like => "LIKE",
        }
    }
}

/// 值：常量（整数/十进制文本/字符串/布尔/空）或主体属性。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PredicateValue {
    /// 整数常量。
    Integer(i64),
    /// 小数常量：带引号的十进制文本（不经过二进制浮点）。
    Decimal { text: String },
    /// 字符串常量。
    Text(String),
    /// 布尔常量。
    Boolean(bool),
    /// 空。
    Null,
    /// 主体属性：放行时由调用方绑定。
    Subject { name: String },
}

/// 行级谓词表达式树。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RowPredicate {
    /// 比较（列，运算符，值）。
    Compare {
        column: String,
        op: CompareOp,
        value: PredicateValue,
    },
    /// 属于（列，值列表）。
    InList {
        column: String,
        values: Vec<PredicateValue>,
    },
    /// 为空（列）。
    IsNull { column: String, negated: bool },
    /// 与（谓词…）。
    And(Vec<RowPredicate>),
    /// 或（谓词…）。
    Or(Vec<RowPredicate>),
    /// 非（谓词）。
    Not(Box<RowPredicate>),
}

impl RowPredicate {
    /// 策略构造时的校验（006 任务 1.2）：空与或、节点数、嵌套层数、属于列表长度、
    /// 列名合法性、值类型。非法即 PolicyError。
    pub fn validate(&self) -> Result<(), PolicyError> {
        let mut nodes = 0usize;
        let mut depth = 0usize;
        self.validate_inner(&mut nodes, &mut depth)?;
        Ok(())
    }

    fn validate_inner(&self, nodes: &mut usize, depth: &mut usize) -> Result<(), PolicyError> {
        *nodes += 1;
        if *nodes > MAX_PREDICATE_NODES {
            return Err(PolicyError::new(format!(
                "row predicate exceeds {MAX_PREDICATE_NODES} nodes"
            )));
        }
        *depth += 1;
        if *depth > MAX_PREDICATE_DEPTH {
            return Err(PolicyError::new(format!(
                "row predicate exceeds nesting depth {MAX_PREDICATE_DEPTH}"
            )));
        }
        match self {
            RowPredicate::Compare { column, value, .. } => {
                validate_column(column)?;
                validate_value(value)?;
            }
            RowPredicate::InList { column, values } => {
                validate_column(column)?;
                if values.is_empty() || values.len() > MAX_IN_LIST_LENGTH {
                    return Err(PolicyError::new(format!(
                        "IN list must have 1..{MAX_IN_LIST_LENGTH} values, got {}",
                        values.len()
                    )));
                }
                for value in values {
                    validate_value(value)?;
                }
            }
            RowPredicate::IsNull { column, .. } => validate_column(column)?,
            RowPredicate::And(children) | RowPredicate::Or(children) => {
                if children.is_empty() {
                    return Err(PolicyError::new("AND/OR must have at least one child"));
                }
                for child in children {
                    self.validate_child(child, nodes, depth)?;
                }
            }
            RowPredicate::Not(child) => {
                self.validate_child(child, nodes, depth)?;
            }
        }
        *depth -= 1;
        Ok(())
    }

    fn validate_child(
        &self,
        child: &RowPredicate,
        nodes: &mut usize,
        depth: &mut usize,
    ) -> Result<(), PolicyError> {
        child.validate_inner(nodes, depth)
    }

    /// 渲染：参数从 ds_N 起按先序编号；括号按优先级补全，不化简。
    /// 返回 (文本, 绑定参数值列表)。渲染前强制结构校验——安全前提不可依赖
    /// 调用方自觉（二次评审 C-P1-3a）。
    pub fn render(
        &self,
        qualifier: &str,
        quote: Option<char>,
        bindings: &SubjectBindings,
    ) -> Result<(String, Vec<String>), PolicyError> {
        self.validate()?;
        validate_column(qualifier)
            .map_err(|_| PolicyError::new("row predicate qualifier must be a plain identifier"))?;
        let mut ctx = RenderContext {
            qualifier: qualifier.to_string(),
            quote,
            bindings,
            params: Vec::new(),
            next_param: 0,
        };
        let text = ctx.render_node(self, false)?;
        Ok((text, ctx.params))
    }
}

fn validate_column(column: &str) -> Result<(), PolicyError> {
    let valid = !column.is_empty()
        && column
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !column.chars().next().expect("non-empty").is_ascii_digit();
    if !valid {
        return Err(PolicyError::new(format!(
            "row predicate column \"{column}\" must be a plain identifier"
        )));
    }
    Ok(())
}

fn validate_value(value: &PredicateValue) -> Result<(), PolicyError> {
    if let PredicateValue::Decimal { text } = value {
        // 十进制文本：至少一位数字；`-` 只许出现在首位（`--` 是注释引导符，
        // 原样进 SQL 文本会吞掉后续谓词——二次评审 C-P1-3b）
        let ok = !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
            && text.matches('.').count() <= 1
            && text.chars().any(|c| c.is_ascii_digit())
            && !text.contains("--")
            && text.starts_with(|c: char| c.is_ascii_digit() || c == '-')
            && text.chars().last().is_some_and(|c| c.is_ascii_digit());
        if !ok {
            return Err(PolicyError::new(format!(
                "decimal value \"{text}\" is not a plain decimal literal"
            )));
        }
    }
    if let PredicateValue::Subject { name } = value {
        // 主体属性名是绑定查找键，永不进入 SQL 文本——只要求非空；
        // 字符集不限（CJK 键合法），进入 SQL 的是查到的绑定值（走参数）
        if name.trim().is_empty() {
            return Err(PolicyError::new(
                "row predicate subject attribute name must not be empty".to_string(),
            ));
        }
    }
    Ok(())
}

/// 主体属性绑定（放行时由调用方带入；缺失即输入错误）。
#[derive(Debug, Clone, Default)]
pub struct SubjectBindings {
    pub values: std::collections::BTreeMap<String, PredicateValue>,
}

impl SubjectBindings {
    pub fn from_json(text: &str) -> Result<Self, crate::error::InputError> {
        let map: std::collections::BTreeMap<String, serde_json::Value> = serde_json::from_str(text)
            .map_err(|e| {
                crate::error::InputError::new(format!("subject bindings are not valid JSON: {e}"))
            })?;
        let mut values = std::collections::BTreeMap::new();
        for (name, value) in map {
            let v = match value {
                serde_json::Value::Number(n) if n.is_i64() => {
                    PredicateValue::Integer(n.as_i64().expect("checked"))
                }
                serde_json::Value::String(s) => PredicateValue::Text(s),
                serde_json::Value::Bool(b) => PredicateValue::Boolean(b),
                serde_json::Value::Null => PredicateValue::Null,
                other => {
                    return Err(crate::error::InputError::new(format!(
                        "subject attribute \"{name}\" has unsupported type: {other}"
                    )))
                }
            };
            values.insert(name, v);
        }
        Ok(Self { values })
    }
}

struct RenderContext<'a> {
    qualifier: String,
    quote: Option<char>,
    bindings: &'a SubjectBindings,
    params: Vec<String>,
    next_param: usize,
}

impl RenderContext<'_> {
    fn qualified_column(&self, column: &str) -> String {
        match self.quote {
            Some(q) => format!("{q}{}{q}.{column}", self.qualifier),
            None => format!("{}.{}", self.qualifier, column),
        }
    }

    fn next_param_name(&mut self) -> String {
        let name = format!("ds_{}", self.next_param);
        self.next_param += 1;
        name
    }

    fn render_value(&mut self, value: &PredicateValue) -> Result<String, PolicyError> {
        match value {
            PredicateValue::Integer(n) => {
                let name = self.next_param_name();
                self.params.push(n.to_string());
                Ok(format!(":{name}"))
            }
            PredicateValue::Decimal { text } => Ok(text.clone()),
            PredicateValue::Boolean(b) => Ok(b.to_string().to_uppercase()),
            PredicateValue::Null => Ok("NULL".to_string()),
            PredicateValue::Text(s) => {
                // 字符串常量也走绑定参数（值不进 SQL 文本）
                let name = self.next_param_name();
                self.params.push(s.clone());
                Ok(format!(":{name}"))
            }
            PredicateValue::Subject { name } => {
                let bound = self.bindings.values.get(name).ok_or_else(|| {
                    PolicyError::new(format!("subject attribute \"{name}\" is not bound"))
                })?;
                match bound {
                    PredicateValue::Integer(n) => {
                        let name = self.next_param_name();
                        self.params.push(n.to_string());
                        Ok(format!(":{name}"))
                    }
                    PredicateValue::Text(s) => {
                        let pname = self.next_param_name();
                        self.params.push(s.clone());
                        Ok(format!(":{pname}"))
                    }
                    PredicateValue::Boolean(b) => Ok(b.to_string().to_uppercase()),
                    PredicateValue::Null => Ok("NULL".to_string()),
                    // 绑定侧的十进制文本同样过校验（注入面与策略侧一致）
                    PredicateValue::Decimal { text } => {
                        validate_value(bound)?;
                        Ok(text.clone())
                    }
                    PredicateValue::Subject { .. } => Err(PolicyError::new(
                        "subject attribute cannot reference another subject attribute",
                    )),
                }
            }
        }
    }

    fn render_node(&mut self, node: &RowPredicate, nested: bool) -> Result<String, PolicyError> {
        let text = match node {
            RowPredicate::Compare { column, op, value } => {
                let value_text = self.render_value(value)?;
                format!(
                    "{} {} {}",
                    self.qualified_column(column),
                    op.sql(),
                    value_text
                )
            }
            RowPredicate::InList { column, values } => {
                let items: Vec<String> = values
                    .iter()
                    .map(|v| self.render_value(v))
                    .collect::<Result<Vec<_>, _>>()?;
                format!(
                    "{} IN ({})",
                    self.qualified_column(column),
                    items.join(", ")
                )
            }
            RowPredicate::IsNull { column, negated } => {
                let suffix = if *negated { " IS NOT NULL" } else { " IS NULL" };
                format!("{}{}", self.qualified_column(column), suffix)
            }
            RowPredicate::And(children) => {
                let parts: Vec<String> = children
                    .iter()
                    .map(|c| self.render_node(c, true))
                    .collect::<Result<Vec<_>, _>>()?;
                if nested {
                    format!("({})", parts.join(" AND "))
                } else {
                    parts.join(" AND ")
                }
            }
            RowPredicate::Or(children) => {
                let parts: Vec<String> = children
                    .iter()
                    .map(|c| self.render_node(c, true))
                    .collect::<Result<Vec<_>, _>>()?;
                if nested {
                    format!("({})", parts.join(" OR "))
                } else {
                    parts.join(" OR ")
                }
            }
            RowPredicate::Not(child) => {
                format!("NOT {}", self.render_node(child, true)?)
            }
        };
        if nested {
            Ok(format!("({text})"))
        } else {
            Ok(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_simple_comparison() {
        let pred = RowPredicate::Compare {
            column: "tenant_id".to_string(),
            op: CompareOp::Eq,
            value: PredicateValue::Integer(7),
        };
        let (text, params) = pred
            .render("orders", None, &SubjectBindings::default())
            .expect("render");
        assert_eq!(text, "orders.tenant_id = :ds_0");
        assert_eq!(params, vec!["7"]);
    }

    #[test]
    fn values_always_bind_parameters() {
        let pred = RowPredicate::InList {
            column: "dept_id".to_string(),
            values: vec![
                PredicateValue::Integer(1),
                PredicateValue::Integer(2),
                PredicateValue::Integer(3),
            ],
        };
        let (text, params) = pred
            .render("orders", None, &SubjectBindings::default())
            .expect("render");
        assert_eq!(text, "orders.dept_id IN (:ds_0, :ds_1, :ds_2)");
        assert_eq!(params, vec!["1", "2", "3"]);
    }

    #[test]
    fn quoted_table_and_and_or() {
        let pred = RowPredicate::And(vec![
            RowPredicate::Compare {
                column: "tenant_id".to_string(),
                op: CompareOp::Eq,
                value: PredicateValue::Subject {
                    name: "租户".to_string(),
                },
            },
            RowPredicate::IsNull {
                column: "deleted_at".to_string(),
                negated: true,
            },
        ]);
        let bindings = SubjectBindings {
            values: [("租户".to_string(), PredicateValue::Integer(9))]
                .into_iter()
                .collect(),
        };
        let (text, params) = pred.render("orders", Some('"'), &bindings).expect("render");
        assert_eq!(
            text,
            "(\"orders\".tenant_id = :ds_0) AND (\"orders\".deleted_at IS NOT NULL)"
        );
        assert_eq!(params, vec!["9"]);
    }

    #[test]
    fn missing_subject_attribute_is_error() {
        let pred = RowPredicate::Compare {
            column: "tenant_id".to_string(),
            op: CompareOp::Eq,
            value: PredicateValue::Subject {
                name: "租户".to_string(),
            },
        };
        let err = pred
            .render("orders", None, &SubjectBindings::default())
            .expect_err("missing binding");
        assert!(err.message.contains("not bound"));
    }

    #[test]
    fn invalid_column_and_bounds_rejected() {
        // 列名带注入形态
        let pred = RowPredicate::Compare {
            column: "create_by = 1 OR 1".to_string(),
            op: CompareOp::Eq,
            value: PredicateValue::Integer(1),
        };
        assert!(pred.validate().is_err());
        // 空与
        let pred = RowPredicate::And(vec![]);
        assert!(pred.validate().is_err());
        // IN 列表超长
        let pred = RowPredicate::InList {
            column: "a".to_string(),
            values: (0..MAX_IN_LIST_LENGTH + 1)
                .map(|i| PredicateValue::Integer(i as i64))
                .collect(),
        };
        assert!(pred.validate().is_err());
    }

    #[test]
    fn decimal_stays_text() {
        let pred = RowPredicate::Compare {
            column: "amount".to_string(),
            op: CompareOp::Gt,
            value: PredicateValue::Decimal {
                text: "0.10".to_string(),
            },
        };
        let (text, _) = pred
            .render("orders", None, &SubjectBindings::default())
            .expect("render");
        assert_eq!(text, "orders.amount > 0.10");
        // 非法小数形态被拒
        let bad = RowPredicate::Compare {
            column: "amount".to_string(),
            op: CompareOp::Gt,
            value: PredicateValue::Decimal {
                text: "0.1.2".to_string(),
            },
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn decimal_comment_injection_rejected() {
        // 回归（二次评审 C-P1-3b）：`--` 是注释引导符，原样进 SQL 文本会吞掉
        // 后续谓词——渲染前校验拒绝
        for text in ["--", "1--2", "-"] {
            let pred = RowPredicate::Compare {
                column: "amount".to_string(),
                op: CompareOp::Gt,
                value: PredicateValue::Decimal {
                    text: text.to_string(),
                },
            };
            assert!(
                pred.render("orders", None, &SubjectBindings::default())
                    .is_err(),
                "{text} 应被拒"
            );
        }
    }

    #[test]
    fn render_rejects_unvalidated_predicates_and_qualifier() {
        // 回归（二次评审 C-P1-3a）：render 自带结构校验——非法列名不再依赖
        // 调用方先调 validate；qualifier 必须是纯标识符
        let pred = RowPredicate::Compare {
            column: "a;DROP TABLE x".to_string(),
            op: CompareOp::Gt,
            value: PredicateValue::Integer(1),
        };
        assert!(pred
            .render("orders", None, &SubjectBindings::default())
            .is_err());
        let pred = RowPredicate::Compare {
            column: "amount".to_string(),
            op: CompareOp::Gt,
            value: PredicateValue::Integer(1),
        };
        assert!(pred
            .render("orders; DROP TABLE x", None, &SubjectBindings::default())
            .is_err());
    }
}
