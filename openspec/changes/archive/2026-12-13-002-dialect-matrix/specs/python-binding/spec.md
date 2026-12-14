# Spec Delta

## Purpose

实验档开关取消后，「未开启实验档」不再是输入错误。

## MODIFIED Requirements

### Requirement: 异常分类

非法输入（方言未登记、上限非法、过滤参数非法）SHALL 抛出输入错误；策略非法 SHALL 抛出策略错误；引擎内部异常 SHALL 抛出引擎错误。三类异常均为常规异常的子类，SHALL NOT 以绕过常规异常捕获的形态抛出，也 SHALL NOT 在消息中暴露内部堆栈。

#### Scenario: 未登记方言抛输入错误

- **GIVEN** 以方言 `db2` 构造引擎
- **WHEN** 执行构造
- **THEN** 抛出输入错误，可被常规的「捕获异常」语句捕获

#### Scenario: 实验档未开启抛输入错误

- **GIVEN** 以方言 `oracle` 构造引擎且未声明允许实验档
- **WHEN** 执行构造
- **THEN** 抛出输入错误，说明该方言属于实验档

#### Scenario: 任一方言不加开关即可构造

- **GIVEN** 以方言 `oracle` 构造引擎，未声明允许实验档
- **WHEN** 执行构造
- **THEN** 构造成功，不抛异常

#### Scenario: 非法策略抛策略错误

- **GIVEN** 保留前缀清单含空串
- **WHEN** 构造策略
- **THEN** 抛出策略错误

#### Scenario: 判定不抛异常

- **GIVEN** 任意输入（含语法错误、超长、超深）
- **WHEN** 调用 check
- **THEN** 不抛异常，结果经返回对象的 verdict 与 findings 表达
