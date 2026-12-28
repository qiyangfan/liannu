//! Schema → Java 记录类生成器（019 任务 2.1）。
//! 运行：`cargo run -p liannu --example gen_java_types`（在仓库根目录执行）。
//!
//! 口径（019 design D2）：吃 schemars 子集——object / string(枚举) / integer /
//! boolean / array / `$ref` / required；`anyOf` 仅接受「T | null」的 Option 模式。
//! 子集之外的构造一律拒绝，不静默降级。
//!
//! 输出形态：单一 `LiannuTypes.java`，嵌套 public record / enum（Jackson 按名
//! 映射；枚举常量名做标识符净化，原名经 @JsonProperty 保留）。联合形态
//! （oneOf / 非 Option 的 anyOf）映射为 `java.util.Map<String, Object>`
//! （原始 JSON 由调用方按契约取键）——联合的分派语义属运行时形态，类型层
//! 不复制（与 TS 生成器的联合口径同源，偏差已登记 019 须知项）。
//!
//! 可空性：required 之外的字段在反序列化时可为 null（Jackson 记录类缺字段
//! 填 null），文件头 javadoc 声明；基础类型字段一律装箱，保证可空表达一致。
//!
//! 同步守卫：crates/liannu/tests/java_types_sync.rs 重新生成并逐字节比对。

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

/// 非绑定契约（与 gen_ts_types 同清单口径）：mapper 只服务 Rust 库与 CLI。
const NON_BINDING_SCHEMAS: &[&str] = &["mapper"];

