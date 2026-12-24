# Elasticsearch Analysis Specification

## Purpose

Elasticsearch `_search` 请求体的静态分析契约：输入 Query DSL JSON body 与调用方填入的索引目标清单，输出经共享证据外壳承载的结构风险报告。目标版本冻结 Elasticsearch 9.6；规则证据源见本变更 research.md。

## Requirements

### Requirement: 输入为已冻结字段面的 search body

输入 SHALL 为 `_search` 请求体 JSON（字段面按冻结版本枚举）加可选索引目标清单（纯 inventory，由调用方从 URL 填入）；`query` 与 `post_filter` 存在时 SHALL 为 JSON 对象。body 中出现字段面之外的字段或非对象查询容器 SHALL 产出结论为 ERROR 的报告与稳定错误码（fail-closed），SHALL NOT 忽略未知字段或畸形查询继续分析。

#### Scenario: 已支持字段面接受

- **GIVEN** 输入 `{"query":{"bool":{"filter":[{"term":{"user.id":"kimchy"}}]}},"size":10}`
- **WHEN** 分析
- **THEN** 输入被接受并进入正常分析

#### Scenario: 未知 body 字段拒绝

- **GIVEN** 输入含冻结字段面之外的字段 `{"frobnicate": true}`
- **WHEN** 分析
- **THEN** 产出结论为 ERROR 的报告与稳定错误码，指明未知字段名

#### Scenario: 非对象 query 拒绝

- **GIVEN** 输入 `{"query":42,"_source":false}`
- **WHEN** 分析
- **THEN** 产出结论为 ERROR 的报告与 INPUT_MALFORMED 稳定错误码

### Requirement: 全量扫描形状

`match_all`、空 query 对象、空 bool 对象、无 query 字段 SHALL 产出拦截发现（FULL_SCAN_SHAPE），说明 SHALL 采用「结构上等价于无过滤条件」口径；带 term/range 等限定子句的 bool SHALL NOT 触发。

#### Scenario: match_all 拦截

- **GIVEN** 输入 `{"query":{"match_all":{}}}`
- **WHEN** 分析
- **THEN** 含 FULL_SCAN_SHAPE 发现

#### Scenario: 限定查询放行

- **GIVEN** 输入 `{"query":{"bool":{"filter":[{"term":{"user.id":"kimchy"}},{"range":{"@timestamp":{"gte":"now-1d/d"}}}]}}}`
- **WHEN** 分析
- **THEN** 无 FULL_SCAN_SHAPE 发现

### Requirement: 前导通配

wildcard 值以 `*` 或 `?` 开头、query_string/simple_query_string 词语以通配开头且未设 `allow_leading_wildcard:false`、regexp 值以 `.*` 开头 SHALL 产出拦截发现（LEADING_WILDCARD），说明 SHALL 引用官方「需检查全部词项」口径且采用 can/may 级措辞；检测范围 SHALL 包含 query、post_filter、rescore query、standard retriever query、kNN filter 与 aggregation filter；后缀通配与显式关闭前导通配的形态 SHALL NOT 触发。

#### Scenario: 前导通配拦截

- **GIVEN** 输入 `{"query":{"query_string":{"query":"user.id:*ing"}}}`
- **WHEN** 分析
- **THEN** 含 LEADING_WILDCARD 发现

#### Scenario: 后缀通配放行

- **GIVEN** 输入 `{"query":{"query_string":{"query":"user.id:ki*","allow_leading_wildcard":false}}}`
- **WHEN** 分析
- **THEN** 无 LEADING_WILDCARD 发现

#### Scenario: rescore 查询中的前导通配拦截

- **GIVEN** 主查询为 `match_all`，rescore 的 `rescore_query` 使用 `query_string` 查询 `*ing`
- **WHEN** 分析
- **THEN** 含 LEADING_WILDCARD 发现

#### Scenario: standard retriever 查询中的前导通配拦截

- **GIVEN** standard retriever 的 query 使用 `query_string` 查询 `*ing`
- **WHEN** 分析
- **THEN** 含 LEADING_WILDCARD 发现

