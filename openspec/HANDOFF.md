# HANDOFF——会话交接（2026-12-18 · 024-3.3 RSS 专项调研收口 + 归档清零）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 本快照写于 2026-12-18 下午（owner 指令「针对这个事情进行充分调研」的专项调研轮），
> 覆盖同日早间收官批快照；调研期间 session-lock 独占。

## 专项调研结论：024-3.3 RSS 回归已收口（根因勘误 + 修复）

**回归归属勘误**：`docs/benchmarks.md` 原注记「024 引入分析管线重构后出现回归」
**归因错误**。三树探针对比铁证：

| 树 | 批次 | bench 同口径探针 |
|---|---|---|
| `345da0b`（021 之前） | 无 advisory tokenize | **6.7 → 7.1 MB，平坦** |
| `3aa28c6`（含 021） | 021 autofix 已落地 | 13 → 401 MB，~65 迭代饱和 |
| HEAD | +024 +列级权限 | 与上一行相同 |

**根因 = 0bd80ea 批（2026-12-17）的 021 autofix**：其 advisory 路径新增的
`tokenize_sql`（修法草稿扫描）对**解析门已拒绝的文档也全文分词**。bench 的 100 KB
文档超长度门（64 KiB），200 次编辑每次都触发全文 tokenize 的交错大块分配序列
（token 流 + CharMap + 中间体），macOS malloc Large 区逐迭代铺新区域（~65 次铺满
102 区后开始复用 → 饱和 ~400 MB）。`heap`/`vmmap` 判定：**活内存仅 ~227 KB——零
泄漏**；涨幅全部是大块区域的碎片化驻留（MADV_FREE 惰性回收，探针驻留窗口内
383 MB → 15 秒后 13.7 MB → 内核回收）。上一轮（12-17）的修复撤回不是方向错，
是没找到这个根因；其「会改变超限 SQL 的修法结果」提示了行为面在修法，但未收敛。

**修复（本批入库）**：解析门拒绝的文档跳过修法草稿扫描（`advisory_stage` 里
`parsed.statements` 为空即不 tokenize/fix_scan；提取为 `drafts_from_tokens`），
**内容扫描照常**（规格「解析失败时内容扫描照常」只覆盖内容扫描；autofix 规格无
「门拒绝文档必须产出草稿」的场景）。验证：

- 复测 `bench_session`：② RSS 比 **1.43（4 432 → 6 320 KB）PASS**；① open 815 μs /
  change 416 μs（回归期 3 163/2 445 μs，提速 ~4-6×）。
- 冻结语料逐字节不变：corpus_replay（1979 主案）/ autofix_replay（8）/ workload
  （10）全绿；全 workspace 测试零失败。
- 回归测试 `gate_rejected_documents_skip_draft_scan_but_keep_content_scan`
  （tests/advisory.rs）：门拒绝无草稿 + 内容扫描照常 + parse-ok 草稿不受影响。
- 全量勘误与证据落 `docs/benchmarks.md`；024 任务 3.3 真勾收口。

## 工作集合状态：active change 清零

023/025 已于早间收官批归档；**024 已在本轮归档**（3.3 收口后按既定裁决归档，
skip_specs 零 delta；`openspec validate --changes --strict` 零 active、specs 75 项
全过）。仓内无未归档变更。

## 本轮提交内容（随后推送）

1. **RSS 修复**：engine.rs advisory_stage 草稿扫描门拒绝跳过 + 回归测试。
2. **勘误与证据**：docs/benchmarks.md（归属勘误 + 调研全程 + 新基线数字）、
   CHANGELOG 3.0.0「021 边界收口」节、024 tasks.md 3.3 真勾注记。
3. **024 归档**（含 3.3 收口注记）+ HANDOFF 重写。
4. 早间批已入库：023/025 实现归档、列级权限两轮、024 前七项、CI 首绿修复
   （jvm-go-bindings）、隔离件处置（见 auth-log #28-#30）。

## 已通过门禁（本轮验证记录）

- 修复验证：fmt / clippy --all-targets -D warnings / workspace tests / machete /
  WASM 双 check（liannu、liannu-lsp lib）/ liannu-lsp replay / mapper_replay、
  bench_session ① PASS ② PASS（数字见上）。
- 早间收官批复跑记录见 auth-log #28-#30 与同日 CI 五工作流全绿。

## 待 owner 裁决/处置（本轮不动，接手者也不得擅自处理）

1. **3.0.0 发布**（CHANGELOG 已备，发布动作按 ADR-0070 须 owner 授权）。
2. 015-7.3 人工验收（真时钟 50ms×200 会话与真实编辑器逐条验收，`editors/vscode/`）。
3. 登记未修（RI_FKey_*、SEM.013）；持续项（变异全量基线、PR-06 对拍 harness、
   criterion 框架、002-4.2 现场「过裁判」、容器镜像、.NET 说明等）。

## 多实例纪律（增量，血泪换来的全在仓记忆 pitfalls）

- **多实例同仓第一步**：确认对方停写（`find -newermt` ≥3 分钟静默，且排除本方后台
  命令自己的写入）→ 占 `~/.agents/session-lock.sh`；写手活跃期绝不对抗恢复。
- 对方内容原样隔离到 proposals-incoming/（已清空并删除，见 auth-log #30），恢复只做
  快照范围；checkout 恢复只救 HEAD 已有文件，未提交新内容被覆盖即真丢失。
