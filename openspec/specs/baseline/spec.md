# baseline Specification

## Purpose

基线与豁免：老项目接入时几百条存量问题不可能一次改完。基线保证「不再新增」；内联豁免让单条语句可以点名跳过某几条审核规则。两者都管不了拦截级问题——安全规则不能被注释或基线绕过。

## Requirements

### Requirement: 内联豁免只对审核问题有效

紧跟在语句最后一个词之后、同一行的注释 `-- liannu:ignore <编号,编号>`（有分号时写在分号之后）SHALL 让该语句上列出的审核规则不再报出；写在语句前面的独占一行注释不属于这条语句；拦截级问题项 SHALL NOT 被豁免。

#### Scenario: 豁免生效

- **GIVEN** 输入 `SELECT * FROM t -- liannu:ignore PERF.003`
- **WHEN** 审核
- **THEN** 不产生 PERF.003，其余规则照常

#### Scenario: 分号之后的豁免注释

- **GIVEN** 输入 `SELECT * FROM t; -- liannu:ignore PERF.003`
- **WHEN** 审核
- **THEN** 不产生 PERF.003

#### Scenario: 写在前一行的注释不算豁免

- **GIVEN** 两行输入，第一行是 `-- liannu:ignore PERF.003`，第二行是 `SELECT * FROM t`
- **WHEN** 审核
- **THEN** 产生 PERF.003

#### Scenario: 拦截级不能被豁免

- **GIVEN** 方言为 `postgres`，输入 `SELECT pg_sleep(1) -- liannu:ignore FORBIDDEN_FUNC`
- **WHEN** 判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

#### Scenario: 豁免了没命中的规则要提示

- **GIVEN** 输入 `SELECT id FROM t -- liannu:ignore PERF.003`
- **WHEN** 审核
- **THEN** 产生一条提示：豁免的 PERF.003 没有命中

### Requirement: 基线记录已接受的审核问题

基线 SHALL 是一份 JSON 文件，每条记录 SHALL 只含规则编号与语句指纹；带基线审核时，在基线里的问题项 SHALL 只计数、不判失败。

#### Scenario: 基线内的问题不判失败

- **GIVEN** 基线里有一条 PERF.003、指纹为 F 的记录，输入 `SELECT * FROM t`（指纹为 F）
- **WHEN** 带基线审核
- **THEN** 退出码为 0，输出注明一条「已在基线中」

#### Scenario: 基线外的新问题判失败

- **GIVEN** 同上基线，输入 `SELECT * FROM u`（表名不同，指纹不同）
- **WHEN** 带基线审核
- **THEN** 退出码为 1，输出含 PERF.003

### Requirement: 基线不能容纳拦截级问题

基线文件里出现拦截级问题码时，SHALL 视为文件非法并返回用法错误。

#### Scenario: 非法的基线被拒

- **GIVEN** 基线文件里有一条 code 为 FORBIDDEN_FUNC 的记录
- **WHEN** 带基线审核
- **THEN** 退出码为 2，标准错误为英文说明

### Requirement: 基线可以更新与清理

`--update-baseline` SHALL 把当前的审核问题项写进基线；`--prune-baseline` SHALL 删除这次没有再出现的记录；带基线审核时 SHALL 报告「已在基线中但这次没出现」的条数。

#### Scenario: 更新基线

- **GIVEN** 一份空基线与一条会命中 PERF.003 的语句
- **WHEN** `--update-baseline` 后带基线审核
- **THEN** 基线文件含一条记录，审核退出码为 0

#### Scenario: 报告已消失的记录

- **GIVEN** 基线里有一条记录，这次审核的输入不再命中
- **WHEN** 带基线审核
- **THEN** 输出含「已消失 1 条」，并建议清理

### Requirement: 基线内容确定

基线文件的序列化 SHALL 逐字节稳定（按规则编号与指纹排序），SHALL NOT 含时间戳、路径、机器名等随调用变化的字段。

#### Scenario: 基线可复现

- **GIVEN** 同一输入
- **WHEN** 两次 `--update-baseline`
- **THEN** 两份基线文件逐字节相同
