# Spec Delta

## Purpose

把 MCP 官方注册表（registry.modelcontextprotocol.io）确立为发布渠道之一：liannu 的 MCP 服务以 `liannu mcp` 子命令形态随 crates.io 的 `liannu` crate 分发，注册表条目引用该 crate 并声明 stdio 传输。所有权验证依赖 crates.io README 中的可见 `mcp-name:` 令牌（注册表校验器探测 crates.io 渲染后的 README，而 crates.io 会剥离 HTML 注释——令牌必须是可见文本）；版本元数据一经发布不可变，更新 = 版本同步后重新发布。这一条把「AI 代理通过官方注册表发现并安装连弩」变成可复现的发布流程。

## ADDED Requirements

### Requirement: MCP 官方注册表上架

MCP 注册表条目 SHALL 以 `io.github.qiyangfan/liannu` 命名，`packages` SHALL 引用 crates.io 的 `liannu` crate（`registryType: cargo`、版本与 crate 版本一致）并声明 stdio 传输与 `mcp` 位置参数；crates.io 上的 crate README SHALL 含可见的 `mcp-name: io.github.qiyangfan/liannu` 行（HTML 注释形式无效）；每次 crate 发版 SHALL 同步更新 `server.json` 版本并重新发布注册表条目；已发布版本的注册表元数据 SHALL NOT 变更。

#### Scenario: 注册表条目与 crate 对齐

- **GIVEN** crates.io 上的 `liannu` crate 版本 V 与仓库内的 `server.json`
- **WHEN** 校验注册表条目
- **THEN** 条目版本为 V、packages 指向 `liannu` 且带 `mcp` 位置参数，`mcp-publisher validate` 通过

#### Scenario: 所有权令牌可见

- **WHEN** 抓取 crates.io 上 `liannu` crate 版本 V 的渲染 README
- **THEN** 渲染结果含精确文本 `mcp-name: io.github.qiyangfan/liannu`

#### Scenario: 版本不可变

- **GIVEN** 注册表上已发布的版本 V
- **WHEN** 尝试以不同元数据重发版本 V
- **THEN** 注册表拒绝（更新只允许新版本）
