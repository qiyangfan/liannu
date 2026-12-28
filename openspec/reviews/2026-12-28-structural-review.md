# 全仓结构审查与修复记录（2026-12-28）

审查基线：`origin/main` `4cd3174`。修复后源码记录：`80390bb`。审查覆盖 Rust 核心与 CLI、MCP、HTTP、LSP、mapper、C、Python、Node、WASM、Go、Java 入口，计划格式适配器、契约与近期历史变更。OpenSpec CLI 检查时没有活动 change；本文件归档的是审查记录，不是 OpenSpec change。

## 1. 审查结论

修复前唯一仍有直接代码证据的结构问题，是五种模型共用一个带模型专属参数并集的公开入口；参数不匹配时会静默忽略。该问题已在 `80390bb` 修复，采用按模型区分的请求类型并保留旧 API 兼容入口。其余检查范围内没有找到需要继续修复的现存结构问题。

## 2. 问题与处理

### 模型分析入口参数没有按模型约束（低）

- **位置**：`crates/liannu/src/envelope/mod.rs:678–742`。旧 `analyze_model` 在 685–692 行同时接收 `ModelKind`、`targets` 和 `endpoint`；文档在 682–684 行说明 `targets` 仅 Elasticsearch 使用、`endpoint` 仅 Milvus 使用，其他模型忽略无关参数。
- **迭代风险**：每增加模型专属参数都会扩大公共签名；调用方可以构造不匹配组合，编译器无法提示。
- **处理**：立即修复。`80390bb` 新增 `ModelAnalysisInput<'a>`、`ModelAnalysisRequest<'a>` 和 `analyze_model_request`；五种模型各有匹配的请求变体。旧 `analyze_model` 保留为弃用兼容包装。仓内 CLI、MCP、Node、Python、HTTP、WASM 调用方已改用类型化入口。
- **设计选择**：普通请求模型调整，无需设计模式。新入口先兼容旧函数，避免本次直接改变外部调用方的构建结果。
- **迁移风险**：旧函数未来移除会影响外部调用方，需按公开 API 版本策略单独处理。

### 其他检查范围

| 检查类别 | 证据与结论 |
| --- | --- |
| 分支、条件与重复流程 | CLI 多模型入口通过 `run_envelope_pipeline` 共用读入、空输入检查、分析、序列化与退出码（`crates/liannu-cli/src/lib.rs:1154–1203`）；`analyze_model_request` 为模型分派单点。未发现仍需合并的同构流程。 |
| 职责、耦合与调用边界 | 引擎表集中在 `crates/liannu/src/engine.rs:57–69`；C 策略入口共用 `policy_op_skeleton`（`crates/liannu-c/src/lib.rs:586–630`）。引擎文件较长不构成单独问题，未找到可证实的职责扩散缺陷。 |
| 抽象与扩展成本 | 计划格式由静态表登记（`crates/liannu/src/explain/adapters/mod.rs:25–52`），符合项目禁止运行时插件的约定。Spark 与 Databricks 的相似循环有明确的段头、算子识别和物理段要求差异（`spark.rs:5–8`、`databricks.rs:8–13`）；当前不合并。 |
| 状态与流程 | 计划阈值已进入共享 `PlanInput`（`crates/liannu/src/explain/mod.rs:139–161`），各入口走共享判定。未发现当前仍分散且语义冲突的状态迁移证据。 |
| 数据模型与转换 | 本轮已用 `ModelAnalysisRequest<'a>` 把模型专属参数放入匹配变体；旧 `analyze_model` 仅作兼容转接。未发现另一组具有相同根因、需要再抽象的对象转换。 |
| 配置、消息与异步 | 本次未找到有明确文件和调用链支撑的重复配置、消息生命周期或异步补偿缺陷；不按问题清单处理。 |
| 历史兼容 | 此前全仓评审列出的安全、数值、并发、LSP、mapper、契约和 CI 问题有修复记录，见 `openspec/reviews/2026-12-28-full-review-remediation.md:19–104`；不作为当前缺陷重复登记。 |

以上“未发现”表示在本次核对范围内没有足够的可定位证据支持重构结论，不等于对未逐项运行的外部消费者或生产运行状态作保证。

## 3. 修复验证

在隔离工作树 `/Users/solvela/workspace/longzhong/liannu-wt/model-analysis-request-typed` 完成：

- `cargo test --locked -p liannu -p liannu-cli -p liannu-node -p liannu-wasm -p liannu-python -p liannu-server`：通过。
- `cargo clippy --locked -p liannu -p liannu-cli -p liannu-node -p liannu-wasm -p liannu-python -p liannu-server --all-targets -- -D warnings`：通过。
- `cargo fmt --all -- --check`、`git diff --check`：通过。
- 为 WASM import guard 按仓库前置条件构建了 `wasm-pack` 包；构建成功，工具提示缺少 `target_features` 段和 LICENSE 文件，不影响构建结果。

以上是本地隔离工作树实测；本次文档归档没有重新运行代码测试。推送后 CI 结果尚待跟踪。

## 4. 后续边界

- 无活动 OpenSpec change 可归档；新增记录放在 `openspec/reviews/`。
- `analyze_model` 兼容包装暂时保留；新仓内调用继续使用类型化入口。
- 015-7.3 VS Code 真实编辑器人工验收仍未完成，具体步骤见 `openspec/HANDOFF.md`。
- 4.0.0 仍未发布；代码合并和发布不由本次结构修复自动触发。
