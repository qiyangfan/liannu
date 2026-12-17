# vscode-extension Specification

## Purpose

VS Code 扩展（`vscode-liannu`）：不含任何判定逻辑的薄客户端。分平台的安装包把语言服务器一起带上，安装与使用都不联网。网页版走 WASM。

## Requirements

### Requirement: 扩展不藏逻辑

扩展 SHALL 只负责携带并启动语言服务器、注册命令、把设置传给服务器、打开预览；扩展代码里 SHALL NOT 出现任何判定、审核或格式化的逻辑。

#### Scenario: 结果与语言服务器一致

- **WHEN** 在扩展里打开一个文件，并用语言服务器的测试客户端对同一内容请求诊断
- **THEN** 两者得到的诊断相同

### Requirement: 分平台的安装包，安装与使用不联网

每个平台的安装包 SHALL 只带该平台的服务器；安装与激活 SHALL NOT 发起任何网络请求；平台不匹配时 SHALL 给出指明平台的英文错误。

#### Scenario: 断网可用

- **GIVEN** 一个没有任何网络的环境
- **WHEN** 安装扩展、打开 SQL 文件
- **THEN** 诊断正常出现

#### Scenario: 平台不匹配

- **GIVEN** 一个没有对应安装包的平台与架构
- **WHEN** 激活扩展
- **THEN** 显示指明平台与架构的错误，不是未捕获的异常

### Requirement: 命令

扩展 SHALL 提供五个命令：解释 SQL（调用 `interpret` 并打开含语义报告与血缘图的 Markdown 预览）、分析查询计划（接收用户粘贴的计划载荷并调用 LSP 显式计划请求）、查看血缘、检查文件、切换方言；另有兜底命令「复制血缘图的源码」。扩展声明的最低编辑器版本 SHALL 是 1.121（Markdown 预览内置 Mermaid 支持的起始版本）。

#### Scenario: 解释语句

- **GIVEN** 光标在一条 SQL 语句上
- **WHEN** 执行「解释 SQL」
- **THEN** 打开一个 Markdown 预览，内容含 `interpretation/1` 语义报告与血缘图

#### Scenario: 分析用户提供的计划

- **GIVEN** 用户选择方言与计划格式并粘贴数据库输出
- **WHEN** 执行「分析查询计划」
- **THEN** 扩展调用 LSP 显式计划请求并展示 `query-plan-analysis/1`，不连接数据库

#### Scenario: 预览里画不出图时能拿到源码

- **WHEN** 执行「复制血缘图的源码」
- **THEN** 剪贴板里是一段可以直接渲染的 Mermaid 文本

#### Scenario: 旧版本编辑器装不上

- **GIVEN** 一个 1.121 之前的 VS Code
- **WHEN** 尝试安装扩展
- **THEN** 编辑器以版本不满足为由拒绝安装

### Requirement: 保存时格式化

设置里打开「保存时格式化」后，保存 SHALL 调用语言服务器的格式化；拿不准的语句 SHALL 保持原样。

#### Scenario: 保存即排版

- **GIVEN** 打开保存时格式化，文档为 `select a,b from t`
- **WHEN** 保存
- **THEN** 文档变为排版后的文本

### Requirement: 配置文件优先于编辑器设置

工作区里有 `.liannu.yaml` 且它与编辑器设置冲突时，SHALL 以配置文件为准，扩展 SHALL 提示哪个设置被遮蔽。

#### Scenario: 被遮蔽的设置

- **GIVEN** 配置文件里的行宽是 100，编辑器设置里的行宽是 40
- **WHEN** 格式化
- **THEN** 按 100 排版，并出现一条「行宽设置被配置文件遮蔽」的提示

### Requirement: 网页版与遥测

扩展 SHALL 有网页版，在 Web Worker 里运行编成 WASM 的同一份语言服务器；扩展 SHALL NOT 发送任何遥测。

#### Scenario: 网页版诊断一致

- **WHEN** 在浏览器的编辑器里打开同一个文件
- **THEN** 诊断与桌面版相同
