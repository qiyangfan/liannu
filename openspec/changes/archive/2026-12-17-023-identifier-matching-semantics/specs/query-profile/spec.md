# Spec Delta

## MODIFIED Requirements

### Requirement: 读写集合

画像 SHALL 给出读到的表与写到的表，口径与血缘的表级血缘相同。画像对 CTE 的判定 SHALL 使用与名称解析相同的表类方言事实，SHALL NOT 私设折叠或引号口径，也 SHALL NOT 随目录或策略变化。

#### Scenario: 读写集合与血缘一致

- **GIVEN** 输入 `INSERT INTO report SELECT * FROM staging`
- **WHEN** 计算画像与血缘
- **THEN** 画像的读写集合与血缘的表级血缘相同

#### Scenario: 带引号 CTE 定义上与血缘同口径

- **GIVEN** 方言 `postgres`，输入 `WITH "Foo" AS (SELECT 1 AS x) SELECT * FROM foo`
- **WHEN** 计算画像与血缘
- **THEN** 画像对 `foo` 的 CTE 判定与血缘一致（按标识符匹配语义精确比对、不匹配，`foo` 计入读集合）；不带引号的 CTE 定义与引用（`WITH foo AS … SELECT * FROM FOO`）则两边都按折叠口径判为 CTE、不计入读集合

#### Scenario: 目录大小写策略不改变 CTE 画像

- **GIVEN** 方言 `postgres`，输入 `WITH foo AS (SELECT 1 AS id) SELECT id FROM FOO`
- **AND** 分别提供 `case_sensitive = true` 与 `case_sensitive = false` 的目录
- **WHEN** 计算名称解析与画像
- **THEN** 两种目录策略下，`FOO` 都按 PostgreSQL 表类方言事实匹配 CTE，画像读集合相同
