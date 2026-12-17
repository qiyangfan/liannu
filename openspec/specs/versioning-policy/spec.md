# versioning-policy Specification

## Purpose

版本与弃用政策：各契约独立做语义化版本；问题码与规则编号不复用；弃用的东西至少保留两个次版本；支持窗口写明。回答的是使用者最关心的那个问题——「升级会不会坏」。

## Requirements

### Requirement: 各契约独立做语义化版本

判定报告、执行计划、格式化、血缘、画像、规则清单、C 接口 SHALL 各自有独立的版本号；引擎版本 SHALL 与它们无关。

#### Scenario: 版本号各自独立

- **WHEN** 查看各契约的版本号
- **THEN** 每份契约都有自己的版本号，不依赖引擎版本

### Requirement: 兼容规则有门禁

只增不改 SHALL 升次版本；删字段、改字段类型、改问题码或规则编号的含义、收紧默认值 SHALL 升主版本。契约的结构定义出现破坏性变化而没有升主版本时，门禁 SHALL 失败。

#### Scenario: 破坏性变化没升主版本被拦下

- **GIVEN** 一次改动从判定报告里删了一个字段，版本号只升了次版本
- **WHEN** 运行发布前门禁
- **THEN** 发布被阻止并指出被删的字段

#### Scenario: 新增字段升次版本

- **GIVEN** 一次改动给判定报告新增了一个可选字段并升了次版本
- **WHEN** 运行发布前门禁
- **THEN** 通过

### Requirement: 问题码与规则编号不复用

同一主版本内，问题码与规则编号的含义 SHALL NOT 改变，被移除的编号 SHALL NOT 被新的规则复用。

#### Scenario: 编号不复用

- **WHEN** 对比同一主版本内任意两个次版本的规则清单
- **THEN** 没有任何一个编号的含义发生变化或被另一条规则占用

### Requirement: 弃用至少保留两个次版本

标为弃用的接口、字段或规则 SHALL 至少保留两个次版本；弃用期间引擎 SHALL 给出弃用提示；移除 SHALL 发生在主版本里并附迁移指南。

#### Scenario: 弃用提示

- **GIVEN** 一个已被标为弃用的接口
- **WHEN** 调用它
- **THEN** 得到指明替代做法的弃用提示，功能仍然可用

### Requirement: 支持窗口写明

`SECURITY.md` SHALL 写明：最新主版本与上一个主版本收到安全修复。

#### Scenario: 支持窗口在文档里

- **WHEN** 阅读 `SECURITY.md`
- **THEN** 能看到哪两个主版本受支持

### Requirement: 第 1 代接口的迁移有对照表

新包不兼容第 1 代（kongming 仓内 0.2.0）的门面接口；文档 SHALL 附第 1 代到新接口的对照表，逐项列出新旧对应。本仓自己已发布的接口与字段被弃用时，SHALL 至少保留两个次版本并登记保留期限。

#### Scenario: 对照表逐项对应

- **WHEN** 阅读 Python 包的迁移文档
- **THEN** 能找到第 1 代的 `liannu.parse(sql, dialect=…)` 到新接口 `check` 的逐项对照，以及 `dialect_tier` 这类已弃用字段的保留期限

### Requirement: 语义解释与计划分析契约独立版本

原 `explain/1` 语义报告 SHALL 迁移为 `interpretation/1`；计划分析 SHALL 使用新的 `query-plan-analysis/1`；静态审核继续使用 `advisory/1`。三份契约 SHALL 独立演进，SHALL NOT 互相复用契约名或字段含义。

#### Scenario: 检查三个契约版本

- **WHEN** 查看语义解释、计划分析与静态审核结果
- **THEN** 契约版本分别为 `interpretation/1`、`query-plan-analysis/1`、`advisory/1`

#### Scenario: 静态与计划字段不混用

- **GIVEN** 一份同时需要静态审核与计划分析的查询
- **WHEN** 分别读取两个结果
- **THEN** 静态发现只在 `advisory/1` 中，计划发现只在 `query-plan-analysis/1` 中

### Requirement: 公开 explain 重命名按破坏性变更发布

将旧语义 `explain` 改名为 `interpret`、把 `explain` 用于计划分析 SHALL 不提供旧语义名称的兼容别名；C ABI SHALL 从 1 升至 2；整仓包 SHALL 在下一个尚未发布的主版本发布。

#### Scenario: 实施时确认主版本目标

- **GIVEN** 本变更准备进入实施与发布阶段
- **WHEN** 确认整仓包的发布版本
- **THEN** 依据正式发布记录与项目版本政策确定主版本号，不从未发布的计划推定具体版本

#### Scenario: 旧语义名称不保留

- **GIVEN** 调用方使用旧的语义 `explain` API、命令或工具名
- **WHEN** 升级到包含本变更的主版本
- **THEN** 旧名称不可调用，迁移文档将其映射到 `interpret`
