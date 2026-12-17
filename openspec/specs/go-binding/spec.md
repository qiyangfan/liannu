# go-binding Specification

## Purpose

Go 模块（`liannu-go`）：cgo 封装 C 接口。结构体由契约生成；原生资源由显式 `Close` 释放，没调也不漏（运行时清理兜底）。

## Requirements

### Requirement: 接口面与资源释放

`liannu-go` SHALL 提供 `NewEngine`、`NewPolicy`、`NewCatalog` 与七个操作的方法——`Check`（判定）、`Guard`（放行）、`Format`（格式化）、`Analyze`（静态审核）、`Interpret`（语义解释）、`Lineage`（血缘）、`Explain`（计划分析）；`Engine`、`Policy`、`Catalog` SHALL 实现 `Close`，并在被回收时由运行时清理释放原生句柄。

#### Scenario: 不调 Close 也不漏

- **GIVEN** 循环构造一万个引擎并丢弃，不调用 `Close`
- **WHEN** 运行结束后在地址 sanitizer 下检查
- **THEN** 没有内存泄漏报告

#### Scenario: 关闭后使用

- **WHEN** 调用 `Close` 之后再调用该引擎的方法
- **THEN** 返回指明「已关闭」的错误，进程不崩

#### Scenario: 语义与计划方法返回不同契约

- **GIVEN** 一份 SQL 与一份合法的已标记数据库计划载荷
- **WHEN** 分别调用 `Interpret` 与 `Explain`
- **THEN** 返回类型分别对应 `interpretation/1` 与 `query-plan-analysis/1`

### Requirement: 结构体由契约生成，原文可取

返回值的结构体 SHALL 由契约生成；每个结果类型 SHALL 有一个返回内核原样 JSON 文本的方法。`json.Marshal` 重新序列化的文本 SHALL NOT 作为比较对象（Go 的标准库会转义 `<`、`>`、`&`）。

#### Scenario: 原文一致

- **WHEN** 取判定结果的原文方法返回的文本，并与向量里的期望比较
- **THEN** 逐字节相同

#### Scenario: 结构体取值一致

- **WHEN** 把入口的实际结果解析到生成的结构体，再读取各字段
- **THEN** 读到的值与向量期望的对应字段相同

### Requirement: 并发安全

同一 `Engine` 与 `Policy` 被多个 goroutine 并发使用时，结果 SHALL 与串行逐字节一致。

#### Scenario: 并发一致

- **GIVEN** 一个引擎、一个策略与一组输入
- **WHEN** 用一百个 goroutine 并发判定全部输入
- **THEN** 每个输入的结果与串行逐字节相同

### Requirement: 错误与 C 接口的错误码一一对应

无效参数（空指针、未登记方言、非法 UTF-8、输入超硬上限）SHALL 以 `Code` 为 `input` 的 `*liannu.Error` 返回，策略文本不合法 SHALL 为 `policy`，引擎内部错误与 panic SHALL 为 `internal`，对应 C 接口错误码 `1`/`5`/`6`；判定、放行等操作 SHALL NOT 因输入内容而返回错误（解析失败、超限是一份 verdict=ERROR 的结果）。

#### Scenario: 未登记方言

- **WHEN** 以方言 `db2` 调用 `NewEngine`
- **THEN** 返回 `Code` 为 `input` 的 `*liannu.Error`

### Requirement: 构建要求明确

模块需要 cgo；SHALL NOT 在 cgo 关闭时编译失败而不给任何提示，文档 SHALL 写明开启 cgo 与交叉编译的做法；最低 Go 版本 SHALL 为 1.24。

#### Scenario: cgo 关闭时的提示

- **GIVEN** `CGO_ENABLED=0`
- **WHEN** 构建依赖 `liannu-go` 的程序
- **THEN** 构建失败，错误信息指明需要开启 cgo

### Requirement: 输出与向量一致

Go 入口跑一致性向量集与语料的输出 SHALL 与期望逐字节相同；当前回放门禁以冻结语料为准——一致性语料（`corpus/`，含策略与限额用例）对照 `corpus/expected.jsonl`，计划语料跨入口用例（`corpus/plans/`）对照其冻结期望。

#### Scenario: 向量回放

- **WHEN** 在 Go 入口回放向量集与冻结语料
- **THEN** 全部逐字节一致

#### Scenario: 一致性语料回放

- **WHEN** 在 Go 入口回放 `corpus/` 全部用例
- **THEN** 输出与 `corpus/expected.jsonl` 逐字节一致

#### Scenario: 计划语料回放

- **WHEN** 在 Go 入口回放 `corpus/plans/` 的跨入口用例
- **THEN** 输出与冻结期望逐字节一致
