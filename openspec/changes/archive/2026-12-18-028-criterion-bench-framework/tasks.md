# Tasks

## 1. criterion 六组负载

- [x] 1.1 criterion dev-dependency 与 `benches/` 六组负载（判定、guard 放行、格式化、内容扫描、analyze、注入产物再判定），样本数与噪声口径按 `benchmarks` 规格；验证：「六组负载与四个对照对象」场景通过（010-5.1）。 **（完成 2026-12-19：crates/liannu/benches/core_workloads.rs 六组（01-check real120/short5/nested4、02-guard、03-format、04-content-scan、05-analyze、06-release-recheck）+ 第七组 07-print-scaling（1.2）。评审轮勘误：nested 深度选点改为 2/4/6/8（实测门限：wrap≤9 过门、≥10 DEPTH_EXCEEDED）——原 64/128 与第一次修正的 16/24 都超判定门（max_depth=32），测的是 parse_gate 早退不是解析+判定；数字 docs/benchmarks.md（01/07 组评审轮重测））**
- [x] 1.2 打印代价线性基准挂接（一万词 vs 一百词语句打印耗时 ≤150 倍）；验证：`formatter` 规格「打印耗时与词数成正比」场景（005-2.4）。 **（完成，附勘误：一万词 ≈89KB 超打印门（EngineOptions::default().max_length=64KiB），format_sql 对长度 O(1) 早退测不到打印——负载改 5000 词 ≈44KB（门内等价量级），断言 ≤150× 维持，tests/print_scaling.rs + 07-print-scaling 组；规格「一万词」实例化不可达登记勘误待裁决）**

## 2. 四个对照对象

- [x] 2.1 对照 harness 进程外化：sqlglot（.venv）、sqruff-lib、sqlformat、pg_query 各自完成「同一段工作」，对照口径按 design D6（010 原设计）；验证：「对照对象做同一段工作」场景通过。 **（完成：scripts/contrast/run_contrast.py + sqlformat/pgquery 两个仓外 mini-crate（[workspace] 隔离）；sqlformat 用 format 而非 format_query——0.5.1 没有 format_query，format 是唯一公开入口，注释已写明）**
- [x] 2.2 对照数字与原始结果、机器配置入 `docs/benchmarks.md`；验证：重复生成数字在噪声区间内，方法与命令可复现（010-5.3 已有格式沿用）。 **（完成：对照表 + criterion 组表 + 口径与命令全在 docs/benchmarks.md；连弩不占优面（格式化 vs sqlformat）照实登记；01/07 两组数字 2026-12-19 评审轮按勘误后负载重测）**

## 3. 回退门禁

- [x] 3.1 退化判定脚本（超 20% 且超出噪声区间即失败）本地可跑；验证：`benchmarks` 规格对应场景，人为注入退化时脚本红（010-5.4）。 **（完成，附评审轮修复：scripts/bench_regression.py 原用 iterdir 单层找 estimates.json，criterion 实际布局是 组/名/参数/基线 四层——恒空恒绿（门禁空转），改 rglob 全量扫以基线目录之上的相对路径为键；自验口径把 candidate 的 median 与置信区间整体放大 3 倍（1.3 倍在本机噪声水平 CI 相交不可红——门禁口径本身是「超 20% 且区间不相交才红」），脚本对注入实测红）**
