# Research

调研日期：2026-12-23。范围：Milvus 向量检索请求静态分析契约的输入载体、表达式语言、参数语义、风险事实与诚实边界。官方来源（milvus.io / milvus-proto 仓库），URL 逐字保留。

## 版本冻结与载体选定

- 当前稳定：**Milvus v3.0 线（v3.0.8，2026-12-16）**；2.6.x 仍维护。来源：https://milvus.io/docs/release_notes.md
- 文档 URL 结构：RESTful 参考带版本目录 `https://milvus.io/api-reference/restful/v3.0.x/...`；用户指南 `/docs/*.md` 无版本目录 = 最新（3.0 口径），历史快照 `/docs/v2.6.x/...`。
- **载体选定 RESTful API v2 JSON**：官方稳定、v1 已宣布弃用（https://milvus.io/api-reference/restful/v2.5.x/About.md ）；gRPC proto（已迁独立仓库 https://github.com/milvus-io/milvus-proto/blob/master/proto/milvus.proto ）否决——向量走二进制 `placeholder_group`，JSON 化丢失语义且非官方文档化请求形态。

## 输入面（RESTful v2，v3.0.x 参考，字段名逐字）

- 数据面端点（POST）：`/v2/vectordb/entities/search`、`/query`、`/hybrid_search`、`/insert`、`/upsert`、`/delete`、`/get`。参考页：Search https://milvus.io/api-reference/restful/v3.0.x/v2/Vector%20%28v2%29/Search.md 、Query 同目录、Hybrid Search 同目录、Delete 同目录。
- 顶层字段 **camelCase**（自 2.5.x/2.6.x 即统一）：`dbName`、`collectionName`（必填）、`data`（与 `ids` 互斥）、`ids`、`annsField`、`filter`、`limit`、`offset`、`outputFields`、`partitionNames`（search/query/hybrid 复数）、`searchParams`、`groupingField`/`groupSize`/`strictGroupSize`、`consistencyLevel`、`exprParams`（模板值）、`functionScore`/`functionChains`（3.0-only）、`orderByFields`。Query 的 `filter` 可选；Delete 的 `filter` 描述必填，"Setting filter to an empty string skips scalar filtering"。
- **`searchParams` 内 snake_case**：REST 指南明确 "Inside `searchParams`, write the metric key in snake_case as `metric_type`"（`metricType` 在该位置会被忽略）——https://milvus.io/docs/index_selection_restful.md ；而 API 参考 schema 又列 `searchParams.metricType`、hybrid `search[]` 用 `metricType`：**官方两处口径分裂，契约按指南收 `metric_type` 同时接受 `metricType` 并注记**。`params` 内键：`radius`/`range_filter`/`nprobe`/`ef`/`search_list`。
- **`partitionName` 单复数分裂**：search/query/hybrid 用 `partitionNames`（复数），insert/upsert/delete 用 `partitionName`（单数）。
- hybrid_search：`search[]` 数组（每元素 `data`/`annsField`/`filter`/`params{radius,range_filter}`/`metricType`/`limit`/`offset`/`exprParams`）+ `rerank`（`{"strategy":"rrf","params":{"k":10}}`，strategy ∈ rrf|weighted）。
- 控制面端点：`/v2/vectordb/collections/{create,drop,load,release,compact,flush,...}` 与 Index 段——独立事实族。

## 布尔表达式语言（官方页）

- 规则页（现名 Scalar Filtering Rules）：https://milvus.io/docs/boolean.md —— 逻辑 `&&/and`、`||/or`、`not`；比较 `> >= < <= == !=`；算术 `+ - * / % **`；`like/LIKE`（`%`/`_`）；`json_contains/JSON_CONTAINS(_ALL/_ANY)`；`array_contains/ARRAY_CONTAINS(_ALL/_ANY)`、`array_length`；`in`/`not in`。优先级表同页。
- JSON 访问：`json_field["key"]` 括号语法（https://milvus.io/docs/json-field-overview.md ）。
- 文本匹配：`TEXT_MATCH`（词间默认 OR）、`TEXT_MATCH_FUZZY`（3.0.0+，distance ∈ {0,1,2}）——https://milvus.io/docs/keyword-match.md 。
- **模板表达式（Filter Templating）**：https://milvus.io/docs/filtering-templating.md —— `filter = "age > {age} AND city IN {city}"` + REST 键 `exprParams`（SDK 侧 filter_params/filterTemplateValues/exprValues 各异）；正则模板 `=~ {pattern}` 值须合法 RE2。**官方动机**：模板 "reduces expression parsing overhead and avoids accidentally changing the filter structure when the pattern contains quotes or operators"；复杂表达式（尤其 CJK）"can significantly affect query performance"。**官方未使用「注入」一词**——契约定位为结构完整性/转义风险，不套 SQL 注入措辞。

## 参数语义（逐项官方出处）

