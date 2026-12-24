# Design

## Context

动机与可观察行为见 proposal.md；验收契约见 `specs/formatter/spec.md` 与 `specs/formatter-options/spec.md`。当前 `translate_query` 在 WITH 列表中硬编码 `, `；CTE 体先经过 `inline_cte_query`，把 `SoftLine`、`HardLine` 都改成空格、把 `BreakableText` 收成不断形态。这样打印器拿不到 CTE 体的宽度边界。文档打印器遇到组内硬换行会强制整组断开，因此 CTE 体需要有自己的可断边界。

## Goals / Non-Goals

**Goals:**

- 让每个 CTE 查询体和 WITH 列表进入现有文档打印器的宽度决策。
- 让短 CTE 体沿用紧凑输出版式，超宽时在已有投影列表与查询子句边界断开。
- 让 WITH 列表沿用 `comma_position`，保持项序、括号与词流。

**Non-Goals:**

- 不重写通用打印器或改变 `layout: expanded` 对所有分组的含义；该模式仍强制展开可断组。
- 不为任意表达式内部新增断点；不可拆分的标识符、字面量与表达式保持原样。

## Decisions

### D1：CTE 查询采用可断上下文，不在生成后压平

为查询翻译区分顶层布局与 CTE 体布局。顶层子句继续使用硬换行；CTE 体中的子句分隔改用软换行并放入 `Group`，让 `fits` 按当前行剩余宽度决定保留空格或断行。CTE 的投影列表继续使用既有分组与列表断点。CTE 括号仍由翻译器显式包住；删除把完整文档树逐节点压成单行文本的 `inline_cte_query`。

这样短 CTE 仍可得到现有单行正文，长 CTE 则能在 `SELECT` 投影项或子句分隔处断开。若复用硬换行，`contains_hard_line` 会让 CTE 组无条件断开，无法保留短体的兼容版式。

### D2：WITH 列表作为独立分组，分隔符复用逗号策略

把 WITH 列表各项及其 CTE 查询体构造成可测宽分组；CTE 项之间使用与 SELECT 列表相同的逗号文档片段，让 `trailing` 和 `leading` 共用已定的选项语义。分组超过行宽时在 CTE 项边界断开；未超过时保留紧凑布局。CTE 体内部另有自身分组，避免仅因列表换行而无条件拆开短体。

不把 WITH 列表继续拼成固定 `Text(", ")`：它既绕过选项，也没有可供宽度判断的软断点。

### D3：保真门禁作为排版改动的验收边界

不改词令牌比较、语句切片、注释处理或 AST。新增用例覆盖短体、多 CTE、超宽体、leading/trailing；并复用 `cte_body_keeps_parentheses`、AST round-trip 与幂等场景。若重排产物改变词流或解析树，仍由既有门禁拒绝，不放宽门禁迁就新布局（ADR-0029、ADR-0030）。

### D4：不扩展公开选项面

沿用 ADR-0028 的文档式打印模型与 ADR-0033 的 `line_width`、`comma_position`、`layout` 选项；不新增类型、字段或命令行参数。

## Risks / Trade-offs

- [单个不可拆分表达式或标识符本身超过行宽] → 不拆词、不改写 SQL；只保证在现有安全边界可断时使用宽度约束，保留语义优先级。
- [CTE 与顶层查询共用翻译路径导致分隔方式串扰] → 显式传递 CTE 布局上下文，并以顶层既有输出、短 CTE 和嵌套 CTE 用例分别钉住两种行为。
- [断行改变既有 CTE 输出字节] → 短 CTE 与默认宽度建立兼容断言；宽度确实不足及 leading 逗号是有意的规范化变化。

## Migration Plan

无数据或配置迁移。先补失败的行为用例，再实现 CTE 可断上下文与 WITH 分组；随后运行 formatter 定向测试、核心库测试和格式检查。保真门禁、AST round-trip、幂等与现有官方方言裁判回归均须通过；严格 OpenSpec 校验作为材料验收。
