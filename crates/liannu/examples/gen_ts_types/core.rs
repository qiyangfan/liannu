//! Schema → TypeScript 生成器核心（012 任务 3.2/3.3）。
//!
//! 输入：contracts/*.schema.json（Rust 类型派生，入库产物）。输出：一份 .d.ts 文本，
//! 由 example 写入 packages/wasm 与 crates/liannu-node，由 ts_types_sync 测试逐字节比对。
//!
//! 口径（design D3）：吃 schemars 子集——object / string(枚举) / integer / boolean /
//! array / `$ref` / required；`anyOf` 仅接受「T | null」的 Option 模式；`oneOf` 仅接受
//! 根级联合（guard 的运行时形态）。子集之外的构造一律拒绝并报错，不静默降级。
//!
//! 本模块被两处以 `#[path]` 方式共享：example（写盘）与 tests/ts_types_sync.rs（比对）。
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

/// contracts/ 目录（相对核心库 crate）。
fn contracts_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts")
}

/// 生成器拒绝输入时的错误形态：给出文件与构造位置，不猜。
fn reject(context: &str, detail: &str) -> ! {
    panic!("schema 子集外的构造，拒绝生成：{context}: {detail}")
}

/// 全局命名类型注册表：跨文件的 `$defs` 按名字合并，重名必须内容一致
///（同型跨文件共享，漂移即生成失败）。
struct Registry {
    defs: BTreeMap<String, Value>,
}

impl Registry {
    fn new() -> Self {
        Self {
            defs: BTreeMap::new(),
        }
    }

    fn merge_defs(&mut self, file: &str, value: &Value) {
        // 递归收集 schema 树里**所有** "$defs" 成员：schemars 对根级 oneOf 枚举
        // （如 guard——Execute/Blocked 无公共 tag）把分支的 $defs 放进分支对象而非
        // 文件顶层，只收顶层会漏掉分支内嵌的命名类型（历史缺陷：InjectedCounts
        // 只剩引用没有定义，tsc 报 TS2304）。
        match value {
            Value::Object(map) => {
                if let Some(defs) = map.get("$defs") {
                    let Some(map) = defs.as_object() else {
                        reject(file, "$defs 必须是对象");
                    };
                    for (name, def) in map {
                        if let Some(existing) = self.defs.get(name) {
                            if existing != def {
                                reject(file, &format!("重名类型 {name} 在多个契约中内容不一致"));
                            }
                        } else {
                            self.defs.insert(name.clone(), def.clone());
                        }
                    }
                }
                for (key, child) in map {
                    if key != "$defs" {
                        self.merge_defs(file, child);
                    }
                }
            }
            Value::Array(items) => {
                for child in items {
                    self.merge_defs(file, child);
                }
            }
            _ => {}
        }
    }
}

