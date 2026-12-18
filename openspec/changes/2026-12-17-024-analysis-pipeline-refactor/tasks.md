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
- [ ] 3.3 运行分析语料回放与工作区门禁；验证 `cargo test --locked -p liannu --test corpus_replay` 和仓库要求的完整门禁。（**阻塞：** `cargo run --locked -p liannu-lsp --release --example bench_session` 的 100 KB 文档延迟通过，但 200 次修改后的 RSS 为 19.22×，超过 2.00×预算。做过一轮针对性修复并复测仍未改善；修复会改变超限 SQL 的修法结果，已撤回。当前原因尚未收敛，按本轮执行规则停止重试。）
