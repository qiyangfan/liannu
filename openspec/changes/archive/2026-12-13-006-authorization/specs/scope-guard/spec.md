# Spec Delta

## Purpose

带行级过滤放行从「给主表加一个条件」扩成「按策略逐表注入」之后，001 里以形态为由的拒绝大部分不再成立；同时补上一种新的拒绝：只给过滤条件却定位不到主表。

## MODIFIED Requirements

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
- **THEN** 结果均为拒绝，params 的原因分别为 DERIVED_TABLE 与 TABLE_FUNCTION

#### Scenario: 集合运算按策略逐表注入

- **GIVEN** 策略含 goods 表的行级规则，输入 `SELECT * FROM goods UNION SELECT * FROM goods`
- **WHEN** 请求带行级过滤放行
- **THEN** 结果为可执行，两个分支各带一个注入条件
