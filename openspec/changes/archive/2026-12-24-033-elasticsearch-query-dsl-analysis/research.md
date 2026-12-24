# Research

调研日期：2026-12-23。范围：Elasticsearch Query DSL `_search` 请求体静态分析契约的输入面、风险事实与诚实边界。官方来源（elastic.co/docs），URL 逐字保留。

## 版本冻结

- 当前稳定：**Elasticsearch 9.6.0**（下载页 "Version: 9.6.0"，2026-12-07 发布；9.5.x / 8.19.x 维护线仍在收补丁）。来源：https://www.elastic.co/downloads/elasticsearch 、https://github.com/elastic/elasticsearch/releases
- body 字段面 9.x 与 8.19 同构（8.19 参考页存在且同形：https://www.elastic.co/guide/en/elasticsearch/reference/8.19/search-search.html ）。

## 输入面（_search body）

主参考：搜索 API v9（https://www.elastic.co/docs/api/elasticsearch/operation/operation-search ）与使用指南（https://www.elastic.co/docs/solutions/search/the-search-api ）。

- 顶层 body 字段（官方名）：`query`、`aggregations`、`from`/`size`（默认 0/10）、`sort`（含 `_script` 脚本排序）、`_source`（默认 true；指定 stored_fields 后默认 false）、`fields`、`docvalue_fields`、`stored_fields`、`script_fields`、`track_total_hits`（默认 10000）、`terminate_after`（默认 0）、`timeout`（默认无）、`search_after` + `pit`、`min_score`、`post_filter`、`indices_boost`、`knn`（顶层）、`runtime_mappings`、`highlight`、`suggest`、`rescore`、`collapse`、`explain`/`profile`/`version`/`track_scores`/`stats`/`seq_no_primary_term`/`ext`/`retriever`/`rank`/`slice`。
- **区分**：`allow_partial_search_results`（默认 true）、`pre_filter_shard_size`、suggest 顶层快捷参数是 **query-string 参数不在 body**。
- 查询类型清单：https://www.elastic.co/docs/api/elasticsearch/types/_types-query_dsl-querycontainer ；主要类型页：match_all（"matches all documents"）、bool、match（operator 默认 OR）、term/terms（上限 65,536 项）、range、exists、prefix、wildcard、regexp（max_determinized_states 默认 10000、单条 1000 字符上限）、fuzzy（max_expansions 默认 50）、script、script_score、function_score、query_string、simple_query_string、knn（num_candidates ≤ 10,000）、semantic。
- 聚合：桶聚合总览（受 `search.max_buckets` 约束，默认 65,536）https://www.elastic.co/docs/reference/aggregations/bucket ；`terms`（默认 top 10、shard_size=size*1.5+10、大 size "push the whole aggregation close to the max_buckets limit"）https://www.elastic.co/docs/reference/aggregations/search-aggregations-bucket-terms-aggregation ；`composite`（默认 size 10、after 流式翻页；官方 "The composite aggregation is expensive"）https://www.elastic.co/docs/reference/aggregations/search-aggregations-bucket-composite-aggregation ；`cardinality`（H++ 近似、precision_threshold 上限 40000）https://www.elastic.co/docs/reference/aggregations/search-aggregations-metrics-cardinality-aggregation ；`significant_terms`（"can be expensive! It will attempt to load every unique word into RAM"）https://www.elastic.co/docs/reference/aggregations/search-aggregations-bucket-significantterms-aggregation ；`top_hits`（默认 3、不建议顶层）https://www.elastic.co/docs/reference/aggregations/search-aggregations-metrics-top-hits-aggregation ；管道聚合 https://www.elastic.co/docs/reference/aggregations/pipeline 。
- 分页与完整性：https://www.elastic.co/docs/reference/elasticsearch/rest-apis/paginate-search-results （"By default, you cannot use from and size to page through more than 10,000 hits… If you need to page through more than 10,000 hits, use the search_after parameter instead"；`track_total_hits` 数值 → relation=gte 下界语义）。
- 字段检索：https://www.elastic.co/docs/reference/elasticsearch/rest-apis/retrieve-selected-fields （`_source`/`fields`/`docvalue_fields`/`stored_fields`/`script_fields` 语义）。
- 多索引：索引目标在 URL 路径（逗号列表、通配、`_all`/省略等价 "Search everything"），body 无此字段；`indices_boost` 不能用于 data streams。来源：https://www.elastic.co/docs/reference/elasticsearch/rest-apis/search-multiple-data-streams-indices

## 风险事实与官方依据（规则集骨架）

