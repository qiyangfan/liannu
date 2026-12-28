//! MyBatis mapper XML 静态抽取（014）：语句清单 → include 展开 → 骨架化 →
//! 逐骨架过内核 → 汇成 [`MapperReport`]，全部位置回指原始字节。
//!
//! 纯计算零 IO：输入是文件内容切片（读文件是调用方的事），XML 解析依赖
//! （roxmltree）只进本 crate，内核 `liannu` 零 IO 面不变。
//!
//! 库接口与 CLI（`liannu mapper`）对同一输入产出逐字节相同的规范序列化。

pub mod expand;
pub mod position;
pub mod skeleton;
pub mod tokens;
pub mod xml;

use std::collections::BTreeSet;

use liannu::dialect::Dialect;
use liannu::mapper_report::{
    MapperCode, MapperFileReport, MapperFinding, MapperReport, MapperStatement,
    MapperStatementKind, SkeletonFinding, SkeletonResult,
};
use liannu::Policy;
use liannu::{Engine, EngineOptions};
use liannu::{ParamValue, Params, Span};

use crate::expand::{
    collect_fragments, expand_children_checked, finding_at, param1, ExpandCx, Fragments, Vars,
};
use crate::position::LineIndex;
use crate::skeleton::{choose_branches, materialize, selection_for, SrcChar};
use crate::xml::{parse_file, Elem, MNode};

/// 单语句变体预算（018）：choose 变体总数与文件内容线性相关，不设上界则
/// 对抗 XML 算力无界——超预算只分析前段并记未完成判定（fail-closed）。
const VARIANT_BUDGET: usize = 64;

