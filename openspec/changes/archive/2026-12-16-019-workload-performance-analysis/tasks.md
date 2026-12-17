# Tasks

## 1. 定义规范化工作负载契约

- [x] 1.1 增加执行样本、聚合观测、来源范围、查询身份、metric、temporality、完整度和策略的 Rust 类型；验证：类型单测覆盖必填字段、非法组合与 14 方言标识。
- [x] 1.2 定义稳定的工作负载错误码、跳过原因、报告状态与 contract version；验证：序列化快照覆盖 PASS、BLOCKED、ERROR 和缺失观测。
- [x] 1.3 定义整数 coefficient、decimal scale、unit 的精确数值契约与 checked comparison；验证：十进制边界、单位换算、精度保留和溢出用例通过。
- [x] 1.4 从 Rust 类型生成 JSON Schema 并更新生成物；验证：`cargo test --locked -p liannu --test contracts_sync` 通过且 schema 差异只来自本契约。

## 2. 校验样本、摘要与数据完整度

- [x] 2.1 为两种 observation 形态编写缺字段、错口径、重复范围、累计值与窗口差值不可混用的失败用例；验证：新增测试先失败并覆盖每个稳定校验码。
- [x] 2.2 实现输入 envelope 校验、records/bytes 上限、未知 metric 保留和缺失指标跳过；验证：合法输入通过，畸形及超限输入返回稳定 ERROR 且不截断。
- [x] 2.3 实现来源完整度与 policy 可评估性的状态映射；验证：完整未命中为 PASS、阈值命中或关键数据缺失为 BLOCKED、无效单位为 ERROR。
- [x] 2.4 记录 14 方言输入标识与无原生遥测字段时的行为；验证：每种登记方言均可序列化，缺失 metric 不会自动补零。

## 3. 分析身份与查询结构

- [x] 3.1 实现 source namespace/scope/native ID 与 `liannu-fingerprint/1` 的并列身份模型；验证：跨实例相同 native ID 不合并，原生 hash 不覆盖连弩指纹。
- [x] 3.2 SQL 样本可用时复用现有方言画像计算指纹，解析失败时继续分析来源指标；验证：解析成功、解析失败、SQL 缺失三类样本均有对应行为。
- [x] 3.3 实现可选 related-evidence 引用与关联声明；验证：未关联的相似计划不绑定，显式关联仅并列证据且不改变来源真实性声明。
- [x] 3.4 验证报告隐私边界；验证：包含敏感字面量、绑定参数和计划载荷的输入，其序列化报告不回显原始内容。

## 4. 实现阈值发现与负担排序

- [x] 4.1 为 metric、statistic、unit、temporality 和阈值比较编写正反用例；验证：单次 execution duration 与 wall-clock、queue、aggregate total 各自只匹配同义策略。
- [x] 4.2 实现无默认阈值的策略求值和来源累计值处理；验证：无阈值时只保留观测，累计值不满足窗口策略时逐项跳过。
- [x] 4.3 实现从完整导入样本推导 observed count/sum/min/max/mean，并传播 sampling 标记；验证：不完整采样不生成总体 percentile，来源 percentile 原样保留其 statistic。
- [x] 4.4 实现单指标/单统计函数排序与确定性 tie-break；验证：同单位同窗口降序排列，不兼容 statistic 不代替且并列结果稳定。
- [x] 4.5 验证性能发现与安全判定隔离；验证：阈值命中只产生工作负载发现，不改变 `report.verdict`、`findings` 或既有 `PERF.*` 字节输出。

## 5. 暴露全部契约入口

- [x] 5.1 增加独立 Rust workload analysis 操作并生成规范 JSON；验证：同一请求重复调用结果逐字节一致，普通 `analyze` 输出快照不变。
- [x] 5.2 增加 CLI JSON 输入（文件或标准输入）与 workload analysis 子命令；验证：CLI 仅读取显式输入，不提供数据库连接、采集或文件路径转发给核心的能力。
- [x] 5.3 在 C 接口暴露同一工作负载操作；验证：生成头文件与实现同步，C 调用的规范报告与核心向量一致。
- [x] 5.4 在 Python 绑定暴露同一工作负载操作与类型；验证：Python 调用回放工作负载向量，输出报告与核心结果一致。
- [x] 5.5 在 Node 与 WASM 绑定暴露同一工作负载操作与类型；验证：两入口回放同一组向量，生成类型与 Rust 契约同步。
- [x] 5.6 在 JVM 与 Go 绑定暴露同一工作负载操作与类型；验证：两入口回放同一组向量，生成类型与 Rust 契约同步。
- [x] 5.7 在 MCP 暴露工作负载分析工具；验证：输入 schema 与规范输入一致，PASS/BLOCKED/ERROR 报告均作为有效工具结果返回。
- [x] 5.8 在 HTTP 暴露工作负载分析路由；验证：有效请求返回与 CLI 相同的规范报告，无法解析的请求返回 400。
- [x] 5.9 为十个契约入口增加共享工作负载一致性向量及文档；验证：执行样本、聚合观测、缺失 metric、来源 reset、阈值命中和三态结果均逐字节对拍，示例调用可运行。
- [x] 5.10 增加宿主侧工作负载采集开关与适配器交接；验证：默认关闭时不读取数据库配置、不调用适配器；显式开启且适配器已配置时只将规范化输入交给核心；开启但缺少适配器时返回稳定配置错误且不尝试连接。

## 6. 验证零 IO 与工作区集成

- [x] 6.1 增加核心工作负载分析的零 IO 结构检查；验证：架构门禁确认核心没有文件、网络、时钟、随机数或数据库驱动调用，宿主默认关闭采集。
- [x] 6.2 更新 ADR 与性能诊断文档，注明宿主采集开关默认关闭、原生采集由外部适配层负责；验证：文档不承诺随包提供 14 个 collector、不定义统一阈值、不预设产品发布版本。
- [x] 6.3 完成工作区门禁与核心 WASM 编译；验证：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`cargo machete`、`cargo llvm-cov --workspace --summary-only --fail-under-lines 71`、`cargo deny check` 与 `cargo check --locked -p liannu --target wasm32-unknown-unknown` 全部通过。
