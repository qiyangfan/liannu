# HANDOFF——会话交接（2026-12-28 · 全量评审修复二期与计划阈值共享入参）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整发布记录见 docs/release-auth-log.md、docs/mutation-baseline.md 与 CHANGELOG.md
> （3.0.0–3.0.2 已发布；**4.0.0 已实施、尚未发布**）。

## 本提交承载了什么（一个提交，rebase 在 ce94e8a 之上）

1. **全量评审修复批（2026-12-28，96 文件 +2363/−404）**：报告归档
   `openspec/reviews/2026-12-28-full-review-remediation.md`。安全与正确性主修：
   普通子查询建立独立解析作用域（相关子查询仍逐层上查），歧义列引用在列级权限
   中 fail-closed 拒绝（消除敏感列漏拦）；工作负载 `i128` 对齐溢出无法比较阈值时
   置缺口标记，结果至少 `BLOCKED`，同步修正十进制输入边界；Node/WASM 对象接口
   拒绝超出 JS 安全整数的工作负载系数（提示改用 `workload_text()`，精确文本接口
   保持原值）。跨绑定的并发与数值修复：Go/Java 关闭句柄等待在途原生调用（读写锁
   与在途计数）；Go `Decimal.Coefficient` 改 `*big.Int`、Java 改 `BigInteger` 承载
   完整 128 位，生成器与回放同步。其余：分享链接压缩输入/解压结果上限 2 MiB 且
   分块读取；CLI `--root` 高于主目录时配置查找截断在主目录；LSP 实现
   `textDocument/completion`、未先 `shutdown` 的 `exit` 返回非零、每文档配置继承；
   mapper include 缺失/循环时语句与文件标为未完整分析、占位符扫描改线性游标；
   C 工作负载接口拒绝空 `out_report`；Node 包类型入口与发布清单统一到
   `binding.d.ts`；HTTP OpenAPI 补齐 workload 请求 Schema；契约同步测试覆盖全部
   生成 Schema；性能回退脚本缺少基线基准时非零退出；工作区既有的 CLI 显式方言
   优先级、配置数值范围校验与 Python 类型桩补齐一并复核入库。
2. **计划阈值收进共享入参**：`PlanInput` 新增可选 `plan003_ratio_min:
   Option<u32>`，从 `PlanOptions` 删除；CLI 与 MCP 把参数写入输入信封，HTTP、LSP、
   C 与 Python/Node/WASM/Go/Java 绑定读取同一 JSON 字段，无各自额外参数。删除
   `corpus/plans/expected-default.jsonl` 与各绑定跳过阈值案例的逻辑，四条带阈值
   计划语料由全部入口逐字节回放。契约 Schema、生成类型、MCP 工具入参与规格同步。
3. **CI 与发布门禁（owner 已授权改工作流）**：`release.yml` 通过 `workflow_call`
   复用 js-bindings / jvm-go-bindings，上传作业依赖这些门禁；全部引用固定到核实过
   的 commit SHA（setup-java v6.3.0、setup-go v7.1.0 与主分支 Dependabot 升级后的
   setup-node v7.2.0 并存）。新增 `.github/workflows/assurance.yml` 并接入
   `gates.yml`：主门禁运行快速模糊测试（5 目标）、Miri 回放、Kani 证明、改动变异
   评分；每日调度运行长时模糊测试与 24 分片全量变异计分。新增
   `scripts/kani-gate.sh`、`scripts/mutant_score.py`、`scripts/test_bench_regression.py`。
4. **文档与规格**：移除 `dialect_tier` 保留说法、实验档开关与旧 schema 白名单口径；
   计划规格写明阈值由共享计划输入承载；CHANGELOG 4.0.0 更新破坏性变更与修复条目。

## 验收终态（2026-12-28 实测）

- fmt/clippy 零警告；`cargo test --locked --workspace` 全绿；llvm-cov **87.79%**
  （下限 71）；machete/deny 过；wasm32 检查（liannu + liannu-lsp lib）过。
- 绑定与语料：Python 重新构建 wheel 后 `PYTHONPATH=python pytest -q python/tests`
  **2188**；Node 回放 **71**；WASM node/bun/deno **63×3**、Chromium **2/2**；
  Go `go test -race ./...` 过；Java Maven 测试过；Playground **7**；
  计划阈值四条语料在各入口逐字节一致。
- 安全门禁：Kani **430** 项检查 0 失败；Miri 过；模糊测试快速运行 **2827** 次无
  崩溃；`actionlint` 与全部工作流 YAML 解析过。
- 本轮 rebase 到 `ce94e8a` 时仅 `jvm-go-bindings.yml` 的 setup-java 行冲突，保留
  Dependabot 的 v6 与固定 SHA 并集；推送后以主分支 CI 终判。

## CI 基线

- 主分支 `ci.yml` 调用可复用 `gates.yml`，其中 `assurance` 会跑 Kani/Miri/快速
  fuzz/改动变异评分，耗时明显长于旧基线；每日 02:00 UTC 另有长时 fuzz 与全量变异
  计分。查批用 `gh run list --commit <全SHA>` 并按 job 下钻。