/// mapper 面的入口：`files` 按调用方给定顺序参与（报告以序号标识文件，
/// CLI 按路径字典序排序后传入以保确定性）。
pub fn analyze(dialect: Dialect, policy: &Policy, files: &[&str]) -> MapperReport {
    let engine = Engine::new(dialect, EngineOptions::default()).expect("typed dialect is valid");
    let lines: Vec<LineIndex> = files.iter().map(|s| LineIndex::new(s)).collect();

    let mut findings: Vec<MapperFinding> = Vec::new();
    let mut statements: Vec<MapperStatement> = Vec::new();
    let mut file_states: Vec<MapperFileState> = Vec::with_capacity(files.len());

    // 1. 解析全部文件；结构错误的文件没有语句也没有片段。
    for (fi, src) in files.iter().enumerate() {
        match parse_file(fi as u32, src) {
            Ok(root) => {
                let ns = root
                    .attr("namespace")
                    .map(|v| v.text())
                    .filter(|s| !s.trim().is_empty());
                if ns.is_none() {
                    findings.push(
                        MapperFinding::new(
                            MapperCode::NamespaceMissing,
                            fi as u32,
                            Params::default(),
                        )
                        .with_location(lines[fi].span(
                            src,
                            root.range.0,
                            root.range.1,
                        )),
                    );
                }
                file_states.push(MapperFileState {
                    root: Some(root),
                    analysis_complete: ns.is_some(),
                    namespace: ns,
                    statement_count: 0,
                });
            }
            Err(fail) => {
                findings.push(
                    MapperFinding::new(
                        MapperCode::XmlUnparsable,
                        fi as u32,
                        param1("detail", fail.detail),
                    )
                    .with_location(lines[fi].span(src, 0, src.len() as u32)),
                );
                file_states.push(MapperFileState {
                    root: None,
                    namespace: None,
                    analysis_complete: false,
                    statement_count: 0,
                });
            }
        }
    }

    // 2. 片段注册表（全部文件先收集——跨文件 include 按文件全集解析）。
    let mut frags = Fragments::default();
    for state in &file_states {
        if let (Some(root), Some(ns)) = (&state.root, &state.namespace) {
            frags.extend(&collect_fragments(root, ns, &mut findings, files, &lines));
        }
    }
    let cx = ExpandCx {
        frags: &frags,
        files,
        lines: &lines,
    };

    // 3. 语句收集：select/insert/update/delete；insert/update 的 selectKey 独立成条。
    let mut stmts_src: Vec<StmtSrc> = Vec::new();
    for (fi, state) in file_states.iter().enumerate() {
        let Some(root) = &state.root else { continue };
        for child in &root.children {
            let MNode::Elem(e) = child else { continue };
            match e.name.as_str() {
                "sql" | "cache-ref" | "cache" | "parameterMap" | "resultMap" => {}
                "select" | "insert" | "update" | "delete" => {
                    collect_statement(e, &mut stmts_src, &mut findings, files, &lines);
                }
                _ => {
                    findings.push(
                        MapperFinding::new(
                            MapperCode::UnknownElement,
                            fi as u32,
                            param1("element", e.name.clone()),
                        )
                        .with_location(lines[fi].span(files[fi], e.range.0, e.range.1)),
                    );
                }
            }
        }
    }

    // 3.5 重复 id 检测（018）：MyBatis 装载期对重复 (ns, id, databaseId) 整仓拒载，
    // 静态面同口径报 error——不是跳过分析，判定照做，finding 驱动 verdict。
    let mut seen_stmt_ids: BTreeSet<(String, String, Option<String>)> = BTreeSet::new();
    for (idx, s) in stmts_src.iter().enumerate() {
        let Some(ns) = &file_states[s.file as usize].namespace else {
            continue;
        };
        let key = (ns.clone(), s.id.clone(), s.dbid.clone());
        if !seen_stmt_ids.insert(key) {
            let mut params = Params::from([
                ("kind".to_string(), ParamValue::Str("statement".to_string())),
                ("namespace".to_string(), ParamValue::Str(ns.clone())),
                ("id".to_string(), ParamValue::Str(s.id.clone())),
            ]);
            if let Some(dbid) = &s.dbid {
                params.insert("database_id".to_string(), ParamValue::Str(dbid.clone()));
            }
            findings.push(
                MapperFinding::new(MapperCode::DuplicateId, s.file, params)
                    .with_statement(idx)
                    .with_location(lines[s.file as usize].span(
                        files[s.file as usize],
                        s.elem_range.0,
                        s.elem_range.1,
                    )),
            );
        }
    }
    for ((ns, id, dbid), elems) in frags.duplicates() {
        for e in elems.into_iter().skip(1) {
            let mut params = Params::from([
                ("kind".to_string(), ParamValue::Str("fragment".to_string())),
                ("namespace".to_string(), ParamValue::Str(ns.clone())),
                ("id".to_string(), ParamValue::Str(id.clone())),
            ]);
            if let Some(d) = &dbid {
                params.insert("database_id".to_string(), ParamValue::Str(d.clone()));
            }
            findings.push(
                MapperFinding::new(MapperCode::DuplicateId, e.file, params).with_location(
                    lines[e.file as usize].span(files[e.file as usize], e.range.0, e.range.1),
                ),
            );
        }
    }

    // 4. 逐语句：展开 → 物化变体 → 逐骨架过内核。
    for (idx, s) in stmts_src.iter().enumerate() {
        let fi = s.file as usize;
        let mut analyzed = true;
        let mut skeletons: Vec<SkeletonResult> = Vec::new();
        if file_states[fi].namespace.is_none() {
            analyzed = false; // 文件级 NAMESPACE_MISSING 已报
        } else if let Some(lang) = &s.lang {
            findings.push(
                MapperFinding::new(
                    MapperCode::LangUnsupported,
                    s.file,
                    param1("lang", lang.clone()),
                )
                .with_statement(idx)
                .with_location(lines[fi].span(
                    files[fi],
                    s.elem_range.0,
                    s.elem_range.1,
                )),
            );
            analyzed = false;
        } else {
            let ns = file_states[fi].namespace.as_deref().expect("checked above");
            let empty_vars = Vars::default();
            let mut path = Vec::new();
            let (content, expansion_complete) = expand_children_checked(
                &s.content,
                ns,
                s.dbid.as_deref(),
                &empty_vars,
                &cx,
                &mut path,
                &mut findings,
            );
            if !expansion_complete {
                analyzed = false;
            }
            let mut branches = Vec::new();
            choose_branches(&content, &mut branches);
            let variant_count = 1 + branches
                .iter()
                .map(|(_, c)| c.saturating_sub(1))
                .sum::<usize>();
            if variant_count > VARIANT_BUDGET {
                analyzed = false; // 没算完的变体不记通过（fail-closed）
                let params = Params::from([
                    (
                        "count".to_string(),
                        ParamValue::Str(variant_count.to_string()),
                    ),
                    (
                        "budget".to_string(),
                        ParamValue::Str(VARIANT_BUDGET.to_string()),
                    ),
                ]);
                findings.push(
                    MapperFinding::new(MapperCode::VariantBudgetExceeded, s.file, params)
                        .with_statement(idx)
                        .with_location(lines[fi].span(files[fi], s.elem_range.0, s.elem_range.1)),
                );
            }
            let mut primary_empty = true;
            for variant in 0..variant_count.min(VARIANT_BUDGET) {
                let sel = selection_for(&branches, variant);
                let m = materialize(&content, &sel, &lines);
                for rf in m.findings {
                    let span = lines[rf.file as usize].span(
                        files[rf.file as usize],
                        rf.range.0,
                        rf.range.1,
                    );
                    findings.push(
                        MapperFinding::new(rf.code, rf.file, rf.params)
                            .with_statement(idx)
                            .with_location(span),
                    );
                }
                if m.skeleton.text.trim().is_empty() {
                    continue;
                }
                primary_empty = false;
                let rep = engine.check(&m.skeleton.text, policy);
                let kf: Vec<SkeletonFinding> = rep
                    .findings
                    .iter()
                    .map(|f| map_kernel_finding(f, &m.skeleton.pieces, s, files, &lines))
                    .collect();
                skeletons.push(SkeletonResult {
                    verdict: rep.verdict,
                    reason: rep.reason,
                    findings: kf,
                });
            }
            if primary_empty {
                findings.push(
                    MapperFinding::new(MapperCode::EmptyStatement, s.file, Params::default())
                        .with_statement(idx)
                        .with_location(lines[fi].span(files[fi], s.elem_range.0, s.elem_range.1)),
                );
                analyzed = false;
            }
        }
        statements.push(MapperStatement {
            index: idx,
            file: s.file,
            id: s.id.clone(),
            kind: s.kind,
            database_id: s.dbid.clone(),
            skeleton_count: skeletons.len(),
            analyzed,
            skeletons,
        });
        file_states[fi].statement_count += 1;
        file_states[fi].analysis_complete &= analyzed;
    }

    // 5. 去重：foreach 两轮与跨变体的重复（同一码 + 同一源字节段 + 同 message）。
    dedupe_findings(&mut findings);
    for st in &mut statements {
        let mut seen = BTreeSet::new();
        for sk in &mut st.skeletons {
            sk.findings.retain(|f| {
                seen.insert((
                    f.code.word().to_string(),
                    f.location.as_ref().map(|l| (l.start.offset, l.end.offset)),
                    f.message.clone(),
                ))
            });
        }
    }

    // 6. 文件汇总与报告。
    let mut finding_counts = vec![0usize; file_states.len()];
    for finding in &findings {
        finding_counts[finding.file as usize] += 1;
    }
    let mut files_out: Vec<MapperFileReport> = Vec::with_capacity(file_states.len());
    for (fi, state) in file_states.iter().enumerate() {
        files_out.push(MapperFileReport {
            index: fi as u32,
            statement_count: state.statement_count,
            finding_count: finding_counts[fi],
            analyzed: state.analysis_complete,
        });
    }
    MapperReport::build(dialect, findings, statements, files.len(), files_out)
}

