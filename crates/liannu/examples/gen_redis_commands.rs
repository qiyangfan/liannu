//! 生成 `src/redis/commands_data.rs` 静态命令登记表（034 任务 1.1）。
//! 运行：`cargo run -p liannu --example gen_redis_commands`（在仓库根目录执行）。
//!
//! 输入 = `corpus/redis/metadata/commands-8.12.json`（官方 8.12 分支
//! `src/commands/**.json` 合并快照，含命令容器元数据；输出时过滤非可执行容器项，
//! since 范围 1.0.0–8.12.0；合并口径见 change 034 research.md。
//! 排序静态表：规则判定读登记表类别而非硬编码命令名（新增命令改表不改规则）；
//! 复杂度带从官方 complexity 字符串机械推导（O(1) 前缀 = Fast，含 O(N) = Scaled，其余 Other）。
//! 字符串机械推导（O(1) 前缀 = Fast，含 O(N) = Scaled，其余 Other）。

// 生成器读语料写源码是构建期工具；零 IO 禁令针对核心库本体。
#![allow(clippy::disallowed_methods)]

use serde_json::Value;
use std::collections::BTreeMap;

fn rust_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn band(complexity: &str) -> &'static str {
    let c = complexity.trim();
    if c.starts_with("O(1)") {
        "Fast"
    } else if c.contains("O(N)") {
        "Scaled"
    } else {
        "Other"
    }
}

fn main() {
    // 破坏性命令名单（登记字段 `destructive` 的数据源）。官方元数据没有
    // DESTRUCTIVE flag，ACL 类别也无法机械推导（FLUSHALL/FLUSHDB 含 @dangerous，
    // 但 CLUSTER RESET 的 acl 为空、SCRIPT FLUSH/FUNCTION FLUSH 只含 @scripting），
    // 名单即数据单点；增删条目在此维护，重新生成即可传导到规则层。
    const DESTRUCTIVE: &[&str] = &[
        "CLUSTER RESET",
        "FLUSHALL",
        "FLUSHDB",
        "FUNCTION FLUSH",
        "SCRIPT FLUSH",
        "SFLUSH",
        "SWAPDB",
        "TRIMSLOTS",
    ];
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/redis/metadata/commands-8.12.json");
    let raw = std::fs::read_to_string(&path).expect("commands-8.12.json snapshot");
    let docs: BTreeMap<String, Value> = serde_json::from_str(&raw).expect("snapshot json");
    let source_count = docs.len();
    let mut rows: Vec<(String, Value)> = docs
        .into_iter()
        .filter(|(_, doc)| {
            !doc.get("summary")
                .and_then(Value::as_str)
                .is_some_and(|summary| summary.starts_with("A container for "))
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let container_count = source_count - rows.len();

    let mut out = String::new();
    out.push_str(
        "//! 命令登记表（生成物，勿手改）：来自 corpus/redis/metadata/commands-8.12.json。\n",
    );
    out.push_str("//! 重新生成：`cargo run -p liannu --example gen_redis_commands`。\n");
    out.push_str("//! 证据：Redis 8.12 官方 per-command JSON（command_flags / acl_categories /\n");
    out.push_str("//! complexity / arity / since 逐字段保留；复杂度带为机械推导）。\n\n");
    out.push_str("/// 官方命令元数据登记条目。\n");
    out.push_str("#[derive(Debug, Clone, Copy)]\npub(crate) struct CommandEntry {\n");
    out.push_str("    pub name: &'static str,\n    pub arity: i32,\n    /// 官方 command_flags（UPPERCASE）。\n    pub flags: &'static [&'static str],\n");
    out.push_str("    /// 官方 ACL 类别（@ 前缀，空格分隔）。\n    pub acl: &'static str,\n    /// 官方 group。\n    pub group: &'static str,\n    /// 官方 since。\n    pub since: &'static str,\n    /// 复杂度带（机械推导：Fast / Scaled / Other）。\n    pub band: Band,\n    /// 破坏性登记（自命名甄别口径：官方无 DESTRUCTIVE flag，名单见生成器）。\n    pub destructive: bool,\n    /// 登记字段依据版本化官方 Redis 命令元数据（复杂度带按 complexity 推导）。\n    pub evidence_grade: super::RedisEvidenceGrade,\n    /// 对应 Redis 8.12 官方命令 JSON 源文件。\n    pub official_source: &'static str,\n}\n\n");
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(crate) enum Band {\n    Fast,\n    Scaled,\n    Other,\n}\n\nimpl Band {\n    pub(crate) fn as_str(self) -> &'static str {\n        match self {\n            Band::Fast => \"fast\",\n            Band::Scaled => \"scaled\",\n            Band::Other => \"other\",\n        }\n    }\n}\n\n");
    out.push_str(&format!(
        "/// 官方命令元数据（Redis 8.12，{} 条可执行命令；{} 条源条目含 {} 个容器项，按名字典序）。\npub(crate) static COMMANDS: &[CommandEntry] = &[\n",
        rows.len(),
        source_count,
        container_count
    ));

    for (name, doc) in &rows {
        let arity = doc.get("arity").and_then(Value::as_i64).unwrap_or(0) as i32;
        let flags: Vec<String> = doc
            .get("command_flags")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_uppercase())
                    .collect()
            })
            .unwrap_or_default();
        let acl = doc
            .get("acl_categories")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| {
                        if s.starts_with('@') {
                            s.to_string()
                        } else {
                            format!("@{}", s.to_uppercase())
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let group = doc
            .get("group")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_uppercase();
        let since = doc
            .get("since")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let complexity = doc.get("complexity").and_then(Value::as_str).unwrap_or("");
        let source_file = doc
            .get("_source_file")
            .and_then(Value::as_str)
            .expect("every command has an official source file");
        assert!(
            source_file.ends_with(".json") && !source_file.contains('/'),
            "invalid official source file: {source_file}"
        );
        let official_source = format!(
            "https://github.com/redis/redis/blob/048c952b2e2625af56ed152431a18556804a322d/src/commands/{source_file}"
        );
        let flags_lit = flags
            .iter()
            .map(|f| format!("    {},", rust_str(f)))
            .collect::<Vec<_>>()
            .join("\n");
        let flags_block = if flags.is_empty() {
            "&[]".to_string()
        } else {
            format!("&[\n{}\n  ]", flags_lit)
        };
        let band_token = match band(complexity) {
            "Fast" => "Band::Fast",
            "Scaled" => "Band::Scaled",
            _ => "Band::Other",
        };
        let destructive = DESTRUCTIVE.binary_search(&name.as_str()).is_ok();
        out.push_str(&format!(
            "  CommandEntry {{\n    name: {},\n    arity: {},\n    flags: {},\n    acl: {},\n    group: {},\n    since: {},\n    band: {},\n    destructive: {},\n    evidence_grade: super::RedisEvidenceGrade::OfficialCommandMetadata,\n    official_source: {},\n  }},\n",
            rust_str(name),
            arity,
            flags_block,
            rust_str(&acl),
            rust_str(&group),
            rust_str(&since),
            band_token,
            destructive,
            rust_str(&official_source)
        ));
    }
    out.push_str("];\n");

    let dest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/redis/commands_data.rs");
    std::fs::write(&dest, out).expect("write commands_data.rs");
    println!("wrote {} commands -> {}", rows.len(), dest.display());
}
