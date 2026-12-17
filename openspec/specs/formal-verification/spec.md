# formal-verification Specification

## Purpose

形式化验证：用 Kani 证明纯函数切口上的要害性质（2026-12-17 口径收敛，owner 拍板）。选的原则是「错了最要命、模型又要小」——只有小而纯的函数才进穷举展开；全管线性质的保障由承接层（端到端测试、模糊属性目标、语料回放）承担，不设全管线 harness。

## Requirements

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

### Requirement: 被证明的函数就是线上跑的函数

证明所针对的函数 SHALL 与发行构建里实际调用的是同一份代码，SHALL NOT 为证明另写一份；这些函数 SHALL 是不做 IO、不依赖全局状态的纯函数。

#### Scenario: 同一份代码

- **WHEN** 检查证明代码引用的函数路径
- **THEN** 指向核心库里的同一个函数，核心库里没有为证明准备的副本

### Requirement: Kani 不进发行构建

Kani SHALL NOT 出现在任何发行二进制的依赖图里；证明代码只存在于单独的目录。

#### Scenario: 依赖检查

- **WHEN** 检查各发行二进制的依赖树
- **THEN** 不含 Kani

### Requirement: 什么时候跑

Kani 证明 SHALL 在每晚与发布前运行；任一证明失败 SHALL 阻止发布。

#### Scenario: 发布前门禁

- **GIVEN** 一个被人为改坏的性质
- **WHEN** 运行发布前门禁
- **THEN** 发布被阻止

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
