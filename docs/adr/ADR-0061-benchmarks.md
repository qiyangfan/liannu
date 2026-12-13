# ADR-0061 基准方法

状态：已接受　日期：2026-12-13

## 决策

criterion 六组负载（判定/分析/血缘/画像/格式化/内容扫描）与四个对照对象（sqlglot、sqruff-lib、sqlformat、pg_query），对照口径按 design D6；性能回退门禁（退化超 20% 且超出噪声即失败）。

## 影响

- 初版基准：docs/benchmarks.md（bench_check 例子，口径与环境已登记）；criterion 框架为持续项。
