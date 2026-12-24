# Spec Delta

## Purpose

Milvus 向量检索请求的静态分析契约：输入 RESTful API v2 JSON（camelCase 字段面 + `params` 内 snake_case 键）与端点身份，输出经共享证据外壳承载的结构风险报告。目标版本冻结 Milvus 3.0；规则证据源见本变更 research.md。本变更同时完成 020 留下的「向量检索逐产品选定契约」决策：首产品 Milvus，其余向量产品各自独立裁决。

## ADDED Requirements

### Requirement: 输入为端点身份加 RESTful v2 请求体

输入 SHALL 由端点身份（search/query/hybrid_search/get/insert/upsert/delete 与集合控制面端点）加对应 RESTful v2 请求体构成；顶层字段面按冻结版本封闭枚举（camelCase），`searchParams.params` 内键按官方指南收 snake_case（`metric_type` 同时接受 `metricType` 并注记可能被忽略）；未知端点与未知字段 SHALL 产出结论为 ERROR 的报告与稳定错误码（fail-closed）。

#### Scenario: 合法 search 请求接受

- **GIVEN** 输入端点 search、请求体 `{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","limit":10,"searchParams":{"metric_type":"COSINE","params":{"ef":100}}}`
- **WHEN** 分析
- **THEN** 输入被接受并进入正常分析

#### Scenario: 未知端点拒绝

- **GIVEN** 端点身份为 `frobnicate`
- **WHEN** 分析
- **THEN** 产出结论为 ERROR 的报告与稳定错误码

### Requirement: 无过滤检索

search/query/hybrid_search 缺 `filter` 或 `filter` 为空串 SHALL 产出拦截发现（NO_FILTER），说明 SHALL 引用官方「过滤把检索范围从整个集合收窄」口径，SHALL NOT 断言本次请求的实际代价；带非空 filter SHALL NOT 触发。

#### Scenario: query 空 filter 拦截

- **GIVEN** 输入 query 端点、请求体 `{"collectionName":"docs","filter":"","limit":10,"outputFields":["title"]}`
- **WHEN** 分析
- **THEN** 含 NO_FILTER 发现

#### Scenario: 带过滤放行

- **GIVEN** 输入 query 端点、请求体 `{"collectionName":"docs","filter":"id == 4321034832910","limit":1,"outputFields":["title"]}`
- **WHEN** 分析
- **THEN** 无 NO_FILTER 发现

### Requirement: 结果集上限与硬限违规

对 Search、Query、HybridSearch 端点，`limit` 缺失 SHALL 产出拦截发现（UNBOUNDED_LIMIT）；这些端点的 `limit` + `offset` 之和大于等于 16,384 SHALL 产出拦截发现并说明为官方硬上限违规；小 limit 且未越硬限 SHALL NOT 触发。其他端点 SHALL NOT 因缺少 `limit` 触发该发现。

#### Scenario: 硬上限违规拦截

- **GIVEN** 输入 `{"collectionName":"docs","filter":"color like \"red_%\"","limit":16384,"offset":1}`
- **WHEN** 分析
- **THEN** 含 UNBOUNDED_LIMIT 发现，说明注明官方硬上限

#### Scenario: 小 limit 放行

- **GIVEN** 输入 `{"collectionName":"docs","filter":"color like \"red_%\"","limit":10,"offset":0}`
- **WHEN** 分析
- **THEN** 无 UNBOUNDED_LIMIT 发现

### Requirement: 向量字段外带面

`outputFields` 含 `"*"` SHALL 产出拦截发现（VECTOR_FIELD_EGRESS）；无 collection schema 时，`outputFields` 与 `annsField` 同名 SHALL 产出同类弱事实发现；显式标量字段清单 SHALL NOT 触发。

#### Scenario: 星号输出拦截

- **GIVEN** 输入 `{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","limit":10,"outputFields":["*"]}`
- **WHEN** 分析
- **THEN** 含 VECTOR_FIELD_EGRESS 发现，说明注明无 schema 时为弱事实

