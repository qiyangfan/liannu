# supply-chain Specification

## Purpose

供应链与来源证明：让「发出来的二进制就是这份源码编出来的」这件事可以被别人验证。依赖有白名单与审计，二进制里嵌着依赖清单，发布产物带物料清单与构建来源证明，核心二进制可复现构建，安全响应有章可循。

## Requirements

### Requirement: 依赖受控

全部构建 SHALL 使用锁文件（`--locked`）；cargo-deny SHALL 检查许可证、安全公告与来源（只许 crates.io）；Rust 核心 SHALL NOT 依赖正则库与 IO 库；核心库 SHALL 继续禁止 `unsafe`。

#### Scenario: 依赖检查通过

- **WHEN** 运行 `cargo deny check`
- **THEN** 没有许可证、安全公告或来源方面的违规；核心的依赖树里没有正则库与 IO 库

#### Scenario: 核心不依赖 IO

- **WHEN** 检查核心库的依赖树
- **THEN** 不含文件、网络、进程相关的库

### Requirement: 依赖更新有固定节奏

仓库 SHALL 配置依赖更新的自动检查（Dependabot），覆盖 Rust、Python、Node 与持续集成里用到的动作，每周检查一次；补丁与次版本的更新 SHALL 按生态合成一组提一个请求，主版本的更新 SHALL 逐个提；每个请求 SHALL 过全部门禁，检查不通过的请求 SHALL NOT 合并；超过三十天没人处理的请求 SHALL 自动关闭，等下一轮再提。安全公告 SHALL 由 cargo-deny 在每次运行时检查，SHALL NOT 只靠每周一次的检查。

#### Scenario: 一个星期只提几组请求

- **WHEN** 查看一周内自动提出的依赖更新请求
- **THEN** 按生态与更新类型分了组，同一生态的补丁更新没有拆成很多个请求；每个请求都跑过全部门禁

#### Scenario: 请求不堆积

- **GIVEN** 某个依赖更新请求三十天没人处理
- **WHEN** 查看这个请求
- **THEN** 它已被自动关闭；重新提出时带新的运行记录，不会攒下一排红着的旧请求

### Requirement: 二进制自带依赖清单

发行二进制 SHALL 用 cargo-auditable 嵌入依赖清单；任何人 SHALL 能用 `cargo audit bin` 读出来。

#### Scenario: 读出依赖清单

- **WHEN** 对发行的 `liannu` 二进制执行 `cargo audit bin`
- **THEN** 得到与锁文件一致的依赖清单

### Requirement: 物料清单与构建来源证明

每次发布的产物 SHALL 附带物料清单（CycloneDX）与构建来源证明（GitHub 的构建来源证明动作）；SHALL 用 cosign 做不带密钥的签名并能在本地验证。

#### Scenario: 验证来源证明

- **WHEN** 下载发布的产物与来源证明并用 cosign 验证
- **THEN** 验证通过

### Requirement: 核心二进制可复现构建

`liannu` 二进制在固定的环境下（Linux 与 macOS）两次独立构建 SHALL 逐字节相同。

#### Scenario: 两次构建相同

- **WHEN** 在两个干净的容器里按文档各构建一次
- **THEN** 两个二进制的哈希相同

### Requirement: 公开接口的语义化版本有人守

cargo-semver-checks SHALL 在每次发布前检查公开 Rust 接口；破坏性变更没有升主版本号时 SHALL 阻止发布。

#### Scenario: 破坏性变更被拦下

- **GIVEN** 一次改动删除了公开接口里的一个函数而版本号只升了次版本
- **WHEN** 运行发布前门禁
- **THEN** 发布被阻止

### Requirement: 安全响应有章可循

`SECURITY.md` SHALL 写明支持的版本、私下报告的渠道、确认收到的时限与修复的目标时限；仓库 SHALL 开启主分支保护、必需的评审与提交里的密钥扫描。

#### Scenario: 文档齐全

- **WHEN** 阅读 `SECURITY.md`
- **THEN** 四项内容都在

### Requirement: 发行构建里没有测试后门

测试专用的开关（触发 panic、故障注入）SHALL 只在测试特性里编译进测试二进制；发行构建里 SHALL NOT 存在。

#### Scenario: 发行二进制里没有后门

- **WHEN** 检查发行构建的依赖树与符号表
- **THEN** 不含任何测试专用的开关
