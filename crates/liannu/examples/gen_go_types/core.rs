//! Schema → Go 结构体生成器（019 任务 2.2）。
//! 运行：`cargo run -p liannu --example gen_go_types`（在仓库根目录执行）。
//!
//! 口径（019 design D3）：与 gen_java_types 同一 schemars 子集；映射差异——
//! 可空字段用指针（*T，json tag 带 omitempty）、行内对象与联合形态统一为
//! `json.RawMessage`（原始字节，调用方按契约取键；json.Marshal 重新序列化
//! 不保证逐字节一致，逐字节文本走各操作的 Raw() 方法——ADR-0050 口径）。
//! 字符串枚举 → 命名 string 类型 + 常量（常量名净化，原名保留在值里）。
//!
//! 同步守卫：crates/liannu/tests/go_types_sync.rs 重新生成并逐字节比对。

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

fn contracts_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts")
}

fn reject(context: &str, detail: &str) -> ! {
    panic!("schema 子集外的构造，拒绝生成：{context}: {detail}")
}

fn contains_format(node: &Value, format: &str) -> bool {
    match node {
        Value::Object(object) => {
            object.get("format").and_then(Value::as_str) == Some(format)
                || object.values().any(|value| contains_format(value, format))
        }
        Value::Array(items) => items.iter().any(|value| contains_format(value, format)),
        _ => false,
    }
}

struct Registry {
    defs: BTreeMap<String, Value>,
}

impl Registry {
    fn merge_defs(&mut self, file: &str, value: &Value) {
        let Some(defs) = value.get("$defs").and_then(Value::as_object) else {
            return;
        };
        for (name, def) in defs {
            if let Some(existing) = self.defs.get(name) {
                if existing != def {
                    reject(file, &format!("重名类型 {name} 在多个契约中内容不一致"));
                }
            } else {
                self.defs.insert(name.clone(), def.clone());
            }
        }
    }
}

const NON_BINDING_SCHEMAS: &[&str] = &["mapper"];

fn render(registry: &Registry, node: &Value, ctx: &str, pointer: bool) -> String {
    if let Some(flag) = node.as_bool() {
        return if flag {
            "json.RawMessage".into()
        } else {
            reject(ctx, "false schema 不可表达")
        };
    }
    let obj = node
        .as_object()
        .unwrap_or_else(|| reject(ctx, "schema 节点必须是对象"));

    if let Some(reference) = obj.get("$ref").and_then(Value::as_str) {
        let name = reference
            .strip_prefix("#/$defs/")
            .unwrap_or_else(|| reject(ctx, &format!("$ref 只接受 #/$defs/ 前缀：{reference}")));
        // 指向多分支联合（运行时形态）的引用 → 原始 JSON，不建模。
        if registry.defs.get(name).is_some_and(|definition| {
            definition.get("oneOf").is_some() || definition.get("anyOf").is_some()
        }) && !registry
            .defs
            .get(name)
            .is_some_and(|definition| string_enum_values(definition).is_some())
        {
            return "json.RawMessage".into();
        }
        if pointer {
            return format!("*{name}");
        }
        return name.to_string();
    }

    if let Some(types) = obj.get("type").and_then(Value::as_array) {
        let names: Vec<&str> = types
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .unwrap_or_else(|| reject(ctx, "type array 项必须是字符串"))
            })
            .collect();
        let non_null: Vec<&str> = names
            .iter()
            .copied()
            .filter(|name| *name != "null")
            .collect();
        if non_null.len() == 1 {
            let mut normalized = obj.clone();
            normalized.insert("type".to_string(), Value::String(non_null[0].to_string()));
            return render(
                registry,
                &Value::Object(normalized),
                ctx,
                pointer || names.contains(&"null"),
            );
        }
        if non_null.is_empty() {
            return "json.RawMessage".into();
        }
        return "json.RawMessage".into();
    }

    if let Some(any_of) = obj.get("anyOf").and_then(Value::as_array) {
        let non_null: Vec<&Value> = any_of.iter().filter(|b| !is_null_schema(b)).collect();
        if non_null.len() == 1 && non_null.len() != any_of.len() {
            return render(registry, non_null[0], ctx, true);
        }
        return "json.RawMessage".into();
    }

    if obj.contains_key("oneOf") {
        return "json.RawMessage".into();
    }

    match obj.get("type").and_then(Value::as_str) {
        Some("string") => {
            if pointer {
                "*string".into()
            } else {
                "string".into()
            }
        }
        Some("integer") | Some("number") => {
            if obj.get("format").and_then(Value::as_str) == Some("int128") {
                "*big.Int".into()
            } else if pointer {
                "*int64".into()
            } else {
                "int64".into()
            }
        }
        Some("boolean") => {
            if pointer {
                "*bool".into()
            } else {
                "bool".into()
            }
        }
        Some("null") => "json.RawMessage".into(),
        Some("array") => {
            let inner = if obj.contains_key("prefixItems") {
                "any".to_string()
            } else {
                let items = obj
                    .get("items")
                    .unwrap_or_else(|| reject(ctx, "array 缺 items"));
                render(registry, items, ctx, false)
            };
            format!("[]{inner}")
        }
        Some("object") | None => {
            if obj.get("properties").is_some() || obj.get("additionalProperties").is_some() {
                "map[string]json.RawMessage".into()
            } else {
                "json.RawMessage".into()
            }
        }
        Some(other) => reject(ctx, &format!("不支持的 type: {other}")),
    }
}