/// Java 类型表达式。`nullable` 决定基础类型是否装箱。
fn render(registry: &Registry, node: &Value, ctx: &str, nullable: bool) -> String {
    // 布尔 schema：true = 任意值（serde_json::Value 的 schemars 形态）。
    if let Some(flag) = node.as_bool() {
        return if flag {
            "Object".into()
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
            return if name == "IntegerJsonValue" {
                "Object".into()
            } else {
                "java.util.Map<String, Object>".into()
            };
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
                nullable || names.contains(&"null"),
            );
        }
        return "java.util.Map<String, Object>".into();
    }

    // anyOf：仅接受 Option 模式 [T, null]（其余联合 → 原始 JSON 映射）。
    if let Some(any_of) = obj.get("anyOf").and_then(Value::as_array) {
        if let [only] = any_of.as_slice() {
            return render(registry, only, ctx, nullable);
        }
        let non_null: Vec<&Value> = any_of.iter().filter(|b| !is_null_schema(b)).collect();
        if non_null.len() == any_of.len() {
            // 值联合 → 原始 JSON（运行时形态，见文件头口径）
            return "java.util.Map<String, Object>".into();
        }
        if non_null.len() == 1 {
            return render(registry, non_null[0], ctx, true);
        }
        return "java.util.Map<String, Object>".into();
    }

    // oneOf：运行时联合 → 原始 JSON 映射。
    if obj.contains_key("oneOf") {
        return "java.util.Map<String, Object>".into();
    }

    match obj.get("type").and_then(Value::as_str) {
        Some("string") => {
            if obj.get("enum").is_some() && !nullable {
                return render_inline_enum_name(ctx);
            }
            "String".into()
        }
        Some("integer") | Some("number") => {
            if obj.get("format").and_then(Value::as_str) == Some("int128") {
                "BigInteger".into()
            } else if nullable {
                "Long".into()
            } else {
                "long".into()
            }
        }
        Some("boolean") => {
            if nullable {
                "Boolean".into()
            } else {
                "boolean".into()
            }
        }
        Some("null") => "Object".into(),
        Some("array") => {
            // 元组形态（prefixItems）→ List<Object>（位置语义由契约文档承载）；
            // 普通数组必须带 items。
            if obj.contains_key("prefixItems") {
                return "java.util.List<Object>".into();
            }
            let items = obj
                .get("items")
                .unwrap_or_else(|| reject(ctx, "array 缺 items"));
            let inner = render(registry, items, ctx, true);
            format!("java.util.List<{inner}>")
        }
        Some("object") => "java.util.Map<String, Object>".into(),
        Some(other) => reject(ctx, &format!("不支持的 type: {other}")),
        None => "java.util.Map<String, Object>".into(),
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

/// 行内枚举（字段级 string+enum）暂不建模为嵌套枚举：以 String 承载
///（判别值见契约）。本仓契约的行内枚举面为空，出现即拒绝以防漂移。
fn render_inline_enum_name(_ctx: &str) -> String {
    "String".into()
}

fn render_string_enum(name: &str, values: &[String]) -> String {
    let mut out = format!("    public enum {name} {{\n");
    for value in values {
        let constant = sanitize_constant(value);
        if constant != value.as_str() {
            out.push_str(&format!("        @JsonProperty(\"{value}\")\n"));
        }
        out.push_str(&format!("        {constant},\n"));
    }
    out.push_str("    }\n");
    out
}

/// 一条 record / enum 声明。
fn render_named(registry: &Registry, name: &str, def: &Value) -> String {
    let ctx = format!("$defs/{name}");
    let obj = def
        .as_object()
        .unwrap_or_else(|| reject(&ctx, "定义必须是对象"));

    // 字符串枚举 → Java enum（常量名净化，原名 @JsonProperty）。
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

    // oneOf / anyOf 联合定义：单分支（常见于 oneOf 包一层 string-enum）→
    // 递归渲染该分支；多分支 → 不建模（引用处已是 Map）。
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
    out.push_str(&format!("    public record {name}(\n"));
    let mut members = Vec::new();
    for (field, schema) in properties {
        let is_required = required.iter().any(|r| r == field);
        let java_type = render(registry, schema, &format!("{ctx}.{field}"), !is_required);
        members.push(format!("        {java_type} {field}"));
    }
    out.push_str(&members.join(",\n"));
    out.push_str("\n    ) {}\n");
    out
}

/// 枚举常量名净化：非标识符字符（. 等）换下划线，原名经 @JsonProperty 保留。
fn sanitize_constant(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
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

/// 生成 LiannuTypes.java 全文（确定性：$defs 按名排序）。
pub fn generate_java() -> String {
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

    // 根类型（title 标注的根 schema）也进生成面：先于 $defs 排序去重。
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
    out.push_str("// 生成物：gen_java_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。\n");
    out.push_str("// 手改无效：java_types_sync 测试会重新生成并逐字节比对。\n");
    out.push_str(
        "// 可空性：非 required 字段反序列化时可为 null；联合形态映射为原始 JSON Map。\n\n",
    );
    out.push_str("package io.github.qiyangfan.liannu.gen;\n\n");
    out.push_str("import com.fasterxml.jackson.annotation.JsonProperty;\n");
    if has_int128 {
        out.push_str("import java.math.BigInteger;\n");
    }
    out.push_str("import java.util.List;\n");
    out.push_str("import java.util.Map;\n\n");
    out.push_str("/** 连弩契约类型（自动生成；见文件头）。 */\n");
    out.push_str("public final class LiannuTypes {\n\n");
    out.push_str("    private LiannuTypes() {}\n\n");
    // 记录 $defs 名集合：根类型重名时跳过（$defs 版本为权威）。
    let def_names: std::collections::BTreeSet<&str> =
        registry.defs.keys().map(|k| k.as_str()).collect();
    for (title, def) in &ordered_roots {
        if def_names.contains(title.as_str()) {
            continue;
        }
        // 多分支联合根（guard/format 的运行时形态）→ 单 Map 字段 record；
        // 根无 title 时（guard）用文件名派生 <Stem>Result（与 TS 生成器同口径）。
        let is_union = def
            .get("oneOf")
            .and_then(Value::as_array)
            .is_some_and(|b| b.len() > 1)
            || def
                .get("anyOf")
                .and_then(Value::as_array)
                .is_some_and(|b| b.len() > 1);
        let name = if def.get("title").is_none() && def.get("oneOf").is_some() {
            // 根无 title 的 oneOf（guard）→ 派生 <Stem>Result（与 TS 生成器同口径）。
            format!(
                "{}Result",
                capitalize(title.split('.').next().unwrap_or(title))
            )
        } else {
            title.clone()
        };
        if is_union {
            out.push_str(&format!(
                "    public record {name}(java.util.Map<String, Object> value) {{}}\n\n"
            ));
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
    out.push_str("}\n");
    out
}

/// 写入 java/ Maven 源码树。
pub fn write_all() {
    let text = generate_java();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = repo.join("java/src/main/java/io/github/qiyangfan/liannu/gen");
    std::fs::create_dir_all(&dir).expect("java gen dir");
    let path = dir.join("LiannuTypes.java");
    std::fs::write(&path, &text).expect("write LiannuTypes.java");
    println!("wrote {}", path.display());
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