| 参数 | 语义/范围/默认 | 出处 |
| --- | --- | --- |
| `metric_type` | L2（越小越相似）/ IP、COSINE（越大越相似）/ JACCARD、HAMMING | https://milvus.io/docs/single-vector-search.md 度量表、https://milvus.io/docs/range-search.md |
| `nprobe`（IVF 系） | 范围 [1, nlist]，默认 8；"improving recall by expanding the search scope but at the cost of increased query latency" | https://milvus.io/docs/ivf-flat.md |
| `ef`（HNSW 系） | 默认 `max(limit,16)`；显式 ef 必须 ≥ limit；推荐 [K, 10K]；"larger ef means higher search accuracy but increases search time" | https://milvus.io/docs/hnsw.md |
| `search_list`（DISKANN） | 范围 [topk, int32_max]，默认 16；REST 指南 "equal to or slightly larger than limit" | https://milvus.io/docs/disk_index.md |
| radius/range_filter | 有效性表：L2 → `range_filter <= distance < radius`（radius 大）；IP/COSINE → `radius < distance <= range_filter`（range_filter 大）；range_filter 可为 0 | https://milvus.io/docs/range-search.md |
| limit/offset | top-K 语义；**硬上限 "the sum of limit and offset in a single ANN search should be less than 16,384"**；topk/nq ≤ 16,384、每 RPC 64 MB、维度 ≤ 32,768 | https://milvus.io/docs/v2.6.x/single-vector-search.md 、https://milvus.io/docs/limitations.md |
| 分组 | `groupingField` + group_size/strict_group_size；strict 只 attempt 不保证 | https://milvus.io/docs/grouping-search.md |
| rerank | RRF `params.k` ∈ (0,16384) 默认 60；Weighted `params.weights` ∈ [0,1] | https://milvus.io/docs/rrf-ranker.md 、https://milvus.io/docs/weighted-ranker.md |
| 迭代过滤 | `searchParams={"hints":"iterative_filter"}` | https://milvus.io/docs/filtered-search.md |
| 库作用域 | "specify the target database in each request body when the operation supports dbName"；缺省落 default 库；库级 deny_reading/deny_writing 静态不可知 | https://milvus.io/docs/manage_databases.md |

## 风险事实与官方依据（规则集骨架）

| 码 | 官方依据 | 风险形态 / 良性对照 |
| --- | --- | --- |
| NO_FILTER | 过滤使检索范围 "reducing the search scope from the whole collection to only the entities matching…"（filtered-search 页） | search/query/hybrid 缺 `filter` 或 `""` / 带过滤与分区 |
| UNBOUNDED_LIMIT | limit+offset < 16,384 硬上限；topk ≤ 16,384 | 缺 limit；limit+offset ≥ 16384（可判违规）/ `"limit":10,"offset":0` |
| VECTOR_FIELD_EGRESS | output fields 可含 "both the vector and scalar fields"；3.0.7 为向量输出加 base64 编码头（release notes） | `outputFields` 含 `"*"` 或向量列名 × 大 limit / 显式标量字段清单 |
| FULL_COLLECTION_SCOPE | 分区 "restrict your searches and queries within certain partitions" | 缺 `partitionNames`（复数面）或 `partitionName`（写面单数）/ 显式分区 |
| EMBEDDED_LITERAL | 模板官方动机（引号/运算符改变过滤结构、解析开销） | filter 内嵌引号/CJK 字面量且无 `exprParams` 占位 / `filter:"age > {age}"` + exprParams |
| EXTREME_ANN_PARAMS | nprobe/ef/search_list 官方权衡措辞与推荐区间 | ef > 10000（推荐区上界）；search_list < limit；nprobe > 65536 / `{"ef":100}` |
| RANGE_INVERSION | radius/range_filter 方向有效性表（有 `metric_type` 时可判方向；无 metric 降级待定事实） | COSINE 下 radius 0.6 > range_filter 0.4 / COSINE 下 0.4 < 0.6 |
| WIDE_DELETE | delete 按过滤删除为官方主路径；主键等值为精确删除 | filter 非主键等值（`reading_time > 15`）/ `filter:"id == 4321034832910"`（官方示例逐字） |
| INSERT_BULK_FACT | 每 RPC 64 MiB 硬限；重复 PK 不检查（"creates a new entity with the same key"） | data 的 JSON 文本长度达到 32 MiB 静态启发式阈值；此长度不等同 protobuf 线缆大小，也不能证明服务端限制违规。重复 PK 与分区事实分别分析。 |
| COLLECTION_MANAGEMENT | 控制面端点族 | load/release/drop/flush/compact/index 端点 → 独立族事实，不与数据访问混码 |
| DEFAULT_DB_SCOPE | 缺 `dbName` 落 default 库 | 作作用域事实承载（target_db=default），不作授权判定 |

## 静态不可声称（诚实边界）

1. 召回/质量：ANN 近似官方定性（索引 "typically lowers the recall rate"），FLAT 才是精确基线——不得输出召回率或质量结论。
2. 延迟：官方只有定性权衡，无数值模型——不得输出延迟预测。
3. 索引存在性：REST describe 不返回索引类型/参数；契约默认无 collection 目录——不得声明「无索引/nprobe 无效」。
4. 加载状态：collection 是否 loaded 静态不可知。
5. 过滤后基数：「命中 0 条/范围小」类断言越界。
6. `V-03` 无 schema 时只能弱事实（`"*"` 与 annsField 同名），schema 目录导入属后续裁决。

## 语料种子（8 条，camelCase 口径）

research 产出 C1–C8：无 filter + 向量列外带 + 大 limit（拦）；过滤+分区+模板占位（放）；query 空 filter + limit+offset 越硬上限 + `outputFields:["*"]`（拦）；主键精确 query（放）；hybrid 双路无 filter + `outputFields:"*"` + limit 16384（拦）；hybrid 过滤 + weighted rerank（放）；insert 重复 PK 无分区（拦）；delete 宽过滤（拦，对照主键等值放行）。全文见调研底稿（2026-12-23 Milvus 调研报告）。

## 调研限制

- `searchParams.metricType`（API 参考 schema）与 `metric_type`（REST 指南）官方口径分裂，契约双收并注记「camelCase 在该位置可能被忽略」。
- 3.0 新增面（functionScore/functionChains/fieldOps/writeCondition/ids）作 3.0-only，2.6 语料不得依赖；2.6 兼容注记单列不进判定。
- 未实测任何集群；全部事实为 3.0 文档口径。