fn is_null_schema(node: &Value) -> bool {
    node.get("type").and_then(Value::as_str) == Some("null")
}

fn string_enum_values(node: &Value) -> Option<Vec<String>> {
    let obj = node.as_object()?;
    if obj.get("type").and_then(Value::as_str) == Some("string") {
        if let Some(values) = obj.get("enum").and_then(Value::as_array) {
            return values
                .iter()
                .map(|value| value.as_str().map(str::to_string))
                .collect();
        }
        return obj
            .get("const")
            .and_then(Value::as_str)
            .map(|value| vec![value.to_string()]);
    }
    let variants = obj.get("oneOf")?.as_array()?;
    if variants.is_empty() {
        return None;
    }
    let mut values = Vec::new();
    for variant in variants {
        values.extend(string_enum_values(variant)?);
    }
    Some(values)
}

fn render_string_enum(name: &str, values: &[String]) -> String {
    let mut out = format!("type {name} string\n\nconst (\n");
    for value in values {
        let constant = format!("{name}{}", sanitize_constant(value));
        out.push_str(&format!("\t{constant} {name} = {}\n", go_string(value)));
    }
    out.push_str(")\n");
    out
}

/// Go 结构体 / 枚举声明。
fn render_named(registry: &Registry, name: &str, def: &Value) -> String {
    let ctx = format!("$defs/{name}");
    let obj = def
        .as_object()
        .unwrap_or_else(|| reject(&ctx, "定义必须是对象"));

    if let Some(values) = obj.get("enum").and_then(Value::as_array) {
        let strings: Vec<String> = values
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .unwrap_or_else(|| reject(&ctx, "枚举值必须是字符串"))
                    .to_string()
            })
            .collect();
        return render_string_enum(name, &strings);
    }
    if let Some(values) = string_enum_values(def) {
        return render_string_enum(name, &values);
    }

    for key in ["oneOf", "anyOf"] {
        if let Some(branches) = obj.get(key).and_then(Value::as_array) {
            let non_null: Vec<&Value> = branches
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) != Some("null"))
                .collect();
            if non_null.len() == 1 {
                return render_named(registry, name, non_null[0]);
            }
            return String::new();
        }
    }

    let Some(properties) = obj.get("properties").and_then(Value::as_object) else {
        return String::new();
    };
    let required: Vec<&str> = obj
        .get("required")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    let mut out = String::new();
    out.push_str(&format!("type {name} struct {{\n"));
    for (field, schema) in properties {
        let is_required = required.iter().any(|r| r == field);
        let go_type = render(registry, schema, &format!("{ctx}.{field}"), !is_required);
        let go_field = go_field_name(field);
        let tag = if is_required {
            format!("\t{go_field} {go_type} `json:\"{field}\"`\n")
        } else {
            format!("\t{go_field} {go_type} `json:\"{field},omitempty\"`\n")
        };
        out.push_str(&tag);
    }
    out.push_str("}\n");
    out
}

