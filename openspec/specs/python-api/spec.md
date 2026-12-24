# python-api Specification

## Purpose

Python 接口面（`liannu`）：在 001 的 check、guard 两个调用之外，把全部能力以带类型标注的不可变对象暴露出来。类型提示由契约生成；纯计算期间不占解释器锁；一套轮子覆盖多个解释器版本。

## Requirements

### Requirement: 接口面覆盖全部能力

Python 包 SHALL 提供引擎与策略的构造与 `Engine.catalog` 目录构造；check、guard、advisory、analyze、lineage、format、interpret、explain、workload 九个 SQL 调用；mongo、es、redis、milvus、memcached 五个模型调用；dialects、default_policy_doc 两个清单函数与 `main` 命令入口。`interpret` 接收 SQL 判定输入并返回 `interpretation/1`；`explain` 接收显式方言、格式版本与计划载荷并返回 `query-plan-analysis/1`；`workload` 接收规范化工作负载输入并返回 `workload-analysis/1`；模型调用接收对应模型的请求文档与显式来源声明（产品、版本）并返回 `model-envelope/1` 外壳对象。结果 SHALL 为带类型标注的不可变对象。

#### Scenario: 各调用各有返回对象

- **WHEN** 对同一引擎分别调用 check、guard、advisory、analyze、lineage、format、interpret、explain、workload 九个操作
- **THEN** 得到九种不同的结果对象，字段与各自契约一致

#### Scenario: analyze 返回统一分析信封

- **GIVEN** SQL 为 `SELECT pg_sleep(1)`
- **WHEN** 调用 `analyze`
- **THEN** 返回对象同时携带判定 findings、advisory、lineage 与 profile 字段，判定部分与 check 一致

#### Scenario: format 返回格式化报告

- **GIVEN** SQL 为 `select 1`
- **WHEN** 调用 `format`
- **THEN** 返回 `format/1` 报告：`status` 为 formatted，`text` 为规范排版，`changed` 标示是否发生改动

#### Scenario: catalog 由 DDL 构造

- **GIVEN** DDL 为 `CREATE TABLE t (a INTEGER)`
- **WHEN** 调用 `catalog`
- **THEN** 返回目录对象，与 CLI `catalog` 输出逐字节一致；输入不含 DDL 时返回 None

#### Scenario: 放行返回执行计划

- **GIVEN** 方言为 `postgres`，策略含行级规则「goods：create_by 等于主体属性 user」与行数上限 1000，主体属性 user 为 7
- **WHEN** 调用 guard，输入 `SELECT * FROM goods`
- **THEN** 结果为可执行，含执行计划（参数 `ds_0` 的值为 7、取数上限 1000）

#### Scenario: interpret 返回旧语义报告

- **GIVEN** SQL 为 `SELECT 1`
- **WHEN** 调用 `interpret`
- **THEN** 返回 `interpretation/1`，含原语义解释字段

#### Scenario: explain 返回计划报告

- **GIVEN** PostgreSQL 方言、已登记 JSON 格式标识与一份有效计划载荷
- **WHEN** 调用 `explain`
- **THEN** 返回 `query-plan-analysis/1`，不连接数据库

#### Scenario: 模型调用返回外壳对象

- **GIVEN** 一份 Redis 命令数组 `["GET","k"]` 与来源声明
- **WHEN** 调用 redis 模型调用
- **THEN** 返回 `model-envelope/1` 外壳对象，verdict 与字段符合 redis-analysis 契约

#### Scenario: 模型调用与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别经 Python 模型调用序列化与对应 CLI 子命令输出
- **THEN** 两份 JSON 逐字节相同

### Requirement: 类型提示由契约生成且类型检查零告警

包 SHALL 带由契约生成的 `.pyi` 类型提示；pyright 与 mypy 的严格模式 SHALL 对包本身与示例代码零告警。

#### Scenario: 类型检查

- **WHEN** 以 pyright 与 mypy 的严格模式检查包与示例代码
- **THEN** 零告警

### Requirement: 异常与 C 接口的错误码一一对应

输入错误、策略错误、非法 UTF-8、输入超限、引擎内部错误 SHALL 分别抛出 `LiannuInputError`、`LiannuPolicyError`、`LiannuEncodingError`、`LiannuLimitError`、`LiannuError`，对应关系见 `design.md` D2 的对照表；它们 SHALL 都是 `LiannuError` 的子类或它本身，`LiannuError` SHALL 直接继承 `Exception`，SHALL NOT 继承 `ValueError`、`RuntimeError` 这类具体的内建异常；判定、审核、放行本身 SHALL NOT 因输入内容而抛异常（SQL 超过引擎的输入上限是一份 verdict=ERROR 的报告，不抛异常）。

#### Scenario: 未登记方言抛输入错误

- **WHEN** 以方言 `db2` 构造引擎
- **THEN** 抛出 `LiannuInputError`

#### Scenario: 被拦截不抛异常

- **WHEN** 对 `DELETE FROM t` 调用 check
- **THEN** 不抛异常，返回对象的 verdict 为 BLOCKED

#### Scenario: 输入超限不抛异常

- **GIVEN** 引擎的输入上限为默认的 64 KiB
- **WHEN** 调用 check，SQL 为 65 KiB
- **THEN** 不抛异常，返回对象的 verdict 为 ERROR、问题项的 code 为 SQL_TOO_LARGE

### Requirement: 纯计算期间不占解释器锁

各调用在内核计算期间 SHALL 释放全局解释器锁；多线程并发调用的结果 SHALL 与单线程逐字节一致。

#### Scenario: 并发不被阻塞

- **GIVEN** 一个线程在做一次较长的审核或计划解析，另一个线程每隔一毫秒计数
- **WHEN** 两线程并发运行
- **THEN** 计数线程的计数不低于只跑它自己时的九成

### Requirement: 一套轮子覆盖多个解释器版本

包 SHALL 以 abi3 构建，同一平台的轮子 SHALL 能在同一大版本的多个解释器上安装运行；SHALL 另外提供自由线程解释器的轮子。

#### Scenario: 多个解释器版本

- **GIVEN** 同一平台的 abi3 轮子
- **WHEN** 分别在受支持的最低、中间与最高解释器版本上安装并跑一致性向量
- **THEN** 都能安装，输出逐字节一致

### Requirement: 入口不藏逻辑

包 SHALL NOT 设置契约之外的默认值，SHALL NOT 做兼容或回退；读文件之类的便利函数 SHALL 只做「读出来、原样交给内核」。

#### Scenario: 便利函数等价于直接传入

- **GIVEN** 一份策略文件
- **WHEN** 分别以便利函数读入与手工读成文本后传入构造策略
- **THEN** 得到的两个策略对象序列化后逐字节相同

### Requirement: 全部输出与向量一致

Python 入口跑一致性向量集的输出 SHALL 与向量里的期望逐字节相同。

#### Scenario: 向量回放

- **WHEN** 在 Python 入口回放向量集
- **THEN** 全部逐字节一致
