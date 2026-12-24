# mcp-server Specification

## Purpose

MCP 服务（`liannu-mcp`）：让 AI 代理在执行 SQL 之前调用连弩。17 个工具全部只做检查，没有任何一个执行 SQL；服务不依赖数据库驱动。拒绝是正常的工具结果，用法错误才是错误。

## Requirements

### Requirement: 工具清单固定且没有执行类工具

`liannu-mcp` SHALL 提供且仅提供 18 个工具：check_sql、guard_sql、lint_sql、format_sql、interpret_sql、explain_plan、lineage_sql、analyze_sql、workload_analyze、list_dialects、list_rules、get_default_policy、validate_policy、check_mongo、check_es、check_redis、check_milvus、check_memcached；SHALL NOT 提供任何执行请求、执行 SQL、访问文件或访问网络的工具。

#### Scenario: 列出工具

- **WHEN** 客户端发送 `tools/list`
- **THEN** 返回 18 个工具，每个都有 `inputSchema`、`outputSchema` 与英文 `description`；`interpret_sql` 与 `explain_plan` 的用途不同，`check_redis` 与 `check_memcached` 各自只服务自己的模型

### Requirement: 模型检查工具承载共享外壳

check_mongo、check_es、check_redis、check_milvus、check_memcached SHALL 各自只接受对应模型的请求文档与显式来源声明（产品、版本），SHALL NOT 依据负载内容猜测模型；`structuredContent` SHALL 为 `model-envelope/1` 外壳 JSON，`content` SHALL 含一段英文摘要与同一份 JSON 的文本。

#### Scenario: 与命令行输出一致

- **GIVEN** 同一份模型请求文档与来源声明
- **WHEN** 分别调用对应模型工具与同名命令行子命令（如 `check_memcached` 与 `liannu memcached --format json`）
- **THEN** 两份 JSON 逐字节相同

#### Scenario: 拦截是正常的工具结果

- **GIVEN** check_memcached 收到 `["flush_all"]`
- **WHEN** 调用
- **THEN** `isError` 为假，`structuredContent.verdict` 为 BLOCKED

#### Scenario: 跨模型负载不是工具错误

- **GIVEN** check_mongo 收到一份合法 JSON 的 Redis 命令数组
- **WHEN** 调用
- **THEN** `isError` 为假，`structuredContent` 是 verdict=ERROR 的外壳报告并含稳定错误码，不伪装为工具错误或放行

#### Scenario: 非法请求体是工具执行错误

- **GIVEN** check_mongo 收到不能解析为 JSON 的输入
- **WHEN** 调用
- **THEN** `isError` 为真，`content` 为英文说明，不含堆栈，不回显输入原文

### Requirement: 工具返回结构化结果

每个工具 SHALL 在 `structuredContent` 里返回对应的契约 JSON（判定报告、执行计划、审核结果、格式化结果、解释报告、血缘、统一分析结果或清单）；`content` SHALL 含一段英文摘要与同一份 JSON 的文本。

#### Scenario: 判定工具

- **GIVEN** 方言为 `postgres`，SQL 为 `SELECT * FROM t`
- **WHEN** 调用 `check_sql`
- **THEN** `structuredContent` 是合法的判定报告（verdict=PASS），`content` 的文本里含同一份 JSON

#### Scenario: 结果符合声明的输出结构

- **WHEN** 用每个工具声明的 `outputSchema` 校验它返回的 `structuredContent`
- **THEN** 全部通过

### Requirement: 拒绝是正常的工具结果

SQL 被策略拦截时，工具 SHALL 返回 `isError` 为假的结果，`structuredContent` 里是 verdict=BLOCKED 的报告；`guard_sql` 被拒时 SHALL NOT 返回任何 SQL 文本。

#### Scenario: 被拦截的语句

- **GIVEN** 方言为 `postgres`，SQL 为 `DELETE FROM t`
- **WHEN** 调用 `check_sql`
- **THEN** `isError` 为假，`structuredContent.verdict` 为 BLOCKED

### Requirement: 用法错误是工具执行错误

方言未登记、策略或目录名字未登记、参数不合法、被限速时，SHALL 返回 `isError` 为真的结果，`content` 为英文说明，SHALL NOT 含堆栈，SHALL NOT 回显 SQL 文本。

#### Scenario: 方言未登记

- **GIVEN** 方言为 `db2`
- **WHEN** 调用 `check_sql`
- **THEN** `isError` 为真，`content` 是指明方言未登记的英文说明

### Requirement: 参数不能引用文件路径

策略与目录两个参数 SHALL 只接受两种取值：启动时登记过的名字（只由字母、数字、下划线、点、连字符组成，长度 1 到 64），或一段内联的 JSON 对象。其他任何取值 SHALL 按未登记的名字处理；服务 SHALL NOT 根据工具参数打开任何文件。

#### Scenario: 传路径读不到文件

- **GIVEN** 策略参数为 `/etc/hosts`
- **WHEN** 调用 `check_sql`
- **THEN** `isError` 为真（策略名未登记），结果里不含该文件的内容

#### Scenario: 相对路径也读不到文件

- **GIVEN** 策略参数为 `../../etc/hosts` 与 `file:///etc/hosts`
- **WHEN** 分别调用 `check_sql`
- **THEN** 两次都是 `isError` 为真（策略名未登记）

### Requirement: 输入上限与限速

