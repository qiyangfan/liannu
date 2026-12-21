# HANDOFF——会话交接（2026-12-21 晚 · 增量评审轮收官）

> 用途：任何新会话/新实例从这里接手。读完后先看仓记忆（`~/.zcode/cli/memories/`）里的
> project-state 与 pitfalls，避免重踩。**本文件每次收官重写，过期内容直接覆盖。**
> 本快照写于 2026-12-21 晚。裁决轮/评审轮/战役的完整记录见 docs/mutation-baseline.md
> 与 CHANGELOG.md，此处只留当前状态与待办。

## 本轮结论（增量评审：评审→修复→复审循环全闭环）

owner 问「上次 review 后有新增吗」——有（裁决轮全部落码未评审），按 ai-code-review
方法论执行增量评审：两个只读代理并行（格式化器逻辑域 / 写目标-测试-规格域）+ 修复
闭环 + 独立二次复审，循环至零新增已证实问题。

1. **代理 B（写目标/测试/规格域）**：缺陷 0 / 风险 1 / 细节 1——① formatter-cli
   规格的「占位符声明」Requirement 悬空（`--placeholder` flag 实现零命中、交叉
   引用随主规格删除断链）→ 同轮删除；② 「拿不准就原样返回」枚举少列
   InvalidOptions → 补「选项非法」。AST 字段口径核对 vendored 源码（`to` 在
   Statement 级、`COPY INTO @stage` 由 kind 判定、非 Snowflake 方言 fail-closed）
   与全部测试实跑均通过。
2. **代理 A（格式化器逻辑域）**：缺陷 4 / 风险 1 / 细节 3——四缺陷全部 CLI 实证
   复现后修复：① `SELECT/*!x*/` 无空白紧跟重切形态注释静默丢失；② 纯版本号
   `/*!50110 */` 被分词器吞成空白令牌三通道全盲；③ `exec_comment_start` 回溯
   无下界劫持下一语句切片；④ 回扫多字节内部切片 panic（exit 101——fail-closed
   红线破口）。修复中途第五缺陷：rfind 收编最右 `/*!` 丢首条注释（改 find 最早）。
   机制收敛：`region_begin` 区域起点定界（最早头收编 + 回溯未闭合残段）、
   `bearing_slice` 字面判定（切片含 `/*!` 即原样返回，完备覆盖全部重切形态；
   误伤面=字符串含 `/*!` 子串，保真安全侧登记）、`floor` 下界、`align_back`
   字符对齐。
3. **冗余防线删除（认证对账甄别）**：prev_end 缺口判定机制与起点空白回退循环被
   字面判定+find 收编完备替代（触发集合与字面判定重合），死代码即删；
   `exec_comment_start` 窗口闭合判定在收编最早头后结构不可达。
4. **独立二次复审**：缺陷 0 / 风险 0 / 细节 2——修复闭环**通过**（六修复点逐一
   核实 + 19 组对抗输入独立实证含 floor 交互/混合尾区/字符串误拦边界/`;;` 悬空
   分号；`;;` 钉已按复审建议补落 `dangling_semicolons_fail_closed_to_passthrough`）。
5. **认证与门禁终态**：mod.rs 加固后干净批 **114 变体 = 92 杀 + 14 不可活 + 5 漏抓
   （align_back 防御守卫 4 条——begin/floor 恒边界对齐循环结构不可达，保留为 span
   折算性质漂移的 panic 防线；窗口 `p*3` 结构不可达 1 条——全部登记 B）+ 3 超时 →
   92/97 = 94.8%**；doc.rs 55 变体 100%；profile.rs 186 变体 0 漏抓；format/mod.rs
   裁决轮批 102 变体 98.8%。全仓 65 测试目标 RC=0 / fmt / clippy -D warnings /
   openspec 76 项 strict / llvm-cov 87.45% / fuzz format_preserves 加固后
   **268,273 次零崩溃零产物**。
6. **已知限制登记（非缺陷）**：CTE 体回排恒单行、Leading 逗号观感（inline_cte_query
   拍平换行）；CRLF 选项下原样切片与尾注内部保留源文换行。

## 已裁决终态（历史轮，详录见 baseline.md 与 CHANGELOG）

- **owner 三问**：COPY INTO 写目标该收已收（Postgres `COPY 表 FROM` + Snowflake
  `COPY INTO 表` 两臂，方向/对象口径排除 TO 与 @stage）；content 手机号+邮箱候选
  重叠不修；ci.yml semver-checks 三细节复核后不构成缺陷（v60 上游阻塞唯一修法
  = 上游升版后钉一行）。
- **行为发现**：4 维持不修（mask 前置短路=防御纵深）；5 修复落地（门禁空白槽位
  +译文臂）；6 新发现修复落地（注释三重盲区）后经增量评审对抗加固。
- **休眠规格承诺裁决=删除**：formatter 主规格删「改动区间」「模板占位符」两条
  零实现 SHALL；formatter-cli 删「占位符声明」；`Doc::LineSuffix` 死变体删除。
- **幸存登记勘误**：3 条假账（同坐标双变异+重试伪账，坑册 #102）；删码暴露
  4 漏抓补钉（坑册 #103）。

## 待 owner 决定

- **提交与推送**：owner 已于 2026-12-21 晚明示「审查完毕后归档，重写 handoff，
  提交，push」——本指令即提交推送授权，工作树一次完整实施收敛为一个提交推送。
- **3.0.0 发布授权**（CHANGELOG 四个小节就绪）。
- **015-7.3 手动验收**（owner 明示不急暂缓——LSP 真实编辑器人工验收，机器可验
  部分已先行覆盖）。

## 待办（非阻塞）

- **cargo-semver-checks v60 支持**：上游发版后钉一行升级 ci.yml。
- **已知限制立项候选**：CTE 体折行与 Leading 逗号观感；CRLF 换行归一。
- **晚间全量夜批**：裁决轮+增量评审动了 format/{mod,doc}/profile 三文件，其余
  文件基线不受影响；下一夜批顺带复验即可。

## 交接须知（最容易重踩的三件事）

1. **认证数字必须干净批**：争抢态 caught 会假阳性、flaky 重试会把真杀降级
   MISSED——missed.txt 必须对照基础日志 `test result:` 行复核（坑册 #102）。
   同坐标双变异（`+→-`/`+→*`）按行号对账会混账；删除死代码会暴露漏抓（#103）。
2. **批运行中禁止编辑树/并发重负载**：变体拷贝取测试时刻树快照，中途编辑
   污染后续统计；llvm-cov 等重门禁等认证批收口后再跑。
3. **单文件认证参数**：`cargo mutants -p liannu -f <file> -o <dir> --jobs 4
   --timeout 120`（8 路会在当前树+日常负载下顶死 24GB 内存——owner 实证）。
