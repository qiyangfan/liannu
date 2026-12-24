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
///
/// Serialize/Deserialize 手写（serde_json Value 中转）：内嵌 tag 的派生实现
/// 对原始类型新类型变体（Integer / Text / Boolean）在序列化时直接 panic、
/// 反序列化也无法往返——手写统一为 `{"kind": <类别>, "value": …}` 平铺形态
/// （decimal 带 text、subject 带 name、null 无值），与 row-predicates 规格
/// 的 decimal 标记口径一致。
#[derive(Debug, Clone, PartialEq, Eq)]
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
///
/// Serialize/Deserialize 手写（serde_json Value 中转）：内嵌 tag 的派生实现
/// 遇到递归类型会静态展开 TaggedSerializer 链到编译爆栈，且 And/Or 的列表
/// 新类型变体在运行时就被 serde 拒绝（`serialize_seq → Unsupported`）。
/// 手写形态：比较/属于/为空是平铺字段，与/或的子谓词进 `children`、非的
/// 子谓词进 `predicate`——嵌套对象自带 kind tag，递归留在运行时。
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl Serialize for RowPredicate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        row_predicate_to_json(self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RowPredicate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        row_predicate_from_json(&value).map_err(serde::de::Error::custom)
    }
}

/// JSON Schema 与手写 serde 的 kind 平铺线格式一致（派生实现是外标签形态，
/// 与线格式互为相反——按派生 schema 校验会拒收引擎能接受的策略，反之亦然）。
impl schemars::JsonSchema for RowPredicate {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "RowPredicate".into()
    }
    fn json_schema(gen: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let value = gen.subschema_for::<PredicateValue>();
        let op = gen.subschema_for::<CompareOp>();
        let child = gen.subschema_for::<RowPredicate>();
        let children = schemars::json_schema!({ "type": "array", "items": child.clone() });
        schemars::json_schema!({
            "oneOf": [
                { "type": "object",
                  "properties": { "kind": { "const": "compare" }, "column": { "type": "string" }, "op": op, "value": value },
                  "required": ["kind", "column", "op", "value"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "in_list" }, "column": { "type": "string" }, "values": { "type": "array", "items": gen.subschema_for::<PredicateValue>() } },
                  "required": ["kind", "column", "values"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "is_null" }, "column": { "type": "string" }, "negated": { "type": "boolean" } },
                  "required": ["kind", "column", "negated"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "and" }, "children": children },
                  "required": ["kind", "children"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "or" }, "children": children },
                  "required": ["kind", "children"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "not" }, "predicate": child },
                  "required": ["kind", "predicate"], "additionalProperties": false },
            ]
        })
    }
}

fn row_predicate_to_json(pred: &RowPredicate) -> serde_json::Value {
    use serde_json::json;
    match pred {
        RowPredicate::Compare { column, op, value } => json!({
            "kind": "compare",
            "column": column,
            "op": op,
            "value": value,
        }),
        RowPredicate::InList { column, values } => json!({
            "kind": "in_list",
            "column": column,
            "values": values,
        }),
        RowPredicate::IsNull { column, negated } => json!({
            "kind": "is_null",
            "column": column,
            "negated": negated,
        }),
        RowPredicate::And(children) => json!({ "kind": "and", "children": children }),
        RowPredicate::Or(children) => json!({ "kind": "or", "children": children }),
        RowPredicate::Not(child) => json!({ "kind": "not", "predicate": child }),
    }
}

