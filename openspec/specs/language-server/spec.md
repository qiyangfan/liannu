# language-server Specification

## Purpose

语言服务器（`liannu-lsp`）：把判定、审核、格式化、解释带进任何支持语言服务器协议的编辑器。写的时候就能看到问题，点一下就能修能修的。不执行 SQL、不连数据库、不联网、不发遥测。

## Requirements

### Requirement: 初始化与能力声明

服务器 SHALL 声明名称 `liannu-lsp`，并声明诊断、代码操作、格式化（全文与范围）、悬停、文档符号、语义高亮、内嵌提示七项能力。

#### Scenario: 初始化

- **WHEN** 编辑器发送初始化请求
- **THEN** 响应里的服务器名称为 `liannu-lsp`，能力里含上述七项

### Requirement: 打开与修改即出诊断

文档打开或修改后，服务器 SHALL 为每个问题项发布一条诊断：严重度（拦截与严重为错误、警告为警告、提示为信息）、问题码、位置、来源 `liannu`、跳转规则文档的链接；诊断的数据里 SHALL 含规则编号与语句指纹。

#### Scenario: 被拦截的语句

- **GIVEN** 方言为 `postgres`，文档内容为 `SELECT pg_sleep(1)`
- **WHEN** 打开文档
- **THEN** 发布一条严重度为错误的诊断，问题码为 FORBIDDEN_FUNC，位置指向该函数调用

#### Scenario: 审核问题按级别映射

- **GIVEN** 文档内容为 `SELECT * FROM t`
- **WHEN** 打开文档
- **THEN** PERF.001 的诊断严重度为警告，级别为提示的规则对应信息的严重度

#### Scenario: 修改后更新

- **GIVEN** 文档已打开
- **WHEN** 把内容改成 `SELECT 1`
- **THEN** 之前的诊断被清除

### Requirement: 方言的确定顺序

方言 SHALL 按以下顺序确定：文档首行的 `-- liannu:dialect=` 声明、配置文件里按路径匹配的规则、文档的语言标识、配置文件里的默认方言；都确定不了时 SHALL 发布一条「未配置方言」的诊断，SHALL NOT 做任何判定。文档的语言标识 SHALL 按方言数据里登记的对照表换算成方言（大小写不敏感）；通用的 `sql` 不对应任何方言，换算不了就落到下一条规则。

#### Scenario: 首行声明优先

- **GIVEN** 配置文件的默认方言是 `postgres`
- **WHEN** 打开首行为 `-- liannu:dialect=mysql` 的文档
- **THEN** 按 MySQL 判定

#### Scenario: 定不了方言不判定

- **GIVEN** 没有任何配置，文档也没有首行声明
- **WHEN** 打开文档
- **THEN** 只有「未配置方言」一条诊断，没有判定或审核的诊断

#### Scenario: 语言标识对应到方言

- **GIVEN** 配置文件的默认方言是 `postgres`，没有路径匹配规则
- **WHEN** 打开语言标识为 `mysql` 的文档
- **THEN** 按 MySQL 判定

#### Scenario: 通用标识不猜方言

- **GIVEN** 配置文件没有默认方言
- **WHEN** 打开语言标识为 `sql` 的文档
- **THEN** 只有「未配置方言」一条诊断

### Requirement: 快速修正

可修正的规则 SHALL 提供代码动作：安全类修正 SHALL 以快速修正的形式给出编辑；不安全类修正 SHALL 以需要确认的命令的形式给出，SHALL NOT 直接改文档。

#### Scenario: 安全修正一键应用

- **GIVEN** 文档内容为 `SELECT COUNT(1) FROM orders`
- **WHEN** 请求该诊断上的代码动作并应用
- **THEN** 文档变成 `SELECT COUNT(*) FROM orders`

#### Scenario: 不安全修正不直接改文档