struct MapperFileState {
    root: Option<Elem>,
    namespace: Option<String>,
    analysis_complete: bool,
    statement_count: usize,
}

/// 单条语句（analyze 内部形态）。
struct StmtSrc {
    file: u32,
    id: String,
    kind: MapperStatementKind,
    dbid: Option<String>,
    elem_range: (u32, u32),
    content: Vec<MNode>,
    lang: Option<String>,
}

/// 语句（含 selectKey 拆分）收集。
#[allow(clippy::too_many_arguments)]
fn collect_statement(
    e: &Elem,
    out: &mut Vec<StmtSrc>,
    findings: &mut Vec<MapperFinding>,
    files: &[&str],
    lines: &[LineIndex],
) {
    fn kind_of(name: &str) -> MapperStatementKind {
        match name {
            "insert" => MapperStatementKind::Insert,
            "update" => MapperStatementKind::Update,
            "delete" => MapperStatementKind::Delete,
            _ => MapperStatementKind::Select,
        }
    }
    let Some(id) = e.attr("id") else {
        findings.push(finding_at(
            MapperCode::XmlUnparsable,
            e.file,
            param1(
                "detail",
                format!("<{}> statement without id attribute", e.name),
            ),
            e,
            files,
            lines,
        ));
        return;
    };
    let lang = e.attr("lang").map(|v| v.text()).filter(|s| !s.is_empty());
    // selectKey：insert/update 的独立子语句（id = 父 id + "!selectKey"，同 MyBatis
    // 注册名）；其余语句类型里的 selectKey 按 DTD 视为未知元素。
    let mut content = Vec::new();
    let mut select_keys = Vec::new();
    for node in &e.children {
        match node {
            MNode::Elem(x) if x.name == "selectKey" => {
                if matches!(e.name.as_str(), "insert" | "update") {
                    select_keys.push(x.clone());
                } else {
                    findings.push(finding_at(
                        MapperCode::UnknownElement,
                        x.file,
                        param1("element", "selectKey"),
                        x,
                        files,
                        lines,
                    ));
                }
            }
            other => content.push(other.clone()),
        }
    }
    out.push(StmtSrc {
        file: e.file,
        id: id.text(),
        kind: kind_of(&e.name),
        dbid: e.attr("databaseId").map(|v| v.text()),
        elem_range: e.range,
        content,
        lang,
    });
    for key in &select_keys {
        // selectKey 没有 id 属性（DTD 不定义）；注册名由父语句 id 派生。
        out.push(StmtSrc {
            file: key.file,
            id: format!("{}!selectKey", id.text()),
            kind: MapperStatementKind::SelectKey,
            dbid: key.attr("databaseId").map(|v| v.text()),
            elem_range: key.range,
            content: key.children.clone(),
            lang: key.attr("lang").map(|v| v.text()).filter(|s| !s.is_empty()),
        });
    }
}

