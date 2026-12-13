# Spec Delta

## Purpose

授权与限额新增 3 个判定类问题码；码表在 004 之后达到 23 个。本增补必须在 `004-advisory-rules` 之后归档。

## MODIFIED Requirements

### Requirement: 稳定码表

问题码 SHALL 取自唯一登记的码表，共 23 个，分两族。判定类 15 个：PARSE_ERROR、DEPTH_EXCEEDED、SQL_TOO_LARGE、CATALOG_REQUIRED 为错误级；EMPTY_STATEMENT、BLOCKED_ROOT、BLOCKED_INTO、BLOCKED_NODE、BLOCKED_LOCK、FORBIDDEN_FUNC、CROSS_SCHEMA、RESERVED_TABLE、SCOPE_NOT_APPLIED、COLUMN_DENIED、LIMIT_NOT_ENFORCED 为拦截级。其中 CATALOG_REQUIRED、COLUMN_DENIED、LIMIT_NOT_ENFORCED 三个只出现在带行级过滤放行的结果里。内容扫描 8 个由 `content-scan` 能力规定：HIDDEN_CHARACTER、CONFUSABLE_IDENTIFIER、ESCAPE_SEQUENCE、CREDENTIAL_IN_SQL、COMMENT_INSTRUCTION（这五个可以是拦截级），FULLWIDTH_PUNCTUATION、SENSITIVE_DATA、PASSWORD_ASSIGNMENT（这三个只进审核结果）。同一主版本内，已有码的含义 SHALL NOT 改变；新增码 SHALL 视为兼容变更。级别与三态的对应有两处例外，都保持各自的结论不变：输入解析失败时，内容扫描的拦截类问题项 SHALL 仍出现在 ERROR 报告里；带行级过滤放行需要表结构目录而调用方没有提供时，结果是 verdict=ERROR、code=CATALOG_REQUIRED。

#### Scenario: 码取自码表且级别与三态一致

- **GIVEN** 一致性语料全部用例（含带行级过滤放行的用例）
- **WHEN** 回放并收集全部问题码
- **THEN** 每个码都在码表内，错误级的码只出现在 verdict=ERROR 的报告里，拦截级的码只出现在 verdict=BLOCKED 的报告里（上面两处例外除外）

#### Scenario: 行级过滤未注入用拦截码表达

- **GIVEN** 输入 `SELECT 1; SELECT * FROM goods`，带「列 create_by 等于 1 个值」的行级过滤请求放行
- **WHEN** 放行
- **THEN** verdict=BLOCKED，code=SCOPE_NOT_APPLIED，问题项的 params 含原因 MULTI_STATEMENT

#### Scenario: 缺目录用错误码表达

- **GIVEN** 策略含列级规则，未提供目录，输入 `SELECT * FROM members`，请求放行
- **WHEN** 放行
- **THEN** verdict=ERROR，code=CATALOG_REQUIRED，不含任何 SQL 文本
