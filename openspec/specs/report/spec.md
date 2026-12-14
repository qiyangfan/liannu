# report Specification

## Purpose

判定报告契约：所有入口对外给出的判定结果长什么样——三态结论、稳定的问题码、位置、确定的顺序、方言与档位标识，以及字节级稳定的序列化结果。

## Requirements

### Requirement: 三态判定

报告 SHALL 给出 verdict，取值为 PASS、BLOCKED、ERROR：没有任何问题项为 PASS；存在拦截类问题项为 BLOCKED；存在引擎无法完成分析的问题项为 ERROR。ERROR 的优先级高于 BLOCKED。

#### Scenario: 无问题项为 PASS

- **GIVEN** 输入 `SELECT * FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS，问题清单为空

#### Scenario: 命中拦截规则为 BLOCKED

- **GIVEN** 输入 `DELETE FROM t`
- **WHEN** 判定
- **THEN** verdict=BLOCKED

#### Scenario: 无法分析为 ERROR

- **GIVEN** 输入 `SELECT FROM WHERE`
- **WHEN** 判定
- **THEN** verdict=ERROR，且问题清单不含拦截类问题项

### Requirement: 报告的顶层字段

报告 SHALL 含 contract_version、engine_version、dialect、dialect_tier、dialect_evidence、verdict、code、reason、statement_count、statements、main_table、tables 与 findings。statements 每项 SHALL 含序号、类型与是否只读；main_table 取不到时 SHALL 为空值。

#### Scenario: 放行报告的字段

- **GIVEN** 方言为 `postgres`，输入 `SELECT 1`
- **WHEN** 判定
- **THEN** dialect 为 `postgres`，dialect_tier 为 `certified`，dialect_evidence 为 `A`，statement_count 为 1，statements 含一项（序号 0、类型 query、只读），main_table 为空，tables 为空，findings 为空

#### Scenario: 多表查询的语句与表引用

- **GIVEN** 输入 `SELECT * FROM a JOIN b ON a.id = b.id`
- **WHEN** 判定
- **THEN** statement_count 为 1，statements 含一项只读查询，tables 含 a 与 b，main_table 为 a

### Requirement: 问题清单的字段

每个问题项 SHALL 含 code、级别（拦截或错误）、英文 message、所属语句序号与 params；SHOULD 含位置与修正提示 suggestion。位置由起止两个点组成，行号与列号从 1 起、字节偏移从 0 起，起点含、终点不含。取不到位置的项 SHALL 省略位置字段。

#### Scenario: 问题项字段齐全

- **GIVEN** 策略禁止 `pg_sleep`，输入 `SELECT pg_sleep(1)`
- **WHEN** 判定
- **THEN** 问题项含 code=FORBIDDEN_FUNC、级别=拦截、非空英文 message、语句序号 0、params 含函数名 pg_sleep；若含位置字段，则位置指向该函数调用

#### Scenario: 无法定位的问题项省略位置

- **GIVEN** 一条 65 KiB 的输入
- **WHEN** 判定
- **THEN** 问题项 code=SQL_TOO_LARGE，且不含位置字段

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

### Requirement: 兼容文本

报告 SHALL 提供 reason 文本，取首个问题项的「码」或「码: 明细」，无问题项时为空。该文本供日志与审计使用；调用方的程序判断 SHALL 依据 code 字段。

#### Scenario: reason 与首个问题项一致

- **GIVEN** 输入 `SELECT * FROM sys_user`，策略含保留前缀 `sys_`
- **WHEN** 判定
- **THEN** reason 为 `RESERVED_TABLE: sys_user`，code 为 RESERVED_TABLE

#### Scenario: 放行时 reason 为空

- **GIVEN** 输入 `SELECT 1`
- **WHEN** 判定
- **THEN** verdict=PASS，reason 为空

### Requirement: 序列化逐字节确定

同一引擎版本对同一输入与同一策略的序列化报告 SHALL 逐字节相同；问题项顺序 SHALL 确定：先按语句序号，再按规则族顺序（非只读根、SELECT INTO、嵌套写节点、行锁子句、禁止函数、保留表、schema 作用域、行级过滤未注入）；报告 SHALL NOT 含时间戳、耗时、路径等随调用变化的字段。

#### Scenario: 重复判定输出一致

- **GIVEN** 同一输入与策略
- **WHEN** 判定并序列化多次
- **THEN** 每次输出的字节完全相同

#### Scenario: 跨规则族的顺序固定

- **GIVEN** 策略禁止 `pg_sleep`、含保留前缀 `sys_`，输入 `SELECT pg_sleep(1) FROM sys_user FOR UPDATE`
- **WHEN** 判定
- **THEN** 问题清单依次为 BLOCKED_LOCK、FORBIDDEN_FUNC、RESERVED_TABLE 三项

### Requirement: 版本标识

报告 SHALL 携带契约版本号（contract_version）与引擎版本号（engine_version）；契约版本 SHALL 独立于引擎版本演进。

#### Scenario: 报告带版本

- **GIVEN** 任意合法输入
- **WHEN** 判定
- **THEN** 报告含非空的 contract_version 与 engine_version

### Requirement: 对外文本语言

message 与 suggestion SHALL 使用英文；问题项的 code 与 params SHALL 足以让调用方不解析文本就定位问题并渲染本地化文案。

#### Scenario: 文本为英文

- **GIVEN** 任意产生问题项的输入
- **WHEN** 判定
- **THEN** 每个问题项的 message 与 suggestion 均为英文文本

#### Scenario: 文案所需信息都在 params 里

- **GIVEN** 策略含保留前缀 `sys_`，输入 `SELECT * FROM sys_user`
- **WHEN** 判定
- **THEN** 问题项的 params 含命名的表名，调用方无需解析 message 即可渲染文案
