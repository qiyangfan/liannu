# HANDOFF——会话交接（2026-12-24 · 4.0.0 全量实施归档轮）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整发布记录见 docs/release-auth-log.md、docs/mutation-baseline.md 与 CHANGELOG.md
> （3.0.0–4.0.0；4.0.0 尚未发布）。

## 当前状态（本轮收官，2026-12-24）

- **OpenSpec 活跃 change 清零**：031–046 十六个 change 全部实施完毕并归档
  （归档序 031→…→046；031/035 因 delta 与主规格逐条全同走 `--skip-specs`）。
  `openspec validate --all --strict` **81/81**（纯主规格）。
- **4.0.0 全量实施已在工作树**（本提交承载）：多模型证据外壳与四模型（031–037）、
  formatter CTE/换行（038/039）、HTTP 旧四路由（040）、semver 门禁（041）、
  Memcached 全链（042–045）、Python 分析面补齐（046）、HTTP 契约文档单一来源化
  与 429 限速、全门禁验收与三轮评审修复。**4.0.0 尚未发布**（workspace/pyproject/
  server.json 已对齐 4.0.0；3.0.2 仍是最新发布版；发布等 owner 指令）。
- **推送与 CI 终态**：559e1e7（feat 全量）+ 9f6f011（auth-log #37）+ 87801d5
  （CI 首红修复）已推 main；**五工作流在 87801d5 全绿**（ci/pages/supply-chain/
  js-bindings/jvm-go-bindings）。首红两根因：js-bindings=TS2456 递归类型别名
  `Record<string,T>` 自引用立即求值位（gen_ts_types 改内联 `{ [key: string]: T }`
  并更新语义钉子——ts_types_sync 只钉文本一致，TS2456 只有 CI 的 tsc 严格门才红，
  修生成器必须同步钉子）；jvm-go=macos runner 零步骤 cancelled（#29 同款抖动，
  同矩阵新提交全绿实证非代码问题）。
- **全门禁终态（收官实测）**：`cargo fmt --check` ✓；`cargo clippy --all-targets
  -- -D warnings` ✓；`cargo test --locked` ✓（71 test-target）；llvm-cov 行覆盖
  **87.07%**（红线 71）；`cargo machete` ✓；`cargo deny check` ✓；wasm32 双检查 ✓；
  Python **2177**（uv build→wheel 手拷 `.so`）；Node **69**；WASM Node 回放 **63** +
  import_guard 3；server **25**（含 429/health 豁免钉子）；`openspec validate
  --all --strict` 81/81。

## 三项遗留裁决与二次评审（2026-12-24，owner「你来裁决」授权）

1. `docs/capabilities.md` 更新至 031–046（五模型、覆盖率 87.07%、96→81 项口径、
   HTTP 段）；顺带修 Python 示例误用 Node 方法名 `check_text` 的真错误。
2. **HTTP 429 兑现**：liannu-server `Arc<Semaphore>` 并发限速（默认 32 与 MCP 同值、
   立即拒绝不排队），层序 body-limit→rate-limit→dup-key，稳定码 `RATE_LIMITED`；
   `/v1/health` 豁免（liveness 探针不节流，防编排器误重启）；13 条 POST 路由
   OpenAPI 补 429。
3. **Python 门面补齐（046）**：`Engine.analyze/lineage/catalog/format` 四方法
   （镜像 napi 同名实现；format= `format/1` 绑定契约，CLI `--json` 逐语句信封是
   展示层口径，012 D2）；**catalog 必须 `py.detach`**（评审轮补，GIL「各调用」条款）。

## 二次评审修复（同日，评三轮新增面）

① `PyEngine.catalog` 补 detach；② 429 health 豁免 + 测试钉子；③ 046 delta 恢复
被缩短删掉的语义 SHALL 句（strict 只比场景名，正文语义丢失校验器防不住——归档
保真须人工对照）。**归档实操坑**：MODIFIED delta 缺主规格场景名会被拒（037 归档
给主规格 sync 进两个模型场景后，045/046 逐一补齐才归档）；delta 与主规格逐条全同
时用 `--skip-specs`（031/035）。

## Memcached 关键口径（043–045 沉淀）

- 冻结 1.6.47（2026-12-12）；`protocol.txt @1.6.47` 唯一规范源，快照在
  `corpus/memcached/metadata/`；命令名大小写敏感；登记表手写人工甄别，机器化下限
  =登记名溯源守卫测试（42 条逐条锚定冻结文档，5 条例外含出处断言）。
- 规则码集差异理由与证据链在 ADR-0001 篇末 ADR-0087。
- CLI 退出码 0/1/2；MCP 第 18 工具；HTTP `POST /v1/memcached` + 共享 `API_ROUTES`
  驱动的 `GET /v1/openapi.json`（schema 从解析用 Rust 类型派生，契约单一来源；
  唯一占位=workload 请求体，wire 契约登记属 019 面待立项）。

## 交接须知（最容易重踩的五件事）

1. **认证数字必须干净批**：争抢态 caught 假阳性、flaky 重试会把真杀降级 MISSED
   （坑册 #102/#103）。
2. **批运行中禁止编辑树/并发重负载**：变体拷贝取测试时刻树快照；llvm-cov 等重门禁
   等认证批收口后再跑。
3. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会顶死 24GB 内存——owner 实证）。
4. **npm 发布一律 staged publishing**（ADR-0077 / 坑册 #104）；平台子包版本是
   git-ignored 组装目录，每次发布手工 bump。
5. **仓内产物新鲜度**：python/tests 测仓内行为，uv build 后必须从 wheel 手拷
   `_liannu.abi3.so`（坑册 #107）；go/java/ts 契约生成物改动后必须重跑对应
   `gen_*_types`（go 漂移实证）；OpenAPI schema 由解析类型派生，改 handler 解析
   必须同步类型。
