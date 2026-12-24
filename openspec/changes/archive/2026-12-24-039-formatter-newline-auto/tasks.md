# Tasks

## 1. 换行行为测试（测试先行）

- [x] 1.1 在 formatter 测试中用 JSON 选项输入覆盖显式 `lf`/`crlf`、Auto 首个 CRLF、Auto 首个 LF、无换行输入、混合 passthrough 与格式化语句、二次格式化；验证：旧实现对 `auto`/`crlf` 的反序列化或行为断言按预期失败。
- [x] 1.2 增加换行枚举与 schema 的规范值断言：只接受 `lf`、`crlf`、`auto`，不再生成 `cr_lf`；验证：`cargo test --locked -p liannu --test contracts_sync` 在旧 schema 上失败。

## 2. Auto 解析与生成输出

- [x] 2.1 增加 `Newline::Auto`，明确序列化值 `auto`，并将 `CrLf` 的规范序列化值改为 `crlf`；验证：JSON 反序列化/序列化与 formatter-options 规格一致，默认选项仍是 `lf`。
- [x] 2.2 在格式化入口按输入首个 LF/CRLF 解析一次 Auto，并让打印器、输出终止符和语句间分隔符共用结果；验证：1.1 的 Auto、显式换行与混合 passthrough 字节断言转绿。

## 3. 契约生成与入口一致性

- [x] 3.1 重生成 `contracts/format-options.schema.json` 及 Node/WASM、Go、Java 类型声明；验证：`cargo test --locked -p liannu --test contracts_sync --test ts_types_sync --test go_types_sync --test java_types_sync` 通过，生成物枚举为 `lf`/`crlf`/`auto`。
- [x] 3.2 为接受 `FormatOptions` JSON 的 C、Node、WASM 入口补充 `auto` 与 `crlf` 字节一致性用例；验证：各入口对同一输入产生与 Rust 核心逐字节相同的格式化文本，passthrough 片段内部字节不变。
- [x] 3.3 运行 formatter 定向测试、核心库测试与格式/lint 检查；验证：`cargo test --locked -p liannu --test formatter`、`cargo test --locked -p liannu`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 全部通过。
