# Spec Delta

## Purpose

入口从三个扩到全部绑定与协议表面；它们回放的不只是语料，还有本变更的一致性向量。

## MODIFIED Requirements

### Requirement: 全入口回放一致

每个入口 SHALL 回放同一份语料与同一份一致性向量，并把输出与期望结果逐字节比对；任一入口不一致即视为门禁失败。

#### Scenario: 三入口回放一致

- **GIVEN** 001 的三入口（Rust 库、命令行、Python 包）
- **WHEN** 回放同一份语料
- **THEN** 输出逐字节相同

#### Scenario: 全部入口回放一致

- **GIVEN** 一致性语料全部用例与一致性向量集
- **WHEN** 分别经 Rust 库、命令行、Python 包、Node 包、WASM 包、JVM 绑定、Go 绑定、MCP 服务与 HTTP 边车回放
- **THEN** 各入口的输出均与期望结果逐字节相同
