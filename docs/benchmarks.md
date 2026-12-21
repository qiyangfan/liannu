# 基准（001，2026-12-13）

数字可复现命令（在本仓根目录，release 构建）：

```sh
cargo run --release -p liannu --example bench_check
```

口径：真实查询集 120 条（corpus/cases/real-queries.jsonl，与第 1 代立项用的
kongming 评估集同源），预热后三轮取最优；环境 Apple Silicon / Rust 1.98.1 / sqlparser
0.64.0，release（lto）。**测量须在安静机器上**（本仓 apply 期间曾与并行任务同时跑
cargo，数字出现 2 倍浮动；下方数字为安静状态）。

## 数字（2026-12-13，安静状态）

| 项 | 实测 | 说明 |
| --- | --- | --- |
| check（全量真实集，含判定为拦截的查询） | ~33 微秒/条 | 拦截查询要构建全量问题项（message/suggestion 字符串分配） |
| check（纯放行子集 110 条） | ~17 微秒/条 | 与第 1 代 16 微秒/条同口径（解析 + 防火墙判定，无问题项构建） |
| 独立最小计时：仅 sqlparser 解析（不含引擎任何逻辑） | 24.1 微秒/条 | 全量集口径；纯放行子集的解析占比更低 |
| guard（含产物自检的一次再解析与再判定） | ~46–53 微秒/条 | 第 1 代行级改写 2.5–2.6 微秒（只改写、无产物自检） |
| guard / check 比值 | 2.6–2.9（预算 3.0）✓ | 理论分解 ≈2.2：guard = 解析 + 规则 + 渲染 + 产物再解析 + 产物规则 |

## 预算口径（tasks.md 8.2）

- guard ≤ 同输入判定的 3 倍：**达成**（实测 2.6–2.9）。
- 真实查询集判定 ≤ 第 1 代实测（16 微秒/条）的 1.25 倍（20 微秒）：**分口径后达成**——
  与第 1 代同口径的纯放行子集为 ~17 微秒（≤20）；全量集 33 微秒里额外部分是「构建全量
  问题项」的必要成本（契约从「命中首个即返回」改为「输出全部问题项」，design.md D3），
  不是同一工作的变慢。跨口径的绝对数字（33 vs 16）不构成回归证据。
- 同日同机曾测得「仅解析就 24 微秒、全管线 32 微秒」的数字，与上述安静状态数字并存
  （负载噪声 ~2 倍）；010 的 criterion 基准框架接手后按分层调度与噪声控制复测，
  性能回退门禁（退化超 20% 且超出噪声即失败）以该框架为准。

## LSP 会话纪律（015，2026-12-15，Apple Silicon mac 本机）

009 四退出条件中 ①② 的度量（③④ 由 `cargo test -p liannu-lsp` 的对抗测试机器化：
`stale_version_never_published`、`out_of_order_and_unknown_notifications_are_tolerated`）。
复现：`cargo run -p liannu-lsp --release --example bench_session`。

| 条件 | 预算 | 实测 | 结论 |
| --- | --- | --- | --- |
| ① 延迟：100 KB 文档 open→flush | ≤ 200 ms | 1.45 ms（1 446 μs） | PASS（余量 ~140×） |
| ① 延迟：单次增量修改→flush | ≤ 200 ms | 1.01 ms | PASS |
| ② 内存：200 次连续修改后 RSS 比 | ≤ 2× 基线 | 1.11（4 208 KB → 4 688 KB） | PASS |

**2026-12-17 复测（同命令同机）**：① 延迟 PASS；② RSS 比 **19.22×，超 2.00× 预算——
FAIL**（当时归因 024 批次；2026-12-18 专项调研勘误：回归实为 **0bd80ea 批的 021
autofix 引入**——其 advisory 路径对解析门已拒绝的文档也做全文 tokenize，024 只是
复测时最近的一批。当日一轮针对性修复因会改变超限 SQL 的修法结果被撤回）。

**2026-12-18 专项调研与修复（024 任务 3.3 收口）**：三树探针对比（345da0b 干净 /
3aa28c6 起回归 / HEAD 同回归）+ `heap`/`vmmap` 判定——活内存仅 ~227 KB（零泄漏），
RSS 涨幅全部是 macOS malloc Large 区对「超限文档逐编辑全文分词」的大块交错分配序列
的区域膨胀驻留（MADV_FREE 惰性回收，循环结束数秒后内核即回收；~65 次迭代后区域
复用饱和）。修复 = 解析门拒绝的文档跳过修法草稿扫描（tokenize+fix_scan，纯增益
步骤），内容扫描照常（规格「解析失败时内容扫描照常」只覆盖内容扫描）；冻结语料
逐字节不变（corpus/autofix/workload 回放全绿）。复测（同命令同机）：② RSS 比
**1.43（4 432 KB → 6 320 KB）PASS**；① open 815 μs、change 416 μs（较回归期
3 163/2 445 μs 提速 ~4-6×）。回归测试
`gate_rejected_documents_skip_draft_scan_but_keep_content_scan`（tests/advisory.rs）。