- 已知抖动：macos 零步骤 cancelled、工件上传超时——先重跑再排查代码。
- workflow 变更 PR：merge 不受令牌 workflow scope 限制，update-branch 才会拒绝。

## 交接须知（最容易重踩的七件事）

1. **阈值只有一条路**：计划分析阈值只认 `PlanInput.plan003_ratio_min`（`u32`），
   不存在 `PlanOptions` 字段；新增入口直接传共享 JSON 信封，不要再为语言绑定加
   单独参数或跳过语料。
2. **大整数边界**：Go/Java 生成类型按契约 `int128` 用大整数；直接改生成器再重跑
   `gen_go_types` / `gen_java_types`，勿手改 `types_gen.go` / `LiannuTypes.java`。
   Node/WASM 对象接口对大整数 fail-closed，精确输入输出走文本接口。
3. **认证数字必须干净批**：争抢态 caught 假阳性、flaky 重试会把真杀降级 MISSED
   （坑册 #102/#103）。批运行中禁止编辑树/并发重负载。
4. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会顶死 24GB 内存——owner 实证）。
5. **npm 发布一律 staged publishing**（ADR-0077 / 坑册 #104）；PyPI 发布走
   release.yml（ADR-0101，tag 触发 + 人工批准）。
6. **仓内产物新鲜度**：python/tests 测仓内行为，uv build 后必须从 wheel 手拷
   `_liannu.abi3.so`（坑册 #105/#107）；contracts/ 新增 schema 文件在未提交状态会
   让 maturin sdist 失败（按 git 追踪文件收集）——提交即自愈。
7. **配置发现三口径**：就近发现逐目录 `.liannu.yaml` 优先 `.liannu.json` 兜底；
   主目录封顶（含显式 `--root` 高于主目录时截断）；路径比较一律 canonicalize。

## 待 owner 裁决挂账

- **015-7.3 真实编辑器人工验收**（ADR-0089 指定保留在 HANDOFF）：VS Code 扩展在
  真实编辑器里的人工验收从未执行过（CI 只覆盖协议回放与桌面二进制一致性）。
  机器可证的都已绿，差的是人眼：
  ```sh
  cargo build --release -p liannu-lsp
  cd editors/vscode && npm install && npm run package
  code --install-extension vscode-liannu-0.1.0.vsix   # bin/ 里放当前平台二进制
  ```
  打开任意含 SQL 的工作区逐项验收（每项记 pass/fail 回填此处）：
  1. 诊断：`SELECT * FROM t` 出 PERF.001 warning；坏策略文件（错列选择器/重复键）
     只降级为一条错误诊断，服务器不崩、不判。
  2. 首行声明 `-- liannu:dialect=mysql` 切方言，保存即重诊。
  3. `.liannu.yaml`：`dialects: { "mig/": oracle }` 对 mig/ 下文档生效；
     未登记方言只出一条配置错误诊断。
  4. 大纲/悬停/语义高亮/补全面板正常；命令面板 liannu: 解释 SQL、血缘 Mermaid 可出图。
  5. 格式化吃配置 `format` 段（如 keyword_case: lower）。
  6. `.liannu.json` 的编辑器补全/校验（jsonValidation，无需设置）。

### 已出账（记录留痕）

- 2026-12-28 全量评审确认缺陷已全部修复入库；无外部资源阻塞项。计划阈值缺少
  公开入参属于已证实缺口，已按 owner 指令收进共享 `PlanInput` 修复。

## Dependabot

- **2026-12-28 收官轮处置（6 合 / 2 暂缓）**：已合 #22（Cargo.lock 组）、#23
  （deploy-pages 5.0.1）、#24（playground vite）、#25（root napi-rs/cli +
  playwright）、#14（setup-java v6）、#12（setup-node v7.2.0）。本评审批在
  `ce94e8a` 之上 rebase 并保留所有新版本与固定 SHA。
- 暂缓 2 个：#19/#18（TypeScript 5.9.3→7.1.2——TS 7 是 Go 重写引擎、不稳定大版本
  线，等生态稳定再手动升，建议直接关掉）。
- **#21 遗留**：Cargo.lock rmcp 3.17，Cargo.toml 仍钉 `rmcp = "3.14.0"`（caret
  满足，能编译）——下次动 liannu-cli 依赖时放宽或对齐。

## 本轮 CI 纪实（892f729 推送后实测）

- `ci`、`js-bindings`、`jvm-go-bindings`、`pages`、`supply-chain` 五个工作流在
  `892f729` 上最终全绿。`ci` 含新接入的 assurance：gates/coverage/min-rust、
  Kani、Miri、五个 fuzz 目标（各快速 10 分钟）、mutation-diff 全部通过；夜间全量
  变异分片按时未触发（skipped 符合预期）。
- `js-bindings` 的 `napi-build (macos-latest)` 首跑零步骤 cancelled（runner 未
  分配，老病），`gh run rerun --failed` 重跑后通过；其余作业一次通过。
- 该轮 `pages` 首次随新工作流构建发布成功；无代码修复，仅 docs 留痕提交跟进。
