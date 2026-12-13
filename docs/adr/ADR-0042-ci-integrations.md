# ADR-0042 持续集成的薄封装

状态：已接受　日期：2026-12-13

## 决策

GitHub Action（组合动作）与 GitLab 流水线模板都是命令行的薄封装：安装二进制、跑审核、上传 SARIF；配置项与命令行参数一一对应。

## 理由

CI 封装不做判定逻辑，升级走二进制版本。

## 影响

- 初版实现：supply-chain 工作流（cargo-deny）；SARIF 上传与 GitLab 模板为持续项。
