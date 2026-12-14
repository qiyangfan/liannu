# custom-rules Specification

## Purpose

自定义规则：用一份数据文件写自己的规范，不用脚本。匹配器只有八种叶子加与、或、非，加载时就校验，求值一定是线性的；最高到严重级，不能产出拦截级问题。

## Requirements

### Requirement: 自定义规则是数据

自定义规则 SHALL 是一份可序列化的文档：命名空间、若干条规则；每条规则含编号、说明、匹配条件与结果（级别、英文消息模板、建议）。自定义规则 SHALL NOT 含任何可执行内容。

#### Scenario: 一条自定义规则生效

- **GIVEN** 自定义规则「表名匹配 `payment_*`、语句是查询、没有行数限制 → 警告」，输入 `SELECT * FROM payment_log`
- **WHEN** 审核
- **THEN** 产生该自定义规则的警告，params 含表名 payment_log

### Requirement: 匹配器只有八种叶子与三种组合

匹配条件 SHALL 只由八种叶子（语句种类、表名、函数名、列名、子句有无、结构有无、指标比较、方言）经「与、或、非」三种组合而成；嵌套深度不超过 8，叶子数不超过 64。

#### Scenario: 组合条件

- **GIVEN** 自定义规则「表名匹配 `order*` 且（有星号或有子查询）→ 提示」，输入 `SELECT * FROM orders` 与 `SELECT id FROM users`
- **WHEN** 审核
- **THEN** 前者命中，后者不命中

#### Scenario: 超过深度上限被拒

- **GIVEN** 一条嵌套了 10 层「非」的自定义规则
- **WHEN** 加载
- **THEN** 返回策略错误并指明深度超过上限，不加载这份文件

### Requirement: 加载即校验

自定义规则 SHALL 在加载时校验：未知字段、未知匹配器名、未知指标名、不合法的级别、消息模板里用了匹配器没有绑定的变量、命名空间与内置前缀重名——任何一项命中 SHALL 返回策略错误并指明位置。

#### Scenario: 模板变量没有绑定

- **GIVEN** 规则的消息模板用了 `{column}`，匹配条件里没有列名匹配器
- **WHEN** 加载
- **THEN** 返回策略错误并指明变量 column 没有绑定

#### Scenario: 与内置前缀重名

- **GIVEN** 命名空间为 `PERF`
- **WHEN** 加载
- **THEN** 返回策略错误并指明与内置规则包前缀重名

### Requirement: 最高到严重级

自定义规则的级别 SHALL 只取严重、警告、提示；声明拦截级的规则 SHALL 在加载时被拒。

#### Scenario: 声明拦截级被拒

- **GIVEN** 一条级别为拦截的自定义规则
- **WHEN** 加载
- **THEN** 返回策略错误

### Requirement: 求值是线性的

自定义规则的求值 SHALL 只查结构索引，SHALL 不遍历语法树；自定义规则 SHALL NOT 影响内置规则的结果。

#### Scenario: 自定义规则与内置规则互不影响

- **GIVEN** 同一输入，一次加载十条自定义规则、一次不加载
- **WHEN** 审核
- **THEN** 两次的内置规则命中结果相同

### Requirement: 自定义规则进输出

自定义规则的问题项 SHALL 出现在审核结果里，带自己的编号；SHALL 出现在 SARIF 输出的规则清单里；SHALL NOT 出现在判定报告里。

#### Scenario: 出现在审核结果与 SARIF 里

- **GIVEN** 一条会命中的自定义规则
- **WHEN** 以 SARIF 格式审核
- **THEN** 输出的规则清单含该编号，结果里有该问题项

### Requirement: 自定义规则可以导出与复述

引擎 SHALL 能把生效的自定义规则原样导出；导出内容重新加载后得到的规则 SHALL 与原来逐字节相同。

#### Scenario: 导出再加载

- **GIVEN** 一份合法的自定义规则文件
- **WHEN** 加载、导出、再加载
- **THEN** 两次加载得到的规则序列化后逐字节相同
