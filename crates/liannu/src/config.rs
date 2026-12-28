//! 配置文件数据契约（009）：`.liannu.yaml` / `.liannu.json` 的共用结构与解析。
//!
//! 纯数据面与纯解析（红线 1）：文件发现、读取与级联合并的驱动留在入口（CLI 的
//! 就近发现按目录收集配置链、LSP 的显式装载），这里只收文本、给合并的纯函数。
//! 曾经 CLI 与 LSP 各持一份手写平行定义且已实质漂移（键集不一致、未知名一边拒绝
//! 一边吞——红线 5 的外延违反，评审 2026-12-27 B-7）；单点在此，两入口消费同一
//! 类型与同一解析。键集即规格 009 的面；未登记键一律拒绝（「不认识的键报错」）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::advisory::PerfThreshold;
use crate::format::doc::FormatOptions;

/// 重复键拒绝的中间值层：构建 `serde_json::Value` 的同时在任意嵌套层级拦截
/// 重复映射键。直接反序列化到 `Value` 会静默后值覆盖（serde_json 与
/// serde_yaml_ng 的 Value 路径都是）——歧义意图按配置错误处理，与策略文档
/// 的重复键拒绝同一口径。
#[derive(Debug)]
struct RejectDuplicateKeys(serde_json::Value);

struct RejectDuplicateKeysVisitor;

impl<'de> serde::de::Visitor<'de> for RejectDuplicateKeysVisitor {
    type Value = RejectDuplicateKeys;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a config value")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
        let mut map = serde_json::Map::new();
        while let Some(key) = a.next_key::<String>()? {
            if map.contains_key(&key) {
                return Err(serde::de::Error::custom(format!(
                    "duplicate entry with key {key:?}"
                )));
            }
            let value: RejectDuplicateKeys = a.next_value()?;
            map.insert(key, value.0);
        }
        Ok(RejectDuplicateKeys(serde_json::Value::Object(map)))
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
        let mut seq = Vec::new();
        while let Some(item) = a.next_element::<RejectDuplicateKeys>()? {
            seq.push(item.0);
        }
        Ok(RejectDuplicateKeys(serde_json::Value::Array(seq)))
    }
    // 配置契约里没有浮点数；浮点标量照实转入，留给具体字段拒绝。
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Self::Value, E> {
        serde_json::Number::from_f64(v)
            .map(|n| RejectDuplicateKeys(serde_json::Value::Number(n)))
            .ok_or_else(|| E::custom("non-finite number in config"))
    }
    // YAML 标签（!!str 等）不是配置面的一部分：直接拒绝，不猜语义。
    fn visit_enum<A: serde::de::EnumAccess<'de>>(self, _a: A) -> Result<Self::Value, A::Error> {
        Err(serde::de::Error::custom(
            "YAML tags are not supported in config files",
        ))
    }
    fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Self::Value, E> {
        Ok(RejectDuplicateKeys(serde_json::Value::Bool(v)))
    }
    fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
        Ok(RejectDuplicateKeys(serde_json::Value::Number(v.into())))
    }
    fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
        Ok(RejectDuplicateKeys(serde_json::Value::Number(v.into())))
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
        Ok(RejectDuplicateKeys(serde_json::Value::String(
            v.to_string(),
        )))
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        Ok(RejectDuplicateKeys(serde_json::Value::Null))
    }
}

impl<'de> Deserialize<'de> for RejectDuplicateKeys {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(RejectDuplicateKeysVisitor)
    }
}

/// `.liannu.yaml` / `.liannu.json` 的共用结构（键面即 009 规格场景所钉）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    /// 默认方言（首行声明与路径规则都定不了时的兜底）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialect: Option<String>,
    /// 按路径前缀匹配的方言规则：键是路径前缀、值是方言名（最长前缀胜出，
    /// 见 `dialect_for_path`；方言名未登记按配置错误处理）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dialects: BTreeMap<String, String>,
    /// 审核设置段（`liannu lint` 消费）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lint: Option<LintConfig>,
    /// 排版选项段（005 的八个选项；`liannu format` 与 LSP 文档格式化消费，
    /// 缺了的键回落到 005 契约默认值）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<FormatConfig>,
    /// 策略文件路径（声明性记录；check/guard 不因它改变判定——规格）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_file: Option<String>,
}

