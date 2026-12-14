# Spec Delta

## Purpose

内容扫描看的是原始文本，不依赖语法树，所以解析失败时照常执行。这是对 001「解析失败不进任何拦截规则」的一处修订。

## MODIFIED Requirements

### Requirement: 解析失败一律拒绝

无法解析的输入 SHALL 得到 ERROR 判定与 PARSE_ERROR 码，SHALL NOT 进入任何语法树上的拦截规则，SHALL NOT 被放行。解析器给出的报错明细 SHALL 附在问题项的 message 中。例外只有内容扫描：它扫描的是原始文本、不依赖语法树，解析失败时 SHALL 照常执行（见 `content-scan` 能力）。

#### Scenario: 语法错误被拒

- **GIVEN** 输入 `SELECT FROM WHERE`
- **WHEN** 判定
- **THEN** verdict=ERROR，问题清单仅含 code=PARSE_ERROR 的一项（内容扫描未命中），不含任何语法树上的拦截类问题项

#### Scenario: 语法正确的查询放行

- **GIVEN** 方言为 `postgres`，输入 `SELECT DISTINCT ON (a) a, data->>'k' FROM t WHERE x = $$a;b$$`
- **WHEN** 判定
- **THEN** verdict=PASS

#### Scenario: MySQL 常见只读写法放行

- **GIVEN** 方言为 `mysql`，输入 `SELECT /*+ INDEX(t idx_a) */ * FROM t FORCE INDEX (idx_a) WHERE a REGEXP '^x' ORDER BY b LIMIT 5, 10`
- **WHEN** 判定
- **THEN** verdict=PASS
