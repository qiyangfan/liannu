//! 解析门：长度门 → 括号预扫描 → 解析器 → 深度门（code-design 3.1）。
//!
//! 门内的拒绝越早越便宜：长度门是常数时间，预扫描是线性时间，都在解析之前。
//! 门没过就只有错误级问题项，不进任何规则。

use sqlparser::ast::Statement;
use sqlparser::parser::Parser;

use crate::dialect::Dialect;
use crate::model::StatementModel;
use crate::report::{Code, Finding, Params};

use super::depth::scan;

/// 解析门的产物： statements 为 None 表示门没过（携带 findings）；否则得到语句列表，
/// 并把语句逐一适配成结构模型（判定与注入计划共用同一次解析结果）。
pub(crate) struct Parsed {
    pub statements: Vec<(Statement, StatementModel)>,
    pub findings: Vec<Finding>,
}

impl Parsed {
    pub(crate) fn empty() -> Parsed {
        Parsed {
            statements: Vec::new(),
            findings: Vec::new(),
        }
    }
}

pub(crate) struct Limits {
    pub max_length: usize,
    pub max_depth: u32,
}

pub(crate) fn parse_gate(sql: &str, dialect: Dialect, limits: &Limits) -> Parsed {
    let pack = dialect.pack();

    // ① 长度门：字节级常数时间拒绝（design.md D6：默认 64 KiB）
    if sql.len() > limits.max_length {
        let mut params: Params = Params::new();
        params.insert("limit".to_string(), limits.max_length.into());
        return Parsed {
            statements: Vec::new(),
            findings: vec![Finding::new(Code::SqlTooLarge, 0, params)],
        };
    }

    // ② 括号预扫描：线性时间；深度超限在解析前拦截；顺带探测内部空段
    let scanned = scan(sql, pack.lex);
    if scanned.max_paren_depth > limits.max_depth as usize {
        let mut params: Params = Params::new();
        params.insert("limit".to_string(), limits.max_depth.into());
        return Parsed {
            statements: Vec::new(),
            findings: vec![Finding::new(Code::DepthExceeded, 0, params)],
        };
    }

    // ③ 解析：方言只能是方言包登记过的那一种；解析器自带的递归保护触发时报
    //    "recursion limit"，按 DEPTH_EXCEEDED 归类（方向同为拒绝）
    let statements = match Parser::parse_sql(super::parser_for(dialect), sql) {
        Ok(list) => list,
        Err(e) => {
            let mut text = e.to_string();
            for prefix in ["sql parser error: ", "tokenizer error: "] {
                if let Some(rest) = text.strip_prefix(prefix) {
                    text = rest.to_string();
                }
            }
            if text.contains("recursion limit") {
                let mut params: Params = Params::new();
                params.insert("limit".to_string(), limits.max_depth.into());
                return Parsed {
                    statements: Vec::new(),
                    findings: vec![Finding::new(Code::DepthExceeded, 0, params)],
                };
            }
            let mut params: Params = Params::new();
            params.insert("detail".to_string(), text.into());
            return Parsed {
                statements: Vec::new(),
                findings: vec![Finding::new(Code::ParseError, 0, params)],
            };
        }
    };

    // 空语句段：空串、纯空白、纯注释、内部空段（gen-1 语义一致）
    if statements.is_empty() || scanned.has_internal_empty_segment {
        return Parsed {
            statements: Vec::new(),
            findings: vec![Finding::new(Code::EmptyStatement, 0, Params::new())],
        };
    }

    // ④+⑤ 深度门与适配合并为一次遍历：建结构模型时顺带计数树深，
    // 深度超限在此拒绝（预扫描只看括号，括号外的深链在此受控拒绝）
    let mut models = Vec::with_capacity(statements.len());
    for stmt in &statements {
        let model = crate::adapt::build_model(stmt, pack);
        if model.depth > limits.max_depth as usize {
            let mut params: Params = Params::new();
            params.insert("limit".to_string(), limits.max_depth.into());
            return Parsed {
                statements: Vec::new(),
                findings: vec![Finding::new(Code::DepthExceeded, 0, params)],
            };
        }
        models.push(model);
    }
    let statements = statements.into_iter().zip(models).collect();
    Parsed {
        statements,
        findings: Vec::new(),
    }
}
