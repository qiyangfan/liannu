# Research

调研日期：2026-12-23。范围：HANDOFF 中登记的 CTE 体折行与 WITH 列表 Leading 逗号观感限制；核对现有规格、文档打印器行为与语义保全边界。

## 现状与源码证据

- `crates/liannu/src/format/mod.rs` 的 `translate_query` 对 WITH 项间分隔硬编码逗号和空格，并把 CTE 查询翻译结果交给 `inline_cte_query`。
- `inline_cte_query` 把 `SoftLine` 与 `HardLine` 都转换成空格，并将 `BreakableText` 收成不断形态。CTE 内部因此失去可供打印器测宽和断行的节点。
- `crates/liannu/src/format/doc.rs` 的 `Group` 通过 `fits` 判断宽度；含 `HardLine` 的组会由 `contains_hard_line` 强制断开。要兼顾短 CTE 紧凑与长 CTE 折行，CTE 体需要可断的软边界。
- `openspec/specs/formatter/spec.md` 已要求子句按行宽排版，并保留 AST、词令牌与幂等；`formatter-options` 已规定 `comma_position`，但没有把 WITH 列表纳入场景。

## 探针结果

可复现记录（原临时探针已删；以下输入与调用在当前树可直接重跑）：

- 输入：两个 CTE（`audit_summary` 聚合 + `risk_flags` 过滤）接三表 JOIN 的
  SELECT，全文见本节末尾折叠块。调用：`liannu::format_sql(sql,
  Dialect::Postgres, &FormatOptions { line_width: 80, ..Default::default() })`，
  取输出最长行。
- 结果一：默认 trailing 逗号下，输出最长行 **288 字符**——CTE 主体被压成单行，
  没有参与行宽约束。
- 结果二：同一输入设 `comma_position = leading`，WITH 项间仍由固定分隔符连接
  （最长行不变、无行首逗号行）——逗号没有移到断开后的下一行行首。
- 探针文件（本轮为 `crates/liannu/examples/probe_cte_replay.rs`）在记录结果后
  删除，不留入测试或产品代码；重跑时按上面调用重建即可。

<details><summary>探针输入 SQL</summary>

```sql
WITH audit_summary AS (SELECT user_id, COUNT(*) AS event_count, MIN(created_at) AS first_seen, MAX(created_at) AS last_seen FROM access_events WHERE tenant_id = 42 AND created_at >= '2026-01-01' GROUP BY user_id), risk_flags AS (SELECT user_id FROM audit_summary WHERE event_count > 1000)
SELECT u.email, a.event_count, a.first_seen, a.last_seen FROM audit_summary a JOIN risk_flags r ON r.user_id = a.user_id JOIN users u ON u.id = a.user_id ORDER BY a.event_count DESC
```

</details>

## 既有保真基线

- `crates/liannu/tests/formatter.rs` 已有 `cte_body_keeps_parentheses`、`multiple_ctes_keep_separating_commas`、带引号 CTE 别名、AST round-trip 与格式化幂等等测试；新布局须沿用这些约束。
- 官方 ADR-0028 决定文档式分组、宽度驱动断行与 `expanded` 强制展开；ADR-0029/0030 要求词令牌、AST、合法性和幂等门禁。此变更只增加 CTE 布局断点，不得放宽门禁。
- 仓内没有冻结的 formatter 输出语料；`corpus/` 下的 formatter referee 脚本不是格式化结果语料。回归以定向 formatter 测试和已有语义裁判为主。

## 立项判断

用上下文区分 CTE 体翻译，不在生成后压平文档树；WITH 列表和 CTE 体分别参与宽度决策，短体继续保持紧凑。WITH 项分隔复用已有逗号选项语义。不会拆开不可分的词或表达式；宽度无法满足时优先保持词法与语义保真。
