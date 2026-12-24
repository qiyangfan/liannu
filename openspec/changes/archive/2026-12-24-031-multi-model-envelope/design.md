# Design

## Context

ADR-0087（020，见 `docs/adr/ADR-0001-foundation.md` 篇内）已裁决：模型独立契约，共享仅限语义完全一致的外壳五类。032–035 四个模型变更已立项且全部依赖本变更。SQL 主干契约（report / policy / catalog）不动；`architecture.rs` 门禁扫描实现段中的解析器类型引用，外壳属于新模块，天然不涉树消费边界，不得引用任何解析器类型。

核心依赖约束：`serde_json` 已是核心库依赖（契约与语料在用）；外壳不新增任何依赖。红线：序列化确定性、无数值浮点、无时间与路径、fail-closed、契约单一来源（Rust 类型即契约）。

## Goals / Non-Goals

**Goals:**

- 外壳类型：来源身份、证据类别、时间窗、采样完整度、结论三态、负载挂载点——全部纯类型，派生 serde + schemars。
- 白名单守卫：架构测试断言外壳字段集合，防后续变更悄悄加「共享负载字段」。
- 契约与语料就位：JSON Schema 入库、冻结样例回放全绿，032–035 可直接消费。

**Non-Goals:**

- 不做任何模型的解析、规则、拦截码（032–035 各自定义）。
- 不提供入口接线（CLI/MCP/HTTP/绑定随模型变更接线）。
- 不迁移 SQL 报告（见 proposal Non-goals，永不做）。

## Decisions

### D1 外壳落在核心库新模块 `envelope`

`crates/liannu/src/envelope/`，内部 `pub(crate)`，对外类型只在 `lib.rs` 门面出现一次。不建 `model`/`multimodel` 这类更大名字：模块名即边界——只放信封，模型实现各占自己的模块（如 `mongo/`、`es/`、`redis/`、`milvus/`，由 032–035 各自建立）。

备选：放进 `report` 模块旁路复用 SQL 报告头——否决：SQL 报告头携带方言、语句分类等 SQL 专属字段，混入即破坏白名单；外壳必须从零五类起。

### D2 字段即白名单，负载单一挂载点

外壳结构（声明顺序即序列化顺序）：

```text
contract_version  外壳契约版本（"model-envelope/1"）
model        模型标识（封闭枚举：mongodb | elasticsearch | redis | milvus）
product      调用方声明的产品边界（字符串，引擎不改写）
declared_version  调用方声明的版本边界（字符串）
evidence     证据类别（封闭枚举：static_request | plan | runtime_sample | aggregate）
completeness 采样完整度（封闭枚举：complete | sampled | unknown）
time_window  可选时间窗 { start, end, unit }（单位封闭枚举，整数边界）
verdict      结论三态（PASS | BLOCKED | ERROR，复用既有 Verdict 类型）
payload      模型负载整体挂载（外壳只透传，不定义内部结构）
```

字段冻结为架构测试：新增外壳字段必须先改本 design 与 ADR-0087 增补，测试即红，防止外壳演变成「报告版万能 AST」。

备选：负载字段按模型命名（`mongo_payload` / `es_payload`…）——否决：外壳每加一个模型就改一次类型，032–035 会互相牵动发布；单一 `payload` 字段配合外层 `model` 判别即可，且各模型负载自带 kind 标签（教训：serde flatten + 内嵌 tag 深坑，用嵌套对象自带 kind tag，负载顶层不用 flatten/tag）。

### D3 时间窗用整数区间 + 单位枚举

`start`/`end` 为整数，`unit` 封闭枚举（如 `ms | s | m | h | d`）。不做日期类型：红线无数值浮点、无墙钟；调用方导入什么就承载什么，换算与对齐是提供方职责。区间合法性（end ≥ start）由构造校验拒绝，fail-closed。

### D4 fail-closed 验收

`serde(deny_unknown_fields)` + 封闭枚举天然拒绝未知字段与未知值；错误文本英文、指明未知字段名（对外文本英文红线）。负载解析失败也 fail-closed：整体拒绝，不产出半份报告——三态 `error` 只用于「负载合法但模型分析报错」的语义，输入坏不是 error 态而是拒绝。

### D5 契约派生与守卫

外壳只嵌 `contract_version`（"model-envelope/1"），不嵌引擎版本——与 workload（workload-analysis/1）、query-plan（query-plan-analysis/1）两份既有契约同口径：非 SQL 报告契约跨引擎补丁版本稳定，冻结语料不随引擎 bump 重生成。结论三态复用既有 `Verdict` 类型（PASS/BLOCKED/ERROR），不另造枚举；模型负载内的 finding 类型由各模型自定义（既有 Finding 的 `Code` 是 SQL 固定码表，不可复用）。手写 serde 的类型（若封闭枚举用普通 derive 即可，无需手写）配 `json_schema!` 宏派生 JsonSchema 的既有纪律；schema 生成纳入 `contracts/` 既有生成管线（`gen_contracts.rs` + `contracts_sync.rs` 守卫）。不新增生成机制。

### D6 语料

`corpus/envelope/`：冻结样例覆盖五类字段各取值的组合、时间窗缺省/提供两态、三态各一例、未知字段拒绝、未知枚举拒绝。样例断言 JSON 序列化逐字节一致；回放测试挂进既有语料回放测试族。032–035 的语料各自建目录，不与外壳混编。

### D7 ADR 记账

裁决追加到 ADR-0087 所在篇（foundation 域）篇末，不单独开档：外壳字段白名单即 D2 清单、负载单一挂载点、fail-closed 口径、模型枚举登记流程（新模型 = 新枚举值 + 架构测试同步 + ADR 增补）。blueprint 第 15 节实现快照行同步。

## Risks / Trade-offs

- [外壳字段被后续模型变更悄然扩张] → D2 架构测试冻结字段集合；扩张必须过 ADR 增补，评审可见。
- [payload 透传导致跨模型负载互相看不懂] → 这是设计意图：模型契约互不共用（ADR-0087）；消费者按 `model` 字段分发。
- [时间窗单位枚举不够用（如纳秒、聚合窗口对齐语义）] → 单位枚举开放增补走 ADR；承载不换算的口径使增补不破坏旧样例。
- [版本声明是自由字符串，可能被滥用写漂] → 引擎只承载不校验产品/版本真伪；支持声明的真实性边界由 020/ADR-0087「支持声明判据」约束调用方，非引擎职责。

## Migration Plan

1. 落地类型 + 守卫测试 + schema + 语料（本变更）。
2. 032–035 各自接入：模型负载类型自带 kind，装入 `payload`；模型枚举已在 D2 登记，无需改外壳。
3. 回退：外壳是新增模块，SQL 主干零触碰；整体下线不产生迁移残留。

## Open Questions

（无——字段清单、fail-closed 口径、语料范围均已定。）
