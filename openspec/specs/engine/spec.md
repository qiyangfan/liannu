# engine Specification

## Purpose

引擎对象的构造与生命周期约束：方言必须显式绑定、实验档方言必须显式开启、输入上限在构造时校验、纯计算零 IO，以及可跨线程并发复用。

## Requirements

### Requirement: 方言必须显式声明

引擎 SHALL 以显式的方言参数构造；方言不在已登记清单内时，构造 SHALL 失败并报告输入错误，SHALL NOT 回退到其他方言或通用方言，SHALL NOT 猜测输入属于哪种方言。

#### Scenario: 以认证档方言构造

- **GIVEN** 方言参数分别为 `postgres` 与 `mysql`
- **WHEN** 构造引擎
- **THEN** 两次构造均成功

#### Scenario: 以未登记方言构造被拒

- **GIVEN** 方言参数为 `db2`（未登记）
- **WHEN** 构造引擎
- **THEN** 返回输入错误，引擎不可用，不产出任何判定结果

### Requirement: 实验档方言须显式开启

以实验档方言构造时，除非显式声明允许实验档，构造 SHALL 失败并报告输入错误；显式开启后构造成功，其报告 SHALL 标明实验档。

#### Scenario: 未开启时被拒

- **GIVEN** 方言参数为 `oracle`（实验档），未声明允许实验档
- **WHEN** 构造引擎
- **THEN** 返回输入错误，不产出任何判定结果

#### Scenario: 开启后可用并标明档位

- **GIVEN** 方言参数为 `sqlite`，并声明允许实验档
- **WHEN** 构造引擎并判定 `SELECT 1`
- **THEN** 构造成功，报告的 dialect 为 `sqlite`、dialect_tier 为 `experimental`

### Requirement: 输入上限在构造时校验

嵌套深度上限与输入字节长度上限 SHALL 在引擎构造时校验：深度上限小于 1、或长度上限不为正时，构造 SHALL 失败并报告输入错误。上限一经构造，SHALL NOT 在判定过程中被修改。

#### Scenario: 非法上限被拒

- **GIVEN** 深度上限为 0 或负数，或长度上限为 0
- **WHEN** 构造引擎
- **THEN** 返回输入错误，不产出任何判定结果

#### Scenario: 显式放宽上限生效

- **GIVEN** 深度上限为 40
- **WHEN** 判定一条括号嵌套 30 层的只读查询
- **THEN** verdict=PASS

### Requirement: 引擎与策略可并发复用

引擎对象与策略对象 SHALL 不可变；同一引擎与策略 SHALL 可被多线程并发用于判定与带行级过滤的放行，各次调用的结果 SHALL 相互独立，并与单线程调用的结果逐字节一致。

#### Scenario: 并发判定结果一致

- **GIVEN** 一个引擎、一个策略与一组输入
- **WHEN** 多线程并发判定全部输入
- **THEN** 每个输入的结果与单线程逐个判定的结果逐字节一致

### Requirement: 判定与放行不产生 IO

引擎在构造、判定与带行级过滤放行的过程中 SHALL NOT 访问网络、文件系统、环境变量、时钟、随机数或外部进程。

#### Scenario: 无 IO 接口引用

- **GIVEN** 核心库全部源码
- **WHEN** 执行静态检查
- **THEN** 对文件、网络、环境变量、时钟、随机数、进程相关接口的任何引用都使检查失败
