# Spec Delta

## Purpose

内容扫描新增 8 个问题码，并登记 001「拦截级的码只出现在 BLOCKED 报告里」的唯一例外：解析失败时，内容扫描的拦截级问题项仍然报出。

## MODIFIED Requirements

### Requirement: 稳定码表

问题码 SHALL 取自唯一登记的码表，分两族。判定类 12 个：PARSE_ERROR、DEPTH_EXCEEDED、SQL_TOO_LARGE 为错误级；EMPTY_STATEMENT、BLOCKED_ROOT、BLOCKED_INTO、BLOCKED_NODE、BLOCKED_LOCK、FORBIDDEN_FUNC、CROSS_SCHEMA、RESERVED_TABLE、SCOPE_NOT_APPLIED 为拦截级。内容扫描 8 个由 `content-scan` 能力规定：HIDDEN_CHARACTER、CONFUSABLE_IDENTIFIER、ESCAPE_SEQUENCE、CREDENTIAL_IN_SQL、COMMENT_INSTRUCTION（这五个可以是拦截级），FULLWIDTH_PUNCTUATION、SENSITIVE_DATA、PASSWORD_ASSIGNMENT（这三个只进审核结果）。同一主版本内，已有码的含义 SHALL NOT 改变；新增码 SHALL 视为兼容变更。级别与三态的对应只有一处例外：输入解析失败时，内容扫描的拦截类问题项 SHALL 仍出现在 ERROR 报告里——看不懂的 SQL 里同样可能藏着不可见字符——此时 verdict 仍为 ERROR。

#### Scenario: 码取自码表且级别与三态一致

- **GIVEN** 一致性语料全部用例（含带行级过滤放行的用例）
- **WHEN** 回放并收集全部问题码
- **THEN** 每个码都在码表内，错误级的码只出现在 verdict=ERROR 的报告里，拦截级的码只出现在 verdict=BLOCKED 的报告里（内容扫描在解析失败时的例外见下）

#### Scenario: 行级过滤未注入用拦截码表达

- **GIVEN** 输入 `SELECT * FROM goods UNION SELECT * FROM goods`，带「列 create_by 等于 1 个值」的行级过滤请求放行
- **WHEN** 放行
- **THEN** verdict=BLOCKED，code=SCOPE_NOT_APPLIED，问题项的 params 含原因

#### Scenario: 内容扫描的拦截级问题项出现在解析失败的报告里

- **GIVEN** 一条既有语法错误、又在代码位置含零宽字符的输入
- **WHEN** 判定
- **THEN** verdict=ERROR，问题清单含 code=PARSE_ERROR 与 code=HIDDEN_CHARACTER 两项
