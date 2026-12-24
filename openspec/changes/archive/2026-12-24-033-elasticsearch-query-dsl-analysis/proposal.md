# Proposal

## Why

ADR-0087（020）把 Elasticsearch Query DSL 列为 P1 第二位独立引擎方向：RAG 与全文检索应用的搜索请求体是结构明确的 JSON，静态风险事实（扫描形状、脚本执行面、部分结果完整性）可确定性判定。031 外壳已交付，本变更接入第二个模型契约。

## What Changes

- 新增能力域 `elasticsearch-analysis`：Elasticsearch `_search` 请求体的静态分析契约。输入为 Query DSL JSON（query、aggregations、from/size、sort、_source、track_total_hits、terminate_after、timeout 等）加调用方从 URL 填入的索引目标清单（纯 inventory 字段），目标版本冻结 Elasticsearch 9.6（2026-12-07 发布）。
- 自有请求模型与规则集：全扫结构形状（match_all / 空 query / bool 无子句）、代价形状（前导通配、regexp 前导 `.*`、fuzzy AUTO）、脚本执行面（script query、script_score、sort by script、script fields——Painless 执行承载）、深分页窗口（from+size 越过 `index.max_result_window` 默认 10000 的请求会被服务端拒绝——静态可判）、无界聚合（terms 无 size 等）、部分结果完整性（terminate_after/timeout/track_total_hits 削减语义）、字段暴露（_source 全拉）；每条规则拦截+放行成对，证据官方文档并标等级。
- 报告经 031 外壳承载：model=elasticsearch、证据类别=静态请求。
- CLI 子命令 `liannu es`：与核心库输出逐字节一致，退出码 0/1/2。
- 一致性语料：`corpus/es/` 冻结样例，纳入语料回放。

## Non-goals

- 不做 ES|QL：ES|QL 是独立查询语言（官方单列），输入编码、计划与诊断面完全不同；Query DSL 先行是 020 已裁决的 P1 边界，ES|QL 若进入按独立变更裁决。
- 不做 Profile/慢日志/Query logging 导入：证据类别不同（计划/运行记录/聚合指标），与静态请求契约无共享解析路径，由后续独立变更按 020 口径立项。
- 不判索引命中/相关性：无 mapping/索引目录输入（020 证据边界）；「前导通配可能昂贵」一类措辞按官方文档原文口径，不冒称实测。
- 不覆盖 `_search` 之外的端点族（index、bulk、reindex、analyze 等）：那些是写/管理面，不是查询分析；首契约聚焦检索请求体，管理面属后续独立裁决。
- 不加阈值类规则（不触碰 policy 能力域）：窗口越界（10000）是官方固定常量不是策略阈值；其余规则为结构布尔事实。
- 不接 MCP/HTTP/绑定入口（见 036/037）；不接 LSP；不定发布版本号。

## Capabilities

### New Capabilities

- `elasticsearch-analysis`: Elasticsearch Query DSL 静态分析契约——输入面、规则集与拦截码、外壳承载、语料一致性。

### Modified Capabilities

- `cli`: 新增 `es` 子命令需求。

## Impact

- `crates/liannu`：新增 `es` 模块（自有请求模型 + 规则，纯 serde_json 结构遍历，过 architecture 门禁与 wasm32 编译）。
- `contracts/`、`corpus/es/`、`crates/liannu-cli`：同 032 口径。
- `docs/adr/`：ADR-0087 篇末增补 ES 契约落地记录。
- 依赖：031（外壳）先行；036/037 依赖本变更。
