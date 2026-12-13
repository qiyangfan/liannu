# Spec Delta

## Purpose

命令行工程修订 001 的一条要求：版本输出从一个字段集扩成三行，面向人的报错说明可以切换中英。

## MODIFIED Requirements

### Requirement: 错误文本与版本

用法与输入错误信息 SHALL 写入标准错误，SHALL NOT 含堆栈与内部路径；未指定语言时 SHALL 为英文，`--lang zh` 时为中文；`liannu --version` SHALL 输出引擎版本、契约版本与 C 接口版本三行；命令行运行过程 SHALL NOT 发起网络请求。

#### Scenario: 版本输出

- **WHEN** 执行 `liannu --version`
- **THEN** 输出含引擎版本号、契约版本号与 C 接口版本号三行

#### Scenario: 错误信息不含堆栈

- **GIVEN** 策略文件不存在
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误为英文说明，不含堆栈

#### Scenario: 中文说明

- **GIVEN** 策略文件不存在，带 `--lang zh`
- **WHEN** 执行 `liannu check`
- **THEN** 退出码为 2，标准错误为中文说明，不含堆栈
