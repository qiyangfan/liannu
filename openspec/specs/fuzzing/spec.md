# fuzzing Specification

## Purpose

模糊测试：五个目标、结构化生成、语料入库、持续跑。底线只有一句：任何输入都不让引擎 panic 或挂起，结论永远是三态之一。

## Requirements

### Requirement: 任意输入不让引擎崩溃或挂起

`check_never_panics` 目标 SHALL 对任意字节输入与 14 种方言调用判定；SHALL NOT panic、SHALL NOT 超过时间上限，结论 SHALL 是 PASS、BLOCKED、ERROR 之一。

#### Scenario: 冒烟时长内零发现

- **WHEN** 运行 `check_never_panics` 十分钟
- **THEN** 没有崩溃、没有挂起、没有断言失败

### Requirement: 结构化生成专挑嵌套与方言特有写法

模糊测试 SHALL 同时使用覆盖率引导的字节级变异与按语法模板的结构化生成；结构化生成的关键字与方言特有写法 SHALL 取自 002 的方言数据文件。

#### Scenario: 能生成带 CTE 的嵌套查询

- **WHEN** 运行结构化生成器一千次并统计产出
- **THEN** 产出的语句里出现过带 CTE 的嵌套查询、集合运算与至少三种方言的特有写法

### Requirement: 格式化与放行的模糊目标

`format_preserves` SHALL 验证 005 的幂等、词令牌序列不变与语法树不变；`guard_monotonic` SHALL 对随机生成的一对「子策略与超策略」验证子策略拦下的超策略也拦。

#### Scenario: 十分钟零发现

- **WHEN** 分别运行两个目标十分钟
- **THEN** 都没有断言失败

### Requirement: 内容扫描与 C 接口的模糊目标

`content_scan_linear` SHALL 对任意 UTF-8 文本验证不 panic 且耗时线性。`c_abi_safety` SHALL 分两步验证 C 接口无内存错误：模糊测试在地址 sanitizer（AddressSanitizer，把内存越界与释放后使用变成运行时报错的检查工具）下跑；Miri（Rust 官方的解释执行器，逐条指令检查未定义行为，比原生执行慢得多）SHALL 只回放回归语料，不做模糊测试。

#### Scenario: sanitizer 下零报告

- **WHEN** 在地址 sanitizer 下运行 `c_abi_safety` 十分钟
- **THEN** 没有内存错误报告

#### Scenario: Miri 回放回归语料

- **GIVEN** `c_abi_safety` 的全部回归语料（种子语料加历次发现）
- **WHEN** 在 Miri 下逐条回放
- **THEN** 没有 Miri 的报错；全部回放的总耗时不超过三十分钟，超时算失败

### Requirement: 语料入库且发现先进回归

模糊测试的种子语料与每一条发现（最小化之后）SHALL 入库；发现 SHALL 先成为回归用例再修复。

#### Scenario: 发现后不可回退

- **GIVEN** 一条曾经让引擎崩溃的输入已入库
- **WHEN** 之后的每次合并跑回归语料
- **THEN** 这条输入每次都被跑，引擎不再崩溃

### Requirement: 分层调度

每次合并 SHALL 跑十分钟的冒烟级模糊测试；每晚 SHALL 跑数小时的全量；接入持续模糊服务 SHALL 是需要 owner 授权的对外动作。

#### Scenario: 合并被崩溃拦下

- **GIVEN** 一次改动让某条输入 panic
- **WHEN** 运行合并前的冒烟模糊测试
- **THEN** 任务失败并给出最小化后的输入

### Requirement: 与官方裁判结论不同的发现进差分登记

模糊测试发现「本引擎放行而官方裁判判定不合法」或反之时，SHALL 进入 002 的差分登记，SHALL NOT 静默丢弃。

#### Scenario: 差异可追溯

- **WHEN** 检查最近一次全量模糊测试的报告
- **THEN** 每条与官方裁判的差异都能在差分登记里找到对应条目或已修复的记录

### Requirement: 挂起与崩溃同等对待

模糊测试对每个输入 SHALL 设超时预算；超时 SHALL 被记为一次发现（挂起），处理方式与崩溃相同。

#### Scenario: 死循环被发现

- **GIVEN** 一个只在测试构建里存在的、会让某个扫描器死循环的开关被打开
- **WHEN** 运行冒烟级模糊测试
- **THEN** 报告一次挂起，并给出触发它的输入
