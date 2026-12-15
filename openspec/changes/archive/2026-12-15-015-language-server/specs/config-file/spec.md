# Spec Delta

## Purpose

语言服务器规格的方言确定顺序（首行声明 → 配置路径规则 → 语言标识 → 配置默认）需要
配置文件承载「按路径匹配的方言规则」。本增量把 `dialects` 键（路径前缀 → 方言）落进
配置契约：前缀既按全路径前缀匹配也按路径段匹配（配置作者写 `mig/`，文档路径是
`/w/mig/x.sql`）；最长前缀胜出。未知键报错的红线不变。

## ADDED Requirements

### Requirement: 按路径匹配的方言规则

配置文件 SHALL 接受 `dialects` 键：映射键为路径前缀、值为方言名。语言服务器按文档
路径匹配规则取方言：前缀 SHALL 按全路径前缀或 `/` 分段后的路径前缀匹配，最长前缀
SHALL 胜出；方言名 SHALL 是登记过的方言（未知方言按配置错误处理）。

#### Scenario: 最长前缀胜出

- **GIVEN** 配置含 `dialects: { "a/": mysql, "a/b/": postgres }`
- **WHEN** 打开路径 `/w/a/b/x.sql` 与 `/w/a/x.sql` 的文档
- **THEN** 前者按 postgres 判定，后者按 mysql 判定

#### Scenario: 未知方言按配置错误处理

- **GIVEN** 配置含 `dialects: { "x/": db2 }`
- **WHEN** 打开路径匹配 `x/` 的文档
- **THEN** 只发布一条配置错误诊断（方言未登记），SHALL NOT 做任何判定
