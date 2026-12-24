# Research

调研日期：2026-12-23。范围：`newline: auto` 的规格承诺与实现差异、CRLF 混排成因、序列化契约拼写及原样返回边界。

## 规格与实现差异

- `openspec/specs/formatter-options/spec.md` 已把 `newline` 列为 `lf`、`crlf`、`auto`，并承诺 Auto 跟随输入首个换行符、无换行输入使用 LF。
- `crates/liannu/src/format/doc.rs` 的公开 `Newline` 目前只有 `Lf`、`CrLf`；打印器与 `between_statements` 都从 `FormatOptions` 取换行值，没有 Auto 的输入探测。
- `crates/liannu/src/format/mod.rs` 对格式化语句使用打印器选定的换行符，对 passthrough 语句则拼回源切片。这个分路解释了混合输出：生成部分可以是 LF，passthrough 片段内部仍有 CRLF。

## 探针与实测

- 纯格式化 CRLF 输入在默认 LF 选项下已被格式化为 LF，输出中的 CR 数为 0；因此缺口不是格式化语句不会归一，而是选项没有 Auto 以及 passthrough 与生成部分的边界没有在规格中说清。
- 含 CRLF passthrough 片段与格式化语句的混合探针输出保留了 passthrough 内部 CR 字节（探针计数为 3），并与生成的 LF 混合。
- 临时探针 `crates/liannu/tests/probe_cte_crlf.rs` 已在记录结果后删除，没有留入测试或产品代码。

## 选项契约拼写漂移

- `Newline` 使用 `serde(rename_all = "snake_case")`；`CrLf` 因此成为 `cr_lf`。
- `contracts/format-options.schema.json` 当前枚举是 `lf`/`cr_lf`；Node/WASM 类型声明、Go 常量与 Java 枚举也生成 `cr_lf`。
- OpenSpec 选项表、ADR-0033 和用户承诺的输入值均为 `crlf`。这是实际 schema 与既有契约文本的漂移；应将规范值统一为 `crlf`，并重生成合同和绑定类型。

## 边界裁决

统一换行的范围定为格式化器生成的语句文本及语句间分隔符。passthrough 语句片段内部保持源字节，满足 `formatter`「拿不准就原样返回」的保真要求。Auto 从原始输入中自左向右找到第一个 LF；其前一个字节是 CR 时选择 CRLF，否则选择 LF；没有 LF 时选择 LF。这样混合输入的选择确定且一次调用内一致。

新增公开 `Newline::Auto` 会影响 Rust 穷尽匹配；把 JSON 拼写从 `cr_lf` 改成 `crlf` 也会影响依赖当前生成拼写的调用方。两者均标为 BREAKING，作为 major release 约束；默认值 `lf` 不变。
