# Proposal

## Why

`formatter-options` 已把 `newline: auto` 列为合法选项并承诺跟随输入首个换行符，但 `Newline` 目前只有 `Lf` 与 `CrLf`。实测还发现，格式化语句使用 LF 时，夹在其中的原样返回语句会保留输入中的 CRLF，令同一份输出混用换行符。

## What Changes

- `formatter-options`（MODIFIED）：落地 `newline: auto`，按输入中首个 LF/CRLF 选择生成换行符；没有输入换行符时选 LF。
- **BREAKING**：将 CRLF 的规范选项名从当前生成的 `cr_lf` 校正为规格约定的 `crlf`；对外 Rust `Newline` 枚举新增 `Auto` 变体，穷尽匹配该枚举的调用方需要更新。
- 明确统一换行符的范围为格式化器生成的语句文本与语句间分隔符；原样返回语句内部字节保持输入原样，继续满足 formatter 的逐字节保真要求。
- 为 `lf`、`crlf` 与 `auto` 统一明确上述范围；默认值仍为 `lf`，不改变既有选项集合及默认值。
- 依据 ADR-0028 的文档式打印模型、ADR-0029/0030 的保真与语义门禁，以及 ADR-0033 的选项集合约定，不改语句级原样返回边界。

## Non-goals

- 不改默认换行符 `lf`：主版本内默认值保持 ADR-0033 的既有裁决。
- 不改写原样返回语句内部的换行字节：该语句的逐字节保真是 formatter 的安全边界，归一化不得覆盖它。
- 不增加单独的输入归一化 API 或命令行开关：现有 `newline` 选项足以决定生成内容的换行方式，避免引入重复接口。
- 不支持独立裸 CR 作为换行种类：既有选项契约只列 LF 与 CRLF，避免扩充未裁决的换行格式。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `formatter-options`：落实 `auto` 语义，并界定显式与自动换行选项对生成文本、语句间分隔符和原样返回语句的作用范围。

## Impact

- `crates/liannu/src/format/doc.rs`：增加 `Newline::Auto` 与输入换行类型选择所需的打印选项状态。
- `crates/liannu/src/format/mod.rs`：在格式化入口识别输入首个换行类型，并将解析结果用于生成文本和语句间分隔符。
- `crates/liannu/tests/formatter.rs`：补充 LF、CRLF、Auto、无换行输入、混合换行与 passthrough 保真边界场景。
- `contracts/format-options.schema.json` 与 Node/WASM、Go、Java 生成类型：同步更新规范化的换行枚举值。
- **BREAKING**：对外 Rust `Newline` 枚举新增 `Auto` 变体，穷尽匹配该枚举的调用方需要更新；JSON 选项值由 `cr_lf` 校正为 `crlf`。默认值仍为 `lf`，无新增依赖。
