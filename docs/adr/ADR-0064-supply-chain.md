# ADR-0064 供应链与来源证明

状态：已接受　日期：2026-12-13

## 决策

cargo-deny（许可证/安全公告/来源只许 crates.io）为核心门禁；cargo-auditable 嵌入依赖清单；物料清单（CycloneDX）与构建来源证明随发布流水线；Dependabot 每周检查（补丁与次版本分组、主版本逐个、三十天自动关闭）；发行构建里没有测试后门。

## 理由

依赖树是最大的供应链攻击面；来源证明让每个产物可追溯到构建。

## 影响

- 初版实现：deny.toml（001 起）与 supply-chain 工作流、dependabot.yml；auditable/CycloneDX/cosign 随发布流水线（011）。
