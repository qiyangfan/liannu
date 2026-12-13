# autofix Specification

## Purpose

自动修正：能修的规则给出「原文本里的起止偏移加替换文本」。修正分两类——安全的只改外观、可证明不改变执行结果；不安全的会改变执行结果，要显式加参数才应用。修完必须重新解析、重新审核，不合格就回滚。

## Requirements

### Requirement: 修正是改动区间

可修正的规则 SHALL 把修正表达为原文本里的起止偏移与替换文本；SHALL NOT 直接修改任何文件内容。

#### Scenario: 产出改动区间

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders`
- **WHEN** 审核并产出修正
- **THEN** 得到一个改动区间，起止偏移对应 `COUNT(1)`，替换文本为 `COUNT(*)`

### Requirement: 默认只应用安全修正

只带 `--fix` 时 SHALL 只应用安全类修正；不安全类修正 SHALL 出现在报告里并标明「需要 `--unsafe`」，SHALL NOT 被应用。

#### Scenario: 安全修正被应用

- **GIVEN** 输入 `SELECT COUNT(1) FROM orders`
- **WHEN** `--fix` 之后重新审核
- **THEN** 输出为 `SELECT COUNT(*) FROM orders`，不再有 STY.013

#### Scenario: 不安全修正默认不动

- **GIVEN** 方言为 `postgres`，输入 `SELECT DISTINCT a FROM t ORDER BY b`
- **WHEN** 分别以 `--fix` 与 `--fix --unsafe` 执行
- **THEN** 前者输出与输入相同（并报告 SEM.005 不可自动应用）；后者去掉了排序项 `b`

### Requirement: 应用之后必须复检

应用修正后，引擎 SHALL 重新解析并重新审核：被修正的规则 SHALL 不再命中；出现新的严重级问题、或解析失败时，SHALL 回滚该语句的全部修正并报告原因。

#### Scenario: 复检发现新问题就回滚

- **GIVEN** 一条语句，它的安全修正应用后会让另一条严重级规则命中
- **WHEN** `--fix`
- **THEN** 这条语句保持原样，报告说明回滚原因

### Requirement: 重叠的改动区间整组放弃

同一语句内的改动区间有重叠时，SHALL 放弃该语句的全部修正并报告，SHALL NOT 应用其中一部分。

#### Scenario: 重叠被放弃

- **GIVEN** 一条语句被两条规则各自给出修正，且两个区间有重叠
- **WHEN** `--fix`
- **THEN** 这条语句保持原样，报告指出重叠的规则编号

### Requirement: 不加参数不改文件

不带 `--fix` 时 SHALL NOT 修改任何文件；带 `--fix` 时 SHALL 只改写内容发生变化的文件；`--fix-dry-run` SHALL 只输出改动差异。

#### Scenario: 试运行不改文件

- **GIVEN** 一个内容为 `SELECT COUNT(1) FROM orders` 的文件
- **WHEN** 执行 `--fix-dry-run`
- **THEN** 标准输出含改动差异，文件内容不变

### Requirement: 修正一次到位

对已经修正过的输出再执行修正，SHALL 不再产生任何改动。

#### Scenario: 修两次等于修一次

- **GIVEN** 任意输入
- **WHEN** `--fix` 两次并比较后一次的输出与前一次
- **THEN** 逐字节相同

### Requirement: 修正不改变安全结论

修正前后，判定报告的 verdict 与问题清单 SHALL 相同；修正 SHALL NOT 把一条被拦截的语句改成放行。

#### Scenario: 修正前后判定一致

- **GIVEN** 任意能被安全修正的输入
- **WHEN** 比较修正前后的判定报告
- **THEN** 两份报告逐字节相同
