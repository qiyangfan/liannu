# Multi Model Envelope Specification

## Purpose

为 032–035 四个非 SQL 分析模型（MongoDB、Elasticsearch、Redis、Milvus）提供唯一允许共享的报告外壳：字段白名单取自 ADR-0087 列出的五类语义完全一致的元数据，外加模型结论三态与 fail-closed 验收语义。外壳不承载任何模型专属负载字段。

## Requirements

### Requirement: 外壳字段白名单

非 SQL 模型报告的外壳 SHALL 且仅 SHALL 包含以下字段组：来源身份（模型标识、产品声明、版本声明）、证据类别、可选时间窗（含其单位）、采样完整度、结论三态与整体负载挂载点。外壳 SHALL NOT 定义任何模型专属负载字段，负载 SHALL 由各模型契约独立定义并整体挂载。

#### Scenario: 字段清单封闭

- **GIVEN** 外壳类型的序列化输出
- **WHEN** 枚举外壳全部字段
- **THEN** 字段集合与白名单五类加结论三态完全一致，不存在承载请求树、计划算子、风险事实或规则码的字段

#### Scenario: 模型负载整体挂载

- **GIVEN** 某模型的分析结果
- **WHEN** 装入外壳
- **THEN** 模型负载以整体形式出现在外壳的负载字段中，外壳不拆解、不翻译、不重复承载负载内的任何字段

### Requirement: 来源身份由调用方声明

外壳的来源身份 SHALL 由调用方显式声明：模型标识取封闭枚举（mongodb / elasticsearch / redis / milvus / memcached），产品与版本为调用方声明的目标边界。引擎 SHALL 按声明值核对契约边界；模型枚举之外的值 SHALL 拒绝。

#### Scenario: 已登记模型接受

- **GIVEN** 调用方声明模型 `mongodb`、产品 `MongoDB`、版本 `8.0`
- **WHEN** 构造外壳
- **THEN** 来源身份按声明值原样承载，引擎不推测、不改写产品与版本

#### Scenario: Memcached 声明接受

- **GIVEN** 调用方声明模型 `memcached`、产品 `Memcached`、版本 `1.6.x`
- **WHEN** 构造外壳
- **THEN** 来源身份按声明值原样承载，序列化名与产品声明逐字符保留

#### Scenario: 未登记模型拒绝

- **GIVEN** 调用方声明模型 `foo`
- **WHEN** 构造外壳
- **THEN** 构造失败并返回明确错误，不产出任何报告

### Requirement: 证据类别与完整度承载

外壳 SHALL 承载证据类别（静态请求 / 计划 / 单次运行记录 / 聚合指标）与采样完整度（完整 / 采样 / 未知）。证据类别为封闭枚举；静态请求类别下，外壳 SHALL 标记其负载仅含结构风险，SHALL NOT 承载耗时、扫描量、索引命中等运行事实字段。

#### Scenario: 静态请求类别

- **GIVEN** 调用方提交静态请求分析并声明证据类别为静态请求
- **WHEN** 装入外壳
- **THEN** 证据类别与完整度按声明承载，负载中不存在任何运行时度量字段

#### Scenario: 完整度未知不解释为负面

- **GIVEN** 调用方声明采样完整度为未知
- **WHEN** 装入外壳
- **THEN** 完整度原样承载为未知，外壳不产生任何把缺失样本解释为「无问题」或「有问题」的推断字段

### Requirement: 时间窗显式且可选

时间窗字段 SHALL 可省略；提供时 SHALL 由显式区间（起、止、单位）构成，单位为封闭枚举。外壳 SHALL NOT 自行生成或填充任何时间值。

#### Scenario: 无时间窗

- **GIVEN** 静态请求分析不需要时间窗
- **WHEN** 构造外壳
- **THEN** 时间窗字段缺省，序列化输出不含空壳时间字段

#### Scenario: 时间窗只来自导入

- **GIVEN** 调用方导入聚合指标并声明时间窗
- **WHEN** 装入外壳
- **THEN** 时间窗按声明值承载，窗口语义（如聚合窗口对齐）由提供方解释，外壳不换算、不对齐

### Requirement: 契约版本标识

外壳 SHALL 携带自身契约版本标识（`model-envelope/1`）；SHALL NOT 携带引擎版本（非 SQL 报告契约跨引擎补丁版本稳定，与 workload、query-plan 两份既有契约同口径）。

#### Scenario: 契约版本承载

- **GIVEN** 任意模型的分析结果装入外壳
- **WHEN** 序列化
- **THEN** 输出含 `contract_version` 为 `model-envelope/1`，不含引擎版本字段

### Requirement: 结论三态

外壳 SHALL 承载模型结论三态：PASS（无阻断发现）、BLOCKED（存在阻断发现）、ERROR（无法完成分析），三态复用既有判定结果的结论类型。三态语义 SHALL 由各模型契约定义；外壳 SHALL 保证三态字段始终存在且取值封闭。

#### Scenario: 三态封闭取值

- **GIVEN** 任意模型负载
- **WHEN** 序列化外壳
- **THEN** 结论字段取值属于 pass / blocked / error 之一，不存在第四态或空值

#### Scenario: 错误态仍出报告

- **GIVEN** 某模型解析输入失败
- **WHEN** 输出报告
- **THEN** 外壳结论为 error 并承载该模型定义的错误说明，不静默丢弃、不降级为 pass

### Requirement: fail-closed 验收

外壳输入中出现的未知字段、未知枚举值 SHALL 一律拒绝，SHALL NOT 忽略或丢弃后继续；负载内任意深度出现非整数数值 SHALL 一律拒绝（外壳序列化语义「数值仅整数」在构造与解析双入口同口径执行）。

#### Scenario: 未知字段拒绝

- **GIVEN** 输入 JSON 含外壳未定义的字段
- **WHEN** 解析
- **THEN** 解析失败并返回指明未知字段名的错误，不产出报告

#### Scenario: 未知枚举拒绝

- **GIVEN** 输入 JSON 的证据类别为枚举之外的值
- **WHEN** 解析
- **THEN** 解析失败并返回明确错误，不产出报告

#### Scenario: 负载非整数数值拒绝

- **GIVEN** 输入 JSON 的负载内嵌套数组携带小数（如 `{"nested":[{"value":1.5}]}`）
- **WHEN** 构造或解析外壳
- **THEN** 拒绝并返回稳定错误码，不产出报告

### Requirement: 确定性序列化

同一外壳值在任意入口的序列化输出 SHALL 逐字节相同：字段顺序取结构体声明顺序，映射一律有序容器，不含墙钟时间与文件路径，数值仅整数。该语义 SHALL 由冻结语料守护。

#### Scenario: 跨次序列化一致

- **GIVEN** 同一外壳值
- **WHEN** 序列化三次
- **THEN** 三次输出逐字节相同

#### Scenario: 语料冻结守护

- **GIVEN** 一致性语料中的外壳冻结样例
- **WHEN** 运行语料回放
- **THEN** 当前输出与冻结期望逐字节一致，任一入口替换为其他绑定亦一致

### Requirement: JSON Schema 为对外唯一契约

外壳的对外 JSON 契约 SHALL 由 Rust 类型派生生成并入库；手写平行定义 SHALL NOT 存在。派生失败或类型与 schema 漂移 SHALL 使同步守卫测试失败。

#### Scenario: schema 漂移即红

- **GIVEN** 外壳 Rust 类型被修改而未重新生成契约
- **WHEN** 运行契约同步守卫
- **THEN** 测试失败并指出漂移点
