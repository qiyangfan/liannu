# Research

调研日期：2026-12-23。范围：MongoDB 请求静态分析契约的输入编码、命令面、风险事实与诚实边界。官方来源（mongodb.com/docs），URL 逐字保留。

## 版本冻结

- 当前稳定：**MongoDB 9.0-series**（官方 Release Notes 索引标注 "Current Stable Release (9.0-series)"，8.3/8.0/7.0 为 Previous Stable）。来源：https://www.mongodb.com/docs/manual/release-notes/
- 契约相关版本事实：9.0 起聚合 per-operation 内存上限（默认 1GB 或服务器内存 20% 取大，https://www.mongodb.com/docs/manual/core/aggregation-pipeline-limits/ ）；ppc64le 不支持 server-side JavaScript（https://www.mongodb.com/docs/manual/core/server-side-javascript/ ）。

## 输入面（wire 命令文档 + Extended JSON v2）

- `find`：https://www.mongodb.com/docs/manual/reference/command/find/ —— filter/sort/projection/skip/limit/batchSize/singleBatch/hint/let/collation/allowDiskUse/maxTimeMS 等；filter 未指定即全匹配；limit 未指定 = no limit，"A limit of 0 is equivalent to setting no limit"；skip "requires the server to scan from the beginning"（https://www.mongodb.com/docs/manual/reference/method/cursor.skip/ ）。
- `aggregate`：https://www.mongodb.com/docs/manual/reference/command/aggregate/ —— pipeline/cursor/allowDiskUse/let/hint（不适用于 $lookup 与 $graphLookup）/bypassDocumentValidation（仅 $out/$merge）等。
- 聚合阶段全集（9.0 manual 阶段索引）：https://www.mongodb.com/docs/manual/reference/mql/aggregation-stages/ —— 27 个标准阶段 + $changeStream 族 + $rankFusion；Atlas 专用（$search/$searchMeta/$vectorSearch/$listSearchIndexes）与元数据特权阶段（$currentOp/$indexStats/$collStats/$planCacheStats/$listSessions/$listSampledQueries/$queryStats/$querySettings/$shardedDataDistribution/$listClusterCatalog）分列。除 $out/$merge/$geoNear/$changeStream 族外所有阶段可重复出现。
- `count`/`distinct`：https://www.mongodb.com/docs/manual/reference/command/count/ （无 query 时基于元数据可能近似，官方推荐 $match+$count 替代）、https://www.mongodb.com/docs/manual/reference/command/distinct/ 。
- 写命令（wire 级）：`update`（updates 数组：q/u/upsert/multi/arrayFilters/hint；multi "updates all documents that meet the query criteria"；替换文档不能 multi）https://www.mongodb.com/docs/manual/reference/command/update/ ；`delete`（deletes 数组：q/limit，limit 0=删全部匹配，官方示例 `q:{}, limit:0` 全删）https://www.mongodb.com/docs/manual/reference/command/delete/ ；updateMany/deleteMany 的官方全量语义（"Specify an empty document { } to update/delete all documents"）https://www.mongodb.com/docs/manual/reference/method/db.collection.updateMany/ 、https://www.mongodb.com/docs/manual/reference/method/db.collection.deleteMany/ 。
- **Extended JSON v2**：https://www.mongodb.com/docs/manual/reference/mongodb-extended-json/ —— Canonical 保类型、Relaxed 保可读，两者皆属 v2（mongoimport 默认接受）；关键类型：`$numberLong`、`$date`、`$oid`、`$binary`、`$numberDecimal`；**BSON 正则值 = `{"$regularExpression":{"pattern":…,"options":…}}`（v1 的 `$regex` 值形态已废）**。驱动把请求文档编码为 BSON 传输（"MongoDB represents queries as BSON objects"，https://www.mongodb.com/docs/manual/faq/fundamentals/ ），EJ v2 是同一文档树的文本表示——对结构分析等价。
- **双面甄别**：`$regex` 作为查询运算符键照常出现（"The query document must be in Extended JSON v2 format"，https://www.mongodb.com/docs/manual/reference/operator/query/regex/ ）；`$regularExpression` 是值类型。契约两者都收，语义不同。

## 风险事实与官方依据（规则集骨架）

