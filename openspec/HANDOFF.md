# HANDOFF——会话交接（2026-12-25 · 复审修正与收敛批收官轮）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 完整发布记录见 docs/release-auth-log.md、docs/mutation-baseline.md 与 CHANGELOG.md
> （3.0.0–3.0.2 已发布；4.0.0 已实施、尚未发布）。

## 当前状态（本轮收官，2026-12-25）

- **收敛批已在工作树（本提交承载）**：15 文件 +478/−509。核心手法=抽公共函数替代
  复制：envelope `validate_declaration`/`size_overflow`（五模型一行调用）、CLI
  `run_envelope_pipeline`（五入口信封管线骨架）、server `resolve(dialect)`（五处
  「方言解析+引擎查找」两步合一）、engine.rs `guard_dispatch`（CLI/server 双调用点）、
  perf.rs `complete_table_gate`（五处目录门槛收敛）、liannu-c `policy_op_skeleton`
  （四入口骨架）。全部行为等价：错误文案逐字节保留（server 方言错误统一为带方言名的
  `unknown dialect "{dialect}"`，测试只钉状态码与错误码，兼容），对外契约零变化
  （`implemented` 字段未实现时省略序列化，wasm/node/python 直接序列化无冻结期望）。
- **复审实锤修正（本轮唯一缺陷）**：`advisory.rs` 的 `IMPLEMENTED_RULES` 白名单虚标
  ——SEM 全 15 条标已实现，但 SEM.004/006/007/008/009/010/011/012/014/015 十条全仓
  无判定代码（semantic::check 只产出 001/002/003/013，005 走 fix_scan 草稿通道；包级
  合并臂按 id 配对、配不上静默不出现，测试原来钉不住）。已改 53 条真实清单（SEM 5 条
  +CNT 7+PERF 39+STY.013+MIG.001），`tests/advisory.rs`
  `implemented_flag_matches_dispatch_arms` 期望与 `docs/rules.md` 实现面口径（63→53
  条）同步。**给这 10 条补实现时必须同步改白名单+测试期望两处**（测试注释已钉纪律）。
- **验收终态（收官实测）**：fmt/clippy 零警告；`cargo test --locked -p liannu` 39
  target 全绿（含 668 单测）；五模型回放（mongo/es/milvus/memcached/redis）+
  perf_corpus + autofix/workload/corpus/envelope 回放 + liannu-cli mcp_gates/mcp_stdio
  全过；语料零漂移（冻结期望 4.0.0 对齐，本批无新差异）；`openspec validate --all
  --strict` 81/81。
- **CI 终态（本轮收官，五工作流全绿）**：061f107 上 ci/pages/supply-chain/
  js-bindings/jvm-go-bindings 全部 success。本轮 CI 三连红的定性：①80cfd77 首红
  两处——js-bindings=macos-15-intel 上传工件 CreateArtifact 五连超时（纯基础设施，
  重跑即绿）；jvm-go=Adoptium API（temurin 发行版的版本解析入口）因安全事件主动
  下线，Set up JDK 22 拿到对方「API temporarily offline」页，两作业连挂两轮；
  ②f3aa8be 换 zulu 后 JVM 侧 ubuntu 22/25 全绿（zulu 实证可用），但 macos 作业
  仍零步骤 cancelled（#29/#37 同款机器抖动）且 js-bindings macos-latest 同病；
  ③061f107 按 owner 指令换 corretto 后 jvm-go-bindings 四作业一次全绿（corretto
  实证可用），js-bindings 重跑后绿（macos 抖动为运行器层，重跑即恢复）。
  **教训沉淀**：macos 零步骤 cancelled 与工件上传超时一律先重跑再排查代码；
  setup-java 的发行版可换（corretto/zulu 均不依赖 Adoptium API），temurin 虽最
  主流但其版本解析单点在 Adoptium，API 宕机时 CI 必红。
- **OpenSpec 活跃 change 清零维持**：031–046 十六个 change 已全部归档（上轮），本轮
  收敛批是归档后的质量批，未新立 change。
- **JDK 口径收敛（2026-12-25 晚，owner 定，6d61825+1bc0b07 已推）**：CI 矩阵
  java: [22,25]→[25]（22 非 LTS 已停支持）；对外口径=需 JDK 22+（FFM 平台硬下限
  JEP 454），官方支持只认 LTS 25，17/21 明确不支持（17 孵化器 API 不同源，21
  需 --enable-preview 且 API 漂移，库不带预览分发；jar 未发布无历史消费者）；
  maven.compiler.release 仍 22 保低版本可跑。已写进 ADR-0084 与 capabilities.md，
  防后人把 22 加回矩阵。
- **4.0.0 尚未发布**（workspace/pyproject/server.json 已对齐 4.0.0；3.0.2 仍是最新
  发布版；发布等 owner 指令）。上轮 559e1e7+9f6f011+87801d5 已推 main 且五工作流全绿。

## 上轮沉淀（2026-12-24，详见 release-auth-log #37）

- 4.0.0 全量实施：多模型证据外壳与四模型（031–037）、formatter CTE/换行（038/039）、
  HTTP 旧四路由（040）、semver 门禁（041）、Memcached 全链（042–045）、Python 分析面
  （046）；HTTP 429 限速（RATE_LIMITED，health 豁免）；契约文档单一来源化（OpenAPI
  schema 从解析类型派生，改 handler 解析必须同步类型）。
- CI 首红两根因：js-bindings=TS2456 递归类型别名（gen_ts_types 改内联索引签名+钉子
  同步）；jvm-go=macos runner 零步骤 cancelled（非代码问题）。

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
6. **实现状态白名单纪律**：`IMPLEMENTED_RULES` 与判定产出源一一对应，新增规则落地
   追加 id 时必须同时补判定产出+测试期望；「包会进判定流程」≠「每条规则有产出」
   （包级合并臂按 id 配对，配不上静默不出现——本轮虚标 10 条的根因）。
