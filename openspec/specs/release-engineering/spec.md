# release-engineering Specification

## Purpose

发布工程：一条流水线产出全部发布物，每个产物带物料清单与构建来源证明，全部门禁通过才上传。整仓统一版本号。

## Requirements

### Requirement: 整仓统一版本号

一次发布 SHALL 用同一个版本号与同一个标签覆盖全部二进制与包。

#### Scenario: 版本一致

- **WHEN** 检查一次发布的全部产物
- **THEN** 五类二进制与全部包的版本号相同

### Requirement: 平台矩阵与产物齐全

发布 SHALL 产出：macOS（arm64、x86_64）、Linux（x86_64、aarch64，glibc 与 musl）、Windows（x86_64）的二进制；shell、PowerShell 安装器与 Homebrew 公式；crates.io 上的 Rust 库；Python 轮子；npm 包；Java 的 jar；Go 模块；容器镜像；编辑器扩展的安装包。

#### Scenario: 产物清单核对

- **WHEN** 对照产物清单检查一次发布
- **THEN** 清单上的每一项都在，每个平台矩阵的组合都有对应的文件

### Requirement: Rust 库在 crates.io 上的发布方式

crates.io 上每个 crate 的第一个版本 SHALL 用一次性的长期令牌发布，发布后 SHALL 撤掉该令牌并登记可信发布；之后的版本 SHALL 由持续集成用身份换取短期令牌发布，SHALL NOT 保管长期令牌。

#### Scenario: 第一个版本之后不留长期令牌

- **GIVEN** 核心库的第一个版本已经发出去
- **WHEN** 检查仓库的秘密设置与 crates.io 上该 crate 的设置
- **THEN** 秘密设置里没有 crates.io 的长期令牌；可信发布的登记指向本仓库与发布用的工作流文件名

#### Scenario: 第二个版本用身份发布

- **GIVEN** 可信发布已登记
- **WHEN** 推送下一个版本标签触发发布
- **THEN** 上传作业用身份换到短期令牌，crates.io 上出现新版本，全程没有长期令牌参与

### Requirement: 全部门禁通过才上传

发布流水线 SHALL 先运行发布前的全部门禁（010）；任一失败时 SHALL NOT 上传任何产物。

#### Scenario: 门禁失败不上传

- **GIVEN** 一个被人为改坏的门禁
- **WHEN** 触发发布
- **THEN** 流水线失败，任何渠道上都没有新版本

### Requirement: 每个产物带物料清单与来源证明

每个发布产物 SHALL 附带物料清单与构建来源证明，并 SHALL 能被第三方在本地验证。

#### Scenario: 第三方验证

- **WHEN** 下载一个发布产物及其来源证明，用文档里的命令验证
- **THEN** 验证通过，物料清单与二进制里嵌的依赖清单一致

### Requirement: 安装器在干净的机器上可用

三种安装方式（shell 安装器、Homebrew、PowerShell）SHALL 各自在对应的干净环境里安装成功并能运行 `liannu --version`。

#### Scenario: 三种安装方式

- **WHEN** 在三个干净的环境里分别用三种方式安装并执行 `liannu --version`
- **THEN** 都输出三行版本信息

### Requirement: 核心二进制可复现

同一标签触发两次发布流水线，`liannu` 二进制在相同平台上的构建产物 SHALL 逐字节相同。

#### Scenario: 两次构建相同

- **WHEN** 对同一提交在两个环境里各构建一次 `liannu`
- **THEN** 两个二进制的哈希相同

### Requirement: 变更日志手写且双语

每个版本 SHALL 有手写的变更日志，中英各一份，按新增、变更、弃用、修复、安全分节。

#### Scenario: 变更日志齐全

- **WHEN** 阅读任意一个正式版本的变更日志
- **THEN** 中英两份都在，五个分节齐全

### Requirement: MCP 官方注册表上架

MCP 注册表条目 SHALL 以 `io.github.qiyangfan/liannu` 命名，`packages` SHALL 引用 crates.io 的 `liannu-cli` crate（`registryType: cargo`、版本与 crate 版本一致）并声明 stdio 传输与 `mcp` 位置参数；crates.io 上的 crate README SHALL 含可见的 `mcp-name: io.github.qiyangfan/liannu` 行（HTML 注释形式无效）；每次 crate 发版 SHALL 同步更新 `server.json` 版本并重新发布注册表条目；已发布版本的注册表元数据 SHALL NOT 变更。

#### Scenario: 注册表条目与 crate 对齐

- **GIVEN** crates.io 上的 `liannu-cli` crate 版本 V 与仓库内的 `server.json`
- **WHEN** 校验注册表条目
- **THEN** 条目版本为 V、packages 指向 `liannu-cli` 且带 `mcp` 位置参数，`mcp-publisher validate` 通过

#### Scenario: 所有权令牌可见

- **WHEN** 抓取 crates.io 上 `liannu-cli` crate 版本 V 的渲染 README
- **THEN** 渲染结果含精确文本 `mcp-name: io.github.qiyangfan/liannu`

#### Scenario: 版本不可变

- **GIVEN** 注册表上已发布的版本 V
- **WHEN** 尝试以不同元数据重发版本 V
- **THEN** 注册表拒绝（更新只允许新版本）