| 码 | 官方依据（逐字要点） | 来源 |
| --- | --- | --- |
| UNBOUNDED_FIND | limit 缺省 = no limit；limit 0 = no limit | find 命令页、cursor.limit 页 |
| FULL_SCAN_SHAPE | 空 filter 全匹配；`$where` "cannot take advantage of indexes… requires a collection scan"；非前缀正则不具备官方描述的前缀范围优化条件（"prefix expression… construct a 'range' from that prefix"，且 case-insensitive "do not improve performance"）；`$ne`/`$nin` "not very selective… may perform no better than scan all documents"（选择性论证非禁用断言）；`$expr` 索引能力仅 $lookup 子管道内五比较符且 let 为常量时官方明示 | https://www.mongodb.com/docs/manual/reference/operator/query/where/ 、https://www.mongodb.com/docs/manual/reference/operator/query/regex/ 、https://www.mongodb.com/docs/manual/core/query-optimization/ 、https://www.mongodb.com/docs/manual/reference/operator/query/expr/ |
| SERVER_SIDE_JS | 安全清单点名 mapReduce/$where/$accumulator/$function；FAQ "You must exercise care… to prevent users from submitting malicious JavaScript"；客户端最佳实践 "the server executes that input as code… same class of risk as eval" | https://www.mongodb.com/docs/manual/administration/security-checklist/ 、https://www.mongodb.com/docs/manual/faq/fundamentals/ 、https://www.mongodb.com/docs/drivers/client-libraries-best-practices/ |
| AGGREGATION_FAN_OUT | `$lookup` "If a supporting index on the foreignField does not exist… likely has poor performance"；`pipeline: []` returns all documents；`$graphLookup` maxDepth 缺省递归到底、超 100MB 需 allowDiskUse；`$facet` 首阶段 "will perform a COLLSCAN… does not make use of indexes"、100MB 硬限不可落盘；`$unwind` 缺省丢 null/missing/空数组文档（结果完整性）；`$unionWith` 并入第二来源 | https://www.mongodb.com/docs/manual/reference/operator/aggregation/lookup/ 、https://www.mongodb.com/docs/manual/reference/operator/aggregation/graphLookup/ 、https://www.mongodb.com/docs/manual/reference/operator/aggregation/facet/ 、https://www.mongodb.com/docs/manual/reference/operator/aggregation/unwind/ |
| UNBOUNDED_AGGREGATION | 结果集 16MB 文档限、阶段数上限 1000（https://www.mongodb.com/docs/manual/core/aggregation-pipeline-limits/ ）；`$sample` 伪随机仅当首阶段+N<5%+>100 文档否则全读随机排序（https://www.mongodb.com/docs/manual/reference/operator/aggregation/sample/ ）；$sort 索引条件（首阶段或仅前随 $match，https://www.mongodb.com/docs/manual/reference/operator/aggregation/sort/ ） | 同左 |
| WRITE_ALL_DOCS | update `multi:true` 全量更新；delete `limit:0` 全删；空 filter 官方语义 "update/delete all documents in the collection" | update/delete 命令页、updateMany/deleteMany 方法页 |
| FIELD_EXPOSURE | "By default, queries in MongoDB return all fields in matching documents"；投影含排他不可混（_id 除外） | https://www.mongodb.com/docs/manual/tutorial/project-fields-from-query-results/ |
| AGGREGATION_WRITE_STAGE | `$out` 整体替换目标集合；`$merge` 可写回同一集合且官方警告 "documents may get updated multiple times or the operation may result in an infinite loop"；`bypassDocumentValidation` 仅对 $out/$merge 生效 | https://www.mongodb.com/docs/manual/reference/operator/aggregation/out/ 、https://www.mongodb.com/docs/manual/reference/operator/aggregation/merge/ |
| PRIVILEGED_META_STAGE | 元数据阶段多为 `aggregate:1` 特权内省面；若干被 Stable API V1 禁用 | aggregation-stages 索引、aggregate 命令页 |

## 注入面诚实度（两条硬结论）

1. **运算符键是正常词汇，一律不上报**：FAQ "If my_query contained special characters… the query simply wouldn't match any documents. users cannot hijack a query and convert it to a delete"；`$ne:null` 与业务合法 `$ne` 语法同形，静态不可区分意图。运算符注入的官方定位是「应用把未校验的外部 JSON 直转查询文档」的生产链路问题（客户端最佳实践页），不在请求结构层。
2. **JS 执行面是可上报的注入相关事实**：官方自己把 $where/mapReduce/$accumulator/$function 列为任意代码执行面并给出 `--noscripting`/`security.javascriptEnabled:false` 缓解（https://www.mongodb.com/docs/manual/administration/security-checklist/ ）。

## 静态不可声称（诚实边界）

1. 不声称实际索引使用：计划由 planner 运行时选择缓存（"the planner may still select the collection scan as the winning plan"，https://www.mongodb.com/docs/manual/core/query-plans/ ）；COLLSCAN/IXSCAN 是 explain 输出的 stage 值不是请求属性。
2. 不声称集合规模：count 无谓词走元数据可能近似；规模只有服务端可知。
3. 正则声明限于句法前缀条件：非前缀形态只说不具备官方前缀范围优化条件，前缀形态不保证实际用索引；`/^a.*/` 与 `/^a/` 官方明示效率不同。
4. `$expr` 只按官方文档化范围表述（$lookup 子管道 + 五比较符 + 常量 let）；$match 中 $expr 的一般索引行为官方未断言。
5. 不声称性能/落盘实际发生：100MB 落盘是条件性运行时行为且 6.0 起默认值取决于服务器参数；`allowDiskUse:true` 是许可位不是事件。
6. explain/profiler 输入不进本契约（证据类别不同，后续独立变更）。

## 语料种子（Extended JSON v2，10 条）

研究产出 10 条混排种子（5 拦截 / 3 良性 + 2 良性补充），覆盖：`$where`+无 limit、定界投影读、非锚定 `$regex`+limit 0、空管道 `$lookup`+$unwind、`$expr`+`$group` 定界聚合、`$graphLookup`+$out、update 空 q + multi、delete 空 q + limit 0、updateOne 按 _id 放行、distinct 带条件放行；并刻意覆盖 EJ 类型面（$date canonical 嵌 $numberLong、$numberLong、$oid、`$regex` 运算符、`$regularExpression` 值类型）。种子全文与逐条依据见调研底稿（本轮 2026-12-23 MongoDB 调研报告），冻结时按 032 tasks 1.2 甄别。

## 调研限制

- `$updateWith` 不存在（官方文档无此阶段/运算符），已从候选清单剔除。
- Atlas 专用阶段（$search 族）在 self-managed 不可用，本契约按结构面登记、不承诺 Atlas 语义。
- 未实测任何服务器；全部事实为 9.0 文档口径；版本化样例冻结在语料里。
