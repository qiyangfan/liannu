# Tasks

- [x] 1.1 `crates/liannu/src/proofs.rs` 按纯函数切口裁剪（剔除 KP-01～04 全管线 harness 与辅助，文件头写决策与承接层映射）——本轮已实施
- [x] 1.2 裁剪后复跑 KP-05 验证绿（0/430，影子 workspace）
- [x] 2.1 `openspec validate 2026-12-17-022-formal-verification-rescope --type change --strict` 通过
- [x] 2.2 归档时同步主规格 Purpose 措辞（「五个最要害的纯函数性质」→ 纯函数切口口径）与每晚/发布前门禁的运行清单
- [x] 2.3 承接层的既有保障保持绿作为回归底线：engine_e2e CTE/占位符钉、fuzz guard_monotonic 与 content_scan_linear 冒烟、语料判定回放
