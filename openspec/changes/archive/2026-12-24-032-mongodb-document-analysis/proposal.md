# Proposal

## Why

ADR-0087（020）把 MongoDB 文档/聚合管道列为 P1 首位独立引擎方向：AI 应用（Agent 状态、会话存储、RAG 元数据）对 MongoDB 的访问面是结构明确的命令文档，静态风险事实可确定性判定。031 已交付四模型共享的证据外壳，本变更是第一个接入外壳的模型契约（依赖 031、032 顺序由依赖图表达）。

## What Changes

- 新增能力域 `mongodb-analysis`：MongoDB 数据访问请求的静态分析契约。输入为 canonical 或 relaxed Extended JSON v2 编码的 wire 命令文档，覆盖 `find`、`aggregate`（标准 pipeline stages）、`count`、`distinct`、`update`、`delete`、`mapReduce`（wire 级命令，helper 方法在驱动层落到同一命令文档）；目标版本冻结 MongoDB 9.0（2026-12 官方 Current Stable Release）。
- 自有请求模型与规则集（不转 SQL AST，不与 SQL 规则共用措辞）：服务端 JavaScript 执行面（`$where`、`$function`、`$accumulator`、`mapReduce`）、无界读（limit 缺省/为零）、全扫结构特征（空 filter、非锚定 regex）、聚合扇出（`$lookup`/`$graphLookup` 无界）、写操作无过滤（updateMany/deleteMany 空 filter）、字段暴露（无 projection）；每条规则同时给拦截场景与放行场景，证据一律官方文档并标等级。
- 报告经 031 外壳承载：model=mongodb、证据类别=静态请求、三态结论、负载整体挂载。
- CLI 子命令 `liannu mongo`：读 Extended JSON 文件或标准输入，输出外壳 JSON，退出码沿用 0/1/2 语义；与核心库输出逐字节一致。
- 一致性语料：`corpus/mongo/` 冻结样例（拦截+放行成对），纳入语料回放。

## Non-goals

- 不做 explain/profiler 导入：那是证据类别不同（计划/运行记录）的独立契约，输入编码与版本化样例要求（020 研究限制：冻结版本并保存版本化样例）与静态请求契约无共享解析路径，混档只会把两套评审绑死；由后续独立变更按 020 迁移计划第 3 条口径立项。
- 不解析 BSON 二进制：输入只收 Extended JSON v2。理由：BSON 解码引入类型系统（decimal128、datetime、binary subtype）与依赖面，对确定性判定无增益；各官方驱动都能产 canonical Extended JSON，调用方在驱动层完成编码即可。
- 不判索引命中/缺失：无 schema/索引目录输入（020 证据边界：缺目录不报缺索引）；结构特征措辞仅在有官方依据时报「无法利用索引范围的形状」一类，不冒称计划事实。
- 不做操作符注入溯源判定：`$ne`/`$gt` 等操作符键是正常 MongoDB 用法，静态无法区分插入来源；注入面只报「服务端代码执行承载存在」，不套 SQL 谓词字面量判据。
- 不加阈值类规则（不触碰 policy 能力域）：首契约规则全部是结构布尔事实，severity 由规则登记固定；要阈值就必须扩 policy 契约，属独立裁决。
- 不接 MCP/HTTP/绑定入口：服务面与绑定面接线见 036/037（依赖本变更），本变更只交付 CLI 比对基准。
- 不接 LSP：语言服务器面向 SQL 编辑面（015 口径）。
- 不定发布版本号（版本治理见 ADR-0065 现行决策）。

## Capabilities

### New Capabilities

- `mongodb-analysis`: MongoDB 请求静态分析契约——输入编码与范围、规则集与拦截码、外壳承载、语料一致性。

### Modified Capabilities

- `cli`: 新增 `mongo` 子命令需求（输入、输出、退出码、与核心库逐字节一致）。

## Impact

- `crates/liannu`：新增 `mongo` 模块（自有请求模型 + 规则，不引用 sqlparser 类型，过 architecture 门禁与 wasm32 编译）。
- `contracts/`：mongodb 请求与外壳负载 JSON Schema。
- `corpus/`：`corpus/mongo/` 冻结语料。
- `crates/liannu-cli`：`mongo` 子命令。
- `docs/adr/`：ADR-0087 篇末增补 MongoDB 契约落地记录（输入编码、版本冻结、规则边界）。
- 依赖：031（外壳）先行；036/037 依赖本变更的契约与语料。
