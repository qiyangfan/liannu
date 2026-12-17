# Spec Delta

## Purpose

Defines Liannu's product boundary for analyzing AI application data-access operations across distinct request models while keeping SQL as its mainline and preserving a pure, offline analysis core.

## ADDED Requirements

### Requirement: 产品定位覆盖 AI 应用数据访问分析

连弩 SHALL 定位为 AI 应用数据访问分析内核，提供执行前静态分析与对调用方显式提交的计划、样本和聚合观测进行分析；SQL SHALL 保持主干。连弩 SHALL NOT 执行被分析操作，或将自身定位为通用数据库客户端、在线监控平台、APM 或数据代理。

#### Scenario: 查看产品能力

- **WHEN** 用户查看产品定位与能力说明
- **THEN** 说明执行前静态分析、导入证据分析和外部采集的职责边界，并说明 SQL 是主干

#### Scenario: SQL 主干与新模型并存

- **GIVEN** 产品路线包含 SQL 与非 SQL 数据访问模型
- **WHEN** 用户查看支持声明
- **THEN** SQL 能力继续按已登记方言声明，非 SQL 能力按各自模型、产品、版本和入口独立声明

### Requirement: 每种数据访问模型保留独立语义

每种已纳入支持范围的数据访问模型 SHALL 使用与其语义相符的输入、结构模型、分析规则和一致性样例；SHALL NOT 因其可通过 JDBC、兼容协议或连接器访问，就宣称其已由 SQL 方言引擎支持。

#### Scenario: 非 SQL 请求进入 SQL 分析入口

- **WHEN** 调用方把 MongoDB、Elasticsearch、Redis 或其他非 SQL 请求提交给 SQL 分析入口
- **THEN** 系统 SHALL NOT 将其解释为 SQL 方言请求或静默改用其他模型

#### Scenario: 多模式产品指定实际 API

- **GIVEN** 产品提供多种 SQL 方言或非 SQL API
- **WHEN** 调用方请求分析该产品
- **THEN** 使用调用方明确指定且已声明支持的产品模式和操作模型，不从产品名称推断 API

### Requirement: 静态分析与来源证据分别归因

分析结果 SHALL 区分请求结构推断、来源计划、单次运行样本和聚合观测；每条结论 SHALL 保留可用的来源、产品/格式版本、范围、单位与完整度，不从一种证据推导其他证据未提供的事实。

#### Scenario: 静态结构没有计划和运行数据

- **GIVEN** 输入只有查询或命令结构
- **WHEN** 生成分析结果
- **THEN** 结果只报告结构可支持的风险，不声称发生了扫描、索引未命中或实际耗时

#### Scenario: 导入来源计划或运行样本

- **GIVEN** 调用方提交受支持来源的计划、样本或聚合观测
- **WHEN** 生成分析结果
- **THEN** 对应结论保留证据类别与来源范围，并与静态推断分开呈现

### Requirement: 核心分析保持零 IO

分析核心 SHALL 只处理显式传入的请求、目录和证据；数据库连接、凭据、日志读取、轮询、扫描、存储、脱敏和告警投递 SHALL 位于核心之外，外部采集设置 SHALL 默认关闭。

#### Scenario: 默认离线分析

- **WHEN** 用户调用任一已支持模型的核心分析
- **THEN** 核心只消费显式输入，不探测环境、不连接外部系统、不要求数据库驱动或凭据

#### Scenario: 用户未启用适配器采集

- **GIVEN** 宿主适配器的采集设置未显式启用或未配置
- **WHEN** 用户分析数据访问请求
- **THEN** 宿主不发起连接、读取日志或扫描键空间

### Requirement: 支持目录区分产品、模型与状态

面向用户的支持声明 SHALL 按具体产品/模式、操作模型、证据类型及实际入口说明状态；候选、规划、排除和已支持状态 SHALL 可区分。SHALL NOT 将连接器目录、类别覆盖或方言兼容性表述为产品级能力已支持。

#### Scenario: 目录列出候选系统

- **WHEN** 产品目录列出尚未实现的系统或模型
- **THEN** 将其标为候选或规划状态，并与已支持能力分开

#### Scenario: 通用连接器未给出底层产品

- **GIVEN** 调用方只选择 JDBCX 或自定义连接模板，没有明确底层数据库产品和模式
- **WHEN** 用户查看连弩支持状态
- **THEN** 系统不宣称已支持该连接器可连接的所有数据库

### Requirement: Redis 大键和热键需要观测证据

Redis/Valkey 命令风险 SHALL 基于显式命令结构分析；大键、热键及实际内存占用 SHALL 仅在输入包含对应来源观测时报告。核心 SHALL NOT 主动扫描目标键空间。

#### Scenario: 仅有 Redis 命令输入

- **GIVEN** 输入含 `KEYS`、集合遍历或其他已知复杂度命令，但不含键大小或热度观测
- **WHEN** 分析命令
- **THEN** 可报告受命令参数和复杂度定义支持的风险，但不声称发现了具体大键或热键

#### Scenario: 导入键空间观测

- **GIVEN** 调用方提供带来源、范围和采样完整度的键大小或访问热度数据
- **WHEN** 分析 Redis/Valkey 缓存风险
- **THEN** 将大键或热键结论标记为导入观测，并保留抽样或扫描限制
