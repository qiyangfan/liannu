//! 官方函数目录的冻结子集核对；不代表该方言全量。

use liannu::Dialect;

#[test]
fn sqlite_core_scalar_catalog_expected_names_are_registered() {
    let registry = Dialect::Sqlite.registry();
    let documented = [
        "abs",
        "changes",
        "char",
        "coalesce",
        "concat",
        "concat_ws",
        "format",
        "glob",
        "hex",
        "if",
        "ifnull",
        "iif",
        "instr",
        "last_insert_rowid",
        "length",
        "like",
        "likelihood",
        "likely",
        "load_extension",
        "lower",
        "ltrim",
        "max",
        "min",
        "nullif",
        "octet_length",
        "printf",
        "quote",
        "random",
        "randomblob",
        "replace",
        "round",
        "rtrim",
        "sign",
        "soundex",
        "sqlite_compileoption_get",
        "sqlite_compileoption_used",
        "sqlite_offset",
        "sqlite_source_id",
        "sqlite_version",
        "substr",
        "substring",
        "total_changes",
        "trim",
        "typeof",
        "unhex",
        "unicode",
        "unistr",
        "unistr_quote",
        "unlikely",
        "upper",
        "zeroblob",
    ];

    for name in documented {
        let entry = registry
            .entries
            .iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("SQLite core function {name} is absent"));
        assert!(
            entry.source.contains("sqlite.org/lang_corefunc.html"),
            "SQLite core function {name} lacks its official catalog source"
        );
    }
}
