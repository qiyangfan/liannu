# Spec Delta

## Purpose

授权与限额新增 3 个判定类问题码；码表在 004 之后达到 23 个。本增补必须在 `004-advisory-rules` 之后归档。

## MODIFIED Requirements

### Requirement: 稳定码表

问题码 SHALL 取自唯一登记的码表，分两族。判定类 12 个与内容扫描 8 个的完整清单见「码取自码表且级别与三态一致」场景的说明列。同一主版本内，已有码的含义 SHALL NOT 改变；新增码 SHALL 视为兼容变更。级别与三态的对应只有一处例外：输入解析失败时，内容扫描的拦截类问题项 SHALL 仍出现在 ERROR 报告里——看不懂的 SQL 里同样可能藏着不可见字符——此时 verdict 仍为 ERROR。

#### Scenario: 码取自码表且级别与三态一致

- **GIVEN** 一致性语料全部用例（含带行级过滤放行的用例）
- **WHEN** 回放并收集全部问题码
- **THEN** 每个码都在码表内，错误级的码只出现在 verdict=ERROR 的报告里，拦截级的码只出现在 verdict=BLOCKED 的报告里（上面两处例外除外）

#### Scenario: 行级过滤未注入用拦截码表达

- **GIVEN** 输入 `SELECT 1; SELECT * FROM goods`，带「列 create_by 等于 1 个值」的行级过滤请求放行
- **WHEN** 放行
- **THEN** verdict=BLOCKED，code=SCOPE_NOT_APPLIED，问题项的 params 含原因 MULTI_STATEMENT

#### Scenario: 解析门未过时不进拦截规则

- **GIVEN** 输入 `SELECT pg_sleep(1) FROM WHERE`，方言默认未关闭
- **WHEN** 判定
- **THEN** verdict=ERROR，问题清单仅含 code=PARSE_ERROR 的一项，不含 FORBIDDEN_FUNC

#### Scenario: 内容扫描的拦截级问题项出现在解析失败的报告里

- **GIVEN** 输入含隐藏字符且解析失败
- **WHEN** 判定
- **THEN** verdict=ERROR，问题清单含内容扫描的拦截级问题项（与 PARSE_ERROR 并存）

#### Scenario: 缺目录用错误码表达

- **GIVEN** 策略含列级规则，未提供目录，输入 `SELECT * FROM members`，请求放行
- **WHEN** 放行
- **THEN** verdict=ERROR，code=CATALOG_REQUIRED，不含任何 SQL 文本
