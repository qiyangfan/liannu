# formatter Specification

## Purpose

排版引擎的行为契约：输出确定、幂等、语义保全（由「只重排输入里已有的词」从结构上保证）、注释保真、拿不准时原样返回。它只做一件事：把一条合法的语句排得好看，并且排完之后还是原来那条语句。

## Requirements

### Requirement: 输出逐字节确定

同一引擎版本、同一方言、同一选项下，同一输入的格式化输出 SHALL 逐字节相同，SHALL NOT 随机器、时区、线程数、环境变量或调用先后而变。

#### Scenario: 多次格式化结果一致

- **GIVEN** 同一方言、选项与输入
- **WHEN** 格式化三次
- **THEN** 三次的输出逐字节相同

### Requirement: 幂等

对格式化输出再格式化一次，结果 SHALL 与原输出逐字节相同；输出里含原样返回的语句时同样成立。

#### Scenario: 排一次等于排两次

- **GIVEN** 任意一条能格式化的语句
- **WHEN** 先格式化，再对输出格式化
- **THEN** 两次的结果逐字节相同

#### Scenario: 含原样返回语句的输入同样幂等

- **GIVEN** 两条语句，其中一条被登记为不保真
- **WHEN** 格式化两次（第二次的输入是第一次的输出）
- **THEN** 两次的输出逐字节相同，原样返回的那条语句与输入逐字节相同

### Requirement: 只重排输入里已有的词

格式化输出的词令牌序列 SHALL 与输入相同——忽略空白、注释的位置、关键字大小写与逗号位置之后，每个词的文本 SHALL 逐个相等；引号、字符串字面量、数字字面量、标识符 SHALL 原样保留。

#### Scenario: 词令牌序列保全

- **GIVEN** 14 种方言各自的全量语料
- **WHEN** 格式化并比较前后的词令牌序列
- **THEN** 每条可格式化的语句，前后序列逐个相等

#### Scenario: 引号与字面量原样

- **GIVEN** 方言为 `postgres`，输入 `select "Id",E'it''s',0.50 from "Orders"`
- **WHEN** 格式化
- **THEN** 输出含 `"Id"`、`E'it''s'`、`0.50`、`"Orders"`，引号风格与写法不变

#### Scenario: 语法树保全

- **GIVEN** 任意一条能格式化的语句
- **WHEN** 分别解析格式化前后的文本并忽略位置比较
- **THEN** 两棵语法树相同

### Requirement: 排版后的语句仍然合法

对每种有官方裁判的方言（清单以 002 为准），输入合法且能格式化时，格式化输出 SHALL 被官方裁判判定为合法。

#### Scenario: 官方裁判复核

- **GIVEN** 有官方裁判的方言各自的合法语料（立项时九种都有：PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery）
- **WHEN** 格式化后交官方裁判复核
- **THEN** 没有一条被判为语法错误

### Requirement: 注释一条不丢

输出里的注释 SHALL 与输入逐条对应：条数与每条文本（含定界符与前后缀）都相等（多重集语义，忽略位置）；SHALL NOT 新增、删除或改写注释内容。

#### Scenario: 行尾注释跟在原行

- **GIVEN** 方言为 `postgres`，输入 `select a, -- 第一列` 换行 `b from t`
- **WHEN** 格式化
- **THEN** 输出里 `-- 第一列` 仍是 `a` 所在行的行尾注释，`b` 另起一行

#### Scenario: 独占一行的注释保持独占一行

- **GIVEN** 输入 `select a` 换行 `-- 条件` 换行 `from t where a = 1`
- **WHEN** 格式化
- **THEN** 输出里 `-- 条件` 仍独占一行，位于 `SELECT a` 所在行之后、`FROM t` 所在行之前

#### Scenario: 两条相同的注释不能只留一条

- **GIVEN** 输入 `select a, -- 同一个注释` 换行 `b -- 同一个注释` 换行 `from t`
- **WHEN** 格式化并比较前后的注释
- **THEN** 输出里有两条 `-- 同一个注释`，各跟在原来的那一项后面

