# Spec Delta

## ADDED Requirements

### Requirement: 显式查询计划分析请求

语言服务器 SHALL 提供显式 `liannu/explainPlan` 请求，接收方言、格式标识、版本元数据与调用方提供的计划载荷；该请求 SHALL 返回 `query-plan-analysis/1`，SHALL NOT 把计划文本当作 SQL 文档自动分析或连接数据库。

#### Scenario: 编辑器请求计划分析

- **GIVEN** 客户端提交已标记且受支持的计划输入
- **WHEN** 调用 `liannu/explainPlan`
- **THEN** 返回与 Rust 核心对同一输入逐字节相同的规范计划报告

#### Scenario: 无计划输入时保持 SQL 诊断

- **GIVEN** 只打开或修改普通 SQL 文档
- **WHEN** 语言服务器发布诊断
- **THEN** 只运行现有 SQL 判定与静态审核，不连接数据库或生成计划

#### Scenario: 计划格式错误

- **GIVEN** 显式计划请求的格式损坏或不受支持
- **WHEN** 调用 `liannu/explainPlan`
- **THEN** 返回稳定错误报告，不把载荷作为 SQL 执行或解释
