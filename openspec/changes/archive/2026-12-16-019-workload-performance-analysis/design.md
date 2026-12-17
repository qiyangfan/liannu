# Design

## Context

见 `proposal.md` 的 Why 与 `research.md` 的官方来源矩阵。当前 `PERF.*` 是 SQL 结构/目录线索；018 的 `query-plan-analysis` 只解析显式提交的计划；`query-profile` 提供 `liannu-fingerprint/1`。本变更增加第四类输入——已采集的运行工作负载数据，不改变前述三类既有契约。

核心继续遵守 `openspec/project.md` 红线 1、3、4、5、10。数据连接、日志读取、监控轮询、采集去重、计数器快照差分、凭据管理、保留和告警投递均发生在核心外。新契约和安全/审核分层遵循 ADR-0019、ADR-0021、ADR-0025、ADR-0026；方言原生身份和格式的差异由显式元数据表达，遵循 ADR-0008、ADR-0009。

## Goals / Non-Goals

**Goals:**

- 以一个纯函数分析有界、已规范化的执行样本及来源聚合观测。
- 宿主侧采集开关默认关闭；启用时只调用宿主已配置的外部适配器，再把规范化数据交给同一个纯分析操作。
- 按具体 metric、statistic 和单位评估调用方阈值；分别识别单次耗时与窗口总负担，不虚构通用慢查询门槛。
- 保留来源、产品上下文、查询身份、时间范围、聚合口径、计数器 temporality 和数据完整度。
- 对可解析的 SQL 样本计算现有画像指纹；允许附带有明示关联关系的静态审核或计划证据，但不把不同证据压成一个分数或执行结论。
- 结果契约独立于 `Analysis`、`advisory/1`、`query-plan-analysis` 和安全 `report`；相同输入和策略经 Rust、C、Python、Node、WASM、JVM、Go、CLI、MCP、HTTP 十个契约入口得到逐字节相同的规范 JSON。

**Non-Goals:**

- 不在核心内实现数据库 collector、监控 daemon、driver、日志订阅、数据库连接、凭据、存储或告警推送；本变更定义宿主采集开关和适配器交接边界，但不随包内置 14 种数据库 collector。14 方言矩阵描述可转换的来源依据，不表示核心读取这些原生格式。
- 不从 SQL 文本或统计代理量自行推断数据库实际采用全表扫描、未命中索引、产生联表风暴或执行时长。
- 不定义统一默认慢阈值、跨来源成本分数、自动建索引建议、自动改写、查询拦截或 `report.verdict` 联动。
- 不把采集去重、轮询间隔、累计计数器 reset/delta 计算、数据保留和脱敏责任转交给核心。
- 不指定引擎或 crate 的发布主版本号；产品 SemVer 按实际变更、发布基线和 `versioning-policy` 处理。

## Decisions

### 1. 工作负载作为独立操作和报告

增加独立的 `WorkloadInput`、`WorkloadPolicy` 与工作负载报告契约，不给现有 `Analysis` 增字段。报告带自己的 contract version、状态、输入完整度、按查询身份分组的观测、阈值发现、跳过原因和可配置指标排名。

状态沿用现有三态结构以减少入口分歧：`PASS` 表示完整且本次已配置规则没有命中；`BLOCKED` 表示工作负载策略命中、需要性能复核；`ERROR` 表示请求无法按契约解析或比较。`BLOCKED` 只表示性能复核，不表示 SQL 执行被拦截，绝不改变 `report.verdict`。CLI 退出码对应 0、1、2。规范 contract version 由新增 Rust 类型和现行契约政策确定；本文不预占产品发布版本。

备选方案是把 observations 塞入 `Analysis.advisories` 或安全 `Report`。这会把实际运行遥测和单条 SQL 静态审核混成同一数据模型，也让普通 SQL `analyze` 的输出变化，故不采用。

### 2. 输入以 observation union 保留原始粒度

顶层输入含显式 `source`、方言/产品上下文、查询身份、数据集范围/完整度和 observation 列表。Observation 只取两类：

- `execution_sample`：一次已完成的执行记录，带来源执行 ID、执行范围以及逐项单次 metric。
- `aggregate_observation`：来源系统已经计算的摘要，带该摘要的统计函数、窗口、执行数、计数器口径与重置 epoch（来源能提供时）。

