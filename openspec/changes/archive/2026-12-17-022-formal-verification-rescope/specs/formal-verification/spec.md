# formal-verification 规格 Delta

## REMOVED Requirements

### Requirement: 被证明的五个性质

**原因**：其中四条（KP-01～04）的验证对象是全管线函数，穷举展开概念上不可行（2026-12-17 owner 拍板剔除，证据见 proposal）；KP-05 由下方 ADDED 的纯函数切口要求承接。

### Requirement: KP-01 渲染不泄露值

**原因**：全管线 harness 不可行。性质由端到端测试承接（engine_e2e 的 guard 系列 + 占位符千级全扫）。

### Requirement: KP-02 合并只增不减

**原因**：同上。性质由模糊属性目标承接（fuzz/guard_monotonic）。

### Requirement: KP-03 根分类的穷尽正确

**原因**：同上。性质由语料判定回放与规则单测承接。

### Requirement: KP-04 匹配完备与 KP-05 等价关系

**原因**：KP-04 同上（fuzz/content_scan_linear + advisory 单测）；KP-05 由下方 ADDED 要求承接。

## ADDED Requirements

### Requirement: 被证明的性质（纯函数切口）

引擎 SHALL 附带对纯函数性质（KP-05：名字折叠是 ASCII 折叠）的 Kani 证明，并 SHALL 为每个证明保留「人为破坏给反例 → 修复 → 复绿」的证据对。SHALL NOT 以 Kani 全管线 harness（解析器+引擎一起进穷举展开）的形式验证任何性质——全管线性质由承接层保障：渲染不泄值由端到端测试承接、策略合并单调由模糊属性目标承接、根分类穷尽由语料回放承接、扫描完备由模糊目标与单测承接。

#### Scenario: 纯函数切口证明全部通过

- **WHEN** 运行全部 Kani 证明
- **THEN** 现存性质（KP-05）验证成功，没有失败与未决的检查

#### Scenario: 破坏证据对在案

- **GIVEN** 名字折叠实现曾被改坏为 Unicode 折叠
- **WHEN** 运行 KP-05 证明
- **THEN** Kani 给出反例（İ 两字符展开、开尔文 K 撞键），修复后同 harness 复绿

#### Scenario: 无全管线 harness

- **WHEN** 查看 src/proofs.rs
- **THEN** 只含纯函数切口 harness，文件头写明全管线剔除决策与各性质的承接层映射

### Requirement: KP-05 名字折叠是 ASCII 折叠

KP-05 SHALL 证明：FoldUnquoted 未加引号的名字折叠与 ASCII 折叠逐点相等（已审计的 Unicode 别名/展开源——İ(U+0130)、开尔文 K(U+212A)、ß(U+00DF)——不与 ASCII 名撞键）；名字比较满足自反、对称、传递。

#### Scenario: 证明通过

- **WHEN** 运行 KP-05
- **THEN** 验证成功

## MODIFIED Requirements

### Requirement: 有界模型的界写明，且证明有预算

每个证明 SHALL 在证明代码旁写明界的取值（树的深度、清单的长度、循环展开的上限）。单个证明在基准机
（16 GB 内存的机器）上 SHALL 在 10 分钟之内跑完，内存峰值 SHALL NOT 超过 8 GB。超出的，SHALL 缩小
模型（字母表、清单长度）后重做，SHALL NOT 放弃性质，SHALL NOT 把界调小而不记录。本条约束单个证明的
建模口径；把性质从证明范围移除（承接层转换）是能力级决策，按变更流程办理，SHALL NOT 适用本条的
「SHALL NOT 放弃性质」。

#### Scenario: 超预算的证明被缩小而不是放弃

- **GIVEN** 一个证明在基准机上超过 10 分钟
- **WHEN** 调整模型
- **THEN** 界的取值被改小并记在证明代码旁，性质本身不变

#### Scenario: 界的三项都写在证明代码旁

- **GIVEN** 任选一个证明
- **WHEN** 查看证明代码旁的说明
- **THEN** 树的深度、清单的长度、循环展开的上限三项都有具体的取值
