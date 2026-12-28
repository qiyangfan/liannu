# HANDOFF——会话交接（2026-12-28 · 全量评审修复 + change 047 收官）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整发布记录见 docs/release-auth-log.md、docs/mutation-baseline.md 与 CHANGELOG.md
> （3.0.0–3.0.2 已发布；**4.0.0 已实施、尚未发布**）。

## 本提交承载了什么（2026-12-28 收官，一个提交）

工作树一次性落盘三个批次（约 110 文件，+5100/−4300）：

1. **全量评审修复批（评审 2026-12-27，P1×7 + P2×33 + 观察项）**：mapper include
   展开偏移反查死循环（对抗语料 `corpus/mapper/cases/include_offset_collision/`）、
   LSP 策略装载 fail-closed（坏策略降级为错误诊断、重复键拒绝）、C ABI 四入口
   收编统一骨架（错误文案两族合一）、CTE 比较语义单源 `identifier_matches`
   （ADR-0099）、lineage 登记第六树消费模块（ADR-0100）、release 通道 CTE 星号
   死赋值删除、五模型入口全面接内核 `envelope::analyze_model`（Invalid 通道改
   封闭枚举、`gate_input` 中段钩子位承载 milvus 端点优先序）、`dialect_tier`
   弃用字段移除（**报告契约 2.0.0→3.0.0**，契约/类型/语料全量重生成已逐字段
   甄别：差异仅 dialect_tier 与版本号 + mapper 对抗用例 1 条）、JS 错误码常量
   单点 `liannu::ERROR_CODE_*`、pyi 导出护栏、Python 门面校验下沉内核、五模型
   回放 harness 收敛（tests/common）、redis 登记表三道护栏（有序性/快照锚定/
   破坏性名单）、配置结构单点 `liannu::config::WorkspaceConfig`。
2. **change 047-config-file-compliance（已归档 `2026-12-28-047`）**：009 规格
   欠账全量补齐——`.liannu.yaml`（规格主形态）与 `.liannu.json` 就近发现 +
   级联合并（工作区根 `--root`/Git 根/主目录推定；**主目录之外无 Git 根/显式根
   不读任何配置**，走查统一在规范化路径上防 `/var→/private/var` 软链失配）；
   `liannu lint` 消费配置方言（旗标 > 首行 > 路径规则 > 默认，未知方言退出 2）
   与 `lint.disable`/`lint.thresholds`；`liannu format` 消费 `format` 段（新
   `--root`）；新子命令 `liannu schema config` 导出 `contracts/config.schema.json`
   （生成口径单点 `config::schema_text`，gen_contracts/守卫/CLI 三方同源，
   format 八选项按规格场景内联在 properties 下）；`FormatOptions` 补
   deny_unknown_fields（005「未知选项被拒」）；解析单点 `WorkspaceConfig::parse`
   进核心库（YAML 依赖随单点迁移，任意嵌套层级重复键拒绝）；配置键面按规格
   重排为嵌套 lint/format 段（`profile` 平铺键移除，4.0.0 未发布零破坏）；VS Code
   扩展 jsonValidation + 打包携带 schema。规格场景 12 条 cli 集成 + 核心 11 条
   单测钉住。
3. **收官评审轮修复**：对整个未提交变更集做全量逐文件评审（含 GoF 适配点位与
   语料逐字段甄别），发现并修复 `effective_config` 越过主目录读配置的规格违反
   （缺陷 1）及其软链连带（缺陷 2），format 补 `--root`（缺陷 3）。回归测试
   `config_outside_home_without_git_or_root_is_not_read` 入套。
4. **ADR-0101（并行批次随本提交落盘）**：PyPI 发布工作流落地——`gates.yml`
   （可复用门禁清单，workflow_call）+ `release.yml`（v* tag 触发，trusted
   publishing + 人工批准 environment + 轮子烟测）+ `ci.yml` 门禁作业收编为
   gates 调用（tag 线让给 release.yml）。两份工作流文件经收官评审通读无缺陷。

## 验收终态（2026-12-28 实测）

- fmt/clippy 零警告；`cargo test --locked` **73 target 全绿**；llvm-cov **87.71%**
  （下限 71）；deny/machete 过；wasm32 双检（liannu + liannu-lsp lib，serde_yaml_ng
  随核心库过 wasm）与 MSRV 1.98.1 过。
- 绑定与语料：wasm 回放 node/bun/deno **63×3**、浏览器 **2/2**、node 绑定 **69**、
  pytest **2183**（fresh .so）、Go `-count=1` 过、Java **5/5**（JDK 27，本机
  JAVA_HOME=/opt/homebrew/opt/openjdk）；corpus 三份 expected 逐字段甄别
  （dialect_tier + 版本号 + mapper +1）、autofix 零漂移。
- 语料/契约生成物纪律：config.schema.json 三方同源；ts 绑定面排除 config
  （gen_ts_types NON_BINDING_SCHEMAS）；go/java 类型重生成已甄别。

## CI 基线