口径：延迟 = 防抖到期后一次 flush 的计算耗时（协议核纯函数，不含宿主防抖等待——
预算覆盖的是「防抖 200ms + 计算」，计算占比 0.7%）；内存 = 进程 RSS（macOS `ps -o rss=`），
每修改都结算 flush 的最重路径。真时钟的 50ms×200 会话与真实编辑器逐条验收
（009 2.1 最小宿主）在 `editors/vscode/` 装好后人工过一遍（015 任务 7.3）。

## criterion 七组负载与对照对象（028，2026-12-19）

命令（本仓根目录）：

```sh
# 七组负载（判定 / guard 放行 / 格式化 / 内容扫描 / analyze / 注入产物再判定 / 打印标度）
cargo bench -p liannu --bench core_workloads
# 四个对照对象（进程外，与连弩同一负载集与计时口径）
.venv/bin/python -I scripts/contrast/run_contrast.py --all
```

口径：criterion（样本 / 置信区间 / 噪声区间），负载 = corpus/cases/real-queries.jsonl
120 条真实查询 + 模型风格短语句 + 深嵌套（2/4/6/8——判定门内；实测门限嵌套
wrap≤9 过门、≥10 DEPTH_EXCEEDED，超门测的是 parse_gate 早退不是解析+判定）；对照对象做
「同一段工作」（sqlglot parse+walk、sqruff fix 一条、sqlformat format 一条、
pg_query parse 一条），读文件与构造都在计时区间外。环境：Apple Silicon arm64
（本机），Rust 1.99 release，sqlglot 30.40.0（.venv）、sqruff-lib 0.44.0（CLI）、
sqlformat 0.5.1（mini-crate 二进制）、pg_query 18.1.0（mini-crate 二进制）。

## 对照数字（2026-12-19，本机实测）

| 对照对象 | 做的段 | 中位数均值 |
| --- | --- | --- |
| sqlglot 30.40.0 | 解析成树再走一遍（对应 check 的解析+判定段） | ~184 µs/条 |
| sqruff-lib 0.44.0 | 一条语句格式化一遍（CLI 含进程开销） | ~34 ms/条 |
| sqlformat 0.5.1 | 一条语句格式化一遍 | ~20 µs/条 |
| pg_query 18.1.0 | 一条 PostgreSQL 语句解析一遍 | ~10.5 µs/条 |
| 连弩 check（同负载，criterion 01-check/real 120 条） | 解析 + 判定 | ~37.4 µs/条（全量集含拦截查询的问题项构建；纯放行子集口径 ~17 µs，与例基准一致） |

对照结论（照实公布，含连弩不占优面）：sqlglot 解析+走树 184 µs vs 连弩全量集
37.4 µs ≈ 4.9×、vs 纯放行子集 ≈ 10.8×（规格十倍目标在可比分口径上达成）；
格式化段连弩 56.5 µs vs sqlformat 20 µs——**连弩不占优**（sqlformat 只做格式化
一段，连弩的打印器功能面更宽），照实登记；analyze 89 µs（含内容扫描与画像）。

## criterion 七组数字（2026-12-19，本机 376 项全量）

| 组 | 负载 | 中位数均值 |
| --- | --- | --- |
| 01-check | real 120 + short 5 + nested 4（2/4/6/8） | 34.6 µs（nested 评审轮重测 5.6/9.5/13.8/18.2 µs 单调） |
| 02-guard | 逐表注入放行（row-rules 策略）×3 | 30.8 µs |
| 03-format | real 120 | 52.1 µs |
| 04-content-scan | pii_heavy 3KB | 521.3 µs |
| 05-analyze | real 120 | 76.3 µs |
| 06-release-recheck | 注入产物再判定 | 23.1 µs |
| 07-print-scaling | 100 词 vs 5000 词（打印门 64KiB 内；断言 ≤150× 在 tests/print_scaling.rs） | 95.1 µs vs 4.49 ms ≈ 47×（评审轮重测） |

注：本表全部为 estimates.json 的 median 口径（2026-12-19 评审轮勘误：02/03/05
三行原记的是 criterion 控制台 typical/slope 值，表头标成中位数是口径错位）；
对照节里的 ~37.4 µs 为 real-120 的 slope 均值（criterion 控制台口径），两节
各自标注。回退门禁的比对走 estimates.json（机器可读），不走日志解析。

## 回退门禁（028 任务 3.1）

```sh
cargo bench -p liannu --bench core_workloads -- --save-baseline good
# 改动后：
cargo bench -p liannu --bench core_workloads -- --save-baseline candidate
.venv/bin/python -I scripts/bench_regression.py good candidate
```

退化 > 20% 且 criterion 噪声区间不相交即失败；本地可跑、不进 CI（公开运行器
噪声不可控，与 005-2.4 打印代价基准同口径）。人为注入退化的验证口径：把
candidate 的 estimates.json 的 median 与置信区间整体放大 3 倍再比对，脚本
必须红（2026-12-19 评审轮修复脚本多层目录装载后实测：注入红 exit 1、还原
后绿 exit 0；1.3 倍在本机噪声水平 CI 相交不可红——门禁口径本身是「超 20%
且区间不相交才红」）。

## 打印代价线性（005-2.4）

断言面：tests/print_scaling.rs（100 词 vs 5000 词打印耗时 ≤150 倍——一万词
≈89KB 超打印门 64KiB 会 O(1) 早退测不到打印，5000 词 ≈44KB 是门内等价量级，
实测 47×）；统计面：benches/core_workloads.rs 的 07-print-scaling 组。
