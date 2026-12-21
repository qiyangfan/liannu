# Proposal

## Why

主规格 `benchmarks` 的「六组负载与四个对照对象」「回退门禁」两节未实现（010-5.1 / 010-5.4，005-2.4 打印代价基准随挂）：现基准是例子驱动（bench_check / bench_session），`docs/benchmarks.md` 预算口径已注明「由 criterion 接手」。作品集的性能声明（判定比 sqlglot 快十倍以上、guard ≤ 3× 判定）目前靠单口径例子数字支撑，需要统计化基准（样本、噪声区间、对照对象做同一段工作）才能站得住。

## What Changes

- criterion benches：六组负载（判定、guard 放行、格式化、内容扫描、analyze、注入产物再判定）进 `benches/`，统计口径按 `benchmarks` 规格「六组负载与四个对照对象」。
- 四个对照对象的进程外 harness（sqlglot 30.40.0 走 .venv；sqruff-lib / sqlformat / pg_query 走各自 CLI 或测试二进制）：对照只测「同一段工作」的墙钟，不进本仓依赖树（machete / deny / mcp_gates 面不受扰动）。
- 回退门禁口径：基线数字与机器配置入 `docs/benchmarks.md`；退化超 20% 且超出噪声区间即失败的判定脚本本地可跑（不进 CI——公开运行器噪声不可控，与 005-2.4 打印代价基准同口径）。

## Non-goals

- 不进 CI 门禁（基准是本地基线 + 记录，理由见上）；不重写 bench_session（LSP 会话纪律门保持例子形态，009 四退出条件口径不变）。
- 不做跨机器对比与性能排行榜（对照数字只在本机同跑同记）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无——实现既有主规格 `benchmarks` 与 `formatter`（打印代价线性）已定义要求，skip_specs 零 delta。

## Impact

- `Cargo.toml`（criterion dev-dependency + [[bench]]）、`benches/`、`scripts/`（对照 harness 与回退判定脚本）、`docs/benchmarks.md`（基线与口径登记）。
- 处置溯源：005-2.4、010-5.1、010-5.4 转入本变更（ADR-0089）。
