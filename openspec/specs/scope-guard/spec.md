# scope-guard Specification

## Purpose

行级过滤的放行入口：把调用方算出的行级权限条件安全地并入查询，再交出可执行的 SQL——只改最外层 WHERE、过滤值走绑定参数、并入不了就拒绝。拒绝的结果里没有 SQL 文本，「没过滤却拿到可执行 SQL」在契约上不存在。已登记方言下规则相同，只有标识符引用符不同。

## Requirements

### Requirement: 放行结果只有可执行与拒绝两种

调用方请求带行级过滤放行一条 SQL 时，引擎 SHALL 返回「可执行」（产物 SQL 与参数名列表）或「拒绝」（判定报告）两者之一；拒绝结果 SHALL NOT 携带任何 SQL 文本，引擎 SHALL NOT 把未经注入的原文当作可执行产物返回。

#### Scenario: 可注入的查询返回可执行结果

- **GIVEN** 输入 `SELECT * FROM goods WHERE price > 10`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，产物的最外层 WHERE 为原条件 AND `goods.create_by = :ds_0`，参数名列表为 `ds_0`

#### Scenario: 不可注入的查询被拒绝且不带 SQL 文本

- **GIVEN** 输入 `SELECT * FROM goods UNION SELECT * FROM goods`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为拒绝，报告 verdict=BLOCKED，含 code=SCOPE_NOT_APPLIED、params 的原因为 MAIN_TABLE_NOT_FOUND 的问题项，结果中没有任何 SQL 文本

### Requirement: 谓词注入到最外层 WHERE

行级条件 SHALL 注入到每一处受保护的表引用所在的查询块：引用在本查询块里是非空一侧时，条件 SHALL 以 AND 并入本块的 WHERE，谓词列以该引用的别名限定（无别名时用表名）；引用在可空一侧时，引擎 SHALL 把这处引用包装成派生表、条件放进派生表的 WHERE。只给过滤条件时，受保护的引用只有主表，条件并入最外层 WHERE。谓词值 SHALL 以命名绑定参数表达，参数名从 `ds_0` 起按注入次序编号；产物 SQL 文本 SHALL NOT 含任何过滤值。

#### Scenario: 列表过滤且无原条件

- **GIVEN** 输入 `SELECT * FROM goods`，过滤为「列 dept_id 属于 3 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 产物的最外层 WHERE 为 `goods.dept_id IN (:ds_0, :ds_1, :ds_2)`，参数名列表为 `ds_0`、`ds_1`、`ds_2`

#### Scenario: 排序与截断子句保留

- **GIVEN** 输入 `SELECT * FROM goods ORDER BY id LIMIT 10`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，产物的最外层 WHERE 含 `goods.create_by = :ds_0`，且仍含 ORDER BY 与 LIMIT 子句

#### Scenario: mysql 方言下同样注入

- **GIVEN** 方言为 `mysql`，输入 `SELECT * FROM goods WHERE price > 10`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，产物的最外层 WHERE 含 `goods.create_by = :ds_0`，参数名列表为 `ds_0`

### Requirement: 限定名保留引号形态

谓词中的主表限定名 SHALL 与原查询中主表引用的引号形态一致，引用符取该方言的标识符引用符。

