# Proposal

## Why

向量检索是 ADR-0087（020）P2 高价值路线（AI/RAG 关键访问模型），蓝图口径是「先逐产品选定契约，不合成通用向量 AST」。候选四家（Qdrant/Milvus/Weaviate/Chroma）中选定 **Milvus** 作为第一个向量产品：请求载体（RESTful v2 JSON）结构最完整、布尔表达式有官方模板占位符机制（与 SQL 侧谓词占位符约定同构）、过滤/ANN 参数语义有官方参数文档可作证据。owner 在立项指令中点名 Milvus。031 外壳已交付，本变更接入第四个模型契约，并完成「向量检索契约选定」这一 020 留下的逐产品决策。

## What Changes

- 新增能力域 `milvus-analysis`：Milvus 数据访问请求的静态分析契约。输入为 RESTful API v2 JSON 请求体（顶层字段 camelCase：`collectionName`/`outputFields`/`partitionNames`/`annsField`/`exprParams`；`searchParams.params` 内 snake_case：`metric_type`/`radius`/`range_filter`/`nprobe`/`ef`/`search_list`），覆盖 search/query/hybrid_search/get 与 insert/upsert/delete，另将集合控制面端点（load/release/drop/flush/compact/index）归入独立事实族；目标版本冻结 Milvus 3.0（v3.0.8，2026-12-16 发布），2.6 兼容注记单列。
- 布尔表达式解析：Milvus filter 表达式语言（比较、IN/LIKE、&&/||/NOT、JSON/数组函数、TEXT_MATCH 族、模板占位符 `{param}` + `exprParams`）；官方未使用「注入」措辞，模板占位约定定位为结构完整性/转义风险（引用官方「避免引号或运算符改变过滤结构」口径），与 SQL 侧谓词占位符约定同构。
- 规则集：无 filter 全集合检索（官方 filtered-search 语义）、limit 未设或 limit+offset 越过官方硬上限 16384、`outputFields` 含向量字段或 `"*"`（向量数据外带面）、缺 `partitionNames` 整集合访问、ANN 参数事实（nprobe/ef/search_list 超官方推荐区间，成本/召回权衡只报参数，不判召回）、radius/range_filter 方向倒置（官方有效性规则，有 metric_type 时静态可判）、写入面（insert 的 JSON 文本长度达到静态 32 MiB 阈值时报告批量事实；该阈值取官方 64 MiB RPC 上限的一半，不代表 protobuf 线缆大小或服务端违规；delete 宽过滤）、控制面分类（load/release/drop/flush/index 归集合管理族不属数据访问——分类事实）；拦截+放行成对。
- 报告经 031 外壳承载：model=milvus、证据类别=静态请求。
- CLI 子命令 `liannu milvus`：与核心库输出逐字节一致，退出码 0/1/2。
- 一致性语料：`corpus/milvus/` 冻结样例。
- blueprint 第 15 节向量路线状态更新：Milvus 从「候选」改「已选定首契约」，Qdrant/Weaviate/Chroma 保持候选（各自独立裁决，不继承本契约规则）。

## Non-goals

- 不判召回/相关性质量：ANN 是近似检索，低延迟或参数大不等于检索有效（020 证据边界：性能结论须与 recall/相关性共同解释，而质量评测属离线基准，不是静态请求分析）；本变更只报 ANN 参数事实。
- 不判索引/集合状态：无 collection schema/索引目录输入（020 证据边界：不报「缺索引」）；metric_type 与索引类型匹配等需要目录的判定不做。
- 不覆盖 gRPC/proto 载体：RESTful v2 JSON 为唯一输入载体（调研定载体时定边界）；gRPC 侧由调用方在网关层转 JSON 或由后续裁决承接。
- 不做 Qdrant/Weaviate/Chroma 契约：逐产品独立裁决（020「不合成通用向量 AST」），不继承本变更任何规则。
- 不做向量库采集/性能观测导入：证据类别不同，属后续独立变更。
- 不加阈值类规则（不触碰 policy 能力域）；官方固定上限（如 topk 上限）不是策略阈值。
- 不接 MCP/HTTP/绑定入口（见 036/037）；不接 LSP；不定发布版本号。

## Capabilities

### New Capabilities

- `milvus-analysis`: Milvus 向量检索请求静态分析契约——输入载体、表达式语言、规则集与拦截码、外壳承载、语料一致性。

### Modified Capabilities

- `cli`: 新增 `milvus` 子命令需求。

## Impact

- `crates/liannu`：新增 `milvus` 模块（RESTful v2 请求模型 + 表达式解析 + 规则）。
- `contracts/`、`corpus/milvus/`、`crates/liannu-cli`：同 032 口径。
- `openspec/blueprint.md` 第 15 节向量路线状态；`docs/adr/` ADR-0087 篇末增补「向量首产品选定 Milvus」裁决记录（选型理由、其余三家边界）。
- 依赖：031（外壳）先行；036/037 依赖本变更。