/// 渲染一个 schema 节点为 TS 类型表达式。`ctx` 用于报错定位。
fn render(registry: &Registry, node: &Value, ctx: &str) -> String {
    // 布尔 schema：true = 任意值（serde_json::Value 的 schemars 形态），false = 不可能
    if let Some(flag) = node.as_bool() {
        return if flag {
            "unknown".into()
        } else {
            "never".into()
        };
    }
    let obj = node
        .as_object()
        .unwrap_or_else(|| reject(ctx, "schema 节点必须是对象"));

    // const：serde 标签枚举的判别值
    if let Some(const_value) = obj.get("const") {
        return match const_value {
            Value::String(s) => format!("'{}'", s.replace('\'', "\\'")),
            other => other.to_string(),
        };
    }

    // $ref：命名类型
    if let Some(reference) = obj.get("$ref").and_then(Value::as_str) {
        let name = reference.strip_prefix("#/$defs/").unwrap_or_else(|| {
            reject(ctx, &format!("$ref 只接受 #/$defs/ 前缀，得到 {reference}"))
        });
        return sanitize_name(name);
    }

    if let Some(types) = obj.get("type").and_then(Value::as_array) {
        if types.is_empty() {
            reject(ctx, "type array 不能为空");
        }
        let parts: Vec<String> = types
            .iter()
            .map(|value| {
                let name = value
                    .as_str()
                    .unwrap_or_else(|| reject(ctx, "type array 项必须是字符串"));
                if name == "null" {
                    return "null".to_string();
                }
                let mut normalized = obj.clone();
                normalized.insert("type".to_string(), Value::String(name.to_string()));
                render(registry, &Value::Object(normalized), ctx)
            })
            .collect();
        return parts.join(" | ");
    }

    // anyOf：仅接受 Option 模式 [T, null]
    if let Some(any_of) = obj.get("anyOf").and_then(Value::as_array) {
        return render_option_union(registry, any_of, ctx);
    }

    match obj.get("type").and_then(Value::as_str) {
        Some("string") => {
            if let Some(enum_values) = obj.get("enum").and_then(Value::as_array) {
                let literals: Vec<String> = enum_values
                    .iter()
                    .map(|v| {
                        let s = v
                            .as_str()
                            .unwrap_or_else(|| reject(ctx, "枚举值必须是字符串"));
                        format!("'{}'", s.replace('\'', "\\'"))
                    })
                    .collect();
                return literals.join(" | ");
            }
            "string".into()
        }
        Some("integer") | Some("number") => "number".into(),
        Some("boolean") => "boolean".into(),
        Some("null") => "null".into(),
        Some("array") => {
            // 元组形态（prefixItems）→ TS 元组；普通数组 → T[]
            if let Some(prefix) = obj.get("prefixItems").and_then(Value::as_array) {
                let members: Vec<String> = prefix
                    .iter()
                    .enumerate()
                    .map(|(i, item)| render(registry, item, &format!("{ctx}[{i}]")))
                    .collect();
                return format!("[{}]", members.join(", "));
            }
            let items = obj
                .get("items")
                .unwrap_or_else(|| reject(ctx, "array 缺 items"));
            let inner = render(registry, items, ctx);
            if inner.contains(' ') {
                format!("({inner})[]")
            } else {
                format!("{inner}[]")
            }
        }
        Some("object") => inline_object(registry, obj, ctx),
        Some(other) => reject(ctx, &format!("不支持的 type: {other}")),
        None => {
            // 无 type 的对象（serde_json::Value 之类）→ unknown
            if obj.get("properties").is_some() || obj.get("additionalProperties").is_some() {
                render_object(registry, obj, ctx)
            } else {
                "unknown".into()
            }
        }
    }
}

/// anyOf → TS 联合（Rust Option 与值联合都是这个形态；分支各自受子集约束）。
fn render_option_union(registry: &Registry, variants: &[Value], ctx: &str) -> String {
    let parts: Vec<String> = variants
        .iter()
        .map(|branch| {
            let inner = render(registry, branch, ctx);
            if inner.contains(' ') {
                format!("({inner})")
            } else {
                inner
            }
        })
        .collect();
    parts.join(" | ")
}

/// 对象 → 行内类型 `{ ... }`（联合成员与数组元素用）。
/// 无 properties 的对象（additionalProperties 形态）退化为索引类型，不加花括号。
fn inline_object(registry: &Registry, obj: &serde_json::Map<String, Value>, ctx: &str) -> String {
    if obj.get("properties").is_none() {
        return render_object(registry, obj, ctx);
    }
    format!("{{\n{}\n}}", render_object(registry, obj, ctx))
}

