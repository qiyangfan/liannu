# Proposal

## Why

三件保障工程已解锁待执行，分别被运行时就绪解锁：① 变异测试全量基线——cargo-mutants 27.1.0 在装（auth-log #18），2026-12-17 scoped 试跑在案（18 变体抓 16 漏 2，现场 /tmp/liannu-mutants），主规格 `mutation-testing` 的得分目标（核心 85% / 安全 95%）从未全量验证；② 官方裁判现场复核——九裁判运行时 2026-12-17 就绪（judges/README 在档证据），002-4.2（执行语法表逐项过裁判）、005-3.3（格式化第三道门禁）、005-4.4（fuzz 满时长）、006-4.1/4.2（限额实例化计划逐条比对）五个任务被此阻塞；③ 发布面轻加固——七 crate 已实际发布 crates.io（auth-log #24），`cargo-semver-checks` 发布门禁与 SQLite 离线裁判（rusqlite bundled）缺位。

## What Changes

- 变异全量基线战役：核心 crate 全量变异跑批，按 `mutation-testing` 规格得分目标分层核对；漏抓变异逐条处理记录（补测试 / 登记等价变异，规格对应场景）。
- 现场过裁判：14 种方言执行语法表逐项实例化产物过官方裁判（不合法写法使构建失败）；格式化产物接官方裁判合法性复核（有裁判的方言逐条）；fuzz `format_preserves` 目标按约定时长满跑零发现。
- SQLite 裁判（rusqlite bundled，`prepare`）入 judge 面，对 sqlite 方言语料逐条裁定并入库。
- CI 增 cargo-semver-checks 岗（发布门禁：公开 API 语义化版本破坏即红）。

## Non-goals

- 不做持续模糊服务（auth-log #15 拍板不做）；不做 SBOM / cosign / 可复现构建 / cargo-auditable（发布流水线域，ADR-0089 销长尾）。
- 不建容器编排：MSSQL / MySQL 按 judges 既有 NOTES 现取复用，门禁不依赖容器。
- 不改判定语义与语料裁定（现场复核只对已入库裁定做重验与增量补位）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无——执行既有主规格 `mutation-testing`、`fuzzing`、`judge-adapters`、`dialect-execution-syntax`、`formatter` 的已定义要求，skip_specs 零 delta。

## Impact

- `fuzz/`（满时长跑批记录）、`001-foundation/probe-data/judges/`（sqlite 裁判脚本 + 复核证据）、`.github/workflows/ci.yml`（semver-checks 岗）、`docs/benchmarks.md` 或 judges/README（基线数字登记）。
- 处置溯源：002-3.2、002-4.2、005-3.3、005-4.4、006-4.1、006-4.2、010-2.1、010-2.2、010-7.5 转入本变更（ADR-0089）。
