# rule-framework Specification

## Purpose

规则框架：216 条内置规则怎么注册、怎么拿到输入、怎么被启停与调级、产出的问题项长什么样。两条铁律：全部规则共用一份结构索引（输入只解析一次）；审核结果永远不改变安全判定的结论。

## Requirements

### Requirement: 规则清单是权威来源

内置规则 SHALL 恰为 217 条（七个规则包），编号唯一；PERF 包 SHALL 有 39 个输出编号。规则清单与 `liannu rules` 导出 SHALL 逐条一致。PERF 旧规划编号与已发布注册表编号的交叉表 SHALL 作为规则清单迁移说明维护；不得改变已发布 `.001`–`.004` 的注册表含义。

#### Scenario: 导出与清单一致

- **WHEN** 执行 `liannu rules --json` 并与现行规则清单逐条比对
- **THEN** 条数为 217，编号、规则包、默认级别、依赖、修正类别与说明一致，PERF 输出编号为 39 个

### Requirement: 规则的元数据

每条规则 SHALL 有编号、规则包、默认级别、目录依赖、列完整性依赖、索引完整性依赖、修正类别与说明；缺少的依赖 SHALL 在 `skipped_rules` 中用稳定原因值逐条列出。未声明目录依赖的规则 SHALL 不因目录缺失而跳过。

#### Scenario: 元数据齐全

- **WHEN** 检查任意一条规则的元数据
- **THEN** 编号、规则包、默认级别、依赖、修正类别与说明非空；依赖输入缺位时有稳定的 skipped 原因

#### Scenario: PERF 索引依赖出现在规则清单

- **GIVEN** 检查 PERF.023 的导出元数据
- **WHEN** 查看 `liannu rules --json`
- **THEN** 结果声明目录与完整索引依赖，缺少该输入时审核结果能列出对应 skipped 原因

### Requirement: 一次解析、一份结构索引

全部内置规则与自定义规则 SHALL 共用同一份结构索引；规则 SHALL NOT 各自遍历语法树；一次审核里输入 SHALL 只被解析一次。

#### Scenario: 解析次数

- **GIVEN** 任意输入与全部规则包
- **WHEN** 审核
- **THEN** 语法树只构建一次，结构索引只构建一次（以计数探针验证）

### Requirement: 规则之间互不影响

关闭任意一组规则或自定义规则 SHALL NOT 改变其余规则的命中结果。

#### Scenario: 关掉风格包

- **GIVEN** 输入 `SELECT * FROM t`
- **WHEN** 分别以「全部规则包」与「关掉风格包」审核
- **THEN** 两次的性能包与建表规范包的命中结果相同

### Requirement: 级别三档加停用，审核结果不改变安全结论

审核问题项的级别 SHALL 只取严重、警告、提示三种之一；审核问题项 SHALL 只出现在审核结果里，SHALL NOT 出现在判定报告里，SHALL NOT 改变 verdict。

#### Scenario: 严重级审核问题不影响判定

- **GIVEN** 目录里 schema `public` 标为完整且没有表 `odrs`，输入 `SELECT id FROM odrs`
- **WHEN** 判定，并审核
- **THEN** 判定的 verdict=PASS 且问题清单为空；审核结果含 code=SEM.001、级别=严重

### Requirement: 按包、按条启停与调级

策略 SHALL 能按规则包整体启停，SHALL 能按编号停用单条规则或调整它的级别，SHALL 能按方言覆盖以上设置。

#### Scenario: 停用单条规则

- **GIVEN** 策略停用 PERF.003，输入 `SELECT * FROM t`
- **WHEN** 审核
- **THEN** 不产生 PERF.003，其余规则照常

#### Scenario: 调级

- **GIVEN** 策略把 DDL.003 调成警告，输入 `CREATE TABLE t (id INT PRIMARY KEY COMMENT '主键', name VARCHAR(50))`
- **WHEN** 审核
- **THEN** 产生 DDL.003，级别为警告，位置指向 `name`

#### Scenario: 按方言覆盖

- **GIVEN** 策略对 `mysql` 停用 DDL.020，输入 `CREATE TABLE t (id SERIAL PRIMARY KEY)`
- **WHEN** 以方言 `postgres` 与 `mysql` 分别审核
- **THEN** 前者产生 DDL.020，后者不产生

### Requirement: 阈值在策略

性能规则的阈值 SHALL 从审核选项的强类型阈值枚举读取，枚举的序列化名称对应规则编号；缺省时 SHALL 使用对应规则清单中的整数默认值。反序列化 SHALL 拒绝未知阈值键与负值；审核选项只影响审核项，不影响判定报告。

#### Scenario: 改阈值

- **GIVEN** 输入含 150 个整数字面量的 IN 列表，PERF.005 默认阈值为 100
- **WHEN** 分别用默认值与 PERF.005 阈值 200 审核
- **THEN** 默认值产生 PERF.005，阈值 200 时不产生

#### Scenario: 审核阈值不影响安全报告