两个变体共用 `metric_id + value + unit + statistic + temporality + source_field` 的 metric envelope，但要求各自适用字段完整。`metric_id` 使用核心静态登记的公共语义族（如 `duration.execution`、`duration.wall_clock`、`duration.queue`、`rows.read`、`bytes.read`、`bytes.spilled`、`executions.count`、`cpu.time`）；方言/供应商专属信号使用受来源 scope 限定的 `source_metric`，不冒充可跨来源比较的公共指标。未知 metric 保留为不透明观测并跳过策略求值，而不是拒绝整个合法 batch。

备选方案是把所有原始数据库行塞进统一 JSON 并在核心猜字段。这会将外部格式漂移、SQL 方言和采集设置带入核心，违背无运行时插件及静态注册原则。核心只接收稳定 envelope；格式到 envelope 的映射在 adapter/host。

### 3. 数字保持精确，比较只发生在同义 metric 上

metric value 使用非负固定精度十进制整数表示：整数 coefficient、十进制 scale 和明确 unit，不使用浮点；原生单位换算由 adapter 按来源文档精确完成。阈值同时声明 metric、statistic、unit、比较符和数值。只有 metric 语义相同且单位可精确换算时才比较；不兼容、溢出或 scale 不支持产生稳定错误/跳过项，不做隐式舍入。

统计函数 `sample`、`sum`、`mean`、`min`、`max`、明确来源支持的 percentile 和 source-defined aggregate 分开标识。核心可以从完整导入样本精确推导 count/sum/min/max/mean，但必须标记为 `observed_input`；不能由截断日志或慢查询采样推导总体分位数。来源已产出的 p95 只有在它声明为 p95 且保留范围后才能参与 p95 策略。

备选方案是把所有时间转为毫秒浮点、把各类累计数转为一列“成本”。它会丢失精度，也无法处理并行 worker time、队列时长、slot/buffer 和云仓库 bytes 的量纲差别，故不采用。

### 4. 计数器差分属于 adapter，核心不轮询

外部 adapter 负责采集快照、辨别源端重启/清空/淘汰、在来源身份稳定时计算安全的窗口 delta，并传入区间观测；若只拿到累计值，就以 `cumulative` 暂存并保留 reset epoch/采集时间。核心只按输入明确声明的 temporality 评估：策略要窗口次数却收到自 reset 累计值时，该规则跳过并写明原因；若策略明确针对累计期本身，可按同一口径阈值比较。

不在核心做两快照差分的理由是：正确性需要知道 queryid/cursor/plan 是否仍是同一对象、server reset 是否发生、两个源表是否同一窗口。PostgreSQL stats reset、MySQL summary truncate、Oracle cursor 生命周期和 Teradata collection period 的规则均不同，核心无法在零 IO 下自行证实。

### 5. 身份空间分离，按显式关联建组

查询身份表示为 `(source_namespace, source_scope, native_id, native_id_algorithm_version)`。scope 可含实例、数据库/schema、用户/role、warehouse、plan/context 等来源字段；它必须由 adapter 填入其能证明的范围。SQL 文本可选；存在且可解析时核心按方言调用现有画像计算 `liannu-fingerprint/1`，该值独立存储。来源 native hash 与连弩 fingerprint 从不自动互换。

默认按完整来源身份分组。策略可请求按连弩指纹形成跨执行形态的 SQL 结构组，但需明确保留 dialect 和调用方指定的数据 scope；不能因指纹相同跨数据库、用户或工作负载边界合并。无法解析的 SQL 不阻止指标分析，只令内部 fingerprint 缺失，并记录关联跳过原因。

这一选择承认两类问题：来源 ID 对本数据库聚合语义最准确，但跨源可比性有限；连弩指纹可对齐 SQL 形状，却不是数据库真实 query identity，可能因解析能力、注释语义和不同 fingerprint 算法产生不同分组。

### 6. 阈值与负担排名分开，不生成综合分数

没有适用阈值时只报告导入事实。策略必须选择一个既有 metric/statistic 和阈值；比较规则由策略显式指定。单次 `duration.execution` 阈值回答单次执行耗时；`duration.total`/`executions.count` 等来源窗口统计回答总体负担。超阈值产生 workload finding，携带 observed value、threshold、unit、statistic、window 和来源 identity。

