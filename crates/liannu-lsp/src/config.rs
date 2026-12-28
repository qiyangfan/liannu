//! 配置装载（协议核的纯解析面）：`.liannu.yaml`（规格主形态，YAML）与
//! `.liannu.json`（CLI 既有形态）同一份结构。文件读取在宿主侧完成，这里只收文本。
//!
//! 语言服务器规格的方言确定顺序需要「按路径匹配的规则」——`dialects` 键
//! （路径前缀 → 方言）随 015 落进配置契约（见 change 015 的 config-file 增量）。

pub use liannu::config::WorkspaceConfig;

/// 解析单点在核心库（评审 2026-12-27 E-1：YAML/JSON 解析、重复键与未知键
/// 拒绝全部随 `WorkspaceConfig::parse` 进核心库，CLI 与 LSP 同一份）。
pub fn parse(text: &str, file_name: &str) -> Result<WorkspaceConfig, String> {
    WorkspaceConfig::parse(text, file_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_yaml_and_json_same_shape() {
        let yaml = parse(
            "dialect: postgres\ndialects:\n  migrations/: mysql\nformat:\n  line_width: 100\n",
            ".liannu.yaml",
        )
        .expect("yaml");
        let json = parse(
            r#"{"dialect":"postgres","dialects":{"migrations/":"mysql"},"format":{"line_width":100}}"#,
            ".liannu.json",
        )
        .expect("json");
        assert_eq!(yaml, json);
        assert_eq!(yaml.dialect.as_deref(), Some("postgres"));
    }

    #[test]
    fn longest_prefix_wins() {
        let c = parse("dialects:\n  a/: mysql\n  a/b/: postgres\n", ".liannu.yaml").expect("parse");
        assert_eq!(
            c.dialect_for_path("/w/a/b/x.sql").as_deref(),
            Some("postgres")
        );
        assert_eq!(c.dialect_for_path("/w/a/x.sql").as_deref(), Some("mysql"));
        assert_eq!(c.dialect_for_path("/w/c/x.sql"), None);
    }

    #[test]
    fn unknown_key_is_rejected() {
        let err = parse("no_such_key: 1\n", ".liannu.yaml").expect_err("reject");
        assert!(err.contains("invalid config"), "{err}");
    }
}