### Requirement: 脚本执行面

body 任一位置出现脚本（script query、script_score、function_score 的 script、script_fields、sort 的 `_script`、rescore 的 script、runtime_mappings 的 script）SHALL 产出拦截发现（SCRIPT_EXECUTION），说明 SHALL 明示 Painless 执行承载与官方沙箱边界，SHALL NOT 对脚本语义或意图作断言；无任何 script 键的请求 SHALL NOT 触发。

#### Scenario: script_score 拦截

- **GIVEN** 输入 `{"query":{"script_score":{"query":{"match_all":{}},"script":{"source":"doc['likes'].value * 2"}}}}`
- **WHEN** 分析
- **THEN** 含 SCRIPT_EXECUTION 发现，说明不含脚本语义断言

#### Scenario: 无脚本放行

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}},"size":10}`
- **WHEN** 分析
- **THEN** 无 SCRIPT_EXECUTION 发现

### Requirement: 深分页窗口

`from` + `size` 越过文档化默认窗口 10,000 SHALL 产出拦截发现（DEEP_PAGINATION_WINDOW），说明 SHALL 采用「超过文档化默认值，可能被服务端拒绝」口径并给出 search_after/PIT 替代路径；窗口内分页 SHALL NOT 触发。

#### Scenario: 越窗拦截

- **GIVEN** 输入 `{"from":45000,"size":100}`
- **WHEN** 分析
- **THEN** 含 DEEP_PAGINATION_WINDOW 发现

#### Scenario: search_after 形态放行

- **GIVEN** 输入 `{"size":100,"sort":[{"@timestamp":"asc"},{"_id":"asc"}],"search_after":[1734988800000,"8"]}`
- **WHEN** 分析
- **THEN** 无 DEEP_PAGINATION_WINDOW 发现

### Requirement: 无界聚合形状

`significant_terms` 出现 SHALL 产出拦截发现（UNBOUNDED_AGGREGATION），说明引用官方「加载每个唯一词项进内存」口径；terms 聚合 `size` 显式越过官方默认 10 SHALL 触发；`cardinality` 的 `precision_threshold` 显式到达官方封顶 40000 SHALL 触发；`composite` 默认 size 10 + after 流式分页属有限默认分页，SHALL NOT 触发；默认 size 的 terms SHALL NOT 触发。

#### Scenario: 大 size terms 拦截

- **GIVEN** 输入 `{"aggs":{"genres":{"terms":{"field":"genre","size":50000}}},"size":0}`
- **WHEN** 分析
- **THEN** 含 UNBOUNDED_AGGREGATION 发现

#### Scenario: 默认 size terms 放行

- **GIVEN** 输入 `{"aggs":{"genres":{"terms":{"field":"genre"}}},"size":10}`
- **WHEN** 分析
- **THEN** 无 UNBOUNDED_AGGREGATION 发现

### Requirement: 部分结果声明

`terminate_after` 大于 0、`timeout` 存在、`track_total_hits` 为数值 SHALL 各产出拦截发现（PARTIAL_RESULTS），说明 SHALL 采用「请求方声明了早停/限时/计数上限，结果可能不完整」口径并引用 relation=gte 与 timed_out 语义；`track_total_hits: true` 且无早停参数 SHALL NOT 触发。

#### Scenario: 早停声明拦截

- **GIVEN** 输入 `{"query":{"match_all":{}},"terminate_after":100}`
- **WHEN** 分析
- **THEN** 含 PARTIAL_RESULTS 发现

#### Scenario: 精确计数放行

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}},"track_total_hits":true}`
- **WHEN** 分析
- **THEN** 无 PARTIAL_RESULTS 发现

### Requirement: 字段暴露

`_source` 缺省且 `stored_fields` 未指定，或显式为 true SHALL 产出拦截发现（FIELD_EXPOSURE），说明按官方返回整个文档源口径；`_source` 为 false、缺省但存在 `stored_fields`、含实际限制范围的 includes/excludes 白名单 SHALL NOT 触发。includes 含通配符 `*` 时仍表示全源返回，SHALL 触发。`fields` 清单是独立返回通道，SHALL NOT 抑制本发现。

