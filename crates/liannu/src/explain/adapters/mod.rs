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

    #[test]
    fn scanner_comment_jump_multiplication_breaks_skip() {
        // 杀: adapters/mod.rs:104:15 replace += with *= in xml_nesting_depth
        // `<!--` 入口在下标 4：×4=16 越过 "-->"（11..14），find_seq 找不到 → None；
        // 正确行为跳过注释、后续 <d/> 计第 2 层。注释在下标 0 时不杀（0*4==0 仍命中），
        // 必须带前置元素把注释推到非零下标。
        assert_eq!(xml_nesting_depth("<ab><!-- x --><d/>"), Some(2));
        // 变异（104: *=）：Some(2) → None
    }

    #[test]
    fn scanner_doctype_entry_jump_multiplication_breaks_skip() {
        // 杀: adapters/mod.rs:111:15 replace += with *= in xml_nesting_depth
        // PI 先行把 DOCTYPE 的 `<` 推到奇数下标 21：×2=42 越过文档（len 40），
        // DOCTYPE 括号循环被整段跳过 → 计不到 <a/> → Some(0)；正确行为 Some(1)。
        // （DOCTYPE 在偶数/零下标时 ×2 不一定越界，不杀。）
        assert_eq!(
            xml_nesting_depth("<?xml version=\"1.0\"?><!DOCTYPE html><a/>"),
            Some(1)
        );
        // 变异（111: *=）：Some(1) → Some(0)
    }

    #[test]
    fn scanner_doctype_truncation_returns_zero_not_panic() {
        // 杀: adapters/mod.rs:113:21 replace < with <= in xml_nesting_depth
        // 截断的 DOCTYPE 内部子集：正确行为扫到尾退出、返回 Some(0)（交给
        // roxmltree 报 malformed）；`<`→`<=` 后循环在 i==len 处取 bytes[len] → 越界
        // panic（测试失败即杀）。
        assert_eq!(xml_nesting_depth("<!DOCTYPE r [<!ENTITY"), Some(0));
        // 变异（113: <=）：panic
    }

    #[test]
    fn scanner_doctype_internal_subset_is_not_rescanned() {
        // 杀: adapters/mod.rs:113:21 replace < with == in xml_nesting_depth
        // `==` 使括号循环永不执行 → 内部子集的声明在文本层被重扫：第二个 `<!ENTITY`
        // 声明又被当成 DOCTYPE 入口（在首个 '>' 处断开），其后子集实体默认值里的
        // `<a><b>x</b></a>`（实体默认值允许 `<`，合法 XML）按开/闭标签计数 → Some(2)；
        // 正确行为方括号护住子集 → Some(1)。
        assert_eq!(
            xml_nesting_depth("<!DOCTYPE r [<!ENTITY p \"<a><b>x</b></a>\">]><c/>"),
            Some(1)
        );
        // 变异（113: ==）：Some(1) → Some(2)
    }

    #[test]
    fn scanner_doctype_bracket_counter_tracks_internal_subset() {
        // 杀: adapters/mod.rs:115:38 replace += with *= in xml_nesting_depth
        // `brackets *= 1` 恒 0 → 子集内实体默认值里的首个 '>'（引号内的 x>）被当成
        // DOCTYPE 结束，`<a><b>y</b></a>` 被文本层计数 → Some(2)；正确行为方括号
        // 护住整个子集直到 ']>' → Some(1)。
        assert_eq!(
            xml_nesting_depth("<!DOCTYPE r [<!ENTITY p \"x><a><b>y</b></a>\">]><c/>"),
            Some(1)
        );
        // 变异（115: *=）：Some(1) → Some(2)
    }

    #[test]
    fn scanner_pi_jump_multiplication_breaks_skip() {
        // 杀: adapters/mod.rs:124:15 replace += with *= in xml_nesting_depth
        // PI `<` 在下标 10：×2=20 越过文档尾（len 19），find_seq 无处可找 → None；
        // 正确行为跳过 PI 后 `</i>` 闭合 → Some(1)。（PI 在偶数零下标时不杀，须偏移。）
        assert_eq!(xml_nesting_depth("<abcdefgh><?x?></i>"), Some(1));
        // 变异（124: *=）：Some(1) → None
    }

    #[test]
    fn scanner_quote_content_is_not_scanned_for_tags() {
        // 杀: adapters/mod.rs:139:21 delete match arm b'"' | b'\'' in xml_nesting_depth
        // 杀: adapters/mod.rs:141:27 replace += with *= in xml_nesting_depth
        // 属性值可含 `/>`（合法 XML）：正确行为引号臂跳过 `"/>`，标签在引号后的 '>'
        // 才结束 → <a> 一层 + <c/> 一层 = Some(2)。
        // 139（删引号臂）：'>' 提前结束标签且误判自闭合 → Some(1)。
        // 141（开引号跳位 *=）：find_byte 命中开引号自身 → 跳位失效，同一失控 → Some(1)。
        assert_eq!(xml_nesting_depth("<a b=\"/>\"><c/></a>"), Some(2));
        // 变异（139/141）：Some(2) → Some(1)
    }

    #[test]
    fn scanner_self_closing_backtrace_skips_whitespace_after_slash() {
        // 杀: adapters/mod.rs:148:33 replace > with < in xml_nesting_depth
        // 杀: adapters/mod.rs:149:31 replace -= with += in xml_nesting_depth
        // 杀: adapters/mod.rs:149:31 replace -= with /= in xml_nesting_depth
        // 回溯循环的职责是跳过 '/' 与 '>' 之间的空白（`<b/ >`）。输入在 XML 层面
        // 畸形（EmptyElemTag 要求 `/>` 相邻），但预扫描器按字节工作、畸形输入本就
        // 交给 roxmltree 拒收；这是唯一能观察到回溯行为的输入形态。
        // 正确：<b/ > 判自闭合 → <c/> 不加深 → Some(2)。
        // 148（j>0→j<0）与 149（-=→+=）：回溯失效，'>' 前是空白非 '/' → 不判自闭合
        //   → <c/> 时 max=3 → Some(3)。
        // 149（-=→/=）：j 不前进、循环体一进即死循环 → cargo-mutants 按超时捕获
        //   （仓库测试跑正确代码，不受影响）。
        assert_eq!(xml_nesting_depth("<a><b/ ><c/></a>"), Some(2));
        // 变异（148/149+=）：Some(2) → Some(3)；变异（149/=）：死循环（超时杀）
    }

    #[test]
    fn scanner_self_closing_requires_slash_before_gt() {
        // 杀: adapters/mod.rs:151:42 replace > with == in xml_nesting_depth
        // 杀: adapters/mod.rs:151:57 replace - with / in xml_nesting_depth
        // 151==（j==0）：'>' 不可能在下标 0（开标签由 '<' 开启），j==0 不可达 →
        //   self_closing 恒 false；151/（j-1→j/1）：bytes[j]=='>' 永非 '/' → 同样恒 false。
        // 两者都使 <b/> 不再自闭合 → <c/> 时 max=3。现有 `<a><b/></a>` 杀不动
        // （max 在失效前已计 2，单调）。必须出现「自闭合之后还有元素」的形态。
        assert_eq!(xml_nesting_depth("<a><b/><c/></a>"), Some(2));
        // 变异（151==/151/）：Some(2) → Some(3)
    }
}