- **GIVEN** 同一 SQL 与策略，分别以 PERF.010 默认阈值和覆盖阈值审核
- **WHEN** 执行分析
- **THEN** advisories 按阈值变化，`report.verdict` 与 `report.findings` 保持不变

### Requirement: 迁移安全包默认停用

未声明迁移文件范围时，迁移安全包 SHALL 不参与审核；声明后 SHALL 参与。

#### Scenario: 普通审核不跑迁移安全包

- **GIVEN** 未声明迁移文件范围，输入 `DROP TABLE orders`
- **WHEN** 审核
- **THEN** 不产生 MIG.001

### Requirement: 审核问题项的结构与顺序

审核问题项 SHALL 含规则编号、级别、英文 message、语句序号、params、可选位置与 suggestion。新增位置字段 SHALL 使用已有起止位置语义；取不到可信范围时省略。顺序 SHALL 先按语句序号、再按规则编号、最后按位置。

#### Scenario: 性能告警带可信位置

- **GIVEN** 输入 `SELECT * FROM users`
- **WHEN** 审核
- **THEN** PERF.001 含指向星号的可选位置、观测事实与复核建议；取不到可信位置时不输出伪造位置

#### Scenario: 顺序确定

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders WHERE amount>10 ORDER BY 1`
- **WHEN** 审核两次
- **THEN** 问题项按语句序号、规则编号与位置排序，重复输出逐字节相同

### Requirement: 解析不了的语句不中断审核

某条语句解析失败时，SHALL 给出 code=PARSE_ERROR 的错误级问题项并继续审核其余语句。

#### Scenario: 一条解析失败、其余照常

- **GIVEN** 输入 `SELECT FROM WHERE; SELECT * FROM t;`
- **WHEN** 审核
- **THEN** 产出一条 PARSE_ERROR（指向第一条语句）与第二条语句的审核问题项

### Requirement: 审核不产生 IO

审核 SHALL NOT 访问网络、文件系统、环境变量、时钟、随机数或进程。

#### Scenario: 无 IO 接口引用

- **GIVEN** `rules/`、`packs/`、`content/`、`fix/`、`sarif/` 模块全部源码
- **WHEN** 执行 001 约定的静态检查
- **THEN** 不出现对文件、网络、环境变量、时钟、进程接口的引用

### Requirement: 审核是线性时间

审核耗时 SHALL 与输入规模成正比：规模 4 倍的输入，耗时不超过 5 倍。

#### Scenario: 规模翻四倍

- **GIVEN** 一条含 100 个选择项的查询，与把它重复成 400 个选择项的查询
- **WHEN** 开启全部规则包分别审核
- **THEN** 后者耗时不超过前者的 5 倍

### Requirement: 缺输入的规则逐条列明

依赖的输入缺位时（没有目录、目录里没有角色标签），对应的规则 SHALL 不判，结果里 SHALL 有 `skipped_rules` 清单逐条列明规则编号与缺的输入；SHALL NOT 静默跳过。方言依赖按「按方言覆盖」的约定处理，不进这份清单。

#### Scenario: 没有目录时列明没判的规则

- **GIVEN** 不提供目录，输入 `SELECT id FROM odrs`
- **WHEN** 审核并开启语义包
- **THEN** `skipped_rules` 含 SEM.001 与缺的输入「目录」，问题项里没有 SEM.001

### Requirement: 修正类别有门槛

修正类别为「安全」的规则 SHALL 在 `rules.md` 第 9 节登记「改写前后逐行等价」的依据；构建时核对，标了安全而没有登记的规则 SHALL 使构建失败。不安全类修正 SHALL 只在显式要求时应用。

#### Scenario: 缺依据的安全修正使构建失败

- **WHEN** 把一条「不安全」规则的修正类别临时改成「安全」而不登记依据，重新构建
- **THEN** 构建失败，错误指出规则编号

### Requirement: 级别词表在四处一一对应

严重、警告、提示 SHALL 在四处有固定映射：`--fail-on` 的 error、warning、hint；SARIF 的 error、warning、note；GitHub Actions 工作流命令的 `::error`、`::warning`、`::notice`；自定义规则文件里的 error、warning、hint。映射表 SHALL 由同一份规则元数据生成。

#### Scenario: 四处映射一致

- **WHEN** 对一条警告级问题项分别以 JSON、SARIF、工作流命令输出，并用 `--fail-on warning` 审核
- **THEN** 三种输出里的级别词分别是 warning、warning、`::warning`，退出码为 1

### Requirement: 问题项按位置逐条产出

同一条规则在同一语句的多个位置命中时，SHALL 每个位置各产出一条问题项；同一位置的同一条规则 SHALL NOT 重复产出。

#### Scenario: 两处运算符缺空格

- **GIVEN** 输入 `SELECT id,name FROM orders WHERE amount>10 AND qty>5`
- **WHEN** 审核
- **THEN** 产生 STY.005 一处与 STY.009 两处，位置分别指向 `amount>10` 与 `qty>5`
