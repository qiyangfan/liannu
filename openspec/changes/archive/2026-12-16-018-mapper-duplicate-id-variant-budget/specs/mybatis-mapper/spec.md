# Spec Delta

## Purpose

评审发现的 mapper 面两处假绿/无界形态收口：重复 id 是 MyBatis 装载期错误，静态面必须与运行时同口径拒绝；choose 变体必须给算力上界，超界按 fail-closed 记未完成判定。

## MODIFIED Requirements

### Requirement: 分支与循环骨架化

`<if>` 内容 SHALL 始终纳入骨架（不判 OGNL 条件）；`<choose>` 分支 SHALL 互斥处理——骨架 SHALL 以有界变体集合覆盖每个分支（每个分支至少出现在一条骨架中），SHALL NOT 把互斥分支拼接成单骨架；多于一个 `<otherwise>` SHALL 出 error 级 finding。变体总数 SHALL 有硬预算（64）：超出预算的语句 SHALL 只分析前 64 个变体、出 error 级 finding 并记 `analyzed=false`（未完成判定不得记通过）。`<foreach>` SHALL 按 open/separator/close 属性形状展开；open/separator/close 是字面属性文本，不做运行时 `${}` 求值；body 内 `#{item}` 归一化为占位符、`${item}` 出注入点 finding。`<bind>` SHALL NOT 产出 SQL 文本，其 `name` 变量记入绑定域。语句内未知元素 SHALL 出 error 级 finding（MyBatis 装载期对未知元素报错）。

#### Scenario: choose 分支有界覆盖

- **GIVEN** `<choose>` 含两个 `<when>` 与一个 `<otherwise>`
- **WHEN** 生成骨架集合
- **THEN** 三个分支文本各出现在至少一条骨架里，骨架总数有界（不超过分支总数加常数），且不含任何一条把两个分支拼接起来的骨架

#### Scenario: foreach 形状与 body 分类

- **GIVEN** `<foreach collection="ids" item="id" open="(" separator="," close=")">#{id}</foreach>` 与另一条 body 为 `${id}`
- **WHEN** 生成骨架与 finding
- **THEN** 前者骨架含 `(?)` 形态；后者出注入点 finding 且骨架保留 `${id}` 原文或其具名分类

#### Scenario: 未知元素报告

- **GIVEN** 语句文本内出现 `<foo>bar</foo>`（不在九个动态标签之列）
- **WHEN** 抽取
- **THEN** 出 error 级 finding，消息含该元素名

#### Scenario: 变体超预算记未完成

- **GIVEN** 一条语句的 `<choose>` 分支组合使变体数超过 64
- **WHEN** 抽取
- **THEN** 出 error 级 finding（VARIANT_BUDGET_EXCEEDED），只产出前 64 条骨架，语句 `analyzed` 为 false，报告 verdict 为 ERROR

## ADDED Requirements

### Requirement: 重复 id 拒绝

同一 `(namespace, id, databaseId)` 组合的语句或 `<sql>` 片段出现多于一次 SHALL 出 error 级 finding（MyBatis 装载期对重复 id 整仓拒载）；`databaseId` 不同的同名变体 SHALL 共存不报；finding 的位置 SHALL 指向第二次出现的元素；报告 verdict SHALL 为 ERROR。

#### Scenario: 重复语句 id

- **GIVEN** 同一 namespace 下两条 `<select id="s">`
- **WHEN** 抽取
- **THEN** 出一条 error 级 finding（DUPLICATE_ID），消息含 namespace 与 id

#### Scenario: 重复片段 id

- **GIVEN** 同一 namespace 下两个 `<sql id="cols">`
- **WHEN** 抽取
- **THEN** 出一条 error 级 finding，位置指向第二个片段

#### Scenario: 同 id 不同 databaseId 共存

- **GIVEN** 同 id 的两条语句分别带 `databaseId="postgres"` 与不带
- **WHEN** 抽取
- **THEN** 无 DUPLICATE_ID finding，两条语句各按自身 databaseId 分析
