# Design

## Context

动机与兼容边界见 proposal.md；行为契约见 `specs/formatter-options/spec.md`。当前 `Newline` 只有 `Lf` 和 `CrLf`，打印器与语句间分隔符从 `FormatOptions` 读取同一换行值；多语句封装会原样拼接 passthrough 语句片段，因此片段内部的原始 CRLF 不会随格式化部分转换。

## Goals / Non-Goals

**Goals:**

- 支持 `newline: auto`，一次调用按输入最先出现的 LF/CRLF 类型选择生成换行符。
- 让格式化器生成的行与语句间分隔符使用同一解析结果。
- 保持 passthrough 语句内容的来源字节，并维持默认 LF 输出。

**Non-Goals:**

- 不把整份输入预处理成统一换行文本；这会改写原样返回语句。
- 不新增裸 CR、平台默认或逐语句自动探测等换行语义。
- 不在本 change 里确定发布版本号；公开枚举新增变体的 semver 影响按 major release 处理。

## Decisions

### D1：在格式化入口解析一次 Auto

给公开 `Newline` 增加 `Auto` 变体。`format_sql` 在开始生成文本前扫描原始输入：第一个 LF 字节若紧邻前一个 CR，解析为 CRLF，否则解析为 LF；输入不含 LF 时解析为 LF。独立 CR 不作为换行种类。把解析后的 LF/CRLF 用于这一次调用的所有格式化语句和语句间分隔符，避免不同子路径各自推断。

显式 `Lf` 与 `CrLf` 保持原有字节选择，`FormatOptions::default()` 仍为 `Lf`。序列化值以选项契约为准：`CrLf` 的规范值为 `crlf`（当前生成物中的 `cr_lf` 是漂移），`Auto` 的值为 `auto`。同步再生 `format-options` schema 与 Node/WASM、Go、Java 类型。由于 `Newline` 是公开枚举，添加 `Auto` 会令穷尽匹配的调用方需要更新；将 JSON 值改为 `crlf` 也会影响依赖旧生成拼写的调用方，因此两项变化都必须随 major release 发布，不作为 3.x 补丁发布。

### D2：只控制生成内容，不改写 passthrough 切片

把解析后的换行选项交给文档打印器、格式化结果终止换行与 `between_statements`。语句级 passthrough 继续拼入源语句片段，不对其内部 LF/CRLF 做替换；这保留 ADR-0029/0030 的保真与语义门禁边界。末尾注释及其他既有封装行为继续沿用现状。

全量输入预归一化看似能让输出每个字节都同一风格，但会改写本来不保真的安全边界，故不采用。逐语句猜换行也不采用，因为需求定义的是输入首个换行类型，且多语句输出需要一个稳定选择。

### D3：测试显式覆盖判定顺序与保真例外

围绕 LF、CRLF、混合换行、无换行输入建立字节断言；另用可格式化与 passthrough 语句组合验证自动选择用于生成段，而 passthrough 片段仍按源字节拼接。为 Auto 输出增加二次格式化断言，确认首个换行选择在输出中稳定。类型 serde 覆盖 `lf`/`crlf`/`auto`，确保 `cr_lf` 不再作为规范值；再生成 schema 与 Node/WASM、Go、Java 类型，并通过契约同步守卫。

## Risks / Trade-offs

- [新增公开枚举变体与修正 JSON 拼写造成源码或输入不兼容] → 标记 BREAKING 并限定 major release；默认值及显式 LF/CRLF 的生成字节保持不变。
- [输入混合 LF/CRLF 时使用者可能期待逐行保留] → 规格明确 Auto 只取输入首个换行种类，所有生成内容统一采用该种类；passthrough 语句是唯一保留源字节的范围。
- [把 passthrough 边界算进自动选择后，输出内部仍可含另一种换行] → 这是保真边界的明示取舍；测试分别断言生成段与 passthrough 段，避免笼统断言整份文本只含一种换行。

## Migration Plan

无数据迁移。先增加 Newline::Auto 与输入换行类型识别的行为测试，再将解析结果用于全部生成路径。同步更新 `format-options` schema、Node/WASM/Go/Java 生成类型与 JSON 反序列化测试；运行 formatter 定向测试、契约同步检查、核心库测试与格式检查。该源码兼容变化只在 major release 中对外发布；本 change 不选择具体版本号。