/// 对象 → interface 成员列表。required 之外的成员全部带 `?`。
fn render_object(registry: &Registry, obj: &serde_json::Map<String, Value>, ctx: &str) -> String {
    let Some(properties) = obj.get("properties").and_then(Value::as_object) else {
        let value_type = match obj.get("additionalProperties") {
            Some(schema @ Value::Object(_)) => render(registry, schema, &format!("{ctx}.*")),
            Some(Value::Bool(false)) => "never".into(),
            Some(Value::Bool(true)) | None => "unknown".into(),
            Some(_) => reject(ctx, "additionalProperties 必须是 schema 或布尔值"),
        };
        // 内联索引签名而非 Record<string, T>：后者在类型别名自引用（如
        // IntegerJsonValue）时是立即求值位，tsc 报 TS2456 循环引用；
        // 对象字面量位才是延迟求值。联合/数组成员的括号由调用方补。
        return format!("{{ [key: string]: {value_type} }}");
    };
    let required: Vec<&str> = obj
        .get("required")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut members = Vec::new();
    for (name, schema) in properties {
        let opt = if required.iter().any(|r| r == name) {
            ""
        } else {
            "?"
        };
        let rendered = render(registry, schema, &format!("{ctx}.{name}"));
        // 联合类型作为对象成员时无需括号（TS 语法允许），但带 null 的可选字段保持原样
        members.push(format!("  {name}{opt}: {rendered};"));
    }
    members.join("\n")
}

/// 顶层枚举定义（string + enum）→ `type X = ...`；对象定义 → `interface X`。
fn render_named(registry: &Registry, name: &str, def: &Value) -> String {
    let ctx = format!("$defs/{name}");
    let obj = def
        .as_object()
        .unwrap_or_else(|| reject(&ctx, "定义必须是对象"));
    if obj.get("enum").and_then(Value::as_array).is_some() {
        let rendered = render(registry, def, &ctx);
        return format!("export type {name} = {rendered};");
    }
    if let Some(any_of) = obj.get("anyOf").and_then(Value::as_array) {
        // 顶层 Option/联合定义不在本仓契约里出现；只允许 Option 模式兜底
        let rendered = render_option_union(registry, any_of, &ctx);
        return format!("export type {name} = {rendered};");
    }
    if let Some(one_of) = obj.get("oneOf").and_then(Value::as_array) {
        // oneOf：serde 内嵌 tag 枚举（FormatReport）与根级运行时联合（guard）。
        // 分支允许两种形态：带 title 的完整 schema（引名字）或行内对象。
        let parts: Vec<String> = one_of
            .iter()
            .map(|branch| {
                if let Some(title) = branch.get("title").and_then(Value::as_str) {
                    sanitize_name(title)
                } else if branch.get("type").and_then(Value::as_str) == Some("object") {
                    inline_object(registry, branch.as_object().expect("object"), &ctx)
                } else {
                    render(registry, branch, &ctx)
                }
            })
            .collect();
        return format!("export type {name} = {};", parts.join(" | "));
    }
    match obj.get("type").and_then(Value::as_str) {
        Some("object") => {
            let body = render_object(registry, obj, &ctx);
            format!("export interface {name} {{\n{body}\n}}")
        }
        Some(_) => {
            let rendered = render(registry, def, &ctx);
            format!("export type {name} = {rendered};")
        }
        None => reject(&ctx, "定义缺 type"),
    }
}

/// 类型名只做最小净化（Rust 类型名本就是合法 TS 标识符；泛型参数已由 schemars 展平）。
fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if cleaned != name {
        // 泛型类型（如 #[serde] 容器名带参数）直接拒绝，不猜名字
        reject(
            &format!("$defs/{name}"),
            "类型名含非标识符字符（泛型定义？）",
        );
    }
    cleaned
}

/// 不进 JS 绑定 TS 面的契约：mapper 报告（014）只服务于 Rust 库与 CLI，
/// wasm/node 包不暴露 mapper 接口，其类型不进 .d.ts（JSON Schema 契约仍在）。
// mapper 是独立能力域的契约；config（009 配置文件结构）是 CLI/编辑器消费面，
// 不进 JS 绑定类型面（gen_contracts 生成、contracts_sync 守卫已覆盖它）。
const NON_BINDING_SCHEMAS: &[&str] = &["mapper", "config"];