/// JSON 字段名 → 导出 Go 字段名：snake_case 转 PascalCase；Go 关键字追加
/// 下划线逃逸（tag 保留原名，序列化不受影响）。
fn go_field_name(json_name: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "type",
        "range",
        "func",
        "var",
        "const",
        "package",
        "import",
        "return",
        "if",
        "else",
        "for",
        "switch",
        "case",
        "default",
        "break",
        "continue",
        "goto",
        "map",
        "chan",
        "interface",
        "select",
        "struct",
        "defer",
        "go",
        "fallthrough",
    ];
    let pascal: String = json_name
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
                None => String::new(),
            }
        })
        .collect();
    let mut candidate = if pascal.is_empty() {
        "Field".to_string()
    } else {
        pascal
    };
    if KEYWORDS.contains(&candidate.to_lowercase().as_str()) {
        candidate.push('_');
    }
    candidate
}

fn go_string(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

fn sanitize_constant(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("_{cleaned}")
    } else {
        cleaned
    }
}

/// 生成 types_gen.go 全文（确定性：$defs 按名排序）。
pub fn generate_go() -> String {
    let dir = contracts_dir();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .expect("contracts dir")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| {
            p.extension().is_some_and(|ext| ext == "json")
                && !p
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .strip_suffix(".schema.json")
                    .map(|stem| NON_BINDING_SCHEMAS.contains(&stem.to_string().as_str()))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut registry = Registry {
        defs: BTreeMap::new(),
    };
    for file in &files {
        let value: Value = serde_json::from_str(
            &std::fs::read_to_string(file).unwrap_or_else(|e| panic!("read {file:?}: {e}")),
        )
        .unwrap_or_else(|e| panic!("parse {file:?}: {e}"));
        registry.merge_defs(
            file.file_name().expect("name").to_string_lossy().as_ref(),
            &value,
        );
    }

    // 根类型（title 标注的根 schema）：多分支联合根 → RawMessage 别名。
    let mut ordered_roots: Vec<(String, Value)> = Vec::new();
    for file in &files {
        let value: Value = serde_json::from_str(
            &std::fs::read_to_string(file).unwrap_or_else(|e| panic!("read {file:?}: {e}")),
        )
        .unwrap_or_else(|e| panic!("parse {file:?}: {e}"));
        // 无 title 根也进队列（oneOf 根派生 <Stem>Result；其余在渲染侧拒绝）。
        let title = value
            .get("title")
            .and_then(Value::as_str)
            .map(|s| s.to_string());
        let stem = file
            .file_stem()
            .expect("stem")
            .to_string_lossy()
            .to_string();
        ordered_roots.push((title.unwrap_or_else(|| stem.clone()), value.clone()));
    }
    let mut out = String::new();
    let has_int128 = registry
        .defs
        .values()
        .any(|definition| contains_format(definition, "int128"))
        || ordered_roots
            .iter()
            .any(|(_, definition)| contains_format(definition, "int128"));
    out.push_str(
        "// 生成物：gen_go_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。\n",
    );
    out.push_str(
        "// 手改无效：go_types_sync 测试会重新生成并逐字节比对。可空字段为指针（omitempty）。\n\n",
    );
    out.push_str("package liannu\n\nimport (\n\t\"encoding/json\"\n");
    if has_int128 {
        out.push_str("\t\"math/big\"\n");
    }
    out.push_str(")\n\n");
    let def_names: std::collections::BTreeSet<&str> =
        registry.defs.keys().map(|k| k.as_str()).collect();
    for (title, def) in &ordered_roots {
        if def_names.contains(title.as_str()) {
            continue;
        }
        let is_union = def
            .get("oneOf")
            .and_then(Value::as_array)
            .is_some_and(|b| b.len() > 1)
            || def
                .get("anyOf")
                .and_then(Value::as_array)
                .is_some_and(|b| b.len() > 1);
        let name = if def.get("title").is_none() && def.get("oneOf").is_some() {
            format!(
                "{}Result",
                capitalize(title.split('.').next().unwrap_or(title))
            )
        } else {
            title.clone()
        };
        if is_union {
            out.push_str(&format!("type {name} = json.RawMessage\n\n"));
            continue;
        }
        let text = render_named(&registry, &name, def);
        if !text.is_empty() {
            out.push_str(&text);
            out.push('\n');
        }
    }
    for (name, def) in &registry.defs {
        let text = render_named(&registry, name, def);
        if !text.is_empty() {
            out.push_str(&text);
            out.push('\n');
        }
    }
    out
}

/// 写入 go/ 模块。
pub fn write_all() {
    let text = generate_go();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = repo.join("go");
    std::fs::create_dir_all(&dir).expect("go dir");
    let path = dir.join("types_gen.go");
    std::fs::write(&path, &text).expect("write types_gen.go");
    println!("wrote {}", path.display());
}
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
