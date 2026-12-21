# Design

## D1 变异战役的分层与止损

全量跑批按模块分层：安全模块（guard / row-filter / columns / autofix 复检）目标 95%，核心其余 85%（`mutation-testing` 规格口径）。跑批用既有 `scripts/mutants-in-diff.sh` 的变体圈定机制但不限 diff（全量模式）。漏抓逐条三选一并记录：补对抗用例、登记等价变异（变异体与原程序语义等价的论证）、登记为超范围（非行为变异）。机器时间预估在案后分节跑批（每节可中断续跑，outcomes.json 为断点）。

## D2 现场过裁判的产物口径

- 执行语法表：每方言每项（行数上限、超时、只读事务、标识符引用）实例化成 SQL 后交对应官方裁判验合法性（002-4.2 原口径「不合法的写法使构建失败」落地为复核脚本断言）。
- 格式化第三道门禁：有裁判方言的可格式化语料，格式化产物逐条交裁判，判语法错误即红（005-3.3）。
- fuzz 满时长：`format_preserves` 目标按 010-1.1 冒烟同机口径放大到约定时长（≥30 分钟/目标），零发现记录在案。

## D3 SQLite 裁判

`rusqlite` bundled 进 dev-dependencies（裁判二进制在 tests 或 examples 侧，不进核心依赖树——mcp_gates 负向门禁保持）；`prepare` 只读判定，错误码口径按 judges 协议（换行分隔 JSON、无状态）。裁定入库 `corpus/judgments/sqlite.json`（重生成命令 + 版本与日期登记），无 Docker 机器上门禁照常运行。

## D4 semver-checks 岗

CI 增独立岗位：`cargo semver-checks` 对 workspace 公开 crate 七件套比对上次发布 tag；失败即红。噪声控制：仅对 `cargo-semver-checks` 支持的 lint 集合生效，例外走 ADR 而非 ignore。
