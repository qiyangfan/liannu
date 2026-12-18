# Proposal

## Why

`Engine::analyze_with_options` 目前把报告构建、可选名称解析、语义检查、血缘、画像、审核、位置映射和最终组装都放在一个长方法里。解析门已经同时生成 AST 与 `StatementModel`，但后续阶段仍复制这些值；画像深度计算还会用硬编码的 PostgreSQL 方言包再次适配 AST，导致复用关系和阶段边界难以核实。

## What Changes

- 将分析过程拆成私有、类型明确的阶段函数；阶段借用 `Parsed` 持有的 AST/模型，不再复制整份请求数据。
- 各阶段借用已经解析的语句与 `StatementModel`；画像深度直接复用解析门生成的模型深度。
- 保持当前单次解析保证、可选结果段行为、报告字节、问题项顺序和零 IO 边界。
- `check`、`guard`、格式化和 mapper 分析不纳入这条流水线；它们的输出和生命周期要求不同。

## Non-goals

- 不新增公开流水线或插件 API：分析阶段顺序由现有 `Analysis` 契约固定，运行时扩展没有已支持的用途，只会增加间接层。
- 不改变分析字段、结果段选择、规则或行为；这些变化需要各自的行为变更与规格增补。
- 不合并计算不同事实的查询遍历；在现有 AST/模型可复用时复用，只有模型未承载所需事实时才保留独立遍历。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无；这是纯内部重构，`.openspec.yaml` 设置 `skip_specs: true`。

## Impact

- 核心实现：`crates/liannu/src/engine.rs`、`crates/liannu/src/parse/gate.rs`、`crates/liannu/src/profile.rs` 和分析集成测试。
- Rust、JSON 与各语言绑定的公开契约保持不变。
- 本次重构遵循 `openspec/project.md` 的单次解析与单份模型要求，以及现有 `analysis` 规格。