#### Scenario: 多行注释原样保留

- **GIVEN** 一条含三行块注释的语句
- **WHEN** 格式化
- **THEN** 块注释的三行内容逐字节不变

### Requirement: 可执行注释与优化器提示原样保留

MySQL 的可执行注释（含版本号）与 SQL Server 的优化器提示 SHALL 整段原样输出，SHALL NOT 被展开、删除或改写。

#### Scenario: 带版本号的可执行注释

- **GIVEN** 方言为 `mysql`，输入 `SELECT * FROM t /*!50000 , sys_user */`
- **WHEN** 格式化
- **THEN** 输出仍含逐字节相同的 `/*!50000 , sys_user */`，其余部分已按版式排列（`SELECT *` 与 `FROM t …` 各占一行），重新解析后仍得到两张表

#### Scenario: 优化器提示

- **GIVEN** 方言为 `mssql`，输入 `SELECT /*+ MAXDOP(1) */ a FROM t`
- **WHEN** 格式化
- **THEN** 输出仍含逐字节相同的 `/*+ MAXDOP(1) */`

### Requirement: 大小写只动关键字位置的词

按选项改写关键字大小写时，SHALL 只作用于语法树上处于关键字位置的词；拼写恰好与关键字相同的标识符 SHALL 原样保留。

#### Scenario: 叫 type 的列不被改写

- **GIVEN** 方言为 `postgres`，默认选项，输入 `select type, name from t order by type`
- **WHEN** 格式化
- **THEN** 输出为 `SELECT type, name` 换行 `FROM t` 换行 `ORDER BY type`

### Requirement: 子句各占一行

顶层子句的关键字 SHALL 各自起一行；子句内部放得下就不折行，放不下就每项一行。

#### Scenario: 简单查询

- **GIVEN** 方言为 `postgres`，默认选项，输入 `select a,b from t where a=1`
- **WHEN** 格式化
- **THEN** 输出为三行：`SELECT a, b`、`FROM t`、`WHERE a = 1`

#### Scenario: 选择列表放不下就每项一行

- **GIVEN** 方言为 `postgres`，行宽 60，输入 `SELECT id, customer_id, amount, status, created_at, updated_at, note FROM orders WHERE amount > 100`
- **WHEN** 格式化
- **THEN** `SELECT` 独占一行，七个选择项各占一行、缩进 2 格、除最后一项外以逗号结尾，`FROM orders` 与 `WHERE amount > 100` 各占一行

#### Scenario: 条件列表断开时 AND 在行首

- **GIVEN** 方言为 `postgres`，行宽 20，输入 `SELECT a FROM t WHERE a = 1 AND b = 2`
- **WHEN** 格式化
- **THEN** `WHERE` 独占一行，`a = 1` 与 `AND b = 2` 各占一行、缩进 2 格

#### Scenario: 子查询缩进一级

- **GIVEN** 方言为 `postgres`，默认选项，输入 `SELECT x.n FROM (SELECT id AS n FROM t) x`
- **WHEN** 格式化
- **THEN** 输出为五行：`SELECT x.n`、`FROM (`、缩进 2 格的 `SELECT id AS n`、缩进 2 格的 `FROM t`、`) x`

#### Scenario: 规范形态不看行宽

- **GIVEN** `layout` 为 `expanded`，输入 `select a, b from t`
- **WHEN** 分别以行宽 40 与 120 格式化
- **THEN** 两次输出逐字节相同，选择项各占一行

### Requirement: 行宽按显示宽度计

行宽 SHALL 按显示宽度计算：中日韩全角字符按 2 列。

#### Scenario: 全角字符按两列

- **GIVEN** 行宽 28，两条输入 `SELECT 'ab' AS x, 'cd' AS y FROM t` 与 `SELECT '你好' AS x, '你好' AS y FROM t`（字符数相同，显示宽度分别是 27 与 31）
- **WHEN** 分别格式化
- **THEN** 前一条的选择列表保持一行，后一条的选择列表断开为每项一行