- **GIVEN** 方言为 `postgres`，文档内容为 `SELECT DISTINCT a FROM t ORDER BY b`
- **WHEN** 请求代码动作
- **THEN** 得到一个需要确认的命令，而不是直接的编辑

### Requirement: 格式化

格式化请求 SHALL 调用 005 的排版器并遵守配置文件里的排版选项；拿不准的语句 SHALL 不产生编辑，同一文档里的其他语句 SHALL 照常格式化。

#### Scenario: 全文与范围格式化

- **GIVEN** 文档有两行 `select a,b from t` 与 `select c from u`
- **WHEN** 分别请求全文格式化与只覆盖第二行的范围格式化
- **THEN** 全文请求返回两条语句的编辑；范围请求只返回第二条语句的编辑

### Requirement: 悬停、大纲、语义高亮、内嵌提示

悬停 SHALL 对函数给出类别与是否被策略禁止、对规则编号给出说明；大纲 SHALL 以每条语句为一个符号、CTE 为子符号；语义高亮 SHALL 区分关键字、标识符、字符串、注释、数字与函数；内嵌提示 SHALL 在每条语句上方给出复杂度评分与档位。

#### Scenario: 悬停函数

- **GIVEN** 光标在 `pg_sleep` 上
- **WHEN** 请求悬停
- **THEN** 返回的内容含「有副作用」与是否被当前策略禁止

#### Scenario: 内嵌提示

- **GIVEN** 一条评分为 4 的语句
- **WHEN** 请求内嵌提示
- **THEN** 该语句上方有一条含 `4` 与「低」档位对应文案的提示

### Requirement: 响应性

修改后 SHALL 防抖 200 毫秒再计算；新版本到来时旧版本的计算结果 SHALL 被丢弃，SHALL NOT 发布过期结果的诊断。100 KB 的文档 SHALL 在 200 毫秒内发布新诊断（010 的基准机器上）。协议处理 SHALL 是纯的：同一段协议消息在桌面宿主与网页宿主里 SHALL 产生相同的输出消息。

#### Scenario: 连续修改只发布最后一次

- **WHEN** 在 50 毫秒内连续修改文档五次
- **THEN** 最终发布的诊断与只做第五次修改的结果相同，且没有发布中间状态的诊断

#### Scenario: 乱序与未知方法不让服务器出错

- **GIVEN** 一段混着重复请求、未知方法、还没初始化就来的请求的协议消息
- **WHEN** 交给协议处理
- **THEN** 不 panic，每个请求都有且只有一条应答，未知方法回「方法不支持」

#### Scenario: 桌面与网页是同一份逻辑

- **GIVEN** 同一段协议消息
- **WHEN** 分别在桌面宿主与网页宿主里回放
- **THEN** 发出的消息序列逐字节相同

### Requirement: 配置变化后重新诊断

工作区里的 `.liannu.yaml` 被保存后，服务器 SHALL 重新读取配置并重新发布全部已打开文档的诊断。

#### Scenario: 改配置生效

- **GIVEN** 一个已打开、有 PERF.003 诊断的文档
- **WHEN** 在 `.liannu.yaml` 里停用 PERF.003 并保存
- **THEN** 该文档的 PERF.003 诊断被清除

### Requirement: 不执行、不联网、不发遥测

`liannu-lsp` 的依赖图 SHALL NOT 含数据库驱动与网络客户端；服务器 SHALL 只从协议消息里取文档内容，SHALL NOT 读取业务文件；SHALL NOT 发送任何遥测。

#### Scenario: 依赖检查

- **WHEN** 检查 `liannu-lsp` 的依赖树
- **THEN** 不含数据库驱动与 HTTP 客户端

### Requirement: 出错不退出

处理请求时发生 panic 时，服务器 SHALL 发布一条「内部错误」诊断并继续运行。

#### Scenario: 人为触发 panic

- **WHEN** 用一个只在测试构建里存在的开关触发 panic
- **THEN** 服务器没有退出，发布了内部错误诊断，之后的请求照常处理