#### Scenario: 全源返回拦截

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}}}`
- **WHEN** 分析
- **THEN** 含 FIELD_EXPOSURE 发现

#### Scenario: 白名单放行

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}},"_source":{"includes":["user.id","message"]}}`
- **WHEN** 分析
- **THEN** 无 FIELD_EXPOSURE 发现

#### Scenario: stored_fields 使缺省 source 关闭

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}},"stored_fields":["user.id"]}` 且没有 `_source`
- **WHEN** 分析
- **THEN** 无 FIELD_EXPOSURE 发现

#### Scenario: 通配 include 仍返回全源

- **GIVEN** 输入 `{"query":{"term":{"user.id":"kimchy"}},"_source":{"includes":["*"]}}`
- **WHEN** 分析
- **THEN** 含 FIELD_EXPOSURE 发现

### Requirement: 昂贵词项形状

prefix 查询、`max_expansions` 显式越过默认 50 的 fuzzy SHALL 产出拦截发现（EXPENSIVE_TERM_SHAPE），说明 SHALL 引用官方 `search.allow_expensive_queries` 管控类口径且不断言本请求必然昂贵；常规 match/term SHALL NOT 触发。

#### Scenario: prefix 拦截

- **GIVEN** 输入 `{"query":{"prefix":{"user.id":"ki"}}}`
- **WHEN** 分析
- **THEN** 含 EXPENSIVE_TERM_SHAPE 发现

#### Scenario: 常规 match 放行

- **GIVEN** 输入 `{"query":{"match":{"message":{"query":"error","operator":"and"}}}}`
- **WHEN** 分析
- **THEN** 无 EXPENSIVE_TERM_SHAPE 发现

### Requirement: 全字段查询

query_string/simple_query_string 未提供 `fields` SHALL 产出拦截发现（ALL_FIELDS_QUERY），说明按官方默认字段 `*` 口径；显式 fields 清单 SHALL NOT 触发。

#### Scenario: 无 fields 拦截

- **GIVEN** 输入 `{"query":{"query_string":{"query":"kimchy"}}}`
- **WHEN** 分析
- **THEN** 含 ALL_FIELDS_QUERY 发现

#### Scenario: 显式 fields 放行

- **GIVEN** 输入 `{"query":{"query_string":{"query":"user.id:kimchy","fields":["user.id"]}}}`
- **WHEN** 分析
- **THEN** 无 ALL_FIELDS_QUERY 发现

### Requirement: 静态不可声称边界

报告 SHALL NOT 断言请求在目标索引上实际昂贵或实际被拒绝；SHALL NOT 含时序数字或集群侧设置状态；索引目标清单 SHALL 只作 inventory 承载，SHALL NOT 作越权判定。

#### Scenario: 措辞 hedging

- **GIVEN** LEADING_WILDCARD 发现的说明文本
- **WHEN** 审读
- **THEN** 使用 can/may 级官方口径，无 is slow / will be expensive 表述

#### Scenario: 目标清单不判越权

- **GIVEN** 索引目标清单含通配模式 `my-index-*`
- **WHEN** 分析
- **THEN** 目标按 inventory 原样承载，不产生任何授权类发现

### Requirement: 结论三态与语料一致

结论 SHALL 为 PASS/BLOCKED/ERROR：有拦截发现为 BLOCKED，输入不可解析或含未知字段为 ERROR 且含稳定错误码，其余为 PASS；结果经共享证据外壳承载（model=elasticsearch、证据类别=静态请求），冻结语料逐字节守护。

#### Scenario: 三态映射

- **GIVEN** 输入分别为拦截样例、放行样例、含未知字段样例
- **WHEN** 分别分析
- **THEN** 结论分别为 BLOCKED、PASS、ERROR

#### Scenario: 语料逐字节回放

- **GIVEN** 冻结语料样例集
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节相同