/// 内核 finding 的骨架坐标 → 源文件坐标。
fn map_kernel_finding(
    f: &liannu::Finding,
    pieces: &[skeleton::Piece],
    stmt: &StmtSrc,
    files: &[&str],
    lines: &[LineIndex],
) -> SkeletonFinding {
    let location = match &f.location {
        Some(span) => {
            let (sf, ss) = map_offset(pieces, span.start.offset, stmt.file, stmt.elem_range);
            let (ef, se) = map_offset(pieces, span.end.offset, stmt.file, stmt.elem_range);
            Some(Span {
                start: lines[sf as usize].position(files[sf as usize], ss),
                end: lines[ef as usize].position(files[ef as usize], se),
            })
        }
        None => Some(lines[stmt.file as usize].span(
            files[stmt.file as usize],
            stmt.elem_range.0,
            stmt.elem_range.1,
        )),
    };
    SkeletonFinding {
        code: f.code,
        severity: f.severity,
        message: f.message.clone(),
        statement: f.statement,
        location,
        params: f.params.clone(),
        suggestion: f.suggestion.clone(),
    }
}

/// 骨架字节偏移 → (文件, 源字节)。合成片映射到锚区间内（按骨架内偏移钳制）。
fn map_offset(
    pieces: &[skeleton::Piece],
    offset: usize,
    fallback_file: u32,
    fallback_range: (u32, u32),
) -> (u32, u32) {
    let offset = offset as u32;
    let piece = pieces
        .iter()
        .find(|p| offset >= p.sk_start && offset < p.sk_end)
        .or_else(|| pieces.last());
    match piece {
        Some(p) => {
            let delta = offset.saturating_sub(p.sk_start);
            match p.src {
                SrcChar::File {
                    file,
                    offset: start,
                } => (file, start.saturating_add(delta)),
                SrcChar::Synth {
                    file,
                    anchor: (a0, a1),
                } => {
                    let anchor_len = a1.saturating_sub(a0);
                    (file, a0.saturating_add(delta.min(anchor_len)))
                }
            }
        }
        None => (fallback_file, fallback_range.0),
    }
}

