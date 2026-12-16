# 018 mapper 面：重复 id 拒绝与 choose 变体预算

## Why

当日全量评审（2026-12-15）发现 mapper 面两处假绿/无界形态：①MyBatis 装载期对重复的语句 id 与重复的 `<sql>` 片段 id 整仓拒载（StrictMap "already contains value"），静态面却静默按首个变体继续分析——被拒载的配置报了 PASS；②`<choose>` 分支变体数与文件内容线性相关（1 + Σ(分支数−1)），对抗 XML 可把变体推到数千，逐变体物化+内核判定算力无界。owner 授权「该修就修」。

## What Changes

- 新增 error 级 MapperCode `DUPLICATE_ID`：同一 `(namespace, id, databaseId)` 的语句或片段出现第二次即报（databaseId 变体共存是 MyBatis 既有语义，不报）；位置指向第二次出现的元素
- 新增 error 级 MapperCode `VARIANT_BUDGET_EXCEEDED`：单语句变体数超过预算 64 时，只分析前 64 个变体、该语句记 `analyzed=false` 并报 error——「没算完就不放行」的 fail-closed 口径
- 语料补四案：重复语句 id、重复片段 id、同 id 不同 databaseId（放行路径）、变体超预算；期望重生成后冻结
- 契约面：`contracts/mapper.schema.json` 重生成（码表扩两项）；engine_version 2.1.0 已在 006cad2 bump，本变更随 2.1.0 发布

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `mybatis-mapper`：MODIFIED「分支与循环骨架化」（变体预算 carve-out）；ADDED「重复 id 拒绝」

## Impact

- `crates/liannu/src/mapper_report.rs` 码表 +2（同主版本新增码不改既有义）；`crates/liannu-mapper/src/lib.rs` 重复检测与预算截断；语料 16→20 案；契约 schema 重生成
