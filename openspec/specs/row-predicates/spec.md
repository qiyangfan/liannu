# row-predicates Specification

## Purpose

行级谓词：策略里声明「哪些行的数据可以看」。它是一棵带类型的表达式树，不是 SQL 字符串——策略文件里不可能藏进一段 SQL，值也不会出现在产物文本里。

## Requirements

### Requirement: 谓词的结构

行级谓词 SHALL 是一棵表达式树，节点为：比较（列、运算符、值）、属于（列、值列表）、为空（列）、与、或、非。运算符 SHALL 取 =、≠、<、≤、>、≥、LIKE 之一；与、或 SHALL 至少含一个子谓词。

#### Scenario: 结构合法的策略构造成功

- **GIVEN** 策略含行级规则「表 goods：create_by 等于主体属性 user」
- **WHEN** 构造策略
- **THEN** 构造成功，可用于放行

#### Scenario: 空的与被拒

- **GIVEN** 策略里有一个不含任何子谓词的「与」节点
- **WHEN** 构造策略
- **THEN** 返回策略错误并指明出错的位置，不产出可用的策略对象

### Requirement: 结构上限

谓词的节点数超过 128、嵌套层数超过 8、属于列表为空或超过 1000 个值时，策略构造 SHALL 失败并报告策略错误（节点上限 128 为 ADR-0034 口径；本条随 2026-12-19 勘误轮由 64 收敛）。

#### Scenario: 超过节点上限被拒

- **GIVEN** 一个含 129 个比较节点的谓词
- **WHEN** 构造策略
- **THEN** 返回策略错误，指明节点数超过上限

#### Scenario: 空的属于列表被拒

- **GIVEN** 一个「属于」节点不含任何值
- **WHEN** 构造策略
- **THEN** 返回策略错误

### Requirement: 列名必须是合法标识符

谓词里的列名 SHALL 是单个合法标识符；含空白、引号、分号、运算符或注释起始的列名 SHALL 使策略构造失败。

#### Scenario: 夹带 SQL 的列名被拒

- **GIVEN** 列名为 `create_by = 1 OR 1` 或 `a;b`
- **WHEN** 构造策略
- **THEN** 返回策略错误，不产出可用的策略对象

### Requirement: 值是带类型的

值 SHALL 是常量（整数、小数、字符串、布尔、空）或主体属性引用，类型在策略构造时确定。小数 SHALL 以带引号的十进制文本表示并带 `decimal` 类型标记，SHALL NOT 以 JSON 数字表示。

#### Scenario: 四种常量

- **GIVEN** 四条行级规则，分别以整数 7、字符串 `east`、布尔真、空值作为比较值
- **WHEN** 构造策略
- **THEN** 四条都构造成功，值的类型分别为整数、字符串、布尔、空

#### Scenario: 小数按原文保留

- **GIVEN** 行级规则「goods：price 大于 9.90」
- **WHEN** 构造策略并序列化
- **THEN** 值是文本 `"9.90"`、类型标记为 `decimal`，末尾的 0 没有丢

### Requirement: 主体属性在放行时绑定

谓词引用主体属性时，放行调用 SHALL 携带主体属性及其取值；缺失属性或类型不符 SHALL 返回输入错误，SHALL NOT 产出任何 SQL。

#### Scenario: 缺属性被拒

- **GIVEN** 规则引用主体属性 tenant，放行时没有给出 tenant
- **WHEN** 请求放行
- **THEN** 返回输入错误并指明缺少的属性名，不产出 SQL 文本

#### Scenario: 类型不符被拒

- **GIVEN** 规则声明 tenant 为整数，放行时给出的 tenant 是字符串 `seven`
- **WHEN** 请求放行
- **THEN** 返回输入错误并指明属性名与期望类型

### Requirement: 值永远走绑定参数

产物 SQL 里 SHALL 只有参数名（从 `ds_0` 起按出现顺序编号），SHALL NOT 含任何值的字面形式；值 SHALL 放在产物的参数清单里。

#### Scenario: 产物文本里没有值

- **GIVEN** 行级规则「goods：create_by 等于主体属性 user」，主体属性 user 为 7，输入 `SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 产物的 SQL 含 `create_by = :ds_0` 且不含 `7`，参数清单含一项（名 `ds_0`、类型整数、值 7）

#### Scenario: 属于列表逐个参数化

- **GIVEN** 行级规则「goods：dept_id 属于三个值 1、2、3」，输入 `SELECT * FROM goods`
- **WHEN** 请求放行
- **THEN** 产物的 SQL 含 `dept_id IN (:ds_0, :ds_1, :ds_2)`，参数清单依次为 `ds_0`、`ds_1`、`ds_2`

### Requirement: 渲染确定

同一棵谓词树 SHALL 永远渲染成同一段文本；括号按优先级补全，引擎 SHALL NOT 化简谓词。

#### Scenario: 或与非的括号

- **GIVEN** 谓词「非（a = 1 或 b = 2）与 c = 3」
- **WHEN** 渲染两次
- **THEN** 两次都得到 `NOT (a = 1 OR b = 2) AND c = 3` 形态的文本，逐字节相同
