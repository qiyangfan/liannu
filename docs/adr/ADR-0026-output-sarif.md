# ADR-0026 输出格式与 SARIF

状态：已接受　日期：2026-12-13

## 决策

文字与 JSON 两种输出，重复输出逐字节相同；SARIF 2.1.0 输出带规则元数据与 partialFingerprints；级别映射（严重→error、警告→warning、提示→note）；GitHub Actions 工作流命令输出与转义按官方规范。

## 理由

SARIF 是代码扫描的事实标准（GitHub 代码扫描直读）；工作流命令让 PR 里有行内标注。

## 备选方案

- 自有 XML：生态不通。

## 影响

- 初版实现：文字与 JSON 输出（analyze/format）；SARIF 与 GitHub Actions 输出为持续项。
