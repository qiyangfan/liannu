# c-abi Specification

## Purpose

C 接口（`libliannu`）：JSON 进、JSON 出，带不透明句柄。它是 Go 与 JVM 的底座，也是社区接入其他语言的公开接口。调用方的任何错误——空指针、垃圾字节、超长输入——都得到明确的错误码，进程不崩；Rust 的 panic 不穿越接口。

## Requirements

### Requirement: 接口清单与版本

C 接口 SHALL 提供下列函数：`liannu_engine_new`、`liannu_engine_free`、`liannu_policy_new`、`liannu_policy_free`、`liannu_check`、`liannu_guard`、`liannu_lint`、`liannu_format`、`liannu_analyze`、`liannu_interpret`、`liannu_explain`、`liannu_lineage`、`liannu_dialects`、`liannu_rules`、`liannu_version`、`liannu_abi_version`、`liannu_string_free`；`liannu_interpret` SHALL 返回 `interpretation/1`，`liannu_explain` SHALL 接收计划输入并返回 `query-plan-analysis/1`；`liannu_abi_version` SHALL 返回 2；头文件 SHALL 由 cbindgen 生成并入库。

#### Scenario: 头文件与生成结果一致

- **WHEN** 重新生成头文件并与入库的头文件比较
- **THEN** 逐字节相同且 ABI 版本为 2

#### Scenario: 两个操作返回独立契约

- **GIVEN** 分别传入合法 SQL 分析参数与合法计划分析参数
- **WHEN** 调用 `liannu_interpret` 与 `liannu_explain`
- **THEN** 两者分别返回 `interpretation/1` 与 `query-plan-analysis/1` 的规范 JSON

### Requirement: 参数与结果都是 JSON 文本

操作函数 SHALL 接受 UTF-8 的 JSON 文本与长度，返回错误码与一份 JSON 文本的输出缓冲；输入 SHALL NOT 要求以空字符结尾。

#### Scenario: 判定函数

- **GIVEN** 方言为 `postgres`、输入为 `SELECT 1` 的 JSON 参数
- **WHEN** 调用 `liannu_check`
- **THEN** 返回成功，输出缓冲里的 JSON 与 Rust 库对同一输入的结果逐字节相同

### Requirement: 错误码固定七种

返回值 SHALL 取七种之一：成功、输入错误、策略错误、非法 UTF-8、空指针、输入超限、内部错误；非成功时 SHALL 在输出参数里给出英文说明。「输入超限」指 JSON 文本超过接口的硬上限（默认 16 MiB，可调），不是 SQL 超过引擎的输入上限（那是一份判定报告，见下面的场景）。错误码与各语言异常的对应关系见 `design.md` D2 的对照表。

#### Scenario: 空指针

- **GIVEN** 输入指针为空
- **WHEN** 调用 `liannu_check`
- **THEN** 返回「空指针」错误码，进程不崩

#### Scenario: 非法 UTF-8

- **GIVEN** 输入含非法的 UTF-8 字节序列
- **WHEN** 调用 `liannu_check`
- **THEN** 返回「非法 UTF-8」错误码

#### Scenario: 输入超限

- **GIVEN** 长度超过接口硬上限（默认 16 MiB）的 JSON 文本
- **WHEN** 调用 `liannu_check`
- **THEN** 返回「输入超限」错误码，内核没有被调用

#### Scenario: SQL 超过引擎的输入上限是一份报告

- **GIVEN** 引擎的输入上限为默认的 64 KiB，参数里是一条 65 KiB 的 SQL
- **WHEN** 调用 `liannu_check`
- **THEN** 返回成功，输出缓冲里是 verdict=ERROR、code=SQL_TOO_LARGE 的判定报告

### Requirement: panic 不穿越接口

内核在调用中 panic 时，接口函数 SHALL 返回「内部错误」，进程 SHALL 继续存活且之后仍可正常调用。

#### Scenario: 人为触发 panic

- **GIVEN** 一个只在测试构建里存在的、会让内核 panic 的开关
- **WHEN** 调用触发 panic 的函数，再调用正常的判定
- **THEN** 第一次返回「内部错误」，第二次正常返回结果

### Requirement: 内存约定

输出缓冲 SHALL 由 Rust 分配、由 `liannu_string_free` 释放；输入缓冲在调用期间 SHALL NOT 被修改；在地址 sanitizer 与 Miri 下跑全部用例 SHALL 无内存错误。

#### Scenario: sanitizer 下无错误

- **WHEN** 在地址 sanitizer 下跑全部 C 接口用例
- **THEN** 没有越界、释放后使用或内存泄漏的报告

### Requirement: 没有全局可变状态且线程安全

同一进程里的多个引擎与策略 SHALL 相互独立；同一引擎与策略被多线程并发使用时，结果 SHALL 与单线程逐字节一致。

#### Scenario: 两个方言互不影响

- **WHEN** 同一进程里构造一个 `postgres` 引擎与一个 `mysql` 引擎并各自判定
- **THEN** 两份结果分别与单独构造时相同

#### Scenario: 多线程一致

- **GIVEN** 一个引擎、一个策略与一组输入
- **WHEN** 八个线程并发判定全部输入
- **THEN** 每个输入的结果与单线程逐字节一致

### Requirement: 未定义行为只出现在垫层

核心库 SHALL 继续禁止 `unsafe`；`unsafe` SHALL 只出现在 C 接口的垫层 crate 里。

#### Scenario: 静态检查

- **WHEN** 检查各 crate 的源码
- **THEN** 核心库不含 `unsafe`，含 `unsafe` 的只有 C 接口的垫层 crate