/// 审核设置段：停用清单与性能阈值。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LintConfig {
    /// 停用的审核规则编号（精确匹配）。用 Option 保留「显式空表清空继承清单」
    /// 与「未声明键继承父配置」的区别（合并规则：列表按存在性整体替换）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disable: Option<Vec<String>>,
    /// 性能阈值覆盖（枚举键的序列化名即 PERF 编号；未知编号在反序列化即拒，
    /// 017 D4）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub thresholds: BTreeMap<PerfThreshold, usize>,
}

/// 排版选项段（005 的八个选项，全部可缺省）。独立于 `FormatOptions` 的具体
/// 字段形态，是为了合并规则里「映射逐键合并」：只有 Option 字段才能区分
/// 「本层没声明」与「声明为缺省值」，合并后经 `resolve` 回落到 005 默认值。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FormatConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword_case: Option<crate::format::doc::KeywordCase>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 8))]
    pub indent: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indent_style: Option<crate::format::doc::IndentStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 20, max = 1000))]
    pub line_width: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comma_position: Option<crate::format::doc::CommaPosition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<crate::format::doc::Layout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(max = 5))]
    pub lines_between_statements: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newline: Option<crate::format::doc::Newline>,
}

impl FormatConfig {
    /// 解析为排版选项：未声明的键回落到 005 契约默认值。
    pub fn resolve(&self) -> FormatOptions {
        let base = FormatOptions::default();
        FormatOptions {
            keyword_case: self.keyword_case.unwrap_or(base.keyword_case),
            indent: self.indent.unwrap_or(base.indent),
            indent_style: self.indent_style.unwrap_or(base.indent_style),
            line_width: self.line_width.unwrap_or(base.line_width),
            comma_position: self.comma_position.unwrap_or(base.comma_position),
            layout: self.layout.unwrap_or(base.layout),
            lines_between_statements: self
                .lines_between_statements
                .unwrap_or(base.lines_between_statements),
            newline: self.newline.unwrap_or(base.newline),
        }
    }
}

/// 结构定义文本（009「结构定义公开」）：`liannu schema config`、gen_contracts
/// 入库产物与 contracts_sync 守卫共用这一个生成口径，不存在第二份手写 schema。
/// 嵌套段落内联（config 类型无递归，安全），使 `format` 一节按规格场景直接
/// 落在 properties 下。
pub fn schema_text() -> String {
    let mut settings = schemars::generate::SchemaSettings::default();
    settings.inline_subschemas = true;
    let schema = schemars::generate::SchemaGenerator::new(settings)
        .into_root_schema_for::<WorkspaceConfig>();
    let mut text = serde_json::to_string_pretty(&schema).expect("serialize schema");
    text.push('\n');
    text
}

impl WorkspaceConfig {
    /// 文本入口（CLI/LSP 的配置文件由此统一解析）：按文件名后缀选 YAML 或
    /// JSON。重复键一律拒绝（歧义即配置错误，与策略文档同一口径）：经
    /// `RejectDuplicateKeys` 中间层在任意嵌套层级拦截；未登记键经
    /// deny_unknown_fields 拒绝。
    pub fn parse(text: &str, file_name: &str) -> Result<Self, String> {
        let value = if file_name.ends_with(".yaml") || file_name.ends_with(".yml") {
            serde_yaml_ng::from_str::<RejectDuplicateKeys>(text)
                .map_err(|e| format!("invalid YAML: {e}"))?
                .0
        } else {
            serde_json::from_str::<RejectDuplicateKeys>(text)
                .map_err(|e| format!("invalid JSON: {e}"))?
                .0
        };
        let config: Self =
            serde_json::from_value(value).map_err(|e| format!("invalid config: {e}"))?;
        if let Some(format_config) = &config.format {
            format_config
                .resolve()
                .validate()
                .map_err(|error| format!("invalid config: format.{error}"))?;
        }
        Ok(config)
    }

