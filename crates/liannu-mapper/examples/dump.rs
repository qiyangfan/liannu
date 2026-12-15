//! 调试示例：直接驱动抽取管线，打印每条语句的骨架文本（实现期排查用）。
//! 运行：cargo run -p liannu-mapper --example dump -- <文件>

#![allow(clippy::disallowed_methods)]

use liannu_mapper::expand::{collect_fragments, expand_children, Fragments, Vars};
use liannu_mapper::skeleton::{choose_branches, materialize, selection_for};
use liannu_mapper::xml::{parse_file, MNode};

fn main() {
    let path = std::env::args().nth(1).expect("usage: dump <file>");
    let src = std::fs::read_to_string(&path).expect("read");
    let root = parse_file(0, &src).expect("parse");
    let ns = root.attr("namespace").map(|v| v.text()).unwrap_or_default();
    let mut findings = Vec::new();
    let lines = vec![liannu_mapper::position::LineIndex::new(&src)];
    let mut frags = Fragments::default();
    frags.extend(&collect_fragments(
        &root,
        &ns,
        &mut findings,
        &[&src],
        &lines,
    ));
    for f in &findings {
        println!("finding {} {:?}", f.code.word(), f.params);
    }
    for child in &root.children {
        let MNode::Elem(e) = child else { continue };
        if !matches!(e.name.as_str(), "select" | "insert" | "update" | "delete") {
            continue;
        }
        println!("== {} id={:?}", e.name, e.attr("id").map(|v| v.text()));
        let content: Vec<MNode> = e.children.clone();
        let vars = Vars::default();
        let mut path = Vec::new();
        let cx = liannu_mapper::expand::ExpandCx {
            frags: &frags,
            files: &[&src],
            lines: &lines,
        };
        let expanded = expand_children(&content, &ns, None, &vars, &cx, &mut path, &mut findings);
        let mut branches = Vec::new();
        choose_branches(&expanded, &mut branches);
        let variants = 1 + branches
            .iter()
            .map(|(_, c)| c.saturating_sub(1))
            .sum::<usize>();
        for v in 0..variants {
            let sel = selection_for(&branches, v);
            let m = materialize(&expanded, &sel, &lines);
            println!("  skeleton[{v}]: {:?}", m.skeleton.text);
            for rf in &m.findings {
                println!("    event {} {:?}", rf.code.word(), rf.params);
            }
        }
    }
}
