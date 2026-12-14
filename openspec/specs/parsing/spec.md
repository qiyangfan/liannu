# parsing Specification

## Purpose

SQL 解析门：把不可信的 SQL 文本变成可判定的结构，对看不懂、超限、为空的输入给出受控拒绝；按方言识别字符串、引用名与注释；同时提取语句与表引用结构，供各判定规则复用同一次解析。

## Requirements

### Requirement: 多语句整体判定

输入含多条语句时，引擎 SHALL 对全部语句逐条判定；任一语句违规，整体即不通过。每个问题项 SHALL 标明所属语句的序号（从 0 起）。

#### Scenario: 多条只读语句放行

- **GIVEN** 输入 `SELECT 1; SELECT * FROM t`
- **WHEN** 判定
- **THEN** verdict=PASS，语句数为 2，问题清单为空

#### Scenario: 后续语句违规被拦

- **GIVEN** 输入 `SELECT 1; DELETE FROM t`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，首个问题项的 code 为 BLOCKED_ROOT，语句序号为 1

### Requirement: 空输入与空语句段受控拒绝

输入为空、仅含空白或仅含注释，以及语句序列中存在空语句段时，引擎 SHALL 给出 BLOCKED 判定与 EMPTY_STATEMENT 码。语句末尾的单个分号 SHALL NOT 被视为空语句段。

#### Scenario: 空输入被拒

- **GIVEN** 输入为空字符串、仅空白或仅注释
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=EMPTY_STATEMENT

#### Scenario: 连续分号被拒

- **GIVEN** 输入 `SELECT 1;;`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=EMPTY_STATEMENT

#### Scenario: 末尾单分号放行

- **GIVEN** 输入 `SELECT 1;`
- **WHEN** 判定
- **THEN** verdict=PASS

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

### Requirement: 嵌套深度上限

引擎 SHALL 对嵌套深度设上限（默认 32，可配置）。括号深度预扫描超限、解析器递归保护触发、语法树深度超限三种情形，SHALL 一律收敛为 ERROR 判定与 DEPTH_EXCEEDED 码，SHALL NOT 以崩溃或未捕获异常的形态失败。

#### Scenario: 超限嵌套被受控拒绝

- **GIVEN** 默认上限 32
- **WHEN** 判定一条括号嵌套 33 层的只读查询
- **THEN** verdict=ERROR，code=DEPTH_EXCEEDED

#### Scenario: 上限内的嵌套放行

- **GIVEN** 默认上限 32
- **WHEN** 判定一条括号嵌套 8 层的只读查询
- **THEN** verdict=PASS

#### Scenario: 括号外的深链同样受控

- **GIVEN** 默认上限
- **WHEN** 判定一条不含括号、由 100 个加号连接的运算链
- **THEN** verdict=ERROR，code=DEPTH_EXCEEDED，引擎不崩溃

#### Scenario: 字面量与注释内的括号不计深度

- **GIVEN** 默认上限
- **WHEN** 判定一条在字符串字面量、dollar 引用或注释里出现 40 个嵌套括号、实际结构只有 3 层的查询
- **THEN** verdict=PASS

### Requirement: 输入字节长度上限

引擎 SHALL 在解析前检查输入的字节长度；超过上限时 SHALL NOT 解析，直接给出 ERROR 判定与 SQL_TOO_LARGE 码。上限默认 64 KiB，可配置。

#### Scenario: 超长输入被拒

- **GIVEN** 默认上限
- **WHEN** 判定一条 65 KiB 的输入
- **THEN** verdict=ERROR，问题清单仅含 code=SQL_TOO_LARGE 的一项，该项不带位置信息

#### Scenario: 上限内输入正常解析

- **GIVEN** 默认上限
- **WHEN** 判定一条 63 KiB 的合法只读查询
- **THEN** verdict=PASS

### Requirement: 语句类型提取

引擎 SHALL 给出每条语句的类型与是否只读；只读类型为普通查询、集合运算查询与括号包裹的子查询三种。集合运算的四种形态（并、交、差，含保留重复的写法）SHALL 均归为集合运算查询。括号包裹的语句 SHALL 按括号内的查询体定类型，括号层数不限：括号里是只读查询或 `TABLE` 简写的仍为只读（类型为子查询）；括号里是 VALUES 或写语句的 SHALL NOT 被归为子查询，也 SHALL NOT 被归为只读。VALUES 语句不论带不带括号 SHALL NOT 被归为只读。

#### Scenario: 只读与非只读类型

- **GIVEN** 输入 `SELECT 1`、`SELECT 1 UNION SELECT 2`、`(SELECT 1)`、`(TABLE t)`、`(DELETE FROM t RETURNING *)`、`((DELETE FROM t RETURNING *))`
- **WHEN** 分别提取语句类型
- **THEN** 前四条的类型均为只读（依次为 query、set_operation、subquery、subquery），后两条的类型为 delete 且非只读

#### Scenario: 交集与差集为只读的集合运算查询