/// 去重：同一 (码, 文件, 语句, 源字节段, message) 只保留一条。
fn dedupe_findings(findings: &mut Vec<MapperFinding>) {
    let mut seen = BTreeSet::new();
    findings.retain(|f| {
        seen.insert((
            f.code.word().to_string(),
            f.file,
            f.statement,
            f.location.as_ref().map(|l| (l.start.offset, l.end.offset)),
            f.message.clone(),
        ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use liannu::Verdict;

    fn analyze_one(src: &str) -> MapperReport {
        let policy = Policy::new(liannu::PolicyDoc::default(), Dialect::Mysql).expect("policy");
        analyze(Dialect::Mysql, &policy, &[src])
    }

    /// 030（delta「值绑定不触发 DOLLAR」）：纯 `#{}` 值绑定是参数化形态，
    /// 不产生 `DOLLAR`，整报告放行。
    #[test]
    fn bind_only_mapper_has_no_dollar_finding() {
        let src = r#"<mapper namespace="ok"><select id="s">SELECT * FROM t WHERE id = #{id}</select></mapper>"#;
        let report = analyze_one(src);
        assert_eq!(report.verdict, Verdict::Pass, "{}", report.reason);
        assert!(
            report.findings.iter().all(|f| f.code != MapperCode::Dollar),
            "bind-only mapper must not raise DOLLAR: {:?}",
            report.findings
        );
    }

    #[test]
    fn file_status_and_counts_cover_mapper_structure_edges() {
        let sources = [
            r#"<mapper namespace="broken"><select id="s">SELECT 1</mapper>"#,
            r#"<mapper><select id="s">SELECT 1</select></mapper>"#,
            r#"<mapper namespace="empty"/>"#,
            r#"<mapper namespace="missing"><select>SELECT 1</select></mapper>"#,
            r#"<mapper namespace="keys"><insert id="save">INSERT INTO t VALUES (1)<selectKey keyProperty="id" resultType="int">SELECT 1</selectKey></insert></mapper>"#,
            r#"<mapper namespace="lang"><select id="s" lang="kotlin">SELECT 1</select></mapper>"#,
            r#"<mapper namespace="unknown"><mystery/></mapper>"#,
        ];
        let policy = Policy::new(liannu::PolicyDoc::default(), Dialect::Mysql).expect("policy");
        let report = analyze(Dialect::Mysql, &policy, &sources);

        assert_eq!(report.files.len(), sources.len());
        assert_eq!(
            report.files[0],
            MapperFileReport {
                index: 0,
                statement_count: 0,
                finding_count: 1,
                analyzed: false,
            }
        );
        assert_eq!(
            report.files[1],
            MapperFileReport {
                index: 1,
                statement_count: 1,
                finding_count: 1,
                analyzed: false,
            }
        );
        assert_eq!(
            report.files[2],
            MapperFileReport {
                index: 2,
                statement_count: 0,
                finding_count: 0,
                analyzed: true,
            }
        );
        assert_eq!(
            report.files[3],
            MapperFileReport {
                index: 3,
                statement_count: 0,
                finding_count: 1,
                analyzed: true,
            }
        );
        assert_eq!(report.files[4].statement_count, 2);
        assert!(report.files[4].analyzed);
        assert!(report.statements.iter().any(|statement| {
            statement.file == 4
                && statement.id == "save!selectKey"
                && statement.kind == MapperStatementKind::SelectKey
        }));
        assert_eq!(
            report.files[5],
            MapperFileReport {
                index: 5,
                statement_count: 1,
                finding_count: 1,
                analyzed: false,
            }
        );
        assert_eq!(
            report.files[6],
            MapperFileReport {
                index: 6,
                statement_count: 0,
                finding_count: 1,
                analyzed: true,
            }
        );
        assert!(report
            .statements
            .iter()
            .all(|statement| { statement.file != 5 || !statement.analyzed }));
    }

    #[test]
    fn per_file_finding_count_uses_deduped_top_level_findings_only() {
        let src = r#"<mapper namespace="com.a.M">
  <sql id="body">SELECT LOAD_FILE('/tmp/x') ${input}</sql>
  <select id="s">
    <choose>
      <when test="enabled"><include refid="body"/></when>
      <otherwise><include refid="body"/></otherwise>
    </choose>
  </select>
  <mystery/>
</mapper>"#;
        let report = analyze_one(src);
        let top_level_count = report
            .findings
            .iter()
            .filter(|finding| finding.file == 0)
            .count();
        let nested_count: usize = report
            .statements
            .iter()
            .filter(|statement| statement.file == 0)
            .flat_map(|statement| &statement.skeletons)
            .map(|skeleton| skeleton.findings.len())
            .sum();

        assert_eq!(top_level_count, 2, "{:?}", report.findings);
        assert_eq!(
            report
                .findings
                .iter()
                .filter(|finding| finding.code == MapperCode::Dollar)
                .count(),
            1,
            "同一片段跨 choose 变体的 finding 只计一次"
        );
        assert!(nested_count > 0, "内核问题应留在 skeleton findings 中");
        assert_eq!(report.files[0].finding_count, top_level_count);
        assert!(report.files[0].finding_count < top_level_count + nested_count);
    }

    #[test]
    fn duplicate_statement_id_is_reported_once_and_both_still_analyzed() {
        let src = r#"<mapper namespace="com.a.M">
  <select id="s">SELECT 1</select>
  <select id="s">SELECT 2</select>
  <select id="t">SELECT 3</select>
</mapper>"#;
        let r = analyze_one(src);
        let dups: Vec<_> = r
            .findings
            .iter()
            .filter(|f| f.code.word() == "DUPLICATE_ID")
            .collect();
        assert_eq!(dups.len(), 1, "{:?}", r.findings);
        assert_eq!(dups[0].statement, Some(1), "finding 指向第二次出现");
        assert_eq!(r.verdict, Verdict::Error);
        assert_eq!(r.statement_count, 3);
        assert!(r.statements.iter().all(|s| s.analyzed), "判定照做不跳过");
        assert!(r.files[0].analyzed, "重复 id 问题不表示文件未分析");
    }

    #[test]
    fn duplicate_fragment_id_points_at_second_and_has_no_statement() {
        let src = r#"<mapper namespace="com.a.M">
  <sql id="cols">a, b</sql>
  <sql id="cols">a, b, c</sql>
  <select id="s">SELECT <include refid="cols"/> FROM t</select>
</mapper>"#;
        let r = analyze_one(src);
        let dups: Vec<_> = r
            .findings
            .iter()
            .filter(|f| f.code.word() == "DUPLICATE_ID")
            .collect();
        assert_eq!(dups.len(), 1, "{:?}", r.findings);
        assert_eq!(dups[0].statement, None);
        assert!(dups[0].message.contains("<sql>"), "{}", dups[0].message);
        assert_eq!(r.verdict, Verdict::Error);
    }

    #[test]
    fn same_id_different_database_id_coexists() {
        let src = r#"<mapper namespace="com.a.M">
  <select id="s" databaseId="v1">SELECT 1</select>
  <select id="s" databaseId="v2">SELECT 2</select>
  <select id="s">SELECT 3</select>
</mapper>"#;
        let r = analyze_one(src);
        assert!(
            !r.findings.iter().any(|f| f.code.word() == "DUPLICATE_ID"),
            "databaseId 变体共存不报: {:?}",
            r.findings
        );
        assert_eq!(r.verdict, Verdict::Pass);
        assert!(r.statements.iter().all(|s| s.analyzed));
    }

    #[test]
    fn variant_budget_truncates_and_fails_closed() {
        let mut src =
            String::from(r#"<mapper namespace="com.a.M"><select id="big">SELECT 1 <choose>"#);
        for i in 0..65 {
            src.push_str(&format!(r#"<when test="a{i}">{i}</when>"#));
        }
        src.push_str("</choose></select></mapper>");
        let r = analyze_one(&src);
        assert!(r
            .findings
            .iter()
            .any(|f| f.code.word() == "VARIANT_BUDGET_EXCEEDED"));
        assert_eq!(r.verdict, Verdict::Error);
        let st = &r.statements[0];
        assert!(!st.analyzed, "超预算语句记未完成");
        assert_eq!(st.skeleton_count, 64, "只产出预算内变体");
    }

    #[test]
    fn variant_budget_edge_is_not_triggered() {
        // 64 个变体（1 + 63）恰在预算内：完整分析、不报。
        let mut src =
            String::from(r#"<mapper namespace="com.a.M"><select id="edge">SELECT 1 <choose>"#);
        for i in 0..64 {
            src.push_str(&format!(r#"<when test="a{i}">{i}</when>"#));
        }
        src.push_str("</choose></select></mapper>");
        let r = analyze_one(&src);
        assert!(r
            .findings
            .iter()
            .all(|f| f.code.word() != "VARIANT_BUDGET_EXCEEDED"));
        assert!(r.statements[0].analyzed);
        assert_eq!(r.statements[0].skeleton_count, 64);
    }
}
