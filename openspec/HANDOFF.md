# HANDOFF——会话交接（2026-12-18 · 023/025 归档收官批）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 本快照写于 2026-12-18（owner 指令「归档，重写 handoff，提交，推送」的收官轮），
> 覆盖 2026-12-17 晚版快照；写快照前树静默、session-lock 独占。

## 当前工作集合（唯一 active change）

### 024 analysis-pipeline-refactor：7/8，3.3 阻塞（不要重启、重试、另开修复方案）

- 1.1–3.2 七项完成：`analyze_with_options` 单次解析门、阶段拆分、`Parsed` 唯一持有
  AST/模型对、语句引用复用（第二份 AST 列表移除）、画像复用 `StatementModel.depth`。
  实现随本批提交入库。
- **3.3 唯一阻塞项**（阻塞原因已复核，与 `docs/benchmarks.md:45` 口径吻合）：
  `cargo run --locked -p liannu-lsp --release --example bench_session` 的 009 四退出
  条件②——200 次连续修改后 RSS ≤ 2× 基线（历史 PASS 1.11）——实测 **19.22×，超
  2.00× 预算**；条件①（100 KB 文档延迟）通过。做过一轮针对性修复并复测未改善；
  修复会改变超限 SQL 的修法结果，已撤回。**根因尚未收敛，按执行规则停止重试**，
  留给后续专项（接手者不得擅自重启该修复）。
- bench_session 产物时间 2026-12-17 16:20 与测量时点对应。

## 本批提交内容（2026-12-18 收官批，随后推送）

1. **023 identifier-matching-semantics：实现 + 归档**。共享匹配（方言包事实
   `identifier_matching` + 单一共享函数 `identifier_matches`，逐侧归一键模型）、
   canonical 目录语义（登记名按原文参与比较）、D3 裁决三层一致（CTE/别名只吃方言
   事实不读目录策略）、语料 `corpus/identifiers/` 43 案十入口回放全绿、ADR-0088、
   CHANGELOG 3.0.0（find_table 签名破坏）。归档时三 delta 已合成主规格：
   name-resolution（+「标识符匹配语义是方言事实」11 场景，改「名字比较」「表引用
   五来源」两要求）、performance-risk-audit（PERF.008 共享匹配口径 + 1 场景）、
   query-profile（读写集合 CTE 口径 3 场景）。
2. **025 mapper-file-state-accounting：实现 + 归档**。逐文件状态记录替换
   roots/namespaces/parsed 三套散装状态；问题项全局去重后只遍历一次；skip_specs
   零 delta 归档。
3. **列级权限两轮（规格-代码漂移裁决=实现，2026-12-18 owner 授权代理拍板）**：
   三判定码进 Code 枚举（12→15）与 contracts（全生成器重跑同步绿）；
   `Engine::guard_with_catalog`（旧 guard 不变，无目录含列级规则即 CATALOG_REQUIRED
   fail-closed）+ `Engine::release_with_catalog` 独立入口（列级放行与行级注入两种
   授权维度；CLI `guard --catalog` / `--filter` 可选）；策略 `column_rules`
   （标签/通配/表+列名 × 拒绝/脱敏/不返回）与 `max_complexity`/`max_in_values`；
   脱敏形态 13 方言全量登记（redshift 无纯函数→全模板 fail-closed 随 002-2.4 补）
   + 静态纯度测试；profile joins 指标从模型 `QueryNode.joins` 落位（003-5.4 修复）
   并进复杂度评分；MAIN_TABLE_NOT_FOUND 原因。场景测试全绿
   （tests/column_permissions.rs）。
4. **024 1.1–3.2 七项**（见上）。
5. fuzz 冒烟语料增量（2026-12-17 晚五目标 nightly 冒烟产出）随批入库。

## 已通过门禁（验证记录）

- 本收官轮复跑：`cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test --locked` 全绿（零失败）；`openspec validate --specs --strict`
  75 项全过、`--changes --strict` 1 项（024）过——023/025 归档后主规格合成即在此
  口径下验证；顺带补正 performance-risk-audit 的 Purpose 过短既有警告。
- 实施会话全绿在档（勾选与逐任务验证注记见归档后各 tasks.md）：十入口回放
  （Rust/CLI/C/Python/Node/WASM/JVM/Go/MCP/HTTP）、coverage 下限 71（ADR-0070）、
  deny、MSRV 1.98.1、WASM 双 check、mapper/autofix/workload 语料逐字节回放。

## 历史任务审计结论（2026-12-17 晚三轮，维持有效）

- 「完成注记未勾」类已清零；真阻塞仅 024 3.3 一项（已登记 `docs/benchmarks.md`）。
- 006-6.1 假勾已更正后，三判定码已随列级权限实现转真（见上第 3 条）。
- 剩余 archive 持续项构成不变：部分完成 29、待确认 15、待执行工程（变异全量基线、
  PR-06 对拍 harness、格式化接裁判复核、criterion 框架、容器镜像、.NET 说明等）。
- 镜像/网络坑：docker.io 被网络 TLS 劫持，**拉镜像一律走
  `public.ecr.aws/docker/library/*` 镜像源**（org 级镜像不在 ECR 范围）。

## 待 owner 裁决/处置（本轮不动，接手者也不得擅自处理）

1. **proposals-incoming 两个隔离件**（原样保全，等裁决）：
   - `023-parallel-rewrite-quarantine-2026-12-17/`：13:57–13:58 第一次碰撞的
     proposal + 5 个新 spec delta 扩写；已知问题——「遗漏 SQL Server」与已实现
     不符、reserved-tables delta 丢失「同作用域 CTE 引用放行」场景。
   - `023-materials-rewrite-quarantine-2-2026-12-17/`：14:43–14:46 第二次碰撞对
     023 六文件的整目录重写（拉回「未实施」叙事）+ GoF 评审文档
     `openspec/reviews/2026-12-17-layered-refactor-patterns.md`。
   - 注：023 已按写手裁决口径实现并归档，两隔离件的内容已被在档实现覆盖，
     处置（删除或归档留存）等 owner 一句话。
2. **024 3.3 RSS 阻塞的专项立项**（勿顺手修；根因未收敛）。
3. **3.0.0 发布**（CHANGELOG 已备，发布动作按 ADR-0070 须 owner 授权）。
4. 024 归档（须先处置 3.3）、015-7.3 人工验收、登记未修（RI_FKey_*、SEM.013）。

## 多实例纪律（增量，血泪换来的全在仓记忆 pitfalls）

- **多实例同仓第一步**：确认对方停写（`find -newermt` ≥3 分钟静默，且排除本方后台
  命令自己的写入）→ 占 `~/.agents/session-lock.sh`；写手活跃期绝不对抗恢复。
- 对方内容原样隔离到 proposals-incoming/，恢复只做快照范围；checkout 恢复只救 HEAD
  已有文件，未提交新内容被覆盖即真丢失。