#### Scenario: 带引号的表名在谓词中保持带引号

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM "Goods"`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 谓词的限定名为带引号的 `"Goods"`，且对产物再判定时 verdict=PASS、表引用与原查询一致

#### Scenario: mysql 带反引号的表名在谓词中保持带反引号

- **GIVEN** 方言为 `mysql`，输入 ``SELECT * FROM `Goods` ``，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 谓词的限定名为带反引号的 `` `Goods` ``，且对产物再判定时 verdict=PASS、表引用与原查询一致

### Requirement: 不可注入形态一律拒绝

带行级过滤放行遇到下列输入时 SHALL 拒绝，报告 SHALL 含 code 为 SCOPE_NOT_APPLIED 的问题项，SHALL NOT 把原文当作可执行产物返回：多条语句（原因 MULTI_STATEMENT）；不可包装的表形态落在可空一侧（原因 UNSUPPORTED_TABLE_FORM）；目录里标为视图、读得到受保护的数据却没有对应规则的对象（原因 VIEW_WITHOUT_RULE）；只给过滤条件而定位不到主表（原因 MAIN_TABLE_NOT_FOUND）。最外层为集合运算、派生表或表函数的查询，在策略里有对应表的行级规则时 SHALL 按逐表注入处理，SHALL NOT 再以形态为由拒绝。

#### Scenario: 多条语句被拒绝且明示原因

- **GIVEN** 输入 `SELECT 1; SELECT * FROM goods`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为拒绝，问题项 code=SCOPE_NOT_APPLIED，params 的原因为 MULTI_STATEMENT

#### Scenario: 只给过滤条件而定位不到主表被拒绝

- **GIVEN** 输入 `SELECT * FROM goods UNION SELECT * FROM goods` 与 `SELECT * FROM (SELECT * FROM goods) s`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 分别请求带行级过滤放行
- **THEN** 结果均为拒绝，params 的原因均为 MAIN_TABLE_NOT_FOUND，结果中没有任何 SQL 文本

#### Scenario: 派生表与表函数被拒绝且明示原因

- **GIVEN** 输入 `SELECT * FROM (SELECT * FROM goods) s` 与 `SELECT * FROM generate_series(1, 3) g`
- **WHEN** 分别请求带行级过滤放行
- **THEN** 结果均为拒绝，params 的原因均为 MAIN_TABLE_NOT_FOUND（定位不到主表；DERIVED_TABLE 与 TABLE_FUNCTION 原因词随 026 收敛撤销）

#### Scenario: 集合运算按策略逐表注入

- **GIVEN** 策略含 goods 表的行级规则，输入 `SELECT * FROM goods UNION SELECT * FROM goods`
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，两个分支各带一个注入条件

### Requirement: 判定不通过的输入不放行

输入的判定结果不是 PASS 时，带行级过滤放行的结果 SHALL 为拒绝，其报告 SHALL 与直接判定的报告逐字节相同，SHALL NOT 追加 SCOPE_NOT_APPLIED 问题项。

#### Scenario: 写语句被拒绝

- **GIVEN** 输入 `DELETE FROM goods`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为拒绝，报告与直接判定逐字节相同（verdict=BLOCKED，code=BLOCKED_ROOT），不产出任何 SQL 文本

#### Scenario: 解析失败的输入被拒绝

- **GIVEN** 输入 `SELECT FROM WHERE`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为拒绝，报告与直接判定逐字节相同（verdict=ERROR，code=PARSE_ERROR）

#### Scenario: 带行锁子句的查询被拒绝

- **GIVEN** 输入 `SELECT * FROM goods WHERE id = 1 FOR UPDATE`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为拒绝，报告与直接判定逐字节相同（verdict=BLOCKED，code=BLOCKED_LOCK）

### Requirement: 过滤参数数量校验

过滤条件由列名、比较方式与值的个数组成，SHALL NOT 携带值本身。「等于」过滤 SHALL 恰有 1 个值，「属于」过滤 SHALL 有 1 到 1000 个值；个数不符或列名不是合法标识符时 SHALL 返回输入错误，SHALL NOT 产出 SQL 文本。个数决定产物里的占位符个数与参数名列表的长度。

#### Scenario: 值数量不符被拒

- **GIVEN** 输入 `SELECT * FROM goods`，过滤为「列 dept_id 属于 0 个值」「列 dept_id 属于 1001 个值」或「列 create_by 等于 2 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 返回输入错误，不产出 SQL 文本

#### Scenario: 多个值的过滤占位符个数相符

- **GIVEN** 输入 `SELECT * FROM goods`，过滤为「列 dept_id 属于 3 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，参数名列表恰有 3 项，产物恰有 3 个占位符，且产物不含任何值

#### Scenario: 值数量符合正常注入

- **GIVEN** 输入 `SELECT * FROM goods`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，参数名列表恰有 1 项

#### Scenario: 过滤列名不是合法标识符

- **GIVEN** 过滤的列名为 `create_by = 1 OR 1` 或 `a;b`
- **WHEN** 请求带行级过滤放行
- **THEN** 返回输入错误，不产出 SQL 文本

### Requirement: 重复放行互不叠加

同一输入与同一过滤被多次请求放行时，每次产物 SHALL 相互独立，SHALL NOT 在已有产物上再次叠加谓词。

#### Scenario: 两次放行产物相同

- **GIVEN** 同一输入与同一过滤
- **WHEN** 连续请求放行两次
- **THEN** 两次产物逐字节相同，且各只含一个注入的谓词

### Requirement: 放行不改变语句的安全属性

对产物再次判定，其 verdict、语句类型集合与表引用集合 SHALL 与原查询一致；不一致时引擎 SHALL 按引擎错误处理，SHALL NOT 交出产物。

#### Scenario: 产物再判定一致

- **GIVEN** 输入 `SELECT count(*) FROM goods g JOIN dept d ON d.id = g.dept_id`，过滤为「列 create_by 等于 1 个值」
- **WHEN** 请求带行级过滤放行，并对产物再次判定
- **THEN** 产物的 verdict=PASS，语句类型集合与表引用集合与原查询相同
