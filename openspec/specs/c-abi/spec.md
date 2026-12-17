# c-abi Specification

## Purpose

C 接口（`libliannu`）：JSON 进、JSON 出，带不透明句柄。它是 Go 与 JVM 的底座，也是社区接入其他语言的公开接口。调用方的任何错误——空指针、垃圾字节、超长输入——都得到明确的错误码，进程不崩；Rust 的 panic 不穿越接口。

## Requirements

### Requirement: 接口清单与版本

C 接口 SHALL 提供下列函数：`liannu_engine_new`、`liannu_engine_free`、`liannu_check`、`liannu_check_safe`、`liannu_interpret`、`liannu_explain`、`liannu_version`、`liannu_abi_version`、`liannu_string_free`，以及「策略、目录与引擎选项句柄」与「七个操作的带策略变体」两条 requirement 列出的加式扩展函数。`liannu_abi_version` SHALL 返回 2；ABI 版本 SHALL 仅在破坏性变更时提升，加式扩展 SHALL NOT 提升版本且 SHALL NOT 改动既有函数签名；018 删除的旧语义入口 SHALL NOT 以别名回归。头文件 SHALL 由 cbindgen 生成并入库。

#### Scenario: 头文件与生成结果一致

- **WHEN** 重新生成头文件并与入库的头文件比较
- **THEN** 逐字节相同

#### Scenario: 加式扩展不升版本

- **GIVEN** 策略、目录、引擎选项句柄与七个操作的带策略变体全部可用
- **WHEN** 调用 `liannu_abi_version`
- **THEN** 返回 2，且既有函数 `liannu_engine_new`、`liannu_check`、`liannu_interpret`、`liannu_explain` 的行为与扩展前逐字节一致

#### Scenario: 两个操作返回独立契约

- **GIVEN** 分别传入合法 SQL 分析参数与合法计划分析参数
- **WHEN** 调用 `liannu_interpret` 与 `liannu_explain`
- **THEN** 两者分别返回 `interpretation/1` 与 `query-plan-analysis/1` 的规范 JSON

### Requirement: 参数与结果都是 JSON 文本

操作函数 SHALL 接受以 NUL 结尾的 UTF-8 文本（JSON 参数、方言名、策略文本、目录文本），返回错误码与一份以 NUL 结尾的 UTF-8 JSON 输出缓冲；输出缓冲 SHALL 由 `liannu_string_free` 释放。JSON 文本内部 SHALL NOT 含裸 NUL（控制字符已按 JSON 转义），NUL 结尾约定与长度前缀约定语义等价。

#### Scenario: 判定函数

- **GIVEN** 方言为 `postgres`、输入为 `SELECT 1` 的 JSON 参数
- **WHEN** 调用 `liannu_check`
- **THEN** 返回成功，输出缓冲里的 JSON 与 Rust 库对同一输入的结果逐字节相同

#### Scenario: 带策略与限额的判定

- **GIVEN** 以 `liannu_engine_new_options` 构造的引擎（带 max_depth/max_length 限额 JSON）与 `liannu_policy_new` 构造的策略句柄
- **WHEN** 调用 `liannu_check_policy` 对一条语料用例判定
- **THEN** 返回成功，输出与 Rust 库以同一方言、同一限额、同一策略对同一输入的结果逐字节相同

### Requirement: 错误码固定七种

返回值 SHALL 取七种之一：`0` 成功、`1` 无效参数（含空指针、未登记方言、非法 UTF-8、超过接口硬上限 16 MiB 的输入文本）、`2` 解析拒绝、`3` 深度超限、`4` SQL 超长、`5` 策略错误、`6` 引擎内部错误。非成功时 SHALL 在输出参数里给出英文说明。解析失败、深度超限与 SQL 超过引擎输入上限 SHALL 作为一份 verdict=ERROR 的报告返回成功（SHALL NOT 以 `2`/`3`/`4` 作为失败码返回）；panic SHALL 归入 `6` 且进程 SHALL 继续存活。

#### Scenario: 空指针

- **GIVEN** 输入指针为空
- **WHEN** 调用 `liannu_check`
- **THEN** 返回 `1`（无效参数）错误码，进程不崩

#### Scenario: 非法 UTF-8

- **GIVEN** 输入含非法的 UTF-8 字节序列
- **WHEN** 调用 `liannu_check`
- **THEN** 返回 `1`（无效参数）错误码

#### Scenario: 输入超限

- **GIVEN** 长度超过接口硬上限（默认 16 MiB）的 JSON 文本
- **WHEN** 调用 `liannu_check`
- **THEN** 返回 `1`（无效参数）错误码，内核没有被调用

#### Scenario: SQL 超过引擎的输入上限是一份报告

- **GIVEN** 引擎的输入上限为默认的 64 KiB，参数里是一条 65 KiB 的 SQL
- **WHEN** 调用 `liannu_check`
- **THEN** 返回成功，输出缓冲里是 verdict=ERROR、code=SQL_TOO_LARGE 的判定报告

#### Scenario: 未登记方言的句柄构造失败

- **GIVEN** 方言名 `db2`
- **WHEN** 调用 `liannu_engine_new`
- **THEN** 返回空句柄，进程不崩；策略文本不合法时 `liannu_policy_new` SHALL 返回空句柄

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

### Requirement: 策略、目录与引擎选项句柄

C 接口 SHALL 提供 `liannu_policy_new(dialect, policy_json)`、`liannu_policy_free`、`liannu_catalog_new(dialect, catalog_json)`、`liannu_catalog_free`、`liannu_engine_new_options(dialect, options_json)`；options JSON 的形态 SHALL 为 `{"max_depth": 整数或 null, "max_length": 整数或 null}`，缺省字段取引擎默认。策略或目录文本不合法、方言未登记时 SHALL 返回空句柄且进程不崩。

#### Scenario: 不合法的策略文本

- **GIVEN** 一份不合策略模式的 JSON 文本
- **WHEN** 调用 `liannu_policy_new`
- **THEN** 返回空句柄，输出参数给出英文说明，进程不崩

### Requirement: 七个操作的带策略变体

C 接口 SHALL 提供 `liannu_check_policy`、`liannu_guard_policy`、`liannu_format_policy`、`liannu_analyze_policy`、`liannu_interpret_policy`、`liannu_lineage_policy` 六个接收策略句柄的变体（`guard`/`interpret`/`lineage` 变体另接收目录句柄，空指针表示无目录）；`format` 变体另接收格式化选项 JSON。语义 SHALL 与各绑定入口同名操作一致：输出为对应契约的规范序列化 JSON。

#### Scenario: 带策略与限额的判定与 Rust 库一致

- **GIVEN** 以 `liannu_engine_new_options` 构造的引擎（带限额）与一条带策略、限额的语料用例
- **WHEN** 调用 `liannu_check_policy`
- **THEN** 输出与 Rust 库以同一方言、同一限额、同一策略对同一输入的结果逐字节相同
