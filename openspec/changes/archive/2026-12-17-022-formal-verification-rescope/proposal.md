# Proposal

## Why

`formal-verification` 规格承诺「五个性质的 Kani 证明」（KP-01～05）。2026-12-16 的实施轮用三轮调参实证：其中四条（KP-01～04）的验证对象是全管线函数（解析器+引擎一起进穷举展开），**概念上不可行**——穷举展开全管线的几万条可达路径，等价于「用电脑算圆周率的位数来证明它是无理数」，方法本身错误而非资源不足（证据：界 512→24、去格式化插值、全具体输入三轴均不收敛，且远超本能力自设的 10min/8GB 预算）。owner 于 2026-12-17 拍板剔除。KP-05（名字折叠）是纯函数切口的可行样板，已全流程闭环：红（反例登记 1/1610）→ 修复（19 处 ASCII 折叠）→ 绿（0/430），分钟级、预算内。

## What Changes

- **能力口径收敛**：Kani 形式化证明的形态定为「纯函数切口」；全管线 harness SHALL NOT 存在（`src/proofs.rs` 已按此裁剪，仅留 KP-05 与决策留痕）。
- **KP-01～04 的性质承接层写进规格**：渲染不泄值→端到端测试（engine_e2e 含占位符千级全扫）；策略合并单调→模糊属性目标（fuzz/guard_monotonic）；根分类穷尽→语料判定回放+规则单测；扫描完备→模糊目标（fuzz/content_scan_linear）+ advisory 单测。
- **KP-05 的破坏证据对入规格口径**：红（Unicode 折叠反例 İk1_/Kx）→ 修（ASCII 折叠）→ 绿（同 harness 复验）。
- **预算条边界澄清**：「SHALL NOT 放弃性质」约束单个证明的建模口径；把性质从证明范围移除（承接层转换）是能力级决策，走本变更流程。

## Capabilities

### Modified Capabilities

- `formal-verification`：删除五性质证明与四条分性质要求；新增「纯函数切口」口径与承接层映射；预算条加能力级决策的边界说明。

## Impact

- `openspec/specs/formal-verification/spec.md`（归档合并时重写 Purpose 措辞）。
- `crates/liannu/src/proofs.rs`（已按新口径收敛——本变更落档时已是既成事实，任务清单核对即可）。
- 每晚/发布前 Kani 门禁的运行清单缩减为现存 harness（KP-05）。
