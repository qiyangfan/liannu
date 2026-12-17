# catalog Specification

## Purpose

表结构目录是引擎的第二个输入：库、表、列、类型、主键、外键、标签与注释。目录可以不完整——不完整时引擎不乱报「不存在」。安全判定永远不依赖目录。

## Requirements

### Requirement: 目录的结构

目录 SHALL 是一份可序列化的文档，带格式版本号，描述 schema、表、列（名、类型、可空、标签）、主键、外键（含基数）、表标签与注释，以及默认 schema、搜索路径、名字是否区分大小写。目录 SHALL 可以从 JSON 文档、建表语句或数据库拉取三种来源得到。

#### Scenario: 从 JSON 文档构造

- **GIVEN** 一份结构合法的目录 JSON
- **WHEN** 构造目录
- **THEN** 构造成功，可用于解析与语义校验

#### Scenario: 从建表语句构造

- **GIVEN** 方言为 `mysql`，输入 `CREATE TABLE orders (id BIGINT PRIMARY KEY, customer_id BIGINT, amount DECIMAL(10,2) NOT NULL COMMENT '金额')`
- **WHEN** 从建表语句构造目录
- **THEN** 得到的表 `orders` 有三列，主键为 `id`，`amount` 不可空且带注释

#### Scenario: 结构不合法的目录被拒

- **GIVEN** 一份缺少格式版本号、或列的类型不是字符串的目录 JSON
- **WHEN** 构造目录
- **THEN** 返回输入错误并指明出错的位置，引擎不带着残缺的目录继续工作

#### Scenario: 未知字段不致命

- **GIVEN** 目录 JSON 里含有本版本不认识的字段
- **WHEN** 构造目录
- **THEN** 构造成功，未知字段被忽略

#### Scenario: 目录的摘要进判定报告

- **GIVEN** 同一输入与同一目录
- **WHEN** 判定两次
- **THEN** 两份报告里的目录摘要相同；换一份不同的目录，摘要不同

### Requirement: 不完整的目录不乱报不存在

目录、schema、表三级 SHALL 各有完整标记。「表不存在」只在该 schema 标为完整时才成立；「列不存在」只在该表的列完整时才成立。

#### Scenario: schema 不完整时不报「表不存在」

- **GIVEN** 目录只含 schema `public` 且该 schema 标为不完整，输入 `SELECT * FROM public.orders`
- **WHEN** 语义校验
- **THEN** 不产生「表不在目录里」的问题项

#### Scenario: schema 完整时报「表不存在」

- **GIVEN** 目录只含 schema `public` 且该 schema 标为完整，输入 `SELECT * FROM public.orders`
- **WHEN** 语义校验
- **THEN** 产生「表不在目录里」的问题项

#### Scenario: 表的列不完整时不报「列不存在」

- **GIVEN** 目录里表 `orders` 标为列不完整，输入 `SELECT note FROM orders`
- **WHEN** 语义校验
- **THEN** 不产生「列不在所属表里」的问题项

### Requirement: 目录可以分片合并

多份目录 SHALL 能合并成一份；同名对象后加入的覆盖先加入的；合并后的完整标记 SHALL 是各份的「全部完整才完整」。合并 SHALL 不改变各份单独使用时的结果。「同名」SHALL 按归一后的「schema 限定全名」判断：不带 schema 的名字先按默认 schema 补全；目录标为不区分大小写时，大小写不同算同名。

#### Scenario: 不带 schema 与带 schema 的同名表合成一张

- **GIVEN** 目录标为不区分大小写、默认 schema 为 `public`，一份分片里有表 `Orders`，另一份里有表 `public.orders`，两份的列都完整
- **WHEN** 合并
- **THEN** 结果里只有一张 `public.orders`，取后加入那份的列定义

#### Scenario: 合并后的完整性取最严

- **GIVEN** 两份目录都描述 schema `public`，一份标为完整、一份标为不完整
- **WHEN** 合并
- **THEN** 合并后的 schema `public` 标为不完整

#### Scenario: 分片各管一部分

- **GIVEN** 一份目录只含 schema `sales` 且标为完整，另一份只含 schema `hr` 且标为完整
- **WHEN** 合并后对 `SELECT * FROM sales.orders` 做语义校验
- **THEN** 表 `orders` 被认出；换成 `SELECT * FROM hr.orders` 且第二份里没有这张表时，产生「表不在目录里」的问题项

### Requirement: 安全判定不依赖目录

