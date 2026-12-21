# Proposal

## Why

MyBatis XML 的运行时 `${}` 已由 `DOLLAR` 拦截，但威胁模型只登记了策略谓词构造风险，且当前文案容易让人把“可注入点”误读成“已证明存在不可信数据流”。需要把检测能力、判定含义和残余风险写成同一份可验证契约，避免把 XML 扫描结果夸大为整个应用无 SQL 注入。

## What Changes

- 明确 `DOLLAR` 表示静态可见的运行时原文替换风险，不表示已证明调用方传入了攻击者控制的数据；由于扫描器看不到调用点和数据来源，仍对受支持的运行时替换保守拦截。
- 明确 `#{}` 绑定参数是值参数化形态；动态表名、列名、排序方向等 SQL 结构必须由调用方以固定白名单控制，扫描器不因注释、命名或 SQL 外形推断白名单安全。
- 在威胁模型中新增独立于行级策略谓词构造的 MyBatis 模板插值威胁，登记入口、前提、影响、缓解、验证和剩余风险。
- 明确 `liannu mapper` 的报告只覆盖调用方提交的 MyBatis XML；`PASS` 不代表调用代码、注解 Mapper、Provider、其他模板或整个应用不存在 SQL 注入风险。
- 调整 `DOLLAR` 的上下文文案：SQL 文本拼接类上下文描述为潜在注入面；参数路径上下文描述为动态绑定路径风险，不把它误称为已证实的 SQL 语法注入。

## Non-goals

- 不做 Java/Kotlin/Python 源码污点分析，也不扫描 MyBatis 注解、Provider、Java DSL、其他 ORM/模板或任意 JDBC 拼接。它们不是当前 XML 输入面的行为，跨过程数据流分析也不是现有确定性 SQL 内核的职责；MyBatis 官方文档确认注解 `<script>` 是另一种动态 SQL 输入面，本变更不把它暗示为已覆盖。
- 不根据 `OR 1=1` 等 SQL 形状猜测注入，不把 SQL 文本判定扩成漏洞签名库。SQL 形状不能证明数据来源。
- 不改变 `check`、`guard`、行级谓词生成或数据库执行行为；不增加绕过 `DOLLAR` 的策略开关。
- 不声称 `DOLLAR` 命中即确认可利用，也不声称扫描通过即应用无注入风险。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `mybatis-mapper`：明确 `DOLLAR` 风险信号语义、参数路径子类、扫描范围与报告结论边界。
- `threat-model`：由十二条扩为十三条，新增 MyBatis 运行时模板插值威胁并要求六项登记与可复核验证。

## Impact

- 安全契约与风险裁决依据：`openspec/specs/mybatis-mapper`、`openspec/specs/threat-model`、`docs/security/threat-model.md`；引用 ADR-0074（MyBatis mapper 面）与 ADR-0056（安全保障与威胁模型）。
- 对外文案：`crates/liannu/src/mapper_report.rs` 中 `DOLLAR` 按现有上下文更准确地表达风险；码值、级别、报告结构和拦截行为保持不变。
- 一致性期望与说明：`corpus/mapper/expected.jsonl`、Mapper 使用文档及 ADR-0074 的边界说明同步更新。
- 不新增依赖、输入面或规则码；既有 Mapper 语料回放作为该威胁的机器验证依据。