#### Scenario: 标量清单放行

- **GIVEN** 输入 `{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","limit":10,"outputFields":["title","likes"]}`
- **WHEN** 分析
- **THEN** 无 VECTOR_FIELD_EGRESS 发现

### Requirement: 全集合范围

search/query/hybrid_search 的 `partitionNames` 不是非空字符串数组、或 insert/upsert/delete 的 `partitionName` 不是非空字符串，SHALL 产出拦截发现（FULL_COLLECTION_SCOPE），说明 SHALL 注明单复数分裂与默认分区语义；仅非空、形状有效的显式分区 SHALL NOT 触发。

#### Scenario: 缺分区拦截

- **GIVEN** 输入 `{"collectionName":"docs","data":[[0.1,0.2]],"annsField":"embedding","filter":"likes > {likes}","exprParams":{"likes":50},"limit":10}`
- **WHEN** 分析
- **THEN** 含 FULL_COLLECTION_SCOPE 发现

#### Scenario: 显式分区放行

- **GIVEN** 同上请求体加 `"partitionNames":["hot"]`
- **WHEN** 分析
- **THEN** 无 FULL_COLLECTION_SCOPE 发现

#### Scenario: 空或错误形状仍拦截

- **GIVEN** partitionNames 为 `[]`、含空白名或不是数组，或写请求的 partitionName 为空或非字符串
- **WHEN** 分析
- **THEN** 含 FULL_COLLECTION_SCOPE 发现

### Requirement: 字面量内嵌与模板占位

`filter` 内嵌引号或非 ASCII 字面量且未使用 `exprParams` 模板占位 SHALL 产出拦截发现（EMBEDDED_LITERAL），说明 SHALL 采用官方结构完整性/转义口径（引用「避免引号或运算符改变过滤结构」措辞），SHALL NOT 使用 SQL 注入表述；模板占位形态 SHALL NOT 触发。

#### Scenario: 内嵌字面量拦截

- **GIVEN** 输入 filter 为 `"status == \"active\" and city == \"北京\""` 且无 `exprParams`
- **WHEN** 分析
- **THEN** 含 EMBEDDED_LITERAL 发现，说明不含注入措辞

#### Scenario: 模板占位放行

- **GIVEN** 输入 filter 为 `"color like \"red_%\" and likes > {likes}"` 且 `"exprParams":{"likes":50}`
- **WHEN** 分析
- **THEN** 无 EMBEDDED_LITERAL 发现

### Requirement: ANN 参数事实

`params` 中 `ef` 大于官方推荐区间上界 10,000、`search_list` 小于 `limit`、`nprobe` 大于 65,536 SHALL 产出拦截发现（EXTREME_ANN_PARAMS），说明 SHALL 采用「超出官方推荐区间/低于下界」口径且 SHALL NOT 断言召回率或延迟；推荐区间内的参数 SHALL NOT 触发。

#### Scenario: 超推荐 ef 拦截

- **GIVEN** 输入 search 请求体 `"searchParams":{"metric_type":"COSINE","params":{"ef":100000}}`
- **WHEN** 分析
- **THEN** 含 EXTREME_ANN_PARAMS 发现

#### Scenario: 推荐区间放行

- **GIVEN** 输入 search 请求体 `"searchParams":{"metric_type":"COSINE","params":{"ef":100}}`
- **WHEN** 分析
- **THEN** 无 EXTREME_ANN_PARAMS 发现

### Requirement: 范围检索方向倒置

`params` 同时含 `radius` 与 `range_filter` 且 `metric_type` 已声明时，方向违背官方有效性表（L2 须 radius 大、IP/COSINE 须 range_filter 大）SHALL 产出拦截发现（RANGE_INVERSION）；`metric_type` 未声明时 SHALL 产出同码的待定事实发现，说明该组合是否有效取决于集合度量且这不是已证实的违规。由于当前所有 finding 均使 verdict 为 BLOCKED，此待定事实仍保守阻断；方向合法或仅设单参数 SHALL NOT 触发。