带不带目录，安全判定的 verdict 与拦截类、错误类问题项 SHALL 逐字节相同；目录只影响可选的解析、语义与血缘结果。不提供目录、也不请求解析时，报告 SHALL 与 001 的报告逐字节相同——不含目录摘要，也不含 `resolved` 段。

#### Scenario: 带不带目录判定相同

- **GIVEN** 同一输入与策略，一次带目录、一次不带
- **WHEN** 判定且不请求解析
- **THEN** 两份报告的 verdict 与问题清单逐字节相同

#### Scenario: 不带目录时与 001 逐字节相同

- **GIVEN** 001 一致性语料里的任意用例
- **WHEN** 不带目录、不请求解析，判定
- **THEN** 报告与 001 的期望报告逐字节相同

### Requirement: 目录随输入一起提供，引擎自己不去取

目录 SHALL 作为输入的一部分交给引擎；核心库在构造目录、解析、语义校验的过程中 SHALL NOT 访问文件、网络、环境变量或进程。从数据库拉取目录是命令行工具做的事（见 007）。

#### Scenario: 核心库不取目录

- **GIVEN** 核心库全部源码
- **WHEN** 执行 001 约定的静态检查
- **THEN** 不出现对文件、网络、环境变量、进程接口的引用

### Requirement: 命令行能从建表语句生成目录

`liannu catalog build` SHALL 读取一份或一批建表语句，输出一份可复用的目录 JSON；解析不了的语句 SHALL 如实报出，并把受影响的对象标为不完整，SHALL NOT 静默丢弃。

#### Scenario: 正常建表语句生成目录

- **GIVEN** 方言为 `postgres`，输入一份含两条建表语句的文件
- **WHEN** 执行 `liannu catalog build`
- **THEN** 输出的目录含两张表，默认 schema 标为完整

#### Scenario: 解析不了的语句如实报出

- **GIVEN** 输入文件里有一条解析不了的语句
- **WHEN** 执行 `liannu catalog build`
- **THEN** 命令以非零退出码结束，标准错误指明语句序号与原因，不输出残缺的目录

#### Scenario: 建表语句里改表后的结构要跟上

- **GIVEN** 输入 `CREATE TABLE orders (id BIGINT PRIMARY KEY); ALTER TABLE orders ADD COLUMN note TEXT;`
- **WHEN** 执行 `liannu catalog build`
- **THEN** 表 `orders` 有列 `id` 与 `note`

### Requirement: 目录提供可标记完整性的索引清单

目录中的每张表 SHALL 能提供有序索引定义与 `indexes_complete` 标记。索引定义 SHALL 表达索引名、唯一性、可选索引方法及有序 key parts；key parts SHALL 区分普通列与表达式，并保留可能影响匹配性的前缀信息。`indexes_complete` 缺省 SHALL 为 `false`。解析不了或未建模的索引形态 SHALL 使受影响表的索引完整性为 `false`，SHALL NOT 静默丢弃后仍标记完整。

#### Scenario: 旧目录 JSON 仍可读取

- **GIVEN** 一份未包含索引字段的有效目录 JSON
- **WHEN** 构造目录
- **THEN** 构造成功，索引集合为空且 `indexes_complete=false`

#### Scenario: 完整索引清单可用于审核

- **GIVEN** 一张表 `orders` 声明完整索引清单，含唯一索引 `orders_pk(id)` 和普通索引 `orders_customer(customer_id)`
- **WHEN** 构造目录并执行性能审核
- **THEN** 两个索引的 key 顺序与唯一性可供规则使用，目录序列化确定

#### Scenario: 不支持的索引表达式降低完整性

- **GIVEN** DDL 含目录构造器无法表达的索引形态
- **WHEN** 从 DDL 构造目录
- **THEN** 受影响表标记 `indexes_complete=false`，相关索引审核规则进入 `skipped_rules`

#### Scenario: 分片合并取更保守的完整性

- **GIVEN** 两份同名表目录，一份 `indexes_complete=true`，另一份为 `false`
- **WHEN** 合并目录
- **THEN** 合并后 `indexes_complete=false`，索引不会被误认为完整

### Requirement: 索引事实只用于审核，不改变安全判定

索引清单 SHALL 只供依赖它的审核规则与分析结果使用。加入索引元数据可以改变目录摘要和依赖目录的审核项，但 SHALL NOT 因此改变 `report.verdict` 或 `report.findings`。

#### Scenario: 索引目录不影响放行结论

- **GIVEN** 同一 SQL 与策略，一次不带目录，一次带含完整索引清单的目录
- **WHEN** 判定并分析
- **THEN** 两次 `report.verdict` 与 `report.findings` 相同，advisories 可因索引事实不同而变化