| 码 | 官方依据（逐字要点） | 来源 |
| --- | --- | --- |
| FULL_SCAN_SHAPE | match_all "matches all documents"；count API 无 query 即 match_all 全量；空 query/空 bool 报「结构上等价于无过滤条件」（bool 页未明文规定空 `{}` 行为，不引 bool 页背书） | match-all 页、count API 页 |
| LEADING_WILDCARD | wildcard "Avoid beginning patterns with `*` or `?`…"；query_string "Allowing a wildcard at the beginning of a word (eg `*ing`) is particularly heavy… all terms in the index need to be examined"；regexp "avoid using wildcard patterns, such as `.*`…without a prefix or suffix"；`allow_leading_wildcard` 默认 true 可关 | wildcard/query_string/regexp 三页 |
| SCRIPT_EXECUTION | script query "Using scripts can result in slower search speeds"；script_score 受 `search.allow_expensive_queries` 管控；script_fields 每命中求值；sort `_script`；rescore script；runtime_mappings 脚本——六个入口都是 Painless 执行承载 | script-query、script-score、sort、retrieve-selected-fields 各页 |
| DEEP_PAGINATION_WINDOW | from+size 越过 10,000（`index.max_result_window` 默认，按索引可配）→「超过文档化默认值，可能被服务端拒绝」；官方替代路径 search_after/PIT | paginate-search-results 页 |
| UNBOUNDED_AGGREGATION | significant_terms "can be expensive…load every unique word into RAM"；composite "is expensive"（且为流式分页，**不采纳「无界」说法**）；terms size 显式越过官方默认 10 → 引 max_buckets 逼近警告；cardinality precision_threshold 封顶 40000 | 各聚合页 |
| PARTIAL_RESULTS | terminate_after 每分片早停（响应 `terminated_early`）；timeout + `timed_out`："returned results may be partial or empty"；track_total_hits 数值 → relation=gte；`allow_partial_search_results` 默认 true（query 参数，body 契约只作声明注记） | API 页、search-your-data 页 |
| FIELD_EXPOSURE | `_source` 缺省时默认返回整个文档源；指定 `stored_fields` 后缺省为 false；includes/excludes 可限制 `_source`，`fields` 是独立返回通道 | retrieve-selected-fields 与 search API 页 |
| EXPENSIVE_TERM_SHAPE | prefix "will not be executed if search.allow_expensive_queries is set to false"；fuzzy "High values in the max_expansions parameter can cause poor performance"（默认 50） | prefix、fuzzy 页 |
| ALL_FIELDS_QUERY | query_string 无 fields → `default_field` 默认取 `index.query.default_field`（`*` 即所有合资格字段） | query-string 页 |

## 静态不可声称（诚实边界）

1. 不主张索引/映射侧成本结论：一切代价引文与目标索引结构相关，无 catalog 时只报「官方对 X 形状的成本警示」，不断言本请求在该索引上昂贵（prefix 有 `index_prefixes` 映射时走优化路径，静态不可见）。
2. 措辞跟随官方 hedging（can/may），不写 is slow / will be expensive。
3. 不做时序/性能数字；`profile` 参数本身只报官方 "adds significant overhead" 一句。
4. 不主张「必然被服务端拒绝」：10,000 窗口与 max_buckets 均可配置。
5. 不主张实际执行结果：`search.allow_expensive_queries`、`script.allowed_types` 是集群侧状态，静态不可知。
6. terminate_after/timeout 只报「请求方声明了早停/限时」结构事实，不预断响应。

## 注入与安全面

- Painless 是受控沙箱（"a controlled sandbox environment…cannot access file systems, networks"，https://www.elastic.co/docs/explore-analyze/scripting/modules-scripting-security ）；inline 与 stored 脚本默认都允许，集群侧管控为 `script.allowed_types`/`script.allowed_contexts`。静态无法区分合法与恶意脚本 → 只报执行面存在 + lang/source/params 清单。
- query_string 把原始语法解析权交给服务端 Lucene 解析器（布尔算子、`field:` 前缀、通配、斜杠正则、模糊 `~`、邻近、范围、加权；保留字符转义规则）——诚实事实是「启用正则/通配/模糊子语法，可枚举出现的语法特性」。
- 任务候选中的 regexp flags `/?indeterminate` 在官方文档无对应物，**剔除**。

## ES|QL 边界

ES|QL 是独立管道查询语言（`_query` 端点，https://www.elastic.co/docs/reference/query-languages/esql ），**不进本契约**；契约文档保留一句边界声明。

## 语料种子（8 条，拦截+放行混合）

match_all；`{"query":{"bool":{}}}`；query_string 前导通配（对照 `allow_leading_wildcard:false` 后缀通配）；`{"from":45000,"size":100}`（对照 search_after 形态）；script_score（对照无 script 基线）；script_fields+`_source:false` 组合；terms size 50000（对照默认 size）；良性基线 bool filter + term + range。全文与逐条依据见调研底稿（2026-12-23 ES 调研报告）。

## 调研限制

- `precision_threshold` 默认 3000 的常见说法未能在本轮页面复现，**不冻结**默认值主张，只冻结 40000 封顶。
- `composite` 无 size 不构成无界（官方为默认 10 + 流式分页）——候选淘汰，改引 "is expensive" 警告；`pre_filter_shard_size` 不作完整性风险项（官方仅描述为预筛优化参数）。
- 未实测任何集群；全部事实为 9.6 文档口径，版本化样例冻结在语料里。