- **GIVEN** 输入 `SELECT a FROM t INTERSECT SELECT a FROM u` 与 `SELECT a FROM t EXCEPT ALL SELECT a FROM u`
- **WHEN** 分别判定
- **THEN** 两者的语句类型均为集合运算查询，verdict=PASS

#### Scenario: VALUES 语句不被当作只读查询

- **GIVEN** 输入 `VALUES (1), (2)`、`(VALUES (1), (2))` 与 `((VALUES (1)))`
- **WHEN** 分别判定
- **THEN** 三者均 verdict=BLOCKED，code=BLOCKED_ROOT

### Requirement: 表引用提取

引擎 SHALL 给出全部表引用，覆盖语句任意深度（WITH 子句体、派生表、子查询、JOIN、表函数）；每项含 schema 段（可空）、表名、是否带引号与引用方式（基表、CTE 名、表函数）。表名与 schema 段 SHALL 去掉引号符，保留原文大小写。引擎并 SHALL 给出最外层查询的主表引用：最外层 FROM 首项为基表或 CTE 名时即为主表，为表函数时 SHALL 标为表函数且表名为空。

#### Scenario: 深层表引用全部提取

- **GIVEN** 输入 `WITH c AS (SELECT * FROM a) SELECT * FROM c JOIN b ON b.id = c.id WHERE EXISTS (SELECT 1 FROM d)`
- **WHEN** 提取表引用
- **THEN** 结果含 a、b、c（引用方式为 CTE 名）与 d，主表为 c

#### Scenario: 表函数被识别

- **GIVEN** 输入 `SELECT * FROM generate_series(1, 10)`
- **WHEN** 提取表引用
- **THEN** 结果含一项引用方式为表函数、表名为空的引用，主表标为表函数

#### Scenario: 带引号的引用名去掉引号符

- **GIVEN** 方言为 `mysql`，输入 `SELECT * FROM `sys_user``；方言为 `postgres`，输入 `SELECT * FROM "Orders"`
- **WHEN** 分别提取表引用
- **THEN** 表名分别为 `sys_user` 与 `Orders`，均标明带引号

### Requirement: 方言词法差异

引擎 SHALL 按方言识别字符串、引用名与注释。会被数据库执行的注释内容 SHALL 按真正的 SQL 处理，SHALL NOT 当作注释忽略；普通注释里的内容 SHALL NOT 参与判定。

#### Scenario: MySQL 可执行注释里的表参与判定

- **GIVEN** 方言为 `mysql`，策略含保留前缀 `sys_`，输入 `SELECT * FROM t /*! , sys_user */`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

#### Scenario: MySQL 可执行注释里的分号被识别为语句边界

- **GIVEN** 方言为 `mysql`，输入 `SELECT 1 /*! ; DROP TABLE t */`
- **WHEN** 判定
- **THEN** 语句数为 2，verdict=BLOCKED，code=BLOCKED_ROOT

#### Scenario: MySQL 可执行注释里的函数参与判定

- **GIVEN** 方言为 `mysql`，输入 `SELECT /*!50000 LOAD_FILE */ ('/etc/passwd')`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 普通注释里的内容不参与判定

- **GIVEN** 方言为 `mysql`，输入 `SELECT 1 /* , sys_user ; DROP TABLE t */`
- **WHEN** 判定
- **THEN** verdict=PASS，语句数为 1，表引用为空

#### Scenario: MySQL 的井号注释

- **GIVEN** 方言为 `mysql`，输入一行 `SELECT 1 # ; DROP TABLE t`
- **WHEN** 判定
- **THEN** verdict=PASS，语句数为 1

#### Scenario: MySQL 的双减号须后跟空白才算注释

- **GIVEN** 方言为 `mysql`，输入 `SELECT 1 --1; DROP TABLE t`（双减号后紧跟数字，按 MySQL 规则不是注释）
- **WHEN** 判定
- **THEN** 语句数为 2，verdict=BLOCKED，首个问题项的 code 为 BLOCKED_ROOT、语句序号为 1

### Requirement: 占位符不做事前替换

引擎 SHALL 原样接受解析器本身支持的占位符形态，SHALL NOT 事前替换或改写占位符；解析器不支持的占位符形态 SHALL 按解析失败处理。

#### Scenario: 命名与序号占位符放行

- **GIVEN** 方言分别为 `postgres` 与 `mysql`，输入 `SELECT * FROM t WHERE a = :name` 与 `SELECT * FROM t WHERE a = $1`
- **WHEN** 判定
- **THEN** 四次判定均 verdict=PASS

#### Scenario: 不支持的占位符按解析失败拒绝

- **GIVEN** 方言为 `mysql`，输入 `SELECT * FROM t WHERE a = %s`
- **WHEN** 判定
- **THEN** verdict=ERROR，code=PARSE_ERROR

#### Scenario: 字面量里的相同字符不受影响

- **GIVEN** 任意认证档方言，输入 `SELECT 'a %s b'`
- **WHEN** 判定
- **THEN** verdict=PASS
