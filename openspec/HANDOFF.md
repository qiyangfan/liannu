# HANDOFF——会话交接（2026-12-17 收官快照）

> 用途：任何新会话/新实例从这里接手。读完后先看 [[仓记忆]]（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**

## 当前树状态

- **主树全门禁绿**：fmt / clippy(-D warnings) / cargo test **331 passed** / wasm32 零 IO / machete /
  `openspec validate --specs`（74 项）。全部改动已随本轮提交推送（见 docs/release-auth-log.md #26）。
- **未发布主版本线 3.0.0**（CHANGELOG 已记 017/018 两小节；版本号 3.0.0 vs 2.x owner 尚未拍板，
  发布需 owner 授权）。

## 已完成（本轮，2026-12-16～17）

- **018 计划分析全量落地并归档**：`src/explain/` + `src/interpret.rs`、C ABI 2、MCP/HTTP/LSP/VS Code/
  三绑定/演练场全链、`corpus/plans/` 31 案；规格 +27/~18/-7（explain 能力退役 → interpretation/
  query-plan-analysis）。
- **保障批次（010）收官**：KP-05 名字折叠证据对闭环（红 1/1610 → 19 处 ASCII 折叠修复 → 绿 0/430）；
  CTE 可见性修复（四引擎探针定口径：PG 未引号折叠/引号原文，SQLite/DuckDB 全折叠〔已知边缘〕，
  CH/MySQL 全精确）；增量评审补齐 adapt/profile 三处漏网折叠 + 5 条回归钉；变异全量基线
  1858 变异 88.9%（timeout 计检出）/84.4% 严格；fuzz 五目标 + Miri 零 UB（前轮）。
- **022-formal-verification-rescope 立项并归档**：全管线 Kani harness 按 owner 拍板剔除（概念上
  不可行——穷举展开全管线=用算圆周率位数证明无理数），形式化证明收敛为纯函数切口（KP-05 为
  样板），各性质承接层映射在 `src/proofs.rs` 文件头与规格。
- **010 档案 4.2/4.3 注记完成口径**。

## 待办（按优先级）

1. **021-autofix apply**（立项已 strict validate 过，0/13 任务未动工）：内核 autofix 纯函数 +
   STY.013/SEM.005 两修法先行 + CLI `liannu fix` + corpus/autofix 回放。
2. **019-jvm-go-bindings apply**（0/29）：JVM(FFM) 先于 Go(cgo)；待确认 Maven Central 账号（owner）、
   Windows cgo 矩阵。
3. **015 任务 7.3**：真实编辑器人工验收（owner 亲自）。
4. **3.0.0 发布**（owner 授权后）：版本号拍板 → python wheel 元数据对齐（pyproject.toml 仍是
   2.0.0，漂移待修）→ 逐注册表发布（crates.io/npm/MCP；流程坑见坑册 #30/#34/#35/#36）。
5. **019-workload-performance-analysis / 020-roadmap**：立项材料在，未实施，未拍板优先级。
6. **登记未修的折叠面批量项**（自洽无分歧，低优先）：catalog 去重键、registry、perf/semantic/
   adapt 限定符折叠的 ASCII 化统一；profile 引号不区分边缘；SQLite/DuckDB 引号折叠边缘。

## 操作要点（防重踩）

- **Kani**：验证跑影子 workspace `/tmp/liannu-verify`（sqlparser 关 recursive-protection；
  liannu/src 从全绿快照拷贝，改 proofs.rs 后手动 cp 回去）；harness 四生死线见坑册 #44。
  harness 只剩 KP-05，unwind 32。
- **变异基线**：`/tmp/liannu-mutants`（scripts/mutants-in-diff.sh；全量 1858 个约 5h）。
- **裁判/语料**：corpus/judges/ 七适配器（docker 走 public.ecr.aws 绕 DNS 投毒，坑册 #25）；
  判定重建用 corpus/tools/regen_judgments.py。
- **提交纪律**：中文单行 `type: 摘要`；对外动作记 docs/release-auth-log.md；CARGO_REGISTRY_TOKEN
  在 owner 环境，永不打印。
- **并行实例**：开工前 `find <目录> -mmin -30` 查外来改动 + 主树 `cargo check -p liannu` 绿才动手；
  撕扯态用快照 worktree 隔离（坑册 #39 影子树纪律）。