fn row_predicate_from_json(value: &serde_json::Value) -> Result<RowPredicate, String> {
    use serde_json::Value as J;
    let kind = value
        .get("kind")
        .and_then(J::as_str)
        .ok_or_else(|| "row predicate requires a \"kind\" tag".to_string())?;
    let field = |name: &str| -> Result<&J, String> {
        value
            .get(name)
            .ok_or_else(|| format!("row predicate \"{kind}\" requires \"{name}\""))
    };
    let column = |value: &J| -> Result<String, String> {
        value
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| "row predicate column must be a string".to_string())
    };
    let children = |value: &J| -> Result<Vec<RowPredicate>, String> {
        value
            .as_array()
            .ok_or_else(|| "row predicate children must be an array".to_string())?
            .iter()
            .map(row_predicate_from_json)
            .collect()
    };
    let pred = match kind {
        "compare" => RowPredicate::Compare {
            column: column(field("column")?)?,
            op: serde_json::from_value(field("op")?.clone())
                .map_err(|e| format!("row predicate op: {e}"))?,
            value: serde_json::from_value(field("value")?.clone())
                .map_err(|e| format!("row predicate value: {e}"))?,
        },
        "in_list" => RowPredicate::InList {
            column: column(field("column")?)?,
            values: serde_json::from_value(field("values")?.clone())
                .map_err(|e| format!("row predicate values: {e}"))?,
        },
        "is_null" => RowPredicate::IsNull {
            column: column(field("column")?)?,
            negated: field("negated")?
                .as_bool()
                .ok_or_else(|| "row predicate negated must be a boolean".to_string())?,
        },
        "and" => RowPredicate::And(children(field("children")?)?),
        "or" => RowPredicate::Or(children(field("children")?)?),
        "not" => {
            let child = row_predicate_from_json(field("predicate")?)?;
            RowPredicate::Not(Box::new(child))
        }
        other => {
            return Err(format!("unknown row predicate kind \"{other}\""));
        }
    };
    Ok(pred)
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

impl Serialize for PredicateValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        predicate_value_to_json(self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PredicateValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        predicate_value_from_json(&value).map_err(serde::de::Error::custom)
    }
}

/// JSON Schema 与手写 serde 的 kind 平铺线格式一致（理由同 RowPredicate）。
impl schemars::JsonSchema for PredicateValue {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PredicateValue".into()
    }
    fn json_schema(_gen: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "oneOf": [
                { "type": "object",
                  "properties": { "kind": { "const": "integer" }, "value": { "type": "integer", "format": "int64" } },
                  "required": ["kind", "value"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "decimal" }, "text": { "type": "string" } },
                  "required": ["kind", "text"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "text" }, "value": { "type": "string" } },
                  "required": ["kind", "value"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "boolean" }, "value": { "type": "boolean" } },
                  "required": ["kind", "value"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "null" } },
                  "required": ["kind"], "additionalProperties": false },
                { "type": "object",
                  "properties": { "kind": { "const": "subject" }, "name": { "type": "string" } },
                  "required": ["kind", "name"], "additionalProperties": false },
            ]
        })
    }
}

fn predicate_value_to_json(value: &PredicateValue) -> serde_json::Value {
    use serde_json::json;
    match value {
        PredicateValue::Integer(n) => json!({ "kind": "integer", "value": n }),
        PredicateValue::Decimal { text } => json!({ "kind": "decimal", "text": text }),
        PredicateValue::Text(s) => json!({ "kind": "text", "value": s }),
        PredicateValue::Boolean(b) => json!({ "kind": "boolean", "value": b }),
        PredicateValue::Null => json!({ "kind": "null" }),
        PredicateValue::Subject { name } => json!({ "kind": "subject", "name": name }),
    }
}

fn predicate_value_from_json(value: &serde_json::Value) -> Result<PredicateValue, String> {
    let kind = value
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "predicate value requires a \"kind\" tag".to_string())?;
    let take = |name: &str| -> Result<serde_json::Value, String> {
        value
            .get(name)
            .cloned()
            .ok_or_else(|| format!("predicate value \"{kind}\" requires \"{name}\""))
    };
    Ok(match kind {
        "integer" => PredicateValue::Integer(
            serde_json::from_value(take("value")?).map_err(|e| format!("integer value: {e}"))?,
        ),
        "decimal" => PredicateValue::Decimal {
            text: take("text")?
                .as_str()
                .ok_or_else(|| "decimal text must be a string".to_string())?
                .to_string(),
        },
        "text" => PredicateValue::Text(
            take("value")?
                .as_str()
                .ok_or_else(|| "text value must be a string".to_string())?
                .to_string(),
        ),
        "boolean" => PredicateValue::Boolean(
            take("value")?
                .as_bool()
                .ok_or_else(|| "boolean value must be a boolean".to_string())?,
        ),
        "null" => PredicateValue::Null,
        "subject" => PredicateValue::Subject {
            name: take("name")?
                .as_str()
                .ok_or_else(|| "subject name must be a string".to_string())?
                .to_string(),
        },
        other => return Err(format!("unknown predicate value kind \"{other}\"")),
    })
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

