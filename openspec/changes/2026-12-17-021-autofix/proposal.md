# Proposal

## Why

autofix 是主规格里**规格完整、实现为零**的悬空能力：`openspec/specs/autofix/` 七条 requirement（改动区间表示、安全/不安全分级、复检回滚、重叠整组放弃、幂等、判定不变、文件安全）在 004/005 归档时已冻结，实现侧却只在 004-5.1 挂「持续项」、005-4.5 挂「搁置（独立特性未立项）」。owner 于 2026-12-17 拍板翻转：值得做。它补上「审核只指出问题、不给出修法」的最后一环——对作品叙事正好落在连弩最硬的位置口径上（sqlparser span 语义、字节偏移、多字节与可执行注释边界）。

## What Changes

- **内核 `liannu::autofix` 新模块（纯计算，零 IO）**：修正的表示（`FixSuggestion { rule, safety, start_byte, end_byte, replacement }`）、按语句分组的应用引擎（重叠整组放弃、复检回滚、幂等、判定不变断言）、安全分级元数据进规则注册表。
- **可修正规则接线**：规格场景点名的两条先行——`STY.013`（`COUNT(1)` → `COUNT(*)`，安全类）与 `SEM.005`（`DISTINCT` + `ORDER BY` 去排序项，不安全类）；其余规则逐条甄别，有可证明安全的修法才登记。
- **advisory 契约加式扩展**：报告条目可选携带 `fixes` 数组（advisory/1 加式字段，不升契约版本；contracts/schema/.d.ts/pyi 全链重生成）。
- **CLI `liannu fix` 子命令**：`--fix`（只应用安全类）、`--unsafe`（显式放行不安全类）、`--fix-dry-run`（只输出差异）；不带 `--fix` 不改任何文件，`--fix` 只改写内容变化的文件。文件读写只在 CLI 层。
- **语料与回放门禁**：`corpus/autofix/` 冻结用例（安全/不安全/重叠/回滚/幂等五类，含多字节与 `/*!` 可执行注释的对抗用例），内核与 CLI 双入口回放逐字节一致。
- **文档**：ADR-0044 或 formatter 域篇追记（位置口径与回滚语义）；README/CHANGELOG 未发布段（不预设版本号）。

## Capabilities

### New Capabilities

（无——autofix 能力规格已存在，本变更纯实现，`.openspec.yaml` 已置 `skip_specs: true`。）

### Modified Capabilities

（无——实现严格落在既有七条 requirement 之内；契约加式扩展由「修正是改动区间」既有 requirement 授权，不改任何规格行为。）

## Impact

- **代码**：`crates/liannu/src/autofix/` 新模块（或 advisory 内扩展）+ 注册表 fix 元数据；`crates/liannu-cli` 新子命令；contracts/ 与 TS/Py 类型桩重生成；`crates/liannu/tests/` 回放与守卫。
- **门禁**：`cargo test --locked` 新增 autofix 回放；既有全量门禁不回退（fmt/clippy/machete/cov 只升不降/deny/wasm32 零 IO——autofix 纯计算，wasm 口径不变）。
- **发布面**：无新增包；CHANGELOG 记未发布段。
- **不做**：不直接改文件内容之外的任何副作用；不带 `--fix` 永不写盘；不安全的修正不做「半自动」灰区；不预设发布版本号。
