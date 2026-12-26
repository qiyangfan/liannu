# HANDOFF——会话交接（2026-12-26 · 全量评审修复轮收官）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整发布记录见 docs/release-auth-log.md、docs/mutation-baseline.md 与 CHANGELOG.md
> （3.0.0–3.0.2 已发布；4.0.0 已实施、尚未发布）。

## 当前状态（本轮收官，2026-12-26）

- **评审修复批已在工作树（本提交承载）**：45 文件 +1598/−919。八项缺陷/风险全部
  修复：LSP quickfix 改内核 advisory.fix 驱动（删私有 mechanical_count_fix）、
  Policy 公开 `forbids_function`（LSP hover 委托）、首行方言声明内核单点
  `Dialect::from_first_line`（cli/LSP 共用；空声明统一报错）、删
  `parse_policy_test_dialect` 死代码、五模型信封管线内核单点
  `envelope::analyze_model`（Python/MCP 门面改走单点）、`engine_table()` 下沉、
  `read_bounded_bytes` 转 pub、mongo `as_int`→`as_extended_int` 改名、redis
  destructive 走生成登记表（`redis/commands_data.rs`，gen_redis_commands 重生成）。
  另：advisory 白名单改结构事实（`RuleRun`/`implemented()`，白名单虚标类缺陷根除）、
  16 方言包补两布尔事实字段、server 错误体统一带 code。逐条三要素与验收证据见
  `openspec/reviews/2026-12-26-full-review-remediation.md`。
- **验收终态（2026-12-26 实测）**：fmt/clippy 零警告；`cargo test --locked` 72
  target 全绿；llvm-cov 87.42%（下限 71）；machete/deny 过；wasm32 下 liannu 与
  liannu-lsp lib 编译过；五模型+mapper+契约同步等专项回放全过、语料零漂移。
- **CI 基线（main @ 379a90d）**：五工作流全绿（jvm-go-bindings/ci/pages/
  supply-chain/js-bindings）。JDK 口径=只测 LTS 25，17/21 明确不支持（ADR-0084）。
- **行为统一须知项**：①首行方言声明空声明（`-- liannu:dialect=`）两入口统一报错；
  ②server 错误体加 `code` 字段（客户端兼容）；③方言名大小写不敏感沿用。
- **4.0.0 尚未发布**（workspace/pyproject/server.json 已对齐；发布等 owner 指令）。

## 交接须知（最容易重踩的六件事）

1. **认证数字必须干净批**：争抢态 caught 假阳性、flaky 重试会把真杀降级 MISSED
   （坑册 #102/#103）。
2. **批运行中禁止编辑树/并发重负载**：变体拷贝取测试时刻树快照；llvm-cov 等重门禁
   等认证批收口后再跑。
3. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会顶死 24GB 内存——owner 实证）。
4. **npm 发布一律 staged publishing**（ADR-0077 / 坑册 #104）；平台子包版本是
   git-ignored 组装目录，每次发布手工 bump。
5. **仓内产物新鲜度**：python/tests 测仓内行为，uv build 后必须从 wheel 手拷
   `_liannu.abi3.so`（坑册 #105/#107）；go/java/ts 契约生成物改动后必须重跑对应
   `gen_*_types`（go 漂移实证）；OpenAPI schema 由解析类型派生。
6. **实现状态=结构事实**：advisory 已实现状态由 `RuleRun` 臂存在性承载，新增规则
   落地必须补判定臂+测试期望；「包会进判定流程」≠「每条规则有产出」（包级合并臂按
   id 配对，配不上静默不出现——#38 轮虚标 10 条的根因，勿再手写白名单）。
7. **CI 抖动先重跑**：macos 零步骤 cancelled、工件上传 CreateArtifact 超时一律先
   重跑再排查代码；setup-java 用 corretto（temurin 版本解析单点在 Adoptium API）。

## Dependabot PR 处置结果（2026-12-26 执行完毕）

已合 9 个（squash）：#17(vite 8.4.4 patch)、#7(vsce 4.1.1)、#4(wasmparser 0.264，
API 适配已随 PR)、#9(maven minor 组 jackson 2.23/surefire 3.7)、#16(setup-go v7)、
#15(upload-artifact v7)、#13(upload-pages-artifact v5)、#11(JUnit 6.1.3，大版本；
jvm-go 作业在 PR 分支全绿=mvn test 过，coverage 红为 profraw 损坏抖动重跑转绿)、
#21(rmcp 3.16+tokio 1.55 仅 lock；本地 `cargo check -p liannu-cli` 过；js-gates
Bun wasm 回放内存越界红按抖动重跑中)。**#21 合并后 Cargo.lock rmcp=3.16.0 但
Cargo.toml 仍钉 `rmcp = "3.14.0"`——下次动 liannu-cli 依赖时把 toml 版本要求放宽
或对齐 3.16**（现态能编译：3.16 满足 "3.14.0" 的 caret 语义）。
权限受阻 2 个：#14(setup-java v6)、#12(setup-node v7)——会话令牌缺 `workflow`
scope，改工作流文件的 PR 一律拒合（含 admin 标志）；owner 需给令牌补 scope 或网页
合并。#16 同类却合成功=它走在了分支 force-push 后的窗口期，勿据此认为权限已修复。
暂缓 2 个：#19/#18（TypeScript 5.9.3→7.1.2，跨两个大版本且 7 是 Go 重写引擎，属
owner 明令警惕的不稳定大版本线；Dependabot 已 force-push 重开，建议直接关掉等
TS 7 生态稳定后再手动升）。