排名也必须声明排序 metric/statistic 和范围。报告可提供例如按窗口 total execution time、count 或 p95 单项排序的列表；并列时按完整身份键排序。不生成权重不可解释的多指标总分，不把排名首位自动叫作“最慢”。同批中存在样本和可能覆盖样本的来源摘要时分别输出，不做合计；明确互斥窗口可由调用方提供关系，核心只按关系检查输入，不做事件去重。

### 7. 运行证据仅按明确关联并列

一个 workload query group 可带 optional `related_evidence`，元素是调用方明确输入的 `advisory/1`、`profile` 或 018 `query-plan-analysis` 引用及 `association_kind`。它只表示外部声明的关联，不视为连弩验证了 SQL 与计划/样本来自相同执行。报告分节保存这些证据和出处；阈值发现、静态 advisories、计划 discoveries 不互相派生，也不合并成慢/快 Boolean 或安全 verdict。

默认不在一次 workload 批量调用里重复解析每条 SQL 并重算全套 `analyze`。若只有 SQL 样本文本，核心可单独算 profile fingerprint；要附静态 advisory 或计划，调用方以同契约显式传入并说明关联。这样避免大批样本重复执行 SQL parser 全管线，也复用现有证据来源边界。

### 8. 私密数据在边界内最少暴露

SQL 文本与原生摘要可能含敏感标识符/字面量。输入允许 SQL 仅用于 fingerprint/画像关联；adapter 在导入前按其权限和产品政策脱敏。核心报告不回显 SQL、参数、整段计划或采集日志，只发出内部 fingerprint、已显式保留的 query identity、metric 和可解释发现。`source_scope` 字段按声明 schema allowlist 建模，禁止把任意 SQL 文本、用户邮箱或 token 放进未结构化标签。核心不写日志、不持久化输入、不注入时钟。

与“回显原始 SQL 便于点开”相比，此方案减少报告、MCP、HTTP 和遥测日志中的意外泄漏；查询全文若需查看，由调用方沿已授权的 source ID 在外部工具中取回。

### 9. 输入有界，输出确定

单次调用只接受有显式 records/bytes 上限的 batch；达到上限返回 `ERROR` 并报告稳定码，不默默截断输入或漏掉最差样本。实现阶段通过内存/时间基准确定默认界限，界限作为强类型分析选项并有上限。阈值发现按来源身份、metric、窗口和统计函数稳定排序；排名按选定数值降序及身份键稳定 tie-break；跳过项按身份与 metric ID 排序。输出不加入“分析时间”或采集路径。

文件导入可由 CLI 在 core 外完成，并把解析后的输入交给同一 Rust 函数。HTTP/MCP 传输接收请求体内联 JSON，不接受文件路径和数据库连接信息。该数据能力不进入 LSP 编辑变更自动诊断循环；IDE 可通过其已有命令调用 CLI/API，但不采集数据库或保留工作负载历史。

### 10. 十个契约入口共享同一操作

工作负载分析 SHALL 覆盖项目一致性契约列出的十个入口：Rust 库、C 接口、Python、Node、WASM、JVM、Go、命令行、MCP 与 HTTP。各入口只负责输入转换、传输和结果呈现，调用同一核心分析操作；规范报告 JSON 使用同一契约与共享向量逐字节对拍，不允许绑定层或服务入口复制阈值、归组或排序逻辑。

CLI 可从文件或标准输入读取规范 JSON；C 和各语言绑定以各自既有调用方式接收同一逻辑输入并返回同一报告；MCP 与 HTTP 使用内联请求体，响应中的工作负载报告 JSON 与 CLI 规范输出一致。MCP 协议封装和 HTTP 响应头不属于报告字节比较范围。CLI 仍按 PASS/BLOCKED/ERROR 返回 0/1/2；MCP 将有效的状态报告作为工具结果返回，HTTP 对有效请求返回报告，对无法解析的请求返回 400。

十入口范围与项目现行契约一致性向量定义一致。LSP、VS Code、网页演练场等交互表面不新增数据库采集或后台监控；若其既有调用路径暴露工作负载分析，也只能转发此共享操作与规范报告，不另建分析逻辑。

