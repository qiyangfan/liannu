# Design

## Context

与 032/034 同构：explain/workload 先例、`serde_json` 已是核心依赖、外壳来自 031。ES 侧的特殊性：`_search` body 字段面必须封闭枚举（fail-closed 面对未知字段），索引目标在 URL 不在 body。规则骨架与官方证据见 research.md，冻结版本 9.6。

## Goals / Non-Goals

**Goals:**

- `es/` 模块：封闭 body 字段面校验、九条规则、外壳化报告。
- 语料族 + CLI 子命令 + 契约 schema，门禁全绿。

**Non-Goals:**

- 不做 ES|QL（独立语言，research 边界声明）；不做 Profile/慢日志导入；不做映射/索引侧成本断言；不做目标清单越权判定；不扩 policy。

## Decisions

### D1 模块与入口

`crates/liannu/src/es/`，门面自由函数 `es::analyze(input: &EsInput) -> ModelReport`。`EsInput` = 来源声明（product、declared_version）+ `targets: Vec<String>`（inventory，可空）+ `body`（search body）。

### D2 封闭字段面与 fail-closed

body 顶层字段与各查询/聚合容器的键面按冻结版本枚举为封闭 schema（serde `deny_unknown_fields` 口径的自有校验）；未知字段 → ERROR 报告（稳定错误码 UNKNOWN_FIELD）。版本 bump 新增官方字段 = 扩枚举 + 语料补样例 + ADR 增补，不走运行时宽容。深度未知键（query 容器内未知查询类型、aggs 内未知聚合类型）同样 fail-closed。

备选：未知字段忽略继续分析——否决：与默认拒绝红线冲突，且字段拼写错误会静默改变查询语义（ES 服务端同样拒绝未知顶层参数）。

### D3 拦截码

九个码：`FULL_SCAN_SHAPE`、`LEADING_WILDCARD`、`SCRIPT_EXECUTION`、`DEEP_PAGINATION_WINDOW`、`UNBOUNDED_AGGREGATION`、`PARTIAL_RESULTS`、`FIELD_EXPOSURE`、`EXPENSIVE_TERM_SHAPE`、`ALL_FIELDS_QUERY`。severity 全部 block；`EsFinding` 自定义类型，message 全部 can/may 级 hedging（research 边界 2），官方口径逐条入文案。数值比较只用官方固定常量（窗口 10000、fuzzy 默认 50、terms 默认 size 10、cardinality 封顶 40000），不设策略阈值。

### D4 判定细节

- 脚本面：递归枚举六个入口键（query.script/script_score/function_score.script、script_fields.*.script、sort._script.script、rescore[].script、runtime_mappings.*.script），出现即报，lang/source/params 进事实清单。
- FULL_SCAN_SHAPE：无 query 字段、`match_all`、query 为空对象、bool 四子句数组全缺省。
- LEADING_WILDCARD：query、post_filter、rescore[].query.rescore_query、standard retriever（含 rrf/linear 子项）、knn.filter 与 aggregation filter 查询树中，wildcard.value 首字符 `*`/`?`；query_string/simple_query_string 的 query 分词首项带前导通配且未设 allow_leading_wildcard:false；regexp.value 以 `.*` 开头。
- UNBOUNDED_AGGREGATION：容器键名枚举 significant_terms 即报（composite 默认 size 10 + after 流式分页属有限默认分页，不报）；terms.size > 10 报；cardinality.precision_threshold ≥ 40000 报（附注封顶）。
- PARTIAL_RESULTS：terminate_after > 0；timeout 存在；track_total_hits 为数值。三者各自成发现（独立事实）。
- FIELD_EXPOSURE：`_source` 缺省且未指定 stored_fields，或显式 true 即报；缺省但存在 stored_fields 时官方默认 false；`_source:false`、对象形态含实际限制范围的 includes/excludes 不报，includes 精确为 `*` 仍报。`fields` 清单不抑制本发现——官方 `_source` 与 `fields` 是独立检索通道，说明只建议 `_source.includes/excludes`。

### D5 语料

`corpus/es/{cases.jsonl,expected.jsonl}` + `examples/gen_es_corpus.rs` + `tests/es_replay.rs`；research 八条种子 + 九码各一拦截一放行 + 未知字段 ERROR + 深层未知查询类型 ERROR + non-object query ERROR + rescore/retriever 查询树 + stored_fields 与 source wildcard 边界 + targets inventory 样例；期望只嵌契约版本。

### D6 CLI 与契约

CLI 子命令 `es`（同 032/034 D6 口径）；契约登记 `gen_contracts.rs` + `contracts_sync.rs`；类型桩在 037。

### D7 记账

ADR-0087 篇末增补 ES 契约落地（封闭字段面口径、九码 hedging 文案纪律、ES|QL 边界）；AGENTS.md 门禁清单增 `es_replay`；blueprint 第 15 节状态更新。

## Risks / Trade-offs

- [封闭字段面在 ES 新版本面前全面 fail-closed] → 这是设计意图（默认拒绝红线）：新版本字段须显式扩枚举并过语料，比静默宽容安全；登记管线可重跑。
- [FIELD_EXPOSURE 对所有默认请求报警造成噪音] → 关卡哲学（AI 生成的检索默认暴露全部字段值得声明一次）+ message 给 `_source.includes` 改写建议；发现不改变调用方能力。
- [数值常量随 ES 版本漂移（窗口/默认值）] → 常量带版本注记集中于一处定义 + 语料钉行为 + ADR 增补流程。

## Migration Plan

同 032/034：模块 + 规则（测试先行）→ 语料 → CLI → schema → 门禁 → validate；036/037 接线；回退整体下线不触碰 SQL 主干。

## Open Questions

（无。）
