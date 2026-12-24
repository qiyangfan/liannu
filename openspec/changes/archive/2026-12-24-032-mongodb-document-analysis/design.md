# Design

## Context

复用 explain/workload 先例（独立 `pub mod`、自由函数、自己的输入/报告类型、自己的语料族）。MongoDB 侧输入是 JSON 文档树，`serde_json` 已是核心库依赖；不需要新解析器依赖。规则骨架与官方证据见 research.md，冻结版本 MongoDB 9.0。

## Goals / Non-Goals

**Goals:**

- `mongo/` 模块：EJ v2 校验、命令文档模型、十个拦截码（九条分析规则与一个未知命令拒绝兜底）、外壳化报告。
- 语料族 + CLI 子命令 + 契约 schema，门禁全绿。

**Non-Goals:**

- 不解析 BSON 二进制（EJ v2 文本面足够，driver 层编码）；不做 explain/profiler 导入；不做索引/规模断言；不扩 policy；运算符键零上报（research 注入面结论）。

## Decisions

### D1 模块与入口

`crates/liannu/src/mongo/`，门面自由函数 `mongo::analyze(input: &MongoInput) -> ModelReport`。`MongoInput` 含来源声明（product、declared_version）与请求文档（serde_json::Value 或解析后的自有树）；解析失败走 ERROR 报告（稳定错误码），不 panic。

备选：引入 `bson` crate 解码二进制——否决：类型系统面（decimal128/binary subtype/datetime）对结构判定无增益，且增加 WASM 与 deny 面审计成本；官方 FAQ 确认请求文档即 BSON 树，EJ v2 是等价文本表示。

### D2 文档模型：先校验后遍历

两步：(a) EJ v2 校验——未知 `$` 类型标签拒绝（fail-closed），`$regularExpression` 值类型与 `$regex` 运算符键分轨；(b) 命令文档归一为自有枚举 `MongoCommand`（Find/Aggregate/Count/Distinct/Update/Delete/MapReduce——mapReduce 是官方点名的服务端 JS 承载面，按受支持命令进入分析；另有 Unsupported 兜底变体承载支持面之外的命令键），aggregate 的 pipeline 归一为阶段序列（阶段名 → 类别登记表，同 Redis 登记表模式：静态表 + 类别判定，规则读类别不点名）。Atlas 专用阶段（$search 族）登记为「平台限定」类别，self-managed 语义外单列注记。

### D3 拦截码

十个码：`UNSUPPORTED_COMMAND`（fail-closed 兜底）、`SERVER_SIDE_JS`、`UNBOUNDED_FIND`、`FULL_SCAN_SHAPE`、`AGGREGATION_FAN_OUT`、`UNBOUNDED_AGGREGATION`、`WRITE_ALL_DOCS`、`FIELD_EXPOSURE`、`AGGREGATION_WRITE_STAGE`、`PRIVILEGED_META_STAGE`。severity 全部 block；`MongoFinding` 自定义类型（code 封闭枚举 + 英文 message + 官方口径措辞），不复用 SQL `Finding`。一文档可产出多个发现（不同事实各自上报）。运算符键零上报由架构测试钉死：规则实现段不得出现对 `$ne`/`$gt`/`$in` 等键的拦截路径（对抗用例：全运算符 filter 的放行样例）。

### D4 判定细节（对 spec 场景的可判定化）

- UNBOUNDED_FIND：limit 字段缺省或 `== 0`（官方语义逐字）。
- FULL_SCAN_SHAPE：filter 缺省/空文档、`$where`（另报 JS）、`$regex`/`$regularExpression` 的 pattern 非句法前缀（首符号非 `^`/`\A`）或 options 含 `i`。前缀判定是纯句法检查，不做正则引擎。
- AGGREGATION_FAN_OUT：`$lookup` 子管道空或无 let 绑定引用；`$graphLookup` 无 maxDepth；`$facet` 位于首阶段；`$unionWith` 出现即报（第二来源）。
- UNBOUNDED_AGGREGATION：管道末端无 `$limit`/`$count`/`$sample`（有限 size）即报；`$sample` size 越官方伪随机条件时说明附注。
- WRITE_ALL_DOCS：update `q:{}`+`multi:true`、delete `q:{}`+`limit:0`、替换文档空 q。
- FIELD_EXPOSURE：find 无 projection；管道读路径无 `$project`/`$unset`（`$count`/`$group` 已限字段则不报）。
- AGGREGATION_WRITE_STAGE：`$out`/`$merge` 出现即报（写面事实）；`bypassDocumentValidation` 附注。

### D5 语料

`corpus/mongo/{cases.jsonl,expected.jsonl}` + `examples/gen_mongo_corpus.rs` + `tests/mongo_replay.rs`；期望只嵌契约版本，不嵌引擎版本。语料族 = research 十条种子 + 十码各一拦截一放行 + EJ 类型面样例（`$regularExpression`、relaxed 模式混入）+ 两类 ERROR + 运算符键放行对抗样例。

### D6 CLI 与契约

CLI 子命令 `mongo`（同 034 D6 口径：退出码 0/1/2、与核心库逐字节一致）；契约登记 `gen_contracts.rs` + `contracts_sync.rs`；类型桩在 037 接线。

### D7 记账

ADR-0087 篇末增补 Mongo 契约落地裁决（含运算符键零上报口径）；AGENTS.md 门禁清单增 `mongo_replay`；blueprint 第 15 节 MongoDB 状态更新。

## Risks / Trade-offs

- [EJ v2 relaxed/canonical 双模式带来类型歧义] → 校验层按官方 v2 语义收（mongoimport 先例），未知标签 fail-closed；冻结语料覆盖两模式样例钉行为。
- [九条分析规则对合法业务查询误拦（无投影读、无界聚合常见）] → 关卡哲学 + message 给定界改写建议；发现间不互斥，调用方按 verdict 与 code 自行处置。
- [阶段登记表滞后于 MongoDB 新版本] → UNSUPPORTED_COMMAND fail-closed 兜底 + 登记表生成管线可重跑（同 Redis D2）。
- [helper 方法（updateMany 等）不在契约面] → wire 命令是驱动层唯一落点（官方 FAQ），helper 在驱动内展开为同一文档；文档写明边界。

## Migration Plan

1. 模块 + 九条分析规则及一个未知命令拒绝兜底（测试先行）→ 语料冻结 → CLI → schema → 门禁 → validate。
2. 036/037 接线；explain/profiler 导入留独立变更。
3. 回退：新增模块整体下线，SQL 主干零触碰。

## Open Questions

（无。）