    /// 级联合并（009 合并规则）：`self` 是近处配置、`parent` 是远处配置。
    /// 标量与列表近者优先（列表按键存在性整体替换）；映射逐键合并（近的键
    /// 覆盖远的同名键，远的其他键保留）。
    pub fn merged_over(self, parent: WorkspaceConfig) -> WorkspaceConfig {
        let mut merged = parent;
        merged.dialect = self.dialect.or(merged.dialect);
        merged.policy_file = self.policy_file.or(merged.policy_file);
        merged.dialects.extend(self.dialects);
        match (self.lint, merged.lint.take()) {
            (Some(child), Some(old)) => {
                let disable = child.disable.or(old.disable);
                let mut thresholds = old.thresholds;
                thresholds.extend(child.thresholds);
                merged.lint = Some(LintConfig {
                    disable,
                    thresholds,
                });
            }
            (child, old) => merged.lint = child.or(old),
        }
        match (self.format, merged.format.take()) {
            (Some(child), Some(old)) => {
                merged.format = Some(FormatConfig {
                    keyword_case: child.keyword_case.or(old.keyword_case),
                    indent: child.indent.or(old.indent),
                    indent_style: child.indent_style.or(old.indent_style),
                    line_width: child.line_width.or(old.line_width),
                    comma_position: child.comma_position.or(old.comma_position),
                    layout: child.layout.or(old.layout),
                    lines_between_statements: child
                        .lines_between_statements
                        .or(old.lines_between_statements),
                    newline: child.newline.or(old.newline),
                });
            }
            (child, old) => merged.format = child.or(old),
        }
        merged
    }

