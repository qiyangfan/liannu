# Spec Delta

## ADDED Requirements

### Requirement: explain 子命令分析外部计划

`liannu explain` SHALL 从调用方指定的计划文件读取载荷，并要求显式给出方言与计划格式标识；必要的产品/格式版本与计划来源类别 SHALL 可传入。子命令 SHALL NOT 连接数据库、发出或执行 SQL。

#### Scenario: 分析 PostgreSQL JSON 计划

- **GIVEN** 方言为 `postgres`、格式为 `postgres-json`，计划文件含一份合法的 JSON 计划
- **WHEN** 执行 `liannu explain`
- **THEN** 输出 `query-plan-analysis/1` 报告，输入 SQL 不要求由连弩执行

#### Scenario: 格式参数缺失

- **GIVEN** 未给 `--dialect` 或 `--plan-format`
- **WHEN** 执行 `liannu explain`
- **THEN** 退出码为 2，标准输出为空，标准错误给出英文用法说明

#### Scenario: 计划文件不可读

- **GIVEN** 计划文件不存在或无法读取
- **WHEN** 执行 `liannu explain`
- **THEN** 退出码为 2，标准错误给出英文输入错误，不输出伪造的 PASS 报告

### Requirement: explain 结果与状态退出码

`liannu explain --format json` SHALL 输出规范计划报告；退出码 SHALL 为 0（PASS）、1（BLOCKED）或 2（用法/输入错误），BLOCKED SHALL 表示需要复核而不是安全策略拦截。

#### Scenario: 风险计划返回复核状态

- **GIVEN** 合法计划中有明确的全表扫描节点
- **WHEN** 执行 `liannu explain --format json`
- **THEN** 输出含 `PLAN.001` 与 `status=BLOCKED`，退出码为 1

#### Scenario: 有效且无发现的计划

- **GIVEN** 合法计划未触发计划发现
- **WHEN** 执行 `liannu explain --format json`
- **THEN** 输出 `status=PASS`，退出码为 0

### Requirement: interpret 子命令承接语义解释

原 `liannu explain` 语义报告 SHALL 迁移到 `liannu interpret`；主版本 SHALL NOT 保留旧子命令作为语义别名。

#### Scenario: 解释 SQL 判定结果

- **GIVEN** 一条 SQL、方言与可选策略/目录
- **WHEN** 执行 `liannu interpret`
- **THEN** 输出 `interpretation/1`，包含原有语义解释内容

#### Scenario: 旧语义调用不兼容

- **GIVEN** 脚本把 SQL 直接传给 `liannu explain`
- **WHEN** 在新主版本运行
- **THEN** 按计划输入参数校验失败，迁移目标为 `liannu interpret`