/// 生成完整 .d.ts 文本（确定性：文件按名排序、$defs 按名排序）。
pub fn generate_dts() -> String {
    let dir = contracts_dir();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .expect("contracts dir")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| {
            let name = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let stem = name
                .strip_suffix(".schema.json")
                .unwrap_or(&name)
                .to_string();
            p.extension().is_some_and(|ext| ext == "json")
                && !NON_BINDING_SCHEMAS.contains(&stem.as_str())
        })
        .collect();
    files.sort();

    let mut registry = Registry::new();
    // 每个文件的根节点缓存：先全量合并 $defs，再渲染（跨文件 $ref 才能解析）
    let mut roots: Vec<(String, String, Value)> = Vec::new();
    for file in &files {
        let file_name = file
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .to_string();
        let name = file_name
            .strip_suffix(".schema.json")
            .unwrap_or(file.file_stem().expect("stem").to_string_lossy().as_ref())
            .to_string();
        let value: Value = serde_json::from_str(
            &std::fs::read_to_string(file).unwrap_or_else(|e| panic!("read {file:?}: {e}")),
        )
        .unwrap_or_else(|e| panic!("parse {file:?}: {e}"));
        registry.merge_defs(&name, &value);
        roots.push((
            name,
            file.file_name()
                .expect("file name")
                .to_string_lossy()
                .to_string(),
            value,
        ));
    }

    // 命名类型：全部 $defs + 每个文件根（根对象有 title；guard 无 title 用文件名映射）
    let mut ordered: Vec<(String, Value)> = Vec::new();
    for (stem, _, value) in &roots {
        // 根级 oneOf 的分支若是带 title 的完整 schema（guard 的 ExecutePlan/Report），
        // 也要登记为命名类型——联合类型引用它们。
        if let Some(one_of) = value.get("oneOf").and_then(Value::as_array) {
            for branch in one_of {
                if let Some(title) = branch.get("title").and_then(Value::as_str) {
                    ordered.push((title.to_string(), branch.clone()));
                }
            }
        }
        let title = value.get("title").and_then(Value::as_str);
        match title {
            Some(title) => ordered.push((title.to_string(), value.clone())),
            None => {
                // 根级 oneOf（guard）：联合的每一支若是完整 schema，其命名类型已由
                // $defs 合并进来；本文件根没有自己的 title，用文件名派生类型名。
                if value.get("oneOf").is_some() {
                    let type_name = format!("{}Result", capitalize(stem));
                    ordered.push((type_name, value.clone()));
                } else {
                    reject(stem, "根 schema 无 title 且不是 oneOf 联合");
                }
            }
        }
    }
    for (name, def) in &registry.defs {
        ordered.push((name.clone(), def.clone()));
    }

    // 渲染：先排序去重（同一类型可能同时是根与 $def）
    let mut rendered: BTreeMap<String, String> = BTreeMap::new();
    for (name, def) in &ordered {
        let name = sanitize_name(name);
        let text = render_named(&registry, &name, def);
        rendered.entry(name).or_insert(text);
    }

    let mut out = String::new();
    out.push_str(
        "// 生成物：gen_ts_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。\n",
    );
    out.push_str(
        "// 手改无效：ts_types_sync 测试会重新生成并逐字节比对。字段可缺省 = 运行时键可缺。\n\n",
    );
    for text in rendered.values() {
        out.push_str(text);
        out.push_str("\n\n");
    }
    out
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// 把生成文本写入两个包（core 与 wasm 共用同一份声明）。
pub fn write_all() {
    let text = generate_dts();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // wasm 包：契约声明是包的 types；node 包：napi CLI 的 index.d.ts 是 derive 参考
    //（不入库），契约声明单独放 contract.d.ts（design D3 的偏差已登记 012 须知项）
    for package in ["packages/wasm", "crates/liannu-node"] {
        let dir = repo.join(package);
        std::fs::create_dir_all(&dir).expect("package dir");
        let file = if package.ends_with("liannu-node") {
            "contract.d.ts"
        } else {
            "index.d.ts"
        };
        let path = dir.join(file);
        std::fs::write(&path, &text).expect("write contract d.ts");
        println!("wrote {}", path.display());
    }
}
