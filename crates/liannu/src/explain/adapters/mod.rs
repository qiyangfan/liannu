//! 方言计划适配器（018）：每种方言独立适配，方言差异不进公共规则层。
//!
//! 每个适配器只认识自己登记的格式轮廓；公共层（mod.rs 与 rules）不分支解析器。
//! 载荷字节/深度/节点预算由 `Budget` 承载；适配器只把源字段映射为规范事实，
//! 不做任何数值换算（十进制字面量保真）。

mod bigquery;
mod clickhouse;
mod databricks;
mod duckdb;
mod hive;
mod mssql;
mod mysql;
mod oracle;
mod postgres;
mod redshift;
mod snowflake;
mod spark;
mod sqlite;
mod teradata;

use super::model::{Budget, PlanNode};
use super::{FormatProfile, PlanError, PlanErrorCode};

/// 静态注册表：格式 ID ↔ 方言解析器一一绑定（ADR-0009：禁止运行时插件，
/// 表由仓库代码固定；未知格式/方言在入口层按稳定错误码拒绝）。
pub(super) static PROFILES: &[FormatProfile] = &[
    postgres::PROFILE,
    mysql::PROFILE_V1,
    mysql::PROFILE_V2,
    mysql::PROFILE_TREE,
    sqlite::PROFILE,
    duckdb::PROFILE_EXPLAIN,
    duckdb::PROFILE_ANALYZE,
    duckdb::PROFILE_PROFILING,
    clickhouse::PROFILE_PLAN,
    clickhouse::PROFILE_PLAN_INDEXES,
    clickhouse::PROFILE_ANALYZE,
    oracle::PROFILE_TEXT,
    oracle::PROFILE_ROWS,
    mssql::PROFILE,
    snowflake::PROFILE,
    bigquery::PROFILE,
    redshift::PROFILE,
    hive::PROFILE_TEXT,
    hive::PROFILE_CBO,
    hive::PROFILE_ANALYZE,
    spark::PROFILE,
    databricks::PROFILE,
    teradata::PROFILE_TEXT,
    teradata::PROFILE_XML,
];

/// 「载荷不是本轮廓认识的形态」错误（适配器内部统一入口）。
pub(super) fn malformed(message: impl Into<String>) -> PlanError {
    PlanError {
        code: PlanErrorCode::PlanInputMalformed,
        message: message.into(),
    }
}

/// 载荷 → JSON 值（语法层；`arbitrary_precision` 保留数字原始字面量）。
pub(super) fn parse_json(payload: &str) -> Result<serde_json::Value, PlanError> {
    serde_json::from_str(payload).map_err(|e| malformed(format!("invalid JSON: {e}")))
}

/// roxmltree 解析器按 XML 嵌套递归（0.20/0.21 皆然），超深文档会打爆调用方
/// 线程栈——16 MiB 限额内的载荷可达数千层。解析前用无回溯的字节扫描预门控
/// 元素嵌套深度：引号、注释、CDATA、PI 与 DOCTYPE（含内部子集）里的内容不
/// 参与计数，这些构造按 XML 语义不可能承载元素嵌套，因此计数不会低估。
/// 超限按 PLAN_DEPTH_EXCEEDED 拒绝，不进入 roxmltree；畸形载荷交给
/// roxmltree 产出规范的 malformed 错误。
pub(super) fn parse_xml<'a>(
    payload: &'a str,
    budget: &Budget,
) -> Result<roxmltree::Document<'a>, PlanError> {
    if let Some(depth) = xml_nesting_depth(payload) {
        if depth > budget.max_depth() {
            return Err(PlanError {
                code: PlanErrorCode::PlanDepthExceeded,
                message: format!(
                    "plan nesting exceeds the configured depth limit ({})",
                    budget.max_depth()
                ),
            });
        }
    }
    roxmltree::Document::parse(payload).map_err(|e| malformed(format!("invalid XML: {e}")))
}

