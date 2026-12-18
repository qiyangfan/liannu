# Tasks

## 1. 固定现有分析行为

- [x] 1.1 补齐或收紧报告、画像、审核在直接入口与统一分析入口之间的完整序列化相等测试；通过检查阶段输入并运行 `cargo test --locked -p liannu --test query_understanding`，确认 `analyze_with_options` 只调用一次解析门且抽出的阶段不重复解析。
- [x] 1.2 覆盖有目录、无目录、解析失败和可选结果段路径，并断言序列化结果相等；通过 `liannu` 聚焦集成测试验证。

## 2. 拆分内部流水线

- [x] 2.1 让 `Parsed` 唯一持有 AST/模型对；各阶段接收明确的借用输入并产出命名结果；通过聚焦集成测试确认公开 `Analysis` 序列化不变。
- [x] 2.2 提取报告/规则、名称解析/语义、血缘、画像、审核和最终映射阶段，保持原有阶段条件；用既有分析测试逐阶段验证。
- [x] 2.3 调整规则与报告辅助函数，借用现有 `StatementModel`；运行 `cargo test --locked -p liannu` 验证。

## 3. 复用已解析的模型

- [x] 3.1 将语句引用传给名称解析、血缘和画像，移除第二份 AST 列表；检查阶段代码没有复制语句集合，并确认完整报告相等。
- [x] 3.2 画像复用 `StatementModel.depth` 并移除第二次模型构建；运行 `cargo test --locked -p liannu --test query_understanding`，确认支持方言的嵌套深度场景。
- [x] 3.3 运行分析语料回放与工作区门禁；验证 `cargo test --locked -p liannu --test corpus_replay` 和仓库要求的完整门禁。（**收口 2026-12-18 专项调研**：RSS 回归根因勘误——不是 024 引入，是 0bd80ea 批的 021 autofix 给 advisory 路径加的全文 tokenize 对解析门拒绝的文档也分词；三树探针对比（345da0b 干净 / 3aa28c6 起回归）+ heap/vmmap 判定零泄漏（活内存 ~227 KB，涨幅全在 macOS malloc Large 区碎片驻留）。修复=门拒绝文档跳过修法草稿扫描（内容扫描照常），语料回放逐字节不变，bench_session 复测 ② RSS 1.43 PASS、① 延迟 815/416 μs。详证见 docs/benchmarks.md 与 tests/advisory.rs 回归测试。）
