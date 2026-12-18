# Design

## Context

此前 `analyze` 用平行的 `roots`、`namespaces` 和 `parsed` 数组按文件索引保存状态。最终汇总在每个文件上都筛选一次全部语句与 mapper 顶层问题项；问题项在筛选前已做去重。文件被视为已分析的条件是 XML 解析成功、有 namespace，且每条发出的语句都已分析。有效但没有语句的 mapper 因此算已分析。

## Goals / Non-Goals

**Goals:**

- 每个输入文件的解析状态、namespace、语句数和分析完整性放在同一记录中。
- 对全局去重后的问题项只做一遍计数，不再按文件逐一过滤整份结果。
- 保持现有报告契约和每个汇总字段的含义。

**Non-Goals:**

- 不改变序列化后的 `MapperFileReport` 或 `MapperStatement` 结构。
- 不改变 `finding_count` 含义：它统计去重后的 mapper 顶层问题项；skeleton 内嵌问题项仍保留在 skeleton 下，不计入该值。
- 不重组 XML 展开或 SQL 分析阶段。

## Decisions

### D1. 每个输入文件使用一条内部状态记录

用单一数组保存每个文件的可选解析根节点、可选 namespace、分析完整性标记和语句计数。根节点缺失表示 XML 解析失败；根节点存在但没有 namespace 表示 XML 已解析但 mapper 不能完整分析。当前实现会继续从缺 namespace 的根节点提取语句，把这些语句标为 `analyzed=false`，并且不注册无法按 namespace 引用的片段；保持此行为。只有 XML 解析成功且 namespace 校验通过后，完整性才初始为真；任何发出的语句未完整分析都会把它清为假。

有效但缺 namespace 的根节点仍会发出语句记录，且这些记录保持 `analyzed=false`。单独的 `parsed` 标记是冗余状态，因为根节点是否存在已经能表示解析是否成功。

### D2. 发出语句时累计计数

每次追加 `MapperStatement` 时递增所属文件的语句计数。这样保持当前语义：缺 `id` 的 `<select>` 只发问题项、不计为语句；`<selectKey>` 自身则计为一条语句。

### D3. 去重后计数问题项

在 `dedupe_findings` 之后，为每个文件分配一个计数，并在遍历最终顶层 `findings` 时递增对应计数。此计数与序列化的顶层问题项列表一致，也避免重复 include/variant 问题项被多算。嵌套于 skeleton 的问题项不计入此值。

### D4. 明确保持完整性语义

XML 解析失败、namespace 缺失或为空、以及任意发出的语句 `analyzed=false` 时，将文件标为未完整分析。保持有效且有 namespace、但不含语句的 mapper 的空集语义：它仍算已分析。缺 `id` 的 statement 元素只发问题项、不发 `MapperStatement`，因此不增加语句计数。根级未知元素和重复 ID 问题项本身不改变完整性；重复 ID 的语句仍会被分析。

使用普通逐文件数据记录，而不是 GoF State 模式：这里保存的是累计事实，并没有可互换的状态行为。数据记录能直接展示有效状态组合，也不需要状态子类或分发。

## Risks / Trade-offs

- 完整性标记可能在错误时机被清除 → 覆盖无效 XML、缺 namespace、空 mapper、不支持的 `lang` 和变体数量上限。
- 文件问题项数可能偏离输出 → 只从最终去重后的顶层问题项列表累计。
- 文件顺序或索引可能改变 → 状态按输入顺序分配，每个报告索引仍取原输入位置。

## Migration Plan

1. 为当前文件状态与计数语义补 mapper 聚焦测试。
2. 用逐文件状态记录替换并行数组，并让片段/语句收集从该记录读取。
3. 发出语句时累计语句数；全局去重后累计 mapper 顶层问题项数。
4. 运行 mapper 单测与冻结 mapper 回放；序列化期望保持不变。