并发与速率超过配置时 SHALL 返回工具执行错误。SQL 入参超过配置的上限（默认 64 KiB）SHALL NOT 当作用法错误：工具 SHALL 返回 `isError` 为假的结果，`structuredContent` 是 verdict=ERROR、code=SQL_TOO_LARGE 的判定报告，与命令行一致。

#### Scenario: 输入超限

- **GIVEN** 一条 65 KiB 的 SQL
- **WHEN** 调用 `check_sql`
- **THEN** `isError` 为假，`structuredContent.verdict` 为 ERROR，问题项的 code 为 SQL_TOO_LARGE

#### Scenario: 并发超限不排队

- **GIVEN** 并发上限为默认的 32
- **WHEN** 已有 32 个工具调用在处理中，又来第 33 个
- **THEN** 第 33 个立即返回 `isError` 为真的结果，`content` 指明被限速，不排队等待

### Requirement: 结果与命令行一致

同一输入、方言、策略与主体属性下，工具 `content` 里的 JSON 文本 SHALL 与同名命令行命令的输出逐字节相同；`structuredContent` 解析出的值 SHALL 与这段文本相等。

#### Scenario: 与命令行一致

- **GIVEN** 同一条 SQL 与策略
- **WHEN** 分别经 `check_sql` 与 `liannu check --json` 执行
- **THEN** 两份 JSON 逐字节相同

### Requirement: 标准输入输出传输下输出干净

以标准输入输出传输运行时，标准输出 SHALL 只有协议消息；日志 SHALL 只写标准错误；默认 SHALL NOT 记录 SQL 文本。

#### Scenario: 标准输出只有协议消息

- **WHEN** 以标准输入输出传输完成一次工具调用并检查标准输出的每一行
- **THEN** 每一行都是合法的协议消息，日志全部在标准错误

### Requirement: HTTP 传输下默认只绑定本机

以 Streamable HTTP 传输运行时，服务 SHALL 校验 `Origin` 请求头：带了而对不上的 SHALL 返回 403；不带 `Origin` 的请求 SHALL 照常处理。默认 SHALL 只绑定 127.0.0.1；绑定对外地址必须显式给出参数。SHALL 按协议 2026-07-28 版工作：没有会话，不应答 `Mcp-Session-Id`。

#### Scenario: 来源头不对被拒

- **GIVEN** 以 HTTP 传输运行，只允许来源 `https://agent.example`
- **WHEN** 发送一个 `Origin` 为 `https://evil.example` 的请求
- **THEN** 请求被拒绝，状态码 403

#### Scenario: 不带来源头的客户端照常工作

- **GIVEN** 以 HTTP 传输运行
- **WHEN** 发送一个不带 `Origin` 请求头的合法请求
- **THEN** 得到正常的结果

#### Scenario: 没有会话

- **WHEN** 发送一个带 `Mcp-Session-Id` 请求头的请求
- **THEN** 服务忽略它，应答里没有 `Mcp-Session-Id`

#### Scenario: 默认只绑定本机

- **GIVEN** 以 HTTP 传输运行且没有指定绑定地址
- **THEN** 服务只监听 127.0.0.1

### Requirement: 服务不依赖数据库驱动

`liannu-mcp` 的依赖图 SHALL NOT 含任何数据库驱动。

#### Scenario: 依赖检查

- **WHEN** 检查 `liannu-mcp` 的依赖树
- **THEN** 不含数据库驱动 crate

### Requirement: 资源与提示模板

服务 SHALL 提供三个资源（`liannu://dialects`、`liannu://rules`、`liannu://policy/default`）与一个提示模板 `liannu-guard-workflow`；模板 SHALL 写明「执行之前先判定、再放行、按执行计划执行」。

#### Scenario: 读取提示模板

- **WHEN** 客户端请求 `liannu-guard-workflow`
- **THEN** 得到一段含「check、guard、按执行计划执行」三个步骤的模板

### Requirement: 重复调用结果一致

同一调用重复执行，`structuredContent` SHALL 逐字节相同。

#### Scenario: 两次调用一致

- **WHEN** 以同一参数调用 `analyze_sql` 两次
- **THEN** 两次的 `structuredContent` 逐字节相同

### Requirement: explain_plan 只分析调用方提供的计划

`explain_plan` SHALL 接收显式方言、计划格式标识、必要版本信息与内联计划载荷，返回 `query-plan-analysis/1`；SHALL NOT 接收文件路径或执行、获取计划的请求。

#### Scenario: 分析计划

- **GIVEN** 计划载荷标明 `postgres`、受支持格式版本与 JSON 计划
- **WHEN** 调用 `explain_plan`
- **THEN** `structuredContent` 是合法的 `query-plan-analysis/1`，`content` 含同一份 JSON 的文本

#### Scenario: 分析状态为 BLOCKED

- **GIVEN** 有效计划命中一个计划风险
- **WHEN** 调用 `explain_plan`
- **THEN** `isError` 为假，`structuredContent.status` 为 BLOCKED，结果说明这是复核状态而非安全拦截

#### Scenario: 不支持的计划格式

- **GIVEN** 方言与格式版本没有受支持的解析轮廓
- **WHEN** 调用 `explain_plan`
- **THEN** `isError` 为假，`structuredContent.status` 为 ERROR，含稳定错误码且不伪装为无发现的 PASS