### 11. 数据采集由宿主显式选择

采集开关属于核心外的 CLI/服务宿主编排配置，缺省为关闭。关闭时工作负载分析只接受调用方提供的规范化输入，不检查数据库环境、不读取连接配置、不尝试网络访问，也不要求安装数据库驱动。十个契约入口的核心分析契约保持纯输入/纯输出；开关状态不改变报告格式、阈值语义或入口一致性。

宿主只有在开关显式启用、采集源与窗口明确、且对应外部适配器已通过宿主静态集成或直接配置后，才可发起采集。适配器在核心外持有连接与凭据，负责源端读取、去重、重置识别和规范化，再把 `WorkloadInput` 交给核心。启用但未配置适配器或来源时，宿主返回稳定配置错误且不得尝试连接；不得因检测到环境变量、数据库地址或驱动而自动开启。核心和报告不接收或回显凭据。

本变更只实现开关的默认关闭行为、宿主调用边界和缺配置处理，不加入动态插件加载机制或具体数据库 collector。实际启用采集需要宿主集成相应适配器；没有适配器时，导入数据分析仍可独立使用。

## Risks / Trade-offs

- [外部数据看似统一但定义不一致] → 每个 metric 携带静态语义标识、单位、统计函数、时态和来源；未映射的专属值只保留并跳过。
- [阈值命中造成误报或用户把 BLOCKED 当安全拦截] → 无默认阈值；finding 展示精确比较；状态与退出码文档声明其只要求性能复核，不改变执行与安全判定。
- [静态样本或日志阈值过滤造成幸存者偏差] → 输出采样/覆盖完整度；禁止从入选慢样本推导总体均值与百分位。
- [来源计数器重置后差分为负或跨生命周期] → 由 adapter 处理 reset epoch；核心拒绝不一致 interval 或只保留累计语义。
- [来源 ID 被错误合并导致结论跨数据库] → 来源 namespace 和 scope 必填；自动归并只用完整身份，SQL fingerprint 默认不跨 scope。
- [批量 SQL 原文包含秘密或个人数据] → SQL 字段可选、核心不回显，规范报告不用 raw plan/SQL/log，adapter 可在导入前脱敏。
- [输入过大导致 WASM/绑定内存压力] → 以 records/bytes 双界限拒绝超限输入；通过可复现基准选定默认值，外部适配层自行分页和存储。
- [查询 ID/metrics 随产品版本改变] → 来源格式和算法版本显式化；未知 source metric 保留为 unsupported，不将历史 hash 当长期兼容 ID。
- [18/19 变更并行造成 public API 冲突] → workload API 独立命名和独立结果类型；依赖仅指 018 的可选关联证据格式，不要求它先完成或归档。

## Migration Plan

1. 按当前报告/契约政策创建工作负载输入、策略、报告和来源完整度的 Rust 类型与独立 JSON Schema；不指定引擎/crate SemVer。
2. 固定有限公共 metric registry、单位/scale 比较规则、observation union、身份 envelope、稳定 error/skip codes 和 batch 上限；为每种代表性统计口径冻结输入样例。
3. 实现纯核心 validator、样本/摘要分析、精确阈值、单指标排名、可选 fingerprint 和独立 related-evidence 输出；跨层任务均有正向、边界和缺失数据场景。
4. 在 Rust、C、Python、Node、WASM、JVM、Go、CLI、MCP 与 HTTP 十个契约入口暴露同一工作负载分析操作；入口只做类型转换、传输和输出。宿主侧采集开关默认关闭，启用时只调用已配置的外部适配器，CLI 文件读取留在 CLI，数据库访问不进入核心。
5. 为 14 种来源研究映射保留官方 citation 与格式适用范围。外部适配器单独开发、单独 version 和测试，不能因 019 核心支持 14 种 SQL 方言而声称 14 种 collector 已实现。
6. 生成契约/schema 和十入口共享向量并逐字节回放；证明核心 WASM 可编译、零网络/文件依赖、报告确定；更新相应 ADR 和能力文档。
7. 回滚只需撤销新增 operation/契约，不迁移核心持久数据，因为核心不存储采集样本。各外部宿主是否保留原始数据由其自身策略负责。
