//! 配置装载（协议核的纯解析面）：`.liannu.yaml`（规格主形态，YAML）与
//! `.liannu.json`（CLI 既有形态）同一份结构。文件读取在宿主侧完成，这里只收文本。
//!
//! 语言服务器规格的方言确定顺序需要「按路径匹配的规则」——`dialects` 键
//! （路径前缀 → 方言）随 015 落进配置契约（见 change 015 的 config-file 增量）。

use std::collections::BTreeMap;

use serde::Deserialize;

/// `.liannu.yaml` / `.liannu.json` 的共用结构（键集与 CLI Config 对齐并扩展方言规则）。
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    /// 默认方言（语言标识与首行声明都定不了时的兜底）。
    #[serde(default)]
    pub dialect: Option<String>,
    /// 按路径前缀匹配的方言规则（语言服务器规格的确定顺序第 2 位）。
    #[serde(default)]
    pub dialects: BTreeMap<String, String>,
    #[serde(default)]
    pub policy_file: Option<String>,
    /// 停用的审核规则（编号如 `PERF.001`；PERF 包输出的闸门）。
    #[serde(default)]
    pub disabled_rules: Vec<String>,
    /// 排版选项（005 的子集）。
    #[serde(default)]
    pub keyword_case: Option<String>,
    #[serde(default)]
    pub line_width: Option<usize>,
}

impl WorkspaceConfig {
    /// 按文本与文件名后缀解析（`.yaml` → YAML，`.json` → JSON）。
    pub fn parse(text: &str, file_name: &str) -> Result<Self, String> {
        let v = Self::parse_value(text, file_name)?;
        serde_json::from_value(v).map_err(|e| format!("invalid config: {e}"))
    }

    fn parse_value(text: &str, file_name: &str) -> Result<serde_json::Value, String> {
        if file_name.ends_with(".yaml") || file_name.ends_with(".yml") {
            serde_yaml_ng::from_str(text).map_err(|e| format!("invalid YAML: {e}"))
        } else {
            serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))
        }
    }

    /// 方言确定顺序的第 2 位：路径规则取最长前缀匹配。前缀既按全路径
    /// 前缀匹配，也按路径段匹配（配置作者写 `mig/`，uri 是 `/w/mig/x.sql`）。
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
    fn parses_yaml_and_json_same_shape() {
        let yaml = WorkspaceConfig::parse(
            "dialect: postgres\ndialects:\n  migrations/: mysql\nline_width: 100\n",
            ".liannu.yaml",
        )
        .expect("yaml");
        let json = WorkspaceConfig::parse(
            r#"{"dialect":"postgres","dialects":{"migrations/":"mysql"},"line_width":100}"#,
            ".liannu.json",
        )
        .expect("json");
        assert_eq!(yaml, json);
        assert_eq!(yaml.dialect.as_deref(), Some("postgres"));
    }

    #[test]
    fn longest_prefix_wins() {
        let c =
            WorkspaceConfig::parse("dialects:\n  a/: mysql\n  a/b/: postgres\n", ".liannu.yaml")
                .expect("parse");
        assert_eq!(
            c.dialect_for_path("/w/a/b/x.sql").as_deref(),
            Some("postgres")
        );
        assert_eq!(c.dialect_for_path("/w/a/x.sql").as_deref(), Some("mysql"));
        assert_eq!(c.dialect_for_path("/w/c/x.sql"), None);
    }

    #[test]
    fn unknown_key_is_rejected() {
        let err = WorkspaceConfig::parse("no_such_key: 1\n", ".liannu.yaml").expect_err("reject");
        assert!(err.contains("invalid config"), "{err}");
    }
}