    /// 方言确定顺序里的路径规则位：最长前缀胜出。前缀既按全路径前缀匹配，
    /// 也按路径段匹配（配置作者写 `mig/`，uri 是 `/w/mig/x.sql`）。
    pub fn dialect_for_path(&self, path: &str) -> Option<String> {
        let candidate = |prefix: &str| -> bool {
            path.starts_with(prefix) || path.contains(&format!("/{prefix}"))
        };
        self.dialects
            .iter()
            .filter(|(prefix, _)| candidate(prefix.as_str()))
            .max_by_key(|(prefix, _)| prefix.len())
            .map(|(_, d)| d.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_prefix_wins() {
        let c = WorkspaceConfig {
            dialects: [
                ("a/".to_string(), "mysql".to_string()),
                ("a/b/".to_string(), "postgres".to_string()),
            ]
            .into_iter()
            .collect(),
            ..Default::default()
        };
        assert_eq!(
            c.dialect_for_path("/w/a/b/x.sql").as_deref(),
            Some("postgres")
        );
        assert_eq!(c.dialect_for_path("/w/a/x.sql").as_deref(), Some("mysql"));
        assert_eq!(c.dialect_for_path("/w/c/x.sql"), None);
    }

    #[test]
    fn unknown_key_is_rejected() {
        // 009 规格「不认识的键报错」：deny_unknown_fields 两入口同口径。
        let err =
            serde_json::from_str::<WorkspaceConfig>("{\"no_such_key\": 1}").expect_err("reject");
        assert!(err.to_string().contains("unknown field"), "{err}");
    }

    #[test]
    fn defaults_serialize_compactly() {
        let text = serde_json::to_string(&WorkspaceConfig::default()).expect("serialize");
        assert_eq!(text, "{}");
        let json_only_dialect =
            serde_json::from_str::<WorkspaceConfig>("{\"dialect\":\"postgres\"}").expect("parse");
        assert_eq!(json_only_dialect.dialect.as_deref(), Some("postgres"));
    }

    #[test]
    fn parses_yaml_and_json_same_shape() {
        let yaml = WorkspaceConfig::parse(
            "dialect: postgres\ndialects:\n  migrations/: mysql\n",
            ".liannu.yaml",
        )
        .expect("yaml");
        let json = WorkspaceConfig::parse(
            r#"{"dialect":"postgres","dialects":{"migrations/":"mysql"}}"#,
            ".liannu.json",
        )
        .expect("json");
        assert_eq!(yaml, json);
        assert_eq!(yaml.dialect.as_deref(), Some("postgres"));
    }

    #[test]
    fn duplicate_keys_rejected_in_both_forms() {
        let err = WorkspaceConfig::parse(
            r#"{"dialect":"postgres","dialect":"mysql"}"#,
            ".liannu.json",
        )
        .expect_err("json dup key");
        assert!(err.contains("duplicate entry with key"), "{err}");
        let err = WorkspaceConfig::parse("dialect: postgres\ndialect: mysql\n", ".liannu.yaml")
            .expect_err("yaml dup key");
        assert!(err.contains("duplicate entry with key"), "{err}");
        // 嵌套层级同样拦截（value 路径在两个格式里都会静默后值覆盖）。
        let err =
            WorkspaceConfig::parse(r#"{"lint":{"disable":[],"disable":["A"]}}"#, ".liannu.json")
                .expect_err("nested dup key");
        assert!(err.contains("duplicate entry with key"), "{err}");
    }

    #[test]
    fn unknown_threshold_rule_is_rejected() {
        let err = serde_json::from_str::<WorkspaceConfig>(
            "{\"lint\":{\"thresholds\":{\"PERF.999\":10}}}",
        )
        .expect_err("unknown threshold key");
        assert!(err.to_string().contains("unknown variant"), "{err}");
    }

    #[test]
    fn child_overrides_parent_scalars() {
        // 规格场景「子目录覆盖父目录」：子目录方言 mysql 胜出。
        let parent =
            serde_json::from_str::<WorkspaceConfig>("{\"dialect\":\"postgres\"}").expect("parent");
        let child =
            serde_json::from_str::<WorkspaceConfig>("{\"dialect\":\"mysql\"}").expect("child");
        let merged = child.merged_over(parent);
        assert_eq!(merged.dialect.as_deref(), Some("mysql"));
    }

    #[test]
    fn maps_merge_per_key() {
        // 规格场景「映射逐键合并」：子目录只覆盖 PERF.005，PERF.010 保留。
        let parent = serde_json::from_str::<WorkspaceConfig>(
            "{\"lint\":{\"thresholds\":{\"PERF.005\":100,\"PERF.010\":5000}}}",
        )
        .expect("parent");
        let child = serde_json::from_str::<WorkspaceConfig>(
            "{\"lint\":{\"thresholds\":{\"PERF.005\":200}}}",
        )
        .expect("child");
        let merged = child.merged_over(parent);
        let lint = merged.lint.expect("lint section");
        assert_eq!(lint.thresholds.get(&PerfThreshold::InList), Some(&200));
        assert_eq!(lint.thresholds.get(&PerfThreshold::Offset), Some(&5000));
    }

    #[test]
    fn lists_replace_as_a_whole_only_when_present() {
        // 规格场景「列表整体替换」：子目录的停用清单整体覆盖；未声明键则继承。
        let parent = serde_json::from_str::<WorkspaceConfig>(
            "{\"lint\":{\"disable\":[\"STY.017\",\"STY.018\"]}}",
        )
        .expect("parent");
        let child =
            serde_json::from_str::<WorkspaceConfig>("{\"lint\":{\"disable\":[\"STY.013\"]}}")
                .expect("child");
        let merged = child.merged_over(parent.clone());
        assert_eq!(
            merged.lint.and_then(|l| l.disable).as_deref(),
            Some(&["STY.013".to_string()][..])
        );
        // 子目录没声明 disable：继承父配置的清单。
        let child = serde_json::from_str::<WorkspaceConfig>("{}").expect("child");
        let merged = child.merged_over(parent.clone());
        assert_eq!(
            merged.lint.and_then(|l| l.disable).as_deref(),
            Some(&["STY.017".to_string(), "STY.018".to_string()][..])
        );
    }

    #[test]
    fn explicit_empty_disable_clears_inherited_list() {
        let parent =
            serde_json::from_str::<WorkspaceConfig>("{\"lint\":{\"disable\":[\"STY.017\"]}}")
                .expect("parent");
        let child =
            serde_json::from_str::<WorkspaceConfig>("{\"lint\":{\"disable\":[]}}").expect("child");
        let merged = child.merged_over(parent);
        assert_eq!(
            merged.lint.and_then(|l| l.disable).as_deref(),
            Some(&[] as &[String])
        );
    }

    #[test]
    fn format_section_merges_per_key_and_resolves_defaults() {
        let parent = serde_json::from_str::<WorkspaceConfig>(
            "{\"format\":{\"line_width\":100,\"keyword_case\":\"upper\"}}",
        )
        .expect("parent");
        let child =
            serde_json::from_str::<WorkspaceConfig>("{\"format\":{\"keyword_case\":\"lower\"}}")
                .expect("child");
        let merged = child.merged_over(parent);
        let options = merged.format.expect("format section").resolve();
        assert_eq!(options.keyword_case, crate::format::doc::KeywordCase::Lower);
        assert_eq!(options.line_width, 100);
        // 未声明段整体回落 005 默认值。
        assert_eq!(FormatConfig::default().resolve(), FormatOptions::default());
    }

    #[test]
    fn config_parse_rejects_out_of_range_format_options() {
        for (field, value) in [
            ("indent", 0),
            ("indent", 9),
            ("line_width", 19),
            ("line_width", 1001),
            ("lines_between_statements", 6),
        ] {
            let text = format!(r#"{{"format":{{"{field}":{value}}}}}"#);
            let error = WorkspaceConfig::parse(&text, ".liannu.json")
                .expect_err("out-of-range option must be rejected");
            assert!(error.contains(field), "{error}");
        }
    }
}
