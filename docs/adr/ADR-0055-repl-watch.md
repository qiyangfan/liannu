# ADR-0055 交互式终端与文件监视

状态：已接受（骨架决策）　日期：2026-12-13

## 决策

liannu repl（rustyline）：语句拼接、十个命令、结果展示；终端不执行 SQL；历史记录默认只在内存。liannu watch（notify）：只处理变化的文件、去抖、删除时撤结果、中断退出码 130。

## 影响

- 实现为持续项（rustyline/notify 依赖）。