/// XML 元素嵌套深度预扫描（字节级状态机；畸形输入返回 None，交给 roxmltree）。
fn xml_nesting_depth(payload: &str) -> Option<usize> {
    let bytes = payload.as_bytes();
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut max = 0usize;
    // 文本层：识别各构造入口。
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"<!--") {
            i += 4;
            i = find_seq(bytes, i, b"-->")?;
        } else if bytes[i..].starts_with(b"<![CDATA[") {
            i += 9;
            i = find_seq(bytes, i, b"]]>")?;
        } else if bytes[i..].starts_with(b"<!") {
            // DOCTYPE（内部子集可有嵌套方括号）或其他声明。
            i += 2;
            let mut brackets = 0i64;
            while i < bytes.len() {
                match bytes[i] {
                    b'[' => brackets += 1,
                    b']' => brackets -= 1,
                    b'>' if brackets <= 0 => break,
                    _ => {}
                }
                i += 1;
            }
            i += 1;
        } else if bytes[i..].starts_with(b"<?") {
            i += 2;
            i = find_seq(bytes, i, b"?>")?;
        } else if bytes[i..].starts_with(b"</") {
            depth = depth.saturating_sub(1);
            // 闭标签体到 '>'。
            i += 2;
            i = find_byte(bytes, i, b'>')? + 1;
        } else {
            // 开标签：进标签层（引号内的 '>' 不结束标签）。
            depth += 1;
            max = max.max(depth);
            i += 1;
            let mut self_closing = false;
            while i < bytes.len() {
                match bytes[i] {
                    b'"' | b'\'' => {
                        let quote = bytes[i];
                        i += 1;
                        i = find_byte(bytes, i, quote)?;
                        i += 1;
                    }
                    b'>' => {
                        // '>' 前最后一个非空白字符是 '/' ⇒ 自闭合。
                        let mut j = i;
                        while j > 0 && (bytes[j - 1] as char).is_whitespace() {
                            j -= 1;
                        }
                        self_closing = j > 0 && bytes[j - 1] == b'/';
                        break;
                    }
                    _ => i += 1,
                }
            }
            if i >= bytes.len() {
                return None;
            }
            if self_closing {
                depth = depth.saturating_sub(1);
            }
            i += 1;
        }
    }
    Some(max)
}

/// 从 `from` 起找首个 `seq` 的下标；找不到返回 None（畸形截断）。
fn find_seq(bytes: &[u8], from: usize, seq: &[u8]) -> Option<usize> {
    let mut i = from;
    while i + seq.len() <= bytes.len() {
        if &bytes[i..i + seq.len()] == seq {
            return Some(i + seq.len());
        }
        i += 1;
    }
    None
}

fn find_byte(bytes: &[u8], from: usize, byte: u8) -> Option<usize> {
    bytes[from..]
        .iter()
        .position(|b| *b == byte)
        .map(|p| p + from)
}

/// 深度优先遍历 JSON 节点树并产出规范事实（前序=源顺序）。`enter`/`take`
/// 消耗预算（深度/节点超限即 ERROR）；`visit` 把单个源对象映射为 `PlanNode`。
/// 递归深度受 `Budget::enter` 的深度上限约束（≤256），不会栈溢出。
pub(super) fn walk_json_tree(
    value: &serde_json::Value,
    depth: usize,
    path: &mut Vec<usize>,
    budget: &mut Budget,
    children_of: fn(&serde_json::Value) -> Vec<serde_json::Value>,
    visit: fn(&serde_json::Value, &str) -> PlanNode,
) -> Result<Vec<PlanNode>, PlanError> {
    budget.enter(depth)?;
    budget.take()?;
    let mut out = vec![visit(value, &dfs_node_id(path))];
    for (i, child) in children_of(value).into_iter().enumerate() {
        path.push(i);
        out.extend(walk_json_tree(
            &child,
            depth + 1,
            path,
            budget,
            children_of,
            visit,
        )?);
        path.pop();
    }
    Ok(out)
}

/// DFS 路径稳定编号（源格式没有节点 ID 时用；如 PostgreSQL JSON）。
pub(super) fn dfs_node_id(path: &[usize]) -> String {
    let mut id = String::from("n");
    for p in path {
        id.push_str(&p.to_string());
    }
    id
}

#[cfg(test)]
mod xml_gate_tests {
    use super::xml_nesting_depth;

    #[test]
    fn scanner_counts_element_nesting_and_skips_non_element_markup() {
        // 常规嵌套
        assert_eq!(xml_nesting_depth("<a><b><c/></b></a>"), Some(3));
        // 子元素自闭合不改变「闭合后」的深度，但嵌套深度按最大开标签层计
        assert_eq!(xml_nesting_depth("<a><b/></a>"), Some(2));
        // 注释、CDATA、PI 里的 '<' 不计数
        assert_eq!(xml_nesting_depth("<!-- <a><b> --><a/>"), Some(1));
        assert_eq!(xml_nesting_depth("<a><![CDATA[<b>]]><c/></a>"), Some(2));
        assert_eq!(xml_nesting_depth("<?xml version=\"1.0\"?><a/>"), Some(1));
        // 引号里的 '>' 不结束标签、不计数错位
        assert_eq!(xml_nesting_depth("<a b='>'><c/></a>"), Some(2));
        assert_eq!(xml_nesting_depth("<a b=\">\"><c/></a>"), Some(2));
        // DOCTYPE 内部子集的声明不计数
        assert_eq!(
            xml_nesting_depth("<!DOCTYPE r [<!ENTITY p \"x\"><!ENTITY q \"y\">]><r/>"),
            Some(1)
        );
    }

    #[test]
    fn scanner_treats_truncation_as_unknown() {
        // 截断/畸形交给 roxmltree 报 malformed（None = 不预判）
        assert_eq!(xml_nesting_depth("<a><b"), None);
        assert_eq!(xml_nesting_depth("<!-- unterminated"), None);
        assert_eq!(xml_nesting_depth("<a b='x"), None);
    }
}
