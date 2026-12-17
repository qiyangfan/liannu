# HANDOFF——会话交接（2026-12-17 收官快照 · 四 change 归档轮）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**

## 当前树状态

- **主规格 75 项 validate 全过**；openspec active 只剩 `2026-12-17-023-identifier-matching-semantics`
  （立项已 strict validate 过，0/17 未实施，等 owner 发令）。
- **021/019×2/020 四 change 已实施完毕并归档**（archive/ 六件：018、019×2、020、021、022）。
- **全仓门禁绿**（归档前最后一轮）：fmt / clippy(-D warnings) / `cargo test --locked --workspace`
  **50 套全过** / llvm-cov **82.55%**（≥71）/ wasm32 零 IO 双 check / machete / deny /
  MSRV 1.98.1 workspace check / JVM mvn 4/4 / Go test / Node 19/19 / WASM 14/14 /
  Python 2111 / MCP 9+9 / server 9/9。
- **未发布主版本线 3.0.0**（CHANGELOG 未发布段已含 010/017/018/019/021；发布号与时机 owner 拍板）。

## 本轮（2026-12-17）落地清单

- **021-autofix**：内核 `liannu::autofix`（分组/重叠放弃/复检回滚/幂等）、STY.013 safe +
  SEM.005 unsafe、CLI `liannu fix`、`corpus/autofix/` 8 案、ADR-0082。
- **019-jvm-go-bindings**：C 面加式扩展（ABI 2）、`java/` FFM（JDK22+）、`go/` cgo、
  类型生成器 + 同步守卫、CI `jvm-go-bindings.yml`、ADR-0083/0084/0085。
- **019-workload**：内核 `liannu::workload`（`workload-analysis/1`）十入口逐字节、CLI `workload`
  （main.rs needs_stdin 补 Workload 分支——管道输入曾失效）、`--collect` fail-closed、
  `corpus/workload/` 10 案、ADR-0086。实施中对照 spec 补齐 related_evidence 与 observed_input
  两特性；单位不兼容修正为报告级 ERROR。
- **020-roadmap**：project.md 定位=「AI 应用数据访问分析内核」、blueprint 第 15 节（103 卡片
  映射 + P1/P2/P3/范围外）、ADR-0087。
- **评审轮修复（三缺陷，回归测试先行）**：①`fix_scan` 字面量搜索起点 bug——`COUNT (1)`
  空白形态漏修（起点写死 i+2 落回括号自身）；②`jvm-go-bindings.yml` cargo build 缺 `--locked`；
  ③`docs/adr/README.md` 17 处旧索引链接断裂（缺 `ADR-` 前缀）。
- **折叠批**：catalog/registry/semantic/adapt 四模块 29 处 Unicode 折叠统一 ASCII
  （`to_ascii_lowercase`/`eq_ignore_ascii_case`），全语料回放逐字节不变。
- **023 立项**：proposal/design/tasks/specs delta + research.md（14 方言标识符匹配语义官方
  证据表）——strict validate 过，未实施。

## 待办（按优先级）

1. **023-identifier-matching-semantics 实施**（owner 发令后）：方言包标识符匹配语义事实 +
   三调用点统一（resolve/catalog/profile）+ `find_table` 签名破坏（Rust API，入 3.0.0）+
   对抗语料矩阵；materials 在 `changes/2026-12-17-023-*/`。
2. **015 任务 7.3**：真实编辑器人工验收（owner 亲自）。
3. **3.0.0 发布**（owner 授权后）：版本号拍板 → pyproject.toml 2.0.0 漂移对齐 → 逐注册表发布
   （crates.io/npm/MCP；Maven Central 账号=owner 侧前置；流程坑见坑册 #30/#34/#35/#36）。
4. **登记未修**（范围外，需裁决）：①registry 静态表 4 个混合大小写函数名（`RI_FKey_*`）
   Strict 模式按未知函数拦（fail-closed 方向，非放行漏洞）；②profile 引号不区分边缘、
   SQLite/DuckDB 引号折叠边缘——已由 023 立项整体承接（实施 023 即消）。

## 已终态、勿再当欠账

- 018-3.6 JVM/Go 计划分析：随 019 绑定落地并回放验证（archive 注记已勾）。
- 018-3.9 REPL `:interpret`/`:explain`：宿主 REPL 裁决不做，随裁决关闭。
- KP-05 注册的自洽折叠面批量项：本轮已修复。
- 评审三缺陷（COUNT 空白形态 / CI --locked / ADR 链接）：已修复并验证。

## 操作要点（防重踩）

- **Kani**：影子 workspace `/tmp/liannu-verify`；harness 只剩 KP-05，unwind 32，生死线见坑册 #44。
- **裁判/语料**：corpus/judges/ 七适配器（docker 走 public.ecr.aws，坑册 #25）。
- **提交纪律**：中文单行 `type: 摘要`；对外动作记 docs/release-auth-log.md；CARGO_REGISTRY_TOKEN
  在 owner 环境，永不打印。
- **本轮实施坑（详见仓记忆 project-state）**：napi 每方法须显式 `js_name` 保蛇形；.mjs 追加块勿
  重复 import；逐字节比较用 `*_text`；python facade 传 dict；maturin=uv+VIRTUAL_ENV+--no-project；
  JVM=temurin-25 JAVA_HOME+maven 3.10.3（pom surefire 已注入 LIANNU_NATIVE_LIB）；go test 语料
  变更后 `-count=1`；方言标识是 mssql；fix_scan 类 token 扫描的搜索起点必须相对前一个锚点。
