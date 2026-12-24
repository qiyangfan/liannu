# Design

## Context

与 032/033/034 同构：explain/workload 先例、外壳来自 031、`serde_json` 已是核心依赖。Milvus 特殊性：端点身份决定 body 形态（四模型中唯一）；官方两处口径分裂（metric 键、partition 单复数）须内建注记；本变更同时是「向量首产品选定」的裁决载体。规则骨架与官方证据见 research.md，冻结版本 Milvus 3.0。

## Goals / Non-Goals

**Goals:**

- `milvus/` 模块：端点分派、camelCase 字段面校验、filter 表达式解析器（词法 + 模板占位识别）、十条事实规则、外壳化报告。
- blueprint 第 15 节向量路线状态改写（Milvus 已选定，其余三家保持候选）。
- 语料族 + CLI 子命令 + 契约 schema，门禁全绿。

**Non-Goals:**

- 不做召回/延迟/索引/加载状态断言；不做 Qdrant/Weaviate/Chroma 契约（独立裁决，不继承规则）；不做 gRPC proto 载体；不扩 policy。

## Decisions

### D1 模块与入口

`crates/liannu/src/milvus/`，门面自由函数 `milvus::analyze(input: &MilvusInput) -> ModelReport`。`MilvusInput` = 来源声明 + `endpoint`（封闭枚举：Search/Query/HybridSearch/Get/Insert/Upsert/Delete + CollectionOp(子枚举)）+ `body`（serde_json::Value）。

### D2 端点分派与封闭字段面

端点 → 各自封闭字段面（serde deny_unknown_fields 口径校验）；官方口径分裂内建为方言注记：`searchParams` 内收 `metric_type` 并接受 `metricType`（注记「camelCase 在该位置可能被忽略」，官方指南口径）；`partitionNames`（读面）/`partitionName`（写面）双名各归各面。3.0-only 字段（functionScore/functionChains/fieldOps/writeCondition/ids）登记为冻结面的一部分，2.6 兼容注记只作展示。

### D3 filter 表达式解析

轻量词法解析器（手写，无正则库依赖）：分词（标识符、字符串字面量、数值、运算符、括号）、模板占位符 `{param}` 识别、引号/CJK 字面量探测。不做完整语法树——规则只需三类判定：是否含 `{param}` 占位、是否内嵌引号或非 ASCII 字面量、是否主键等值形态（delete）。RE2 有效性不做校验（正则模板值的有效性归调用方）。

### D4 拦截码

十个码：`NO_FILTER`、`UNBOUNDED_LIMIT`、`VECTOR_FIELD_EGRESS`、`FULL_COLLECTION_SCOPE`、`EMBEDDED_LITERAL`、`EXTREME_ANN_PARAMS`、`RANGE_INVERSION`、`WIDE_DELETE`、`INSERT_BULK_FACT`、`COLLECTION_MANAGEMENT`，外加 `UNKNOWN_ENDPOINT`（fail-closed 兜底）。severity 全部 block；`MilvusFinding` 自定义类型。数值参照官方硬限/推荐区间（16384、64 MiB、ef 10000、nprobe 65536）；INSERT_BULK_FACT 另用 32 MiB 静态 JSON 文本阈值（官方 64 MiB RPC 上限的一半），计算序列化 `data` 的 JSON 文本字节数。此值不是 protobuf 线缆大小，也不证明服务端限制违规。未声明 metric_type 的 RANGE_INVERSION 是待定事实而非已证实违规，但当前 findings 统一阻断，因此仍按 fail-closed 返回 BLOCKED。

### D5 语料

`corpus/milvus/{cases.jsonl,expected.jsonl}` + `examples/gen_milvus_corpus.rs` + `tests/milvus_replay.rs`；research C1–C8 种子 + 各码成对 + 未知端点/未知字段 ERROR + 控制面族样例 + 默认库事实样例；期望只嵌契约版本。

### D6 CLI 与契约

CLI 子命令 `milvus`（同 032–034 D6 口径）；契约登记 `gen_contracts.rs` + `contracts_sync.rs`；类型桩在 037。

### D7 记账与向量路线状态

ADR-0087 篇末增补两件事：Milvus 契约落地（载体、字段面分裂注记、十码边界）+ **向量首产品选定裁决**（选型理由：RESTful v2 JSON 官方文档化最完整、模板占位机制与 SQL 占位符约定同构、参数语义有官方参数页；Qdrant/Weaviate/Chroma 保持候选，各自独立裁决不继承本契约）。blueprint 第 15 节路线表向量状态同步改写（15.1 盘点快照不动）。AGENTS.md 门禁清单增 `milvus_replay`。

## Risks / Trade-offs

- [官方口径分裂导致行为歧义] → 双收 + 注记 + 语料钉行为；上游明确后随 ADR 增补收敛。
- [无 schema 时向量外带判定只是弱事实] → 设计意图（020 证据边界：缺目录不报缺索引）；schema 目录导入属后续独立裁决。
- [JSON 文本长度与 protobuf RPC 线缆大小不同] → 只把 data JSON 文本长度达到 32 MiB 作为静态启发式事实；报告明确说明该值不是线缆大小，也不证明服务端限制违规。

## Migration Plan

同 032/033/034：模块 + 规则（测试先行）→ 语料 → CLI → schema → 门禁 → validate；036/037 接线；回退整体下线不触碰 SQL 主干。

## Open Questions

（无。）