#### Scenario: COSINE 倒置拦截

- **GIVEN** 输入 `"searchParams":{"metric_type":"COSINE","params":{"radius":0.6,"range_filter":0.4}}`
- **WHEN** 分析
- **THEN** 含 RANGE_INVERSION 发现

#### Scenario: COSINE 合法放行

- **GIVEN** 输入 `"searchParams":{"metric_type":"COSINE","params":{"radius":0.4,"range_filter":0.6}}`
- **WHEN** 分析
- **THEN** 无 RANGE_INVERSION 拦截发现

### Requirement: 写入面与控制面族

delete 的 `filter` 仅在形如 `field == scalar_literal` 或 `field == {parameter}` 的单一比较时按主键等值近似放行；函数、字段表达式或其他比较形态 SHALL 产出拦截发现（WIDE_DELETE）。insert/upsert 的 `data` 序列化 JSON 文本长度达到静态 32 MiB 阈值时 SHALL 产出批量事实发现（INSERT_BULK_FACT），说明 SHALL 明确该阈值取官方每 RPC 64 MiB 上限的一半、JSON 文本长度不等同 protobuf 线缆大小且不证明服务端限制违规；重复主键事实也由该发现承载。集合控制面端点（create/drop/load/release/flush/compact/index）SHALL 归入独立的集合管理事实族，SHALL NOT 与数据访问族混用拦截码。

#### Scenario: 宽过滤删除拦截

- **GIVEN** 输入 delete 端点、请求体 `{"collectionName":"medium_articles","filter":"reading_time > 15"}`
- **WHEN** 分析
- **THEN** 含 WIDE_DELETE 发现

#### Scenario: 主键等值删除放行

- **GIVEN** 输入 delete 端点、请求体 `{"collectionName":"medium_articles","filter":"id == 4321034832910"}`
- **WHEN** 分析
- **THEN** 无 WIDE_DELETE 发现

#### Scenario: 函数比较删除按宽范围拦截

- **GIVEN** 输入 delete 端点、请求体 `{"collectionName":"medium_articles","filter":"array_length(tags) == 0"}`
- **WHEN** 分析
- **THEN** 含 WIDE_DELETE 发现

#### Scenario: 控制面归独立族

- **GIVEN** 输入端点为 collections/drop
- **WHEN** 分析
- **THEN** 结果归集合管理事实族，不含数据访问族拦截码

### Requirement: 静态不可声称边界

报告 SHALL NOT 含召回率、质量、延迟、索引存在性、加载状态、过滤后基数的任何断言；`dbName` 缺省 SHALL 仅承载目标库为 default 的作用域事实。

#### Scenario: 无质量断言

- **GIVEN** 任意输入的分析报告
- **WHEN** 检查负载
- **THEN** 不含召回率、延迟、索引存在性、加载状态相关字段或断言

#### Scenario: 默认库事实

- **GIVEN** 请求体无 `dbName`
- **WHEN** 分析
- **THEN** 负载作用域事实为目标库 default，无授权类发现

### Requirement: 结论三态与语料一致

结论 SHALL 为 PASS/BLOCKED/ERROR：有拦截发现为 BLOCKED，输入不可解析、端点或字段未知为 ERROR 且含稳定错误码，其余为 PASS；结果经共享证据外壳承载（model=milvus、证据类别=静态请求），冻结语料逐字节守护。

#### Scenario: 三态映射

- **GIVEN** 输入分别为拦截样例、放行样例、未知端点样例
- **WHEN** 分别分析
- **THEN** 结论分别为 BLOCKED、PASS、ERROR

#### Scenario: 语料逐字节回放

- **GIVEN** 冻结语料样例集
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节相同
