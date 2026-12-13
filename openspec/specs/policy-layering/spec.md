# policy-layering Specification

## Purpose

策略分层：一份基础策略（团队底线）加若干层覆盖（项目、环境、调用方）。合并规则是「只增不减」——上层只能更严，不能更松；底层可以给某些部分加锁，加了锁的部分上层碰不得。

## Requirements

### Requirement: 清单取并集

基础策略与覆盖层的保留表、禁止函数、允许的 schema 等清单，合并后 SHALL 取并集。

#### Scenario: 两层的保留表都在

- **GIVEN** 基础策略的保留前缀为 `sys_`，覆盖层的保留前缀为 `tmp_`，输入 `SELECT * FROM tmp_cache`
- **WHEN** 以合并后的策略判定
- **THEN** verdict=BLOCKED，code=RESERVED_TABLE

### Requirement: 限额取更小

行数上限、超时、复杂度上限、最大 IN 列表长度，合并后 SHALL 取各层中最小的。

#### Scenario: 上层收紧生效

- **GIVEN** 基础策略的行数上限为 1000，覆盖层的行数上限为 100
- **WHEN** 以合并后的策略放行 `SELECT * FROM orders`（方言为 `postgres`）
- **THEN** 产物的 SQL 以 `LIMIT 100` 结尾

#### Scenario: 上层放宽无效

- **GIVEN** 基础策略的行数上限为 1000，覆盖层的行数上限为 5000
- **WHEN** 以合并后的策略放行 `SELECT * FROM orders`（方言为 `postgres`）
- **THEN** 产物的 SQL 以 `LIMIT 1000` 结尾

### Requirement: 函数模式取更严

函数模式合并后 SHALL 取更严的一种（严格优先于默认）。

#### Scenario: 上层开启严格模式

- **GIVEN** 基础策略为默认函数模式，覆盖层为严格模式，方言为 `postgres`，输入 `SELECT random()`
- **WHEN** 以合并后的策略判定
- **THEN** verdict=BLOCKED，code=FORBIDDEN_FUNC

### Requirement: 行级与列级规则取并集且相互是与

行级规则与列级规则合并后 SHALL 取并集；同一张表命中多条行级规则时，各条条件 SHALL 相与。

#### Scenario: 同一张表的两条规则相与

- **GIVEN** 基础策略的行级规则「orders：tenant_id 等于主体属性 tenant」，覆盖层的行级规则「orders：status 不等于 'draft'」，主体属性 tenant 为 7，输入 `SELECT * FROM orders`
- **WHEN** 以合并后的策略放行
- **THEN** 产物的 WHERE 含两个条件，以 AND 相连

### Requirement: 加锁的部分不能被上层放宽

基础策略可以把若干部分标为加锁；覆盖层试图改动加锁的部分时，生效策略的构造 SHALL 失败并报告策略错误。

#### Scenario: 放宽加锁的限额被拒

- **GIVEN** 基础策略把限额部分加锁且行数上限为 1000，覆盖层的行数上限为 5000
- **WHEN** 构造生效策略
- **THEN** 返回策略错误并指明是哪一部分被加锁，不产出可用的策略对象

#### Scenario: 未加锁时上层收紧可用

- **GIVEN** 基础策略的行数上限为 1000 且未加锁，覆盖层的行数上限为 100
- **WHEN** 构造生效策略
- **THEN** 构造成功

### Requirement: 合并与顺序无关

多份覆盖层按「只增不减」合并，结果 SHALL 与覆盖层的先后次序无关，逐字节相同。

#### Scenario: 交换次序结果不变

- **GIVEN** 两份覆盖层，一份收紧行数上限、一份追加保留前缀
- **WHEN** 以两种次序分别与基础策略合并并序列化
- **THEN** 两种次序的生效策略逐字节相同

### Requirement: 生效策略带摘要

合并后的生效策略 SHALL 有确定的摘要（BLAKE3）；同样的输入层 SHALL 得到同样的摘要，摘要进执行计划的 policy_digest。

#### Scenario: 摘要稳定

- **GIVEN** 同一份基础策略与同一组覆盖层
- **WHEN** 合并两次并取摘要
- **THEN** 两次的摘要相同；换一份不同的覆盖层，摘要不同