/// 十进制文本校验（策略侧与绑定侧共用同一口径）：至少一位数字；`-` 只许出现
/// 在首位（`--` 是注释引导符，原样进 SQL 文本会吞掉后续谓词——二次评审 C-P1-3b）。
pub(crate) fn validate_decimal_text(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        && text.matches('.').count() <= 1
        && text.chars().any(|c| c.is_ascii_digit())
        && !text.contains("--")
        && text.starts_with(|c: char| c.is_ascii_digit() || c == '-')
        && text.chars().last().is_some_and(|c| c.is_ascii_digit())
}

fn validate_value(value: &PredicateValue) -> Result<(), PolicyError> {
    if let PredicateValue::Decimal { text } = value {
        if !validate_decimal_text(text) {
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
    /// 文本入口：文档级 JSON 重复键拒绝（serde last-wins 会静默丢前值）。
    pub fn from_json(text: &str) -> Result<Self, crate::error::InputError> {
        if let Some(key) = crate::envelope::duplicate_json_key(text) {
            return Err(crate::error::InputError::new(format!(
                "duplicate JSON object key {key:?}"
            )));
        }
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

    fn compare0() -> RowPredicate {
        RowPredicate::Compare {
            column: "a".to_string(),
            op: CompareOp::Eq,
            value: PredicateValue::Integer(1),
        }
    }

    #[test]
    fn structural_bounds_are_exact() {
        // 变异测试补漏（027 任务 1.2）：节点数与属于列表的边界恰在 128/1000
        // 上——128 个节点合法、129 非法；1000 个值合法、1001 非法。
        // 129 个比较节点串成与（恰超 128 上限一节，直接构造嵌套与形态）
        fn compare(i: usize) -> RowPredicate {
            RowPredicate::Compare {
                column: format!("c{i}"),
                op: CompareOp::Eq,
                value: PredicateValue::Integer(1),
            }
        }
        // 节点计数与嵌套深度要同时满足上限：平衡二叉与（128 节点深度 8 ≤ 8）
        fn build(n: usize) -> RowPredicate {
            match n {
                1 => compare(0),
                2 => RowPredicate::And(vec![compare(0)]),
                _ => {
                    let left = n / 2;
                    RowPredicate::And(vec![build(left), build(n - 1 - left)])
                }
            }
        }
        assert!(
            build(MAX_PREDICATE_NODES).validate().is_ok(),
            "128 节点合法"
        );
        assert!(
            build(MAX_PREDICATE_NODES + 1).validate().is_err(),
            "129 节点非法"
        );
        // 1000 个值合法、1001 非法
        let list = |n: usize| RowPredicate::InList {
            column: "a".to_string(),
            values: (0..n).map(|i| PredicateValue::Integer(i as i64)).collect(),
        };
        assert!(list(MAX_IN_LIST_LENGTH).validate().is_ok(), "1000 值合法");
        assert!(
            list(MAX_IN_LIST_LENGTH + 1).validate().is_err(),
            "1001 值非法"
        );
    }

    #[test]
    fn nesting_depth_bounds_are_exact() {
        // 变异测试补漏（027 任务 1.2）：嵌套层数恰 8 合法、9 非法（> 与 -=
        // 的变异都由这组正反例抓）。
        fn deep(n: usize) -> RowPredicate {
            if n == 1 {
                return compare(0);
            }
            RowPredicate::And(vec![deep(n - 1), compare(n - 1)])
        }
        fn compare(i: usize) -> RowPredicate {
            RowPredicate::Compare {
                column: format!("c{i}"),
                op: CompareOp::Eq,
                value: PredicateValue::Integer(1),
            }
        }
        assert!(deep(MAX_PREDICATE_DEPTH).validate().is_ok(), "8 层合法");
        assert!(
            deep(MAX_PREDICATE_DEPTH + 1).validate().is_err(),
            "9 层非法"
        );
    }

    #[test]
    fn row_predicate_json_roundtrip_all_variants() {
        // 变异测试补漏（027 任务 1.2）：RowPredicate 六种变体逐一往返（
        // to_json 被换成 Default 之类的变异当场红）。
        let preds = vec![
            RowPredicate::Compare {
                column: "a".to_string(),
                op: CompareOp::Eq,
                value: PredicateValue::Integer(1),
            },
            RowPredicate::InList {
                column: "a".to_string(),
                values: vec![PredicateValue::Integer(1), PredicateValue::Null],
            },
            RowPredicate::IsNull {
                column: "a".to_string(),
                negated: true,
            },
            RowPredicate::And(vec![compare0(), compare0()]),
            RowPredicate::Or(vec![compare0(), compare0()]),
            RowPredicate::Not(Box::new(compare0())),
        ];
        for p in preds {
            let text = serde_json::to_string(&p).expect("serialize");
            let back: RowPredicate = serde_json::from_str(&text).expect("deserialize");
            assert_eq!(p, back, "{text}");
        }
        // and / not 的手写形态（kind tag + children/predicate 嵌套对象）
        let text = serde_json::to_string(&RowPredicate::And(vec![compare0()])).expect("ser");
        // serde_json 默认 BTreeMap：对象键按字母序输出（children 在 kind 前）
        assert_eq!(
            text,
            r#"{"children":[{"column":"a","kind":"compare","op":"eq","value":{"kind":"integer","value":1}}],"kind":"and"}"#
        );
    }

    #[test]
    fn subject_bindings_parse_edges() {
        // 变异测试补漏（027 任务 1.2）：from_json 的非法 JSON / 非整数数字 /
        // 浮点数拒绝（is_i64 守卫的两面）。
        let ok = SubjectBindings::from_json(r#"{"user": 7, "tenant": "t1", "flag": true}"#)
            .expect("valid bindings");
        assert_eq!(ok.values.get("user"), Some(&PredicateValue::Integer(7)));
        // 浮点数不是支持的值类型
        assert!(SubjectBindings::from_json(r#"{"user": 1.5}"#).is_err());
        // 非法 JSON
        assert!(SubjectBindings::from_json("{oops").is_err());
    }

    #[test]
    fn subject_bindings_reject_duplicate_json_keys() {
        // serde 的 last-wins 会静默用 "b" 覆盖 "a"——歧义绑定文档不进判定面。
        let err = SubjectBindings::from_json(r#"{"tenant": "a", "tenant": "b"}"#)
            .expect_err("duplicate key rejected");
        assert!(err.message.contains("duplicate JSON object key"), "{err:?}");
    }

    #[test]
    fn predicate_value_json_roundtrip_all_variants() {
        // 手写序列化（029 补漏）：六种值形态逐一往返（派生实现对原始类型
        // 新类型变体在序列化时 panic、反序列化无法往返）
        let values = vec![
            PredicateValue::Integer(7),
            PredicateValue::Decimal {
                text: "9.90".to_string(),
            },
            PredicateValue::Text("east".to_string()),
            PredicateValue::Boolean(true),
            PredicateValue::Null,
            PredicateValue::Subject {
                name: "租户".to_string(),
            },
        ];
        for v in values {
            let text = serde_json::to_string(&v).expect("serialize");
            let back: PredicateValue = serde_json::from_str(&text).expect("deserialize");
            assert_eq!(v, back, "{text}");
        }
        // decimal 形态与 row-predicates 规格口径一致（text 保留末尾 0）
        let text = serde_json::to_string(&PredicateValue::Decimal {
            text: "9.90".to_string(),
        })
        .expect("serialize");
        assert_eq!(text, r#"{"kind":"decimal","text":"9.90"}"#);
    }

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

    // 变异测试补漏（夜批 2026-12-20）：杀 436:58（.all 闭包 `c == '-'` 翻转，
    // 46 列的 `c == '.'` 翻转一并钉住）与 440:63（starts_with 闭包 `c == '-'
    // ` 翻转）。注意 "1a" 杀不动 436:58——末位非数字守卫在原版与变异下同样
    // 拒收；必须用 "1a1"（末位是数字、中间掺字母）才能暴露 .all 翻转。
    #[test]
    fn decimal_text_charset_and_leading_sign_bounds() {
        for text in ["1", "0.10", "1.5", "-1", "-1.5"] {
            assert!(validate_decimal_text(text), "{text} 应为合法小数文本");
        }
        for text in ["1a", "1a1", ".5", "1.5x", "a1", "1..2"] {
            assert!(!validate_decimal_text(text), "{text} 应为非法小数文本");
        }
    }
}
