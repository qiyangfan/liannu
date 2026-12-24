# Proposal

## Why

`HANDOFF.md` 已将 CTE 体折行与 Leading 逗号观感列为已知限制。实测中，CTE 体经过 `inline_cte_query` 把换行压成空格，行宽 80 时仍出现 215 字符长行；WITH 列表分隔符又固定为逗号加空格，导致 `comma_position: leading` 对该列表无效。

## What Changes

- `formatter`（MODIFIED）：新增 WITH 列表与 CTE 体的布局要求；CTE 体参与行宽决策，超宽时按可断位置折行，短体继续保持紧凑；WITH 列表在断开时遵守逗号位置选项。
- `formatter-options`（MODIFIED）：把逗号位置要求扩展到 WITH CTE 列表；未断开的列表仍保持原来的行内逗号形态。
- 保持词令牌序列、语法树、注释保真与幂等要求；沿用 ADR-0028 的文档式打印模型、ADR-0029/0030 的词法与语义保全门禁、ADR-0033 的既有选项集合。

## Non-goals

- 不改变 `layout: expanded` 的既有语义：它继续展开所有可断分组，避免本变更重定义全局布局模式。
- 不新增命令行选项或选项默认值：现有 `line_width`、`comma_position` 已能表达目标行为，避免扩大配置面。
- 不重排其他列表或子句：本变更只补 WITH 列表与 CTE 体的布局缺口，避免扩大格式化行为变化面。
- 不改变注释承载策略：含注释语句继续按既有保真边界原样返回，避免为排版改动削弱注释安全保证。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `formatter`：增加 WITH 列表与 CTE 体按行宽折行的要求。
- `formatter-options`：`comma_position` 的适用列表增加 WITH CTE 列表。

## Impact

- `crates/liannu/src/format/mod.rs` 与 `crates/liannu/src/format/doc.rs`：调整 CTE 文档构造和 WITH 分隔符。
- `crates/liannu/tests/formatter.rs`：补充短 CTE、超宽 CTE、多个 CTE、Leading/Trailing 逗号、幂等及语法树保全场景。
- 无新增依赖、报告字段或入口 API。
