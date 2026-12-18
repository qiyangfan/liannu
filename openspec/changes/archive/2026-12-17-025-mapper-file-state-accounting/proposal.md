# Proposal

## Why

Mapper 分析用三个并行数组分别保存每个文件的解析根节点、namespace 和解析成功标记，最后又对每个文件反复扫描全部结果来重算语句数和问题项数。文件状态因此隐含在数组下标关系里，汇总工作量也随文件数与结果数相乘增长。

## What Changes

- 用一个私有的逐文件状态记录替换并行状态数组，把解析根节点、namespace 和分析完整性放在一起。
- 语句发出时累计语句数；全局去重后只遍历一次 mapper 问题项，得到每个文件的问题项数。
- 保持输入顺序、文件索引、`analyzed` 语义、计数语义、报告 JSON 和确定性输出不变。

## Non-goals

- 不修改公开 mapper 报告类型，也不新增逐文件状态字段；现有布尔值与计数仍是序列化契约。
- 不改变 mapper 报告顶层问题项与 skeleton 内嵌问题项的分布；改变 `finding_count` 含义需要单独决策。
- 不把 XML 解析、片段收集、语句展开和 SQL 检查合并成通用框架；它们有不同的数据与失败状态。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无；这是纯内部重构，`.openspec.yaml` 设置 `skip_specs: true`。

## Impact

- 核心实现：`crates/liannu-mapper/src/lib.rs` 和对应聚焦测试。
- `MapperReport` 与 `MapperFileReport` 的序列化保持逐字节稳定。
- 汇总从每个文件反复筛选结果，改为在问题项全局去重后线性累计。