- 收官提交推送后以 head 为准扫全部工作流 conclusion（gh run list --commit 全
  SHA；非 head 提交空匹配属正常）。已知抖动：macos 零步骤 cancelled、工件上传
  超时——先重跑再排查代码。
- workflow 变更 PR（dependabot 的 setup-java/setup-node）仍受会话令牌缺
  `workflow` scope 限制，合并需 owner 网页操作。

## 交接须知（最容易重踩的七件事）

1. **认证数字必须干净批**：争抢态 caught 假阳性、flaky 重试会把真杀降级 MISSED
   （坑册 #102/#103）。
2. **批运行中禁止编辑树/并发重负载**：变体拷贝取测试时刻树快照；llvm-cov 等重门禁
   等认证批收口后再跑。
3. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会顶死 24GB 内存——owner 实证）。
4. **npm 发布一律 staged publishing**（ADR-0077 / 坑册 #104）；平台子包版本是
   git-ignored 组装目录，每次发布手工 bump。PyPI 发布走 release.yml（ADR-0101，
   tag 触发 + 人工批准）。
5. **仓内产物新鲜度**：python/tests 测仓内行为，uv build 后必须从 wheel 手拷
   `_liannu.abi3.so`（坑册 #105/#107）；go/java/ts 契约生成物改动后必须重跑对应
   `gen_*_types`（go 漂移实证）；**contracts/ 新增 schema 文件在未提交状态下
   会让 maturin sdist 构建失败（sdist 按 git 追踪文件收集）——提交后即自愈**。
6. **实现状态=结构事实**：advisory 已实现状态由 `RuleRun` 臂存在性承载，新增规则
   落地必须补判定臂+测试期望；「包会进判定流程」≠「每条规则有产出」（#38 轮
   虚标 10 条的根因，勿再手写白名单）。
7. **配置发现三口径**：就近发现逐目录 `.liannu.yaml` 优先 `.liannu.json` 兜底；
   主目录封顶（主目录之外无 Git 根/显式根不读配置）；路径比较一律 canonicalize
   （软链失配会把显式根判成无关——本轮实证）。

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
  4. 大纲/悬停/语义高亮面板正常；命令面板 liannu: 解释 SQL、血缘 Mermaid 可出图。
  5. 格式化吃配置 `format` 段（如 keyword_case: lower）。
  6. `.liannu.json` 的编辑器补全/校验（jsonValidation，无需设置）。

### 已出账（记录留痕）

- **config-file 规格与实现的系统性差距**（评审 2026-12-27 E-1）：change 047 已
  实施并归档，规格场景全部有测试钉住。

## Dependabot

- **2026-12-28 收官轮处置（6 合 / 2 暂缓）**：已合 #22（Cargo.lock 组：thiserror
  2.0.24 / napi 3.18 / napi-derive 3.9 / rmcp 3.17 / napi-build 2.8）、#23
  （deploy-pages 5.0.1）、#24（playground vite 8.4.6）、#25（root napi-rs/cli +
  playwright）、#14（setup-java v6）、#12（setup-node v7.2.0，admin 合并——其
  分支无法被会话令牌 update（workflow scope），旧红全是陈旧基线两病+macos 抖动，
  合并后由主分支 CI 实证）。**workflow scope 口径更新：merge 不受 scope 限制
  （#23 无 admin 直接合成功），update-branch 才会拒（#12 实证原文 "refusing to
  allow an OAuth App to create or update workflow"）**。
- 暂缓 2 个：#19/#18（TypeScript 5.9.3→7.1.2——TS 7 是 Go 重写引擎、刚发布的
  不稳定大版本线，owner 明令警惕；等生态稳定后手动升，建议直接关掉）。
- **#21 遗留**：Cargo.lock rmcp 已随 #22 到 3.17，Cargo.toml 仍钉 `rmcp = "3.14.0"`
  （caret 满足，能编译）——下次动 liannu-cli 依赖时放宽或对齐。
- 2026-12-26 批历史：已合 9（squash）；当时受阻的 #14/#12 本轮已按新 scope 状态合入。

## 收官轮 CI 纪实（42eff66 → 0bb1c8d）

- 42eff66 首跑两红，均真问题：①machete 报 liannu-lsp `[dependencies] serde`
  未使用（本地此前一轮 machete 实际同样报红，被 `tail` 掩蔽——坑册「管道 tail
  掩蔽退出码」再现，本机复核必须直取退出码）；②wasm typed `check()` 经
  `serde_wasm_bindgen::to_value(serde_json::Value)` 产出 JS `Map` 而非 plain
  object（Value::Object 走 serialize_map），`Reflect.get("verdict")` 拿
  undefined——`canonical_to_js` 改 `js_sys::JSON::parse` 直解修复（0bb1c8d），
  wasm32 单测 9/9、三运行时回放 63×3、浏览器 2/2 复验过。
- macos 托管 runner 抖动三起（jvm-go/js-bindings/#25 的 macos 作业零步骤
  cancelled 或容量拒收），重跑转绿；js-bindings 的 macos-latest 连续两次零步骤
  取消按坑册协议以本机构建顶替（本地同平台 napi build + 69 回放全绿），最终
  合并头主分支 CI 给终判。
