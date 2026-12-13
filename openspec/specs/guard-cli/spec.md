# guard-cli Specification

## Purpose

`liannu guard` 的扩展：从「给主表加一个条件」升级为「按策略放行」。主体属性与目录可以从命令行或文件带入，产物是执行计划的 JSON；被拒时输出判定报告，永远不输出 SQL 文本。

## Requirements

### Requirement: 按策略放行并输出执行计划

`liannu guard --dialect <方言> --policy-file <文件>` SHALL 按生效策略放行标准输入里的 SQL；可执行时退出码为 0，标准输出为执行计划的 JSON。

#### Scenario: 按策略放行

- **GIVEN** 方言为 `postgres`，策略含行级规则「goods：create_by 等于主体属性 user」与行数上限 1000，`--principal user=7`，标准输入为 `SELECT * FROM goods`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 0，标准输出为合法 JSON，含注入条件、参数 `ds_0`（值 7）与取数上限 1000

### Requirement: 被拒时输出判定报告且不含 SQL 文本

放行被拒时，`liannu guard` SHALL 退出码为 1，标准输出为判定报告的 JSON，SHALL NOT 含任何 SQL 文本。

#### Scenario: 列级规则缺目录

- **GIVEN** 策略含列级规则，未提供 `--catalog`，标准输入为 `SELECT * FROM members`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 1，输出 verdict=ERROR、code=CATALOG_REQUIRED，不含任何 SQL 文本

### Requirement: 主体属性与目录的传入方式

主体属性 SHALL 能以 `--principal 名=值` 逐个给出，或以 `--principal-file <文件>` 整体给出；目录 SHALL 以 `--catalog <文件>` 给出。两者都给出主体属性时 SHALL 返回用法错误。`--principal` 的值 SHALL 先按 JSON 值解析（`user=7` 是整数 7，`flag=true` 是布尔真），解析不出来时按字符串处理（`tenant=t1`）；值的类型与规则声明的类型不符时按输入错误处理。

#### Scenario: 从文件读主体属性

- **GIVEN** `--principal-file` 指向一份含 `{"user": 7}` 的文件，行级规则引用主体属性 user
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 0，参数 `ds_0` 的值为 7

#### Scenario: 缺主体属性

- **GIVEN** 行级规则引用主体属性 user，没有给出任何主体属性
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 2，标准错误含英文说明，不产出 SQL 文本

#### Scenario: 两种方式同时给出被拒

- **GIVEN** 同时给出 `--principal` 与 `--principal-file`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 2

#### Scenario: 值按 JSON 解析

- **GIVEN** 行级规则「goods：create_by 等于主体属性 user」（整数），`--principal user=7 --principal tenant=t1`
- **WHEN** 执行 `liannu guard`，标准输入为 `SELECT * FROM goods`
- **THEN** 退出码为 0，参数 `ds_0` 的值是整数 7；把 `user=seven` 换上去则退出码为 2

### Requirement: 001 的过滤条件写法仍然可用

不带策略文件、只给 `--filter` 时，`liannu guard` SHALL 按 001 的契约工作：把过滤条件当作「主表的临时行级规则」注入，参数只有名字没有值，产物只有 SQL 与参数名列表。定位不到主表时（最外层不是单个 SELECT：集合运算、VALUES 根语句、最外层 FROM 首项是派生表或表函数）SHALL 拒绝，问题项 code=SCOPE_NOT_APPLIED，params 的原因为 MAIN_TABLE_NOT_FOUND，SHALL NOT 产出 SQL 文本。

#### Scenario: 只给过滤条件

- **GIVEN** 方言为 `postgres`，输入 `SELECT * FROM goods`，`--filter create_by:eq`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 0，产物的 WHERE 含 `goods.create_by = :ds_0`，参数名列表为 `ds_0`

#### Scenario: 只给过滤条件而定位不到主表

- **GIVEN** 输入 `SELECT * FROM goods UNION SELECT * FROM goods`，`--filter create_by:eq`
- **WHEN** 执行 `liannu guard`
- **THEN** 退出码为 1，输出 verdict=BLOCKED、code=SCOPE_NOT_APPLIED，params 的原因为 MAIN_TABLE_NOT_FOUND，不含任何 SQL 文本

### Requirement: 产物与库函数逐字节一致

`liannu guard` 输出的执行计划 SHALL 与库函数对同一输入返回的执行计划逐字节相同。

#### Scenario: 命令行与库函数一致

- **GIVEN** 同一输入、策略与主体属性
- **WHEN** 分别经命令行与库函数放行并序列化
- **THEN** 两份执行计划逐字节相同

### Requirement: 可选的解释输出

`--explain` SHALL 在标准错误输出一份文字说明：注入了哪些条件、脱敏了哪些列、落实了哪些限额、哪些由驱动兜底；SHALL NOT 改变标准输出与退出码。

#### Scenario: 解释不改变产物

- **GIVEN** 同一输入与策略
- **WHEN** 分别带与不带 `--explain` 执行
- **THEN** 两次的标准输出与退出码相同，带 `--explain` 的那次标准错误含「由驱动兜底」或已落实限额的说明
