# policy-testing Specification

## Purpose

策略单测：授权策略是代码，改一行就可能让某个租户看到别人的数据。`liannu policy test` 让策略作者像写单元测试一样，把自己的策略用一张表回归一遍。

## Requirements

### Requirement: 用例文件的格式

用例 SHALL 含名字、方言、SQL，可选主体属性、目录与期望；期望 SHALL 是三种之一：拦截（带问题码，可带原因）、错误（带问题码）、可执行（可断言产物包含的文本、参数名清单、取数上限、超时毫秒数）。

#### Scenario: 三种期望各一例

- **GIVEN** 一份含三条用例的文件，期望分别为拦截、错误、可执行
- **WHEN** 执行 `liannu policy test`
- **THEN** 三条都被执行并各自与期望比较

#### Scenario: 格式不对被拒

- **GIVEN** 一条既没有 SQL 也没有期望的用例
- **WHEN** 执行 `liannu policy test`
- **THEN** 退出码为 2，标准输出指明用例文件与出错字段，不执行任何用例

### Requirement: 逐条比较并报告差异

每条用例 SHALL 构造生效策略、判定或放行、与期望比较；不一致时 SHALL 报告用例名、期望与实际。

#### Scenario: 失败用例被点名

- **GIVEN** 一条期望拦截（code=RESERVED_TABLE）的用例，实际放行
- **WHEN** 执行 `liannu policy test`
- **THEN** 退出码为 1，输出含该用例名、期望的 code 与实际的 verdict

### Requirement: 可执行用例的断言

期望为可执行的用例，SHALL 能断言产物 SQL 包含若干文本片段、参数名清单、取数上限与超时毫秒数。

#### Scenario: 断言注入的条件

- **GIVEN** 行级规则「goods：create_by 等于主体属性 user」，用例期望可执行且产物包含 `create_by = :ds_0`、参数名为 `ds_0`
- **WHEN** 执行 `liannu policy test`
- **THEN** 该用例通过

#### Scenario: 断言取数上限

- **GIVEN** 行数上限 500，用例期望可执行且取数上限为 500
- **WHEN** 执行 `liannu policy test`
- **THEN** 该用例通过

### Requirement: 退出码

`liannu policy test` 的退出码 SHALL 为：0 全部通过；1 有用例失败；2 用法错误（目录或文件读不到、格式不对）。

#### Scenario: 全部通过

- **GIVEN** 一份全部符合期望的用例文件
- **WHEN** 执行 `liannu policy test`
- **THEN** 退出码为 0，输出含通过的用例数

#### Scenario: 文件读不到

- **GIVEN** 指定的目录不存在
- **WHEN** 执行 `liannu policy test`
- **THEN** 退出码为 2，标准错误为英文说明

### Requirement: 输出确定

同一份用例与策略，重复执行 `liannu policy test` 的输出 SHALL 逐字节相同（用例按文件名与出现顺序排列），SHALL NOT 含耗时等随调用变化的字段。

#### Scenario: 重复执行一致

- **GIVEN** 同一份用例目录
- **WHEN** 连续执行两次
- **THEN** 两次输出逐字节相同
