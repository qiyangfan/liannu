# column-permissions Specification

## Purpose

列级权限：哪些列不能看（拒绝）、只能看打码后的值（脱敏）、`SELECT *` 里不出现（不返回）。规则按标签、列名通配或「表 + 列名」选列；列级规则必须配目录——看不见列就判断不了权限，不知道不等于没违规。

## Requirements

### Requirement: 拒绝：这一列不能出现

动作为拒绝的列（命中规则且列在目录里）出现在语句的任何位置时，引擎 SHALL 拦截，问题项 code=COLUMN_DENIED，结果中 SHALL NOT 有 SQL 文本。

#### Scenario: 按标签拒绝

- **GIVEN** 目录里 `members.ssn` 带标签 `pii`，列级规则「带 pii 标签的列：拒绝」，输入 `SELECT id, ssn FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，verdict=BLOCKED，问题项 code=COLUMN_DENIED，位置指向 `ssn`

#### Scenario: 出现在条件里同样拒绝

- **GIVEN** 同上目录与规则，输入 `SELECT id FROM members WHERE ssn = 'x'`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=COLUMN_DENIED

#### Scenario: 星号里带出被拒绝的列同样拒绝

- **GIVEN** 同上目录与规则，目录里 `members` 的列完整，输入 `SELECT * FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=COLUMN_DENIED，params 含列名 ssn

### Requirement: 脱敏：只能出现在输出表达式里

动作为脱敏的列出现在输出表达式里时，引擎 SHALL 把该列的引用替换成按模板生成的脱敏表达式，输出列名 SHALL 保持不变。

#### Scenario: 按列名通配脱敏

- **GIVEN** 方言为 `postgres`，目录里 `members.phone` 是文本列，列级规则「名为 `*_phone` 的列：脱敏，保留前 3 后 4」，输入 `SELECT name, phone FROM members`
- **WHEN** 请求放行
- **THEN** 结果为可执行；产物的选择列表里不再有裸的 `phone` 引用，第二项是脱敏表达式且别名为 `phone`；对产物再判定 verdict=PASS

#### Scenario: 表达式内部的引用同样替换

- **GIVEN** 同上目录与规则，输入 `SELECT CONCAT(phone, '#', name) AS label FROM members`
- **WHEN** 请求放行
- **THEN** 产物里 `phone` 的引用被替换成脱敏表达式，`name` 不变

#### Scenario: 脱敏模板的几种

- **WHEN** 分别以「全部遮盖」「保留首尾」「固定值」「哈希」「邮箱」五种模板生成脱敏表达式
- **THEN** 五种产物都只含该方言登记为纯粹函数的调用，且同一条语句同一模板重复放行逐字节相同

### Requirement: 脱敏列出现在输出表达式之外时拒绝

动作为脱敏的列直接出现在 WHERE、连接条件、GROUP BY、ORDER BY、HAVING 的裸列位置或窗口函数的分区与排序里时，引擎 SHALL 拦截，问题项 code=COLUMN_DENIED，params 的原因为 MASKED_IN_PREDICATE。经 CTE 或派生表输出之后，外层对这些输出列的使用 SHALL NOT 受此限。

#### Scenario: 条件里引用脱敏列被拒

- **GIVEN** 列级规则「`*_phone`：脱敏」，输入 `SELECT name FROM members WHERE phone LIKE '138%'`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=COLUMN_DENIED，params 的原因为 MASKED_IN_PREDICATE

#### Scenario: 经 CTE 输出后可以使用

- **GIVEN** 同上规则，输入 `WITH t AS (SELECT name, phone FROM members) SELECT * FROM t WHERE phone LIKE '138%'`
- **WHEN** 请求放行
- **THEN** 结果为可执行，CTE 体内的 phone 被替换成脱敏表达式，外层的条件保持不变

### Requirement: 脱敏需要的函数被策略禁止时不降级

产物需要的脱敏函数被生效策略的函数规则禁止时，引擎 SHALL 拦截，问题项 code=COLUMN_DENIED，params 的原因为 MASK_FUNCTION_FORBIDDEN；SHALL NOT 放行未脱敏的列。

#### Scenario: 严格模式下缺少函数

- **GIVEN** 方言为 `postgres`，函数模式为严格且策略未允许 `repeat`，列级规则「`*_phone`：脱敏，保留前 3 后 4」，输入 `SELECT phone FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=COLUMN_DENIED，params 的原因为 MASK_FUNCTION_FORBIDDEN

### Requirement: 不返回：星号里剔除、显式引用拒绝

动作为不返回的列 SHALL 从展开后的星号里剔除；显式引用该列时引擎 SHALL 拦截，问题项 code=COLUMN_DENIED。

#### Scenario: 星号里不出现

- **GIVEN** 目录里 `members` 的列依次为 `id`、`name`、`ssn`，列级规则「`members.ssn`：不返回」，输入 `SELECT * FROM members`
- **WHEN** 请求放行
- **THEN** 产物的选择列表为 `id` 与 `name`

#### Scenario: 显式引用被拒

- **GIVEN** 同上目录与规则，输入 `SELECT ssn FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，问题项 code=COLUMN_DENIED

### Requirement: 列级规则必须配目录

生效策略含列级规则而调用方没有提供目录，或目录对涉及的表不完整（列不完整、星号展不开）时，引擎 SHALL 返回判定错误，verdict=ERROR，问题项 code=CATALOG_REQUIRED，SHALL NOT 产出 SQL 文本。

#### Scenario: 没有目录

- **GIVEN** 列级规则「带 pii 标签的列：拒绝」，不提供目录，输入 `SELECT * FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，verdict=ERROR，问题项 code=CATALOG_REQUIRED

#### Scenario: 列不完整

- **GIVEN** 同上规则，目录里 `members` 的列标为不完整，输入 `SELECT * FROM members`
- **WHEN** 请求放行
- **THEN** 结果为拒绝，verdict=ERROR，问题项 code=CATALOG_REQUIRED

#### Scenario: 没有列级规则时不要求目录

- **GIVEN** 生效策略不含列级规则，不提供目录，输入 `SELECT * FROM members`
- **WHEN** 请求放行
- **THEN** 结果为可执行，不含 CATALOG_REQUIRED 问题项

### Requirement: 列级权限不影响判定入口

不带放行请求的判定 SHALL NOT 产生 COLUMN_DENIED 与 CATALOG_REQUIRED；这两个码只出现在放行请求的结果里。

#### Scenario: 判定入口不受影响

- **GIVEN** 列级规则「带 pii 标签的列：拒绝」，不提供目录，输入 `SELECT id, ssn FROM members`
- **WHEN** 判定
- **THEN** verdict=PASS，不含 COLUMN_DENIED 与 CATALOG_REQUIRED
