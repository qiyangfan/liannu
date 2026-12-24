# node-binding Specification

## Purpose

Node 包（`@qiuyefei/liannu`）：原生部分拆成按平台的可选依赖，同步方法给小输入，异步方法在线程池里跑。声明文件由契约生成；同一份原生模块在 Node 的多个大版本与 Electron 里可用。

## Requirements

### Requirement: 包结构与安装

`@qiuyefei/liannu` SHALL 是入口包；原生模块 SHALL 拆成按平台的可选依赖；安装时 SHALL 只下载当前平台的那一份；不支持的平台上 SHALL 给出明确的英文错误。

#### Scenario: 安装后可调用

- **WHEN** 在受支持的平台上安装 `@qiuyefei/liannu` 并导入
- **THEN** 导入成功，依赖里只多出当前平台的一个包

### Requirement: 同步与异步两种调用

包 SHALL 为十三个操作（check、guard、lint、format、analyze、interpret、explain、lineage、mongo、es、redis、milvus、memcached）各提供同步与异步方法；`interpret` SHALL 接收 SQL 并返回 `interpretation/1`，`explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`，模型方法 SHALL 接收对应模型的请求文档与显式来源声明并返回 `model-envelope/1`；模型异步方法 SHALL 在线程池执行并返回与对应同步文本方法逐字节相同的规范 JSON；异步方法 SHALL NOT 阻塞事件循环。

#### Scenario: 异步方法不阻塞事件循环

- **GIVEN** 一次较长的异步审核或计划解析与一个每毫秒触发的定时器
- **WHEN** 两边并发运行
- **THEN** 定时器的触发次数不低于只跑它自己时的九成

#### Scenario: 两种方法结果相同

- **GIVEN** 同一 SQL 或同一计划输入
- **WHEN** 分别调用同步与异步方法
- **THEN** 两份规范 JSON 逐字节相同

#### Scenario: 两种解释用途使用不同方法

- **GIVEN** 一份 SQL 与一份计划载荷
- **WHEN** 分别调用 `interpret(sql)` 与 `explain(plan)`
- **THEN** 前者返回 `interpretation/1`，后者返回 `query-plan-analysis/1`

#### Scenario: 模型方法返回外壳

- **GIVEN** 一份 Memcached 命令数组与来源声明
- **WHEN** 分别调用 memcached 同步与异步方法
- **THEN** 两份结果为 `model-envelope/1` 且逐字节相同

#### Scenario: 模型方法与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别经模型方法序列化与对应 CLI 子命令输出
- **THEN** 两份 JSON 逐字节相同

### Requirement: 声明文件由契约生成，两种模块格式都支持

包 SHALL 带由契约生成的 `.d.ts`；SHALL 同时提供 ESM 与 CommonJS 两种入口；TypeScript 严格模式 SHALL 对示例代码零告警。

#### Scenario: 类型检查

- **WHEN** 以 TypeScript 严格模式检查示例代码
- **THEN** 零告警

### Requirement: 错误与 C 接口的错误码一一对应

输入错误、策略错误、非法 UTF-8、输入超限、引擎内部错误 SHALL 抛出带 `code` 的 `LiannuError`，`code` 依次为 `input`、`policy`、`encoding`、`limit`、`internal`（对照表见 `design.md` D2）；判定、审核、放行本身 SHALL NOT 因输入内容而抛异常（SQL 超过引擎的输入上限是一份 verdict=ERROR 的结果对象，不抛异常）。

#### Scenario: 未登记方言

- **WHEN** 以方言 `db2` 构造引擎
- **THEN** 抛出 `code` 为 `input` 的 `LiannuError`

#### Scenario: 结果对象自带内核的原文

- **WHEN** 调用 check 并读取结果对象的原文方法
- **THEN** 得到的文本与 `liannu check --json` 的输出逐字节相同

### Requirement: 多个 Node 大版本与 Electron 可用

同一份原生模块 SHALL 在受支持的最低、最高 Node 大版本与受支持的 Electron 版本上可用，输出逐字节一致。

#### Scenario: 多版本一致

- **WHEN** 在三个运行时里回放一致性向量
- **THEN** 都能运行，输出逐字节一致

### Requirement: 入口不藏逻辑且输出与向量一致

包 SHALL NOT 设置契约之外的默认值，SHALL NOT 做兼容或回退；Node 入口跑向量集的输出 SHALL 与期望逐字节相同。

#### Scenario: 向量回放

- **WHEN** 在 Node 入口回放向量集
- **THEN** 全部逐字节一致
