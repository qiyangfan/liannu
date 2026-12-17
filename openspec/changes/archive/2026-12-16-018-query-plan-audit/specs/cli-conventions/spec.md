# Spec Delta

## MODIFIED Requirements

### Requirement: 子命令面

`liannu` SHALL 提供下列子命令：check、guard、lint、format、analyze、interpret、explain、lineage、catalog、policy、rules、functions、dialects、judges、schema、completions、man、repl、watch；`interpret` SHALL 生成原有语义说明，`explain` SHALL 分析调用方提供的查询计划；每个子命令 SHALL 有帮助文本与示例。

#### Scenario: 每个子命令都有帮助与示例

- **WHEN** 对每个子命令执行 `--help`
- **THEN** 退出码为 0，输出含用法、参数说明与至少一个示例；`interpret` 与 `explain` 的用途清楚区分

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
