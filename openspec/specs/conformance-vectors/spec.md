# conformance-vectors Specification

## Purpose

契约先行与一致性向量：全部对外契约以 Rust 类型为准，各语言的类型声明由它生成；一份共享的向量集，每个入口都要跑，输出逐字节一致。这是「七个语言入口说的是同一件事」的唯一保证。

## Requirements

### Requirement: 契约以 Rust 类型为准，类型声明由它生成

全部对外结果类型 SHALL 由 Rust 类型生成 JSON Schema；Python、TypeScript、Java、Go 的类型声明 SHALL 由这份 Schema 生成；生成器与生成结果 SHALL 入库，生成结果 SHALL NOT 被手改。

#### Scenario: 重新生成结果一致

- **GIVEN** 入库的生成器与 Rust 类型
- **WHEN** 重新生成四种语言的类型声明
- **THEN** 与已入库的声明逐字节相同

### Requirement: 字段名就是 JSON 字段名

各语言入口 SHALL NOT 对字段名做命名转换；JSON 里的字段名在所有语言里相同。

#### Scenario: 四种语言字段名一致

- **WHEN** 在 Python、TypeScript、Java、Go 的类型声明里找判定报告的语句计数字段
- **THEN** 四处都叫 `statement_count`

### Requirement: 向量集覆盖每份契约

一致性向量 SHALL 覆盖每一份对外契约的每条规则的至少一个场景；向量 SHALL 由内核生成并入库，重新生成 SHALL 逐字节相同。

#### Scenario: 覆盖检查

- **WHEN** 对照全部契约的规则清单检查向量集
- **THEN** 每条规则至少被一条向量覆盖，缺一条使门禁失败

### Requirement: 规范序列化只有一份实现

规范 JSON 文本 SHALL 由内核产出，各入口 SHALL 原样透传这份文本；约定是：键按契约里的顺序、UTF-8、紧凑分隔符、不转义非 ASCII 字符，字符串只转义必须转义的字符（双引号、反斜杠、小于 0x20 的控制字符）。契约里 SHALL NOT 出现浮点数字段：数值字段 SHALL 是整数且绝对值不超过 2^53−1，带小数的值 SHALL 用十进制字符串。入口把结果解析成本地对象后，读到的值 SHALL 与向量期望相等；重新序列化的文本 SHALL NOT 作为比较对象。

#### Scenario: 十个入口的文本逐字节相同

- **GIVEN** 一条结果里含中文、双引号、制表符与非 ASCII 字符
- **WHEN** 在十个入口取出输出的 JSON 文本
- **THEN** 十份文本逐字节相同

#### Scenario: 契约里没有浮点数

- **WHEN** 检查全部契约的 JSON Schema
- **THEN** 没有小数类型的字段；整数类型的字段都标了不超过 2^53−1 的上限

#### Scenario: 本地对象取值一致

- **GIVEN** 向量期望的输出里含整数字段与中文字符串
- **WHEN** 在各入口把输出解析成本地对象并读取这几个字段
- **THEN** 读到的值与期望相同

### Requirement: 只用 Schema 的一个子集

契约的 JSON Schema SHALL 只出现 object、string、integer、boolean、array、enum、`$ref` 与 required；SHALL NOT 出现 oneOf、anyOf、allOf。类型声明生成器只需要认这个子集。

#### Scenario: Schema 没有组合关键字

- **WHEN** 扫描全部契约的 Schema
- **THEN** 没有 oneOf、anyOf、allOf

### Requirement: 所有入口逐字节一致

Rust 库、C 接口、Python、Node、WASM、JVM、Go、命令行、MCP 服务、HTTP 边车十个入口 SHALL 各自跑完整份向量集，输出 SHALL 与期望逐字节一致。

#### Scenario: 十个入口回放

- **WHEN** 在十个入口上回放向量集
- **THEN** 每个入口的每条输出都与向量里的期望逐字节相同

#### Scenario: 任一入口不过就拦下发布

- **GIVEN** 某个入口的一条输出与期望不一致
- **WHEN** 运行发布前门禁
- **THEN** 门禁失败并指出入口名与向量编号
