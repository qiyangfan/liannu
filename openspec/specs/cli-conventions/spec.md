# cli-conventions Specification

## Purpose

命令行工程：版本、补全、手册、双语文案、子命令面与输出约定。目标是「像一个成熟的工具」——装上之后不用翻文档就能发现它能做什么，报错能看懂，脚本可以可靠地集成。

## Requirements

### Requirement: 子命令面

`liannu` SHALL 提供下列子命令：check、guard、lint、format、analyze、interpret、explain、lineage、catalog、policy、rules、functions、dialects、judges、schema、completions、man、repl、watch；`interpret` SHALL 生成原有语义说明，`explain` SHALL 分析调用方提供的查询计划；每个子命令 SHALL 有帮助文本与示例。

#### Scenario: 每个子命令都有帮助与示例

- **WHEN** 对每个子命令执行 `--help`
- **THEN** 退出码为 0，输出含用法、参数说明与至少一个示例；`interpret` 与 `explain` 的用途清楚区分

### Requirement: 补全与手册由参数定义生成

`liannu completions <shell>` SHALL 生成 bash、zsh、fish、PowerShell 四种补全脚本；`liannu man` SHALL 生成全部子命令的手册页；两者 SHALL 由参数定义生成，输出逐字节稳定。

#### Scenario: 生成补全

- **WHEN** 两次执行 `liannu completions bash` 并在 bash 里加载生成的脚本
- **THEN** 两次输出逐字节相同，加载后输入 `liannu ` 再按补全键能列出全部子命令

#### Scenario: 生成手册

- **WHEN** 执行 `liannu man --output <目录>`
- **THEN** 目录里有每个子命令一份手册页

### Requirement: 结构定义导出

`liannu schema <名称>` SHALL 导出指定格式的结构定义（JSON Schema），名称 SHALL 取 policy、catalog、config、custom-rules、plan、report 之一；未知名称 SHALL 返回用法错误。

#### Scenario: 导出六种结构定义

- **WHEN** 对六个名称分别执行 `liannu schema <名称>`
- **THEN** 各得到一份合法的 JSON Schema

### Requirement: 面向人的文案可切换中英

`--lang zh` 与 `--lang en` SHALL 切换终端里的解释与报错说明；两套文案的键集合 SHALL 相同；JSON 输出 SHALL 不受语言影响。

#### Scenario: 切换语言

- **GIVEN** 同一条 SQL 判定输入
- **WHEN** 分别以 `--lang zh` 与 `--lang en` 执行 `liannu interpret`
- **THEN** 两份文本的问题码相同、语言不同

#### Scenario: JSON 不受语言影响

- **WHEN** 分别以两种语言执行 `liannu check --format json`
- **THEN** 两份输出逐字节相同

#### Scenario: 计划报告语言无关

- **GIVEN** 同一份有效计划输入
- **WHEN** 分别以 `--lang zh` 与 `--lang en` 执行 `liannu explain --format json`
- **THEN** 两份 JSON 逐字节相同

#### Scenario: 文案键集合一致

- **WHEN** 比较中英两套文案目录的键
- **THEN** 键集合相同，缺一条使门禁失败

### Requirement: 输出约定

标准输出 SHALL 只有结果；标准错误 SHALL 只有日志与报错；用法错误 SHALL 为英文、不含堆栈、退出码 2；全部子命令 SHALL 是库函数的薄封装。

#### Scenario: 用法错误

- **WHEN** 以非法的参数执行任意子命令
- **THEN** 退出码为 2，标准输出为空，标准错误是英文说明且不含堆栈

### Requirement: 退出码约定一致

全部子命令 SHALL 遵守同一个退出码约定：0 成功或通过，1 被拒绝或有失败线之上的问题项，2 用法或输入错误；长时间运行的子命令（repl、watch）以中断信号退出时退出码为 130。

#### Scenario: 中断长时间运行的命令

- **WHEN** 向运行中的 `liannu watch` 发送中断信号
- **THEN** 进程退出，退出码为 130
