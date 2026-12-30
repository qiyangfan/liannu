# HANDOFF——会话交接（2026-12-28 · 类型化模型入口与 CI 收尾）

> 本文件是当前快照；后续收官时重写。仓库历史评审细节见 `openspec/reviews/`，不要把已关闭的旧问题重新当作待办。

## 当前状态

- `origin/main` 最近已核对为 `4cd3174`。本次修复在独立工作树 `/Users/solvela/workspace/longzhong/liannu-wt/model-analysis-request-typed`，分支 `wt/model-analysis-request-typed`；代码修复为 `80390bb`，同分支含本轮审查、handoff 和授权/CI 留痕。
- 主工作区此前被另一个会话占用；本任务没有写入主工作区。
- OpenSpec CLI 当前报告没有活动 change。结构审查已存入 `openspec/reviews/2026-12-28-structural-review.md`；没有虚构待归档 change。
- 4.0.0 已于 2026-12-30 发布。

## 本轮完成

- 为五种模型增加 `ModelAnalysisRequest<'a>` 类型化入口和 `analyze_model_request`。Elasticsearch 与 Milvus 的专用参数只在各自请求变体中出现；MongoDB、Redis、Memcached 不再接收无关参数。
- 旧 `analyze_model` 保留为弃用兼容包装；当前仓内 CLI、MCP、Node、Python、HTTP、WASM 调用点已迁移到类型化请求。
- 结构审查结论和证据见 `openspec/reviews/2026-12-28-structural-review.md`。既有 19 项修复及其记录见 `openspec/reviews/2026-12-28-full-review-remediation.md`。

## 本地验证

在上述隔离工作树执行并通过：

```sh
cargo test --locked -p liannu -p liannu-cli -p liannu-node -p liannu-wasm -p liannu-python -p liannu-server
cargo clippy --locked -p liannu -p liannu-cli -p liannu-node -p liannu-wasm -p liannu-python -p liannu-server --all-targets -- -D warnings
cargo fmt --all -- --check
git diff --check
```

WASM import guard 所需的 `wasm-pack` 包已构建；构建成功，有缺少 `target_features` 段和 LICENSE 文件的提示。核心 `ci` 工作流在 `c2ddb0c` 上手动运行（run `52287993571`）并全绿：semver、gates、coverage、Miri、Kani、min-rust、五个 fuzz 均通过；三个 mutation job 按事件条件跳过。

## 交接事项

1. owner 已确认推送目标为远端 `wt/model-analysis-request-typed`；分支已创建并推送。核心 CI run `52287993571` 已全绿。`js-bindings`、`jvm-go-bindings` 和 `supply-chain` 不会由该分支 push 触发，需要 PR 或 main 事件才会运行；本轮没有创建 PR。
2. 核心门禁全绿；若后续需要 JS/JVM/Go/供应链工作流的托管运行器结果，应先明确是否创建 PR。macOS 零步骤取消和工件上传超时按已有记录先重跑，再判断是否代码问题。
3. 015-7.3 VS Code 真实编辑器人工验收仍待 owner 执行，步骤如下：
   - `cargo build --release -p liannu-lsp`
   - `cd editors/vscode && npm install && npm run package`
   - 将当前平台二进制放入 `editors/vscode/bin/`，安装生成的 `vscode-liannu-0.1.0.vsix`
   - 在含 SQL 的工作区检查诊断、首行方言声明、配置继承、补全/悬停/大纲/语义高亮、解释与血缘命令、格式化配置和 JSON 配置补全。

## 长期约束

- 计划分析阈值只放在 `PlanInput.plan003_ratio_min`，不要重新加到 `PlanOptions` 或给绑定单独加参数。
- Go/Java 绑定的契约 128 位整数使用大整数；Node/WASM 对象接口对不能精确表示的 JS 整数拒绝输入，精确路径使用文本接口。
- 生成类型从生成器更新，不直接手改生成产物。仓内新契约文件要纳入同步门禁。
- 语言绑定、规则适配器和 CLI 流程优先复用现有类型与共享入口；静态登记符合项目约定，勿为封闭扩展点添加运行时插件。