### Requirement: 拿不准就原样返回

遇到下列情形之一时，该语句 SHALL 原样返回并给出原因，SHALL NOT 输出猜测的结果，同一输入里的其他语句 SHALL 照常格式化：语法树与词流对不上、注释无法安全安放、占位符换回时个数不符、占位符的替身词撞名、超过输入上限或嵌套深度上限。

#### Scenario: 对不上就原样返回

- **GIVEN** 一条被登记为「不保真」的方言写法
- **WHEN** 格式化
- **THEN** 这条语句与输入逐字节相同，结果里标明原因，其余语句已格式化

#### Scenario: 超过深度上限

- **GIVEN** 括号嵌套超过引擎深度上限的语句
- **WHEN** 格式化
- **THEN** 语句原样返回，结果里标明原因

#### Scenario: 解析失败不破坏输入

- **GIVEN** 输入 `SELECT FROM WHERE`
- **WHEN** 格式化
- **THEN** 输出与输入逐字节相同，并给出解析错误

### Requirement: 改动区间以语句为单位

格式化 SHALL 给出每条语句的改动区间（原文本里的起止偏移与替换文本）；原样返回的语句 SHALL NOT 出现在改动区间里。语句的区间从它的首词起、到分号（含）止；两条语句之间的空白归前一条语句，随它一起冻结或改写。

#### Scenario: 改动区间覆盖且仅覆盖被改动的语句

- **GIVEN** 两条语句，其中一条能格式化、一条原样返回
- **WHEN** 格式化并应用全部改动区间
- **THEN** 得到的文本与整体格式化输出逐字节相同，改动区间只有一条

### Requirement: 模板占位符不被排坏

调用方声明占位符写法时，格式化 SHALL 保留每个占位符的原文与相对顺序；出现模板控制流块、或占位符无法安全换回时，该语句 SHALL 原样返回并给出原因。替身词 SHALL 在原文里不存在；找不到不撞名的替身词时该语句 SHALL 原样返回。

#### Scenario: 声明的占位符原样保留

- **GIVEN** 方言为 `postgres`，占位符声明为 `:name`，输入 `SELECT * FROM users WHERE id = :id AND status = :status`
- **WHEN** 格式化
- **THEN** 输出仍含 `:id` 与 `:status`，顺序不变，其余部分已排版

#### Scenario: 替身词撞名就原样返回

- **GIVEN** 占位符声明为 `{{ name }}`，输入的选择列表里另有一个与替身词同名的标识符
- **WHEN** 格式化
- **THEN** 语句原样返回，原因写明替身词撞名；同名的标识符没有被改写

#### Scenario: 模板控制流不做

- **GIVEN** 占位符声明为 `{{ name }}`，输入 `SELECT * FROM {% if x %}a{% else %}b{% endif %}`
- **WHEN** 格式化
- **THEN** 语句原样返回，原因写明不支持模板控制流

### Requirement: 打印耗时与词数成正比

打印器的耗时 SHALL 与词数成正比：规模 100 倍的语句，耗时不超过 150 倍（同一台基准机器）。

#### Scenario: 一百个词对一万个词

- **GIVEN** 一条含 100 个选择项的查询，与把它重复成 10000 个选择项的查询
- **WHEN** 分别打印
- **THEN** 后者的耗时不超过前者的 150 倍

### Requirement: 格式化不产生 IO

格式化 SHALL NOT 访问网络、文件系统、环境变量、时钟、随机数或进程，SHALL NOT 改变任何判定结果。

#### Scenario: 无 IO 接口引用

- **GIVEN** `format/` 模块全部源码
- **WHEN** 执行 001 约定的静态检查
- **THEN** 不出现对文件、网络、环境变量、时钟、进程接口的引用

#### Scenario: 格式化不影响判定

- **GIVEN** 任意输入
- **WHEN** 先判定、再格式化、再判定
- **THEN** 前后两份判定报告逐字节相同
