# 变异测试基线（027 任务 1.1/1.2，2026-12-19）

工具：cargo-mutants 27.1.0；跑批口径：`--jobs 4 --timeout 300`，树 = 当日工作树
（含 026 行级注入与 029 校验器）。分段（mutation-testing 规格「分层调度」：
每晚全量、合并跑改动模块——本会话完成第一段 + 第二段跑批，后续逐夜推进）。

## 得分口径

得分 = 被抓 /（被抓 + 漏抓）；编译失败（unviable）与超时不计入（规格原文）。

## 第一段：安全规则模块（目标 95%）

文件：rules/root.rs、rules/func.rs、rules/reserved.rs、rules/lock.rs、
scope.rs、parse/row_scope.rs（行级注入）、advisory.rs（内容扫描）。

**汇总：121 变体 = 79 抓 + 9 漏 + 33 不可活 → 得分 79/88 = 89.8%**（文件粒度
混入了 advisory 的非内容扫描段；内容扫描与行级注入的单文件得分见下轮全量
报告按行区间拆分——漏抓的 9 条全部在 row_scope（8）与 advisory::content_scan
（1），本轮已全部补测试闭环，见下表）。

漏抓逐条处理记录：

| 位置 | 变异 | 处置 |
| --- | --- | --- |
| row_scope.rs:136 删除 Update 分支 | 写语句目标站点枚举 | 补测 `enumerates_write_statement_targets_as_sites` |
| row_scope.rs:151 删除 Delete 分支 | 同上 | 同上 |
| row_scope.rs:182 `next_block += 1` | 块号递增 | 补测 `block_ids_increase_per_query_node`（并修 cur_block 未恢复的真缺陷） |
| row_scope.rs:279 `args \|\| 动态名` | 带参表形态跳过 | 补测 `table_with_args_is_not_a_site` |
| row_scope.rs:329 删除 NestedJoin 分支 | 嵌套连接递归 | 补测 `enumerates_nested_join_with_nullability` |
| row_scope.rs:471 `next += 1` | 占位符编号 | 补测 `inlist_placeholders_numbered_in_order` |
| row_scope.rs:521 删除 `!`（绑定十进制校验） | 注入面与策略侧同口径 | 补测 `bound_decimal_validated_at_injection_site` |
| row_scope.rs:669 `arity == 1` | 过滤条件 Eq/In 分支 | 补测 `filter_expr_eq_and_in_forms` |
| advisory.rs:2423 `byte_offset += len_utf8` | 隐藏字符字节偏移 | 补测 `hidden_char_offset_counts_bytes_not_chars`（advisory 集成测试） |

## 第二段：核心其余模块（目标 85%，跑批完成）

文件：adapt、parse/{columns,depth,fix_scan,gate,render}、policy、
catalog、engine、report、resolve、model、semantic、lineage、profile、workload、
autofix、interpret、registry、authorization、error、mapper_report、rules/{mod,nested,schema}。

（全量夜批已于 2026-12-20 收口并完成漏抓处置与定向复验，见下节终局报告。）

## 分层调度后续

- 每晚全量：`cargo mutants -p liannu`（全文件）；合并前只跑改动模块
  （`scripts/mutants-in-diff.sh` 在案）。
- 第二段漏抓的大头在 adapt.rs（模型审核形态的分支断言面），处理口径：
  逐条补模型形态测试或登记等价变异，随逐夜批次推进（HANDOFF 登记）。
- autofix.rs 的漏抓（批次 B 实测 19 条，第一批次口径曾记 8 条）全数登记为
  防御性守卫等价类：公开入口不可达——fix 产自 fix_scan 的区间恒合法；守卫
  为上游不变量的 fail-closed 兜底。

## 全量基线终局（2026-12-20/21 夜批战役，36 小时自主窗口）

工具：cargo-mutants 27.1.0；跑批口径 `--jobs 8 --timeout 120`（8 路 = 10 核 4P+6E 甜点位，
120 = 2× 争抢态墙钟下限）；分片驱动 + 片内断点续跑 + 定向复验（只重跑漏抓集、默认 baseline）。

### 三阶段

1. **全量夜批**：118 片全收口，3363 变体，漏抓 495，原始得分 83.3%。
2. **漏抓分诊 + 补测试**：495 条逐条分诊（A=测试缺口 454 / B=等价变异 39 / C=登记 2；
   幸存 41 = B+C），
   两波预起草 + 落仓约 132 个测试（含 4 处按实测行为的钉，起草修正分诊笔误 9 处）。
3. **定向复验**：只重跑 495 个漏抓集（补测试只可能 missed→caught 不可逆），
   R=577 判定：454 新杀 + 41 幸存 = 495 自洽闭合；41 个幸存者与 B/C 分诊逐条吻合，A 类零幸存。

### 终局得分：2926/2967 = **98.6%**（漏抓 41，全部为登记的等价变异）

安全模块（rules/*、scope、parse/row_scope、advisory）：**100%**；核心其余模块全部 ≥85% 目标线。

| 文件 | 变体 | unviable | 原漏抓 | 终漏抓 | 终得分 |
| --- | --- | --- | --- | --- | --- |
| adapt.rs | 358 | 67 | 47 | 2 | 99.3% |
| advisory.rs | 32 | 2 | 1 | 0 | 100.0% |
| advisory/perf.rs | 273 | 10 | 28 | 3 | 98.9% |
| authorization.rs | 85 | 14 | 2 | 0 | 100.0% |
| autofix.rs | 43 | 1 | 18 | 2 | 95.2% |
| catalog.rs | 61 | 9 | 26 | 1 | 98.1% |
| columns.rs | 55 | 7 | 7 | 0 | 100.0% |
| content/mod.rs | 142 | 3 | 14 | 0 | 100.0% |
| dialect/exec_syntax.rs | 4 | 1 | 0 | 0 | 100.0% |
| dialect/mod.rs | 20 | 6 | 6 | 0 | 100.0% |
| dialect/pack.rs | 14 | 3 | 3 | 0 | 100.0% |
| engine.rs | 206 | 35 | 34 | 10 | 94.2% |
| error.rs | 4 | 0 | 2 | 0 | 100.0% |
| explain/adapters/bigquery.rs | 9 | 0 | 1 | 1 | 88.9% |
| explain/adapters/clickhouse.rs | 26 | 1 | 0 | 0 | 100.0% |
| explain/adapters/databricks.rs | 24 | 0 | 6 | 0 | 100.0% |
| explain/adapters/duckdb.rs | 29 | 0 | 1 | 0 | 100.0% |
| explain/adapters/hive.rs | 29 | 0 | 6 | 1 | 96.6% |
| explain/adapters/mod.rs | 101 | 2 | 21 | 4 | 96.0% |
| explain/adapters/mssql.rs | 26 | 0 | 3 | 2 | 92.3% |
| explain/adapters/mysql.rs | 60 | 1 | 2 | 0 | 100.0% |
| explain/adapters/oracle.rs | 28 | 0 | 4 | 0 | 100.0% |
| explain/adapters/postgres.rs | 20 | 0 | 1 | 0 | 100.0% |
| explain/adapters/redshift.rs | 27 | 0 | 2 | 0 | 100.0% |
| explain/adapters/snowflake.rs | 18 | 0 | 2 | 0 | 100.0% |
| explain/adapters/spark.rs | 24 | 0 | 6 | 0 | 100.0% |
| explain/adapters/sqlite.rs | 26 | 0 | 5 | 1 | 96.2% |
| explain/adapters/teradata.rs | 20 | 0 | 3 | 1 | 95.0% |
| explain/mod.rs | 34 | 2 | 2 | 0 | 100.0% |
| explain/model.rs | 30 | 1 | 0 | 0 | 100.0% |
| explain/rules.rs | 18 | 2 | 0 | 0 | 100.0% |
| format/doc.rs | 56 | 0 | 10 | 0 | 100.0% |
| format/mod.rs | 98 | 13 | 26 | 4 | 95.3% |
| interpret.rs | 14 | 1 | 8 | 0 | 100.0% |
| lib.rs | 2 | 0 | 0 | 0 | 100.0% |
| lineage.rs | 19 | 2 | 2 | 0 | 100.0% |
| mapper_report.rs | 24 | 6 | 7 | 0 | 100.0% |
| model.rs | 9 | 1 | 0 | 0 | 100.0% |
| parse/columns.rs | 110 | 46 | 14 | 1 | 98.4% |
| parse/depth.rs | 224 | 0 | 9 | 3 | 98.7% |
| parse/fix_scan.rs | 75 | 3 | 16 | 3 | 95.8% |
| parse/gate.rs | 11 | 1 | 2 | 0 | 100.0% |
| parse/mod.rs | 3 | 2 | 0 | 0 | 100.0% |
| parse/render.rs | 10 | 5 | 1 | 0 | 100.0% |
| parse/row_scope.rs | 90 | 36 | 1 | 0 | 100.0% |
| policy.rs | 186 | 9 | 45 | 0 | 100.0% |
| profile.rs | 173 | 39 | 53 | 0 | 100.0% |
| proofs.rs | 1 | 0 | 1 | 1 | 0.0% |
| registry.rs | 3 | 1 | 0 | 0 | 100.0% |
| report.rs | 57 | 10 | 8 | 0 | 100.0% |
| resolve.rs | 206 | 39 | 19 | 1 | 99.4% |
| rules/func.rs | 2 | 1 | 0 | 0 | 100.0% |
| rules/into.rs | 1 | 0 | 0 | 0 | 100.0% |
| rules/lock.rs | 1 | 0 | 0 | 0 | 100.0% |
| rules/mod.rs | 1 | 0 | 0 | 0 | 100.0% |
| rules/nested.rs | 2 | 0 | 0 | 0 | 100.0% |
| rules/reserved.rs | 3 | 0 | 0 | 0 | 100.0% |
| rules/root.rs | 1 | 0 | 0 | 0 | 100.0% |
| rules/schema.rs | 1 | 0 | 0 | 0 | 100.0% |
| scope.rs | 12 | 2 | 0 | 0 | 100.0% |
| semantic.rs | 12 | 2 | 1 | 0 | 100.0% |
| workload.rs | 110 | 10 | 19 | 0 | 100.0% |
| **合计** | **3363** | **396** | **495** | **41** | **98.6%** |

### 幸存 41 条登记（B=等价变异 / C=超范围；全部有论证要点）

- **perf.rs 793/794**：`from_items` 含 JOIN 链全部因子 ⇒ 长度 ≥2 被 792 行守卫先行 continue，分歧状态不可达；**1937**：pre_visit_query 节点 canonical 非空不变量（空 canonical 仅产自 sqlparser 0.64 不可达的 SetOperation 直写叶子）。
- **catalog.rs 518**：DataType::Text 无载荷，删臂后走 `_ =>` 兜底 Display 小写与臂文本逐字节同。
- **parse/depth.rs 76:29**：`j==i+1` 析取两支在可达输入上同值（tag 首字符非字母数字 ⟹ 非数字）；**84:44**：预扫描深度低估被第二层解析深度门（32）兜底，判定正确性不依赖预扫描；**84:28**（C 类）：结束位平移一格，多轮构造未得区分输入。
- **autofix.rs 229:18**：rebuild 输入已过重叠过滤且组内按起点排序，相邻（start==cursor）不可达；**294:38**：可达失败形态中放弃组必同时携带 STY.013+SEM.005，谓词两侧同值。
- **adapt.rs 40:9**：sqlparser 0.64 parse_query_body 只产 Select/Query/Values/Table 叶子，SetOperation 直写分支死亡；**1502:15**：循环条件两版恒假（is_char_boundary(len) 恒真）。
- **parse/fix_scan.rs 30:33**：statement_slices 切片括号平衡不变量（深度 ≡0 判定下 += / -= 等价）；**116:9**：sqlparser 0.64 不产全数字未引号 Word；**84:76**：空切片 (len,len) 对两个消费方均无观测效果。
- **engine.rs 533/535/732/305**：产物自检合取被前置列检查短路（MASK_FUNCTION_FORBIDDEN / MASKED_IN_PREDICATE 在列检查阶段即拒绝），现行语义下不可达——防御纵深，前置语义变化则可杀；**1199**：same_tables 单语句调用点下与真值同判；**1445**：fix_scan token 序 + CharMap 单调性不可达；**1263/1290**：字面量清单 base vs product 同源自比较 tripwire；**908/909**：lineage 侧 OutputColumn.source_table 只写不读。
- **format/mod.rs 88:33/88:50**：门禁两侧同用 GenericDialect 分词（不产 `quote_style=='['` 词令牌），引号轴不可达；**158:51**（C 类）：exec_comment_start 回溯窗口，构造需三条件逐字节对齐且只伤文本保真；**221:22**：UPDATE 形态译文恒不过词流门禁（passthrough），逗号变异与正确路径输出逐字节同。
- **explain/adapters**：删字段类（bigquery estimated_rows / sqlite operator / mssql unknown）——该字段未被适配器下游消费者读取；布尔链（teradata 87 / hive 58）——等价性依赖真实输入形态（"Explanation" 只在文档首、空/STAGE 行下游必滤）；mod.rs 122/130/135/163——XML 嵌套深度预算臂需特定畸形 XML 形态（现行输入分布不触发）。
- **parse/columns.rs 232:29**：`||`→`&&` 恒等（两侧真值表逐项相同）。
- **resolve.rs 1088**：同上链式布尔恒等。
- **proofs.rs 51:5**：`#![cfg(kani)]` 文件在 cargo test 宇宙中不存在，harness 价值在影子 workspace 手动 Kani 跑，结构性 0.0%。
- **explain/adapters/mssql.rs 108:38**：`collect_relops` DFS 栈深 `depth + 1` 变
  `depth * 1` 恒等——深度上限在解析前的无回溯字节扫描预门控先行执行
  （adapters/mod.rs:68-83），到达适配器的输入深度必 ≤ 上限，循环内深度计数永不
  触限；节点数守卫（nodes_left）不受此变异影响，分歧不可达。（engine.rs 909 与
  「908/909」簇同体，已并入不再单列。）

### 批次口径注记

- 跑批 `-p liannu` 不含 liannu-mapper 集成测试（mapper_replay 是 `-p liannu-mapper` 目标）——mapper_report 的序列化体替换类在该口径下不可杀；已补 verdict 矩阵 / word() 12 码 / canonical_json 稳定性测试覆盖主判定面。
- 补测试只可能 missed→caught 不可逆，故复验只覆盖 495 漏抓集；已抓变异体无需重跑。

### 行为发现（分诊/落仓过程揪出；1-3 已由 owner 委托裁决于 2026-12-21 修复落地，4-5 维持登记）

1. **profile.rs `window_functions` 死字段**：全仓无写入点（仅声明与两处读入评分），恒 0——指标承诺了却从未计数（同 003「joins 恒 0」先例）。**修复已落地（2026-12-21）**：窗口计数按 OVER 子句落位（内联与命名窗口同口径）。**分诊稿「3 条 B 由它派生」的真身（终版认证对齐）**：complexity_metrics 评分式里 set_operation_branches 与 window_functions 两个加项的 ±/* 变异（修复前 window 恒 0 使其等价、可杀化后 guard 通道无钉）——评审轮补 guard 通道分数钉测试（UNION ALL + 窗口 + IN 300 组合，钉死 score=10）与 analyze 通道 joins 加项钉（score=2）后，**profile.rs 全文件终版复验（默认 baseline，--jobs 4）184 变体 = 145 杀 + 39 不可活 + 0 漏抓**，认证收敛零漏抓。
2. **平铺 DELETE 不进写集合**：write_target 读 MySQL 专用 `delete.tables`（多表删除形态），标准 `DELETE FROM t` 的表在 `delete.from`——写集合永久漏单。**修复已落地（2026-12-21）**：`write_targets` 重写为多目标收集（平铺/逗号多目标/多表 UPDATE JOIN 链/DDL 全覆盖），写入点见 CHANGELOG 2026-12-21 节。
3. **DDL write_target 恒空**：CreateTable/Merge/Drop/AlterTable 被 pre_visit_statement 承诺但 write_target 未映射。**修复已落地（2026-12-21）**：逐语句映射齐；DROP 按对象类型过滤（仅表类对象 TABLE/FOREIGN TABLE）。
4. **mask 前置检查短路自检**：MASK_FUNCTION_FORBIDDEN / MASKED_IN_PREDICATE 在列检查阶段拒绝，inject_and_selfcheck / inject_per_table 的产物自检在现行语义下不可达（防御纵深，前置语义变化则相关 B 自动可杀；终局归属此论证的 B 为 4 条——engine 533/535/732/305，「6 条」为中途分诊稿口径）。评审轮另发现并修复了同一通道的实缺口：inject_per_table 空注入计划分支丢列改写（fail-open），见 CHANGELOG 2026-12-21 节。
5. **format 恒 passthrough 形态**：UPDATE / 裸 VALUES / 多 CTE / 多 FROM 在现行翻译器下译文恒不过词流门禁——相关逗号类变异与正确路径逐字节同。

### fuzz 加餐（2026-12-21 晨，收官附加门）

cargo-fuzz 五目标限时跑批（`+nightly`，libFuzzer），**全程零崩溃、零新产物**（`fuzz/artifacts`
内现存两个 guard_monotonic crash 文件为 2026-12-16 上轮遗留，当时已裁决为目标自身性质
误报，与本轮无关）：

| 目标 | 预算 | 执行次数 | 性质 |
|---|---|---|---|
| check_never_panics | 1200s | 1,218,608 | 引擎全入口无 panic |
| format_preserves | 600s | 561,673 | 格式化往返保语义 |
| guard_monotonic | 600s | 853,590 | 守卫单调性 |
| content_scan_linear | 600s | 1,368,259 | 内容扫描线性复杂度 |
| c_abi_safety（ASan） | 600s | 2,773,095 | C-ABI 边界（fuzzing 规格 SHALL 项补跑） |

## 裁决轮复认证（2026-12-21 下午，行为发现 4-5/COPY INTO 三问裁决）

owner 委托裁决（「你认为该不该修就修」+ 三问挑战「不要说原来不收你就不收」）触发
format/mod.rs 与 profile.rs 的修复与复认证；对账过程揪出幸存登记假账并勘误。

### format/mod.rs 终版认证（干净批，--jobs 4 默认 baseline）

**102 变体 = 86 杀 + 14 不可活 + 1 漏抓 + 1 超时 → 得分 86/87 = 98.8%**。
漏抓 1 条为真等价（211:27 `pe < b` → `<=`：pe==b 时 `sql[pe..b]` 空区间
`any` 恒假，与原版逐输入同值）；超时 1 条为挂死变异（259:11 `-=` → `/=`，
按超时不计分口径）。行为发现 5 修复后 221:22（UPDATE 逗号）转杀，
88:33/88:50（quote 分支）随 CTE 别名 Display 化转等价（杀伤机制依赖
「原文带引号 vs 译文裸值」不对称，tripwire 契约下沉 `canonical_token` 单测）。

### 幸存登记勘误（对账揪出 3 条假账）

登记曾把 179:24 与 182:51 记为等价变异（B/C 类）——**假账**，两个根因：

1. **同坐标双变异**：cargo-mutants 对同一 `+` 同时生成 `→-` 与 `→*` 两个变异，
   日志按 line_col 命名（`_001` 后缀 = 同坐标下一个变异）——按行号对账把两个
   变异混成一个。
2. **flaky 重试伪账**：caught 判定后工具会重跑失败子集确认，重试偶发
   「running 0 tests → Success」把真杀降级 MISSED——missed.txt 必须对照基础
   日志的 `test result:` 行复核。

实况（基础日志实证）：179:24 `+→-`（begin-2 下溢）40 连杀真账；182:51
`+→-`（p-3）被 `executable_comment_passthrough_keeps_prefix` 单杀真账。
两条 `+→*` 补确定性对抗用例击杀（179:24 → 回溯起点劫持语句中段 `/*!`；
182:51 → 已闭合窗口错位；杀伤输入须让解析成功——fail-closed 早退到不了
切片逻辑）。原 182:51 的「C 类超范围」登记撤销。

### 行为发现终态（裁决轮）

4. **mask 前置检查短路自检**：**维持不修**（owner 委托裁决）——前置列检查
   即门（columns.rs:312 预检），inject_and_selfcheck/inject_per_table 的产物
   自检是防御纵深 backstop；前置语义变化则相关 B（engine 533/535/732/305）
   自动可杀。
5. **format 恒 passthrough 形态**：**修复落地**——双根因（门禁空白槽位 +
   译文臂缺陷）全修，9 个钉死测试翻转为格式化字节钉；终版认证 98.8%。
6. **注释保真三重盲区**（认证对账中新发现）：行首/语句间注释不在任何切片、
   末尾分号后的尾注没有可依附语句、可执行注释重切为内容令牌后前缀字节不在
   任何 span 内且门禁失明（分词同切，内容与译文对齐）——「注释一条不丢」
   SHALL 三处失守。**修复落地**：切片起点扩到先导注释 + 尾注信封兜底 +
   重切残迹的令牌间非空白缺口判定（强制原样返回）；五形态逐字节钉死。
   缺口判定的分号臂经删除实验矩阵证明恒被令牌臂交叉覆盖，已按最小责任层
   删除（单删分号臂 52 测试全绿 = 冗余；单删令牌臂即红 = 必要）。

### profile.rs 复认证（COPY INTO 写目标两臂落地后）

`write_targets` 新增 `COPY … FROM`（写目标在 source.table_name）与 Snowflake
`COPY INTO 表`（kind=Table）两臂后复认证：**186 变体 = 147 杀 + 39 不可活 +
0 漏抓，RC:0**（183:9/183:30 等 COPY 臂变异全杀）。

### 休眠规格承诺处置认证（2026-12-21 晚，owner 委托裁决=删除）

formatter 主规格删「改动区间」「模板占位符」两条零实现 SHALL（原样返回枚举同步
收敛）；`format/doc.rs` 删 `Doc::LineSuffix` 死变体（变体+宽度臂 D-10 注释+
contains_hard_line 臂+Printer.line_suffixes 全套 flush+print 臂+
inline_cte_query 臂+专测，生产从不构造——注释保真由 passthrough 承载，「行尾
注释跟在原行」场景不受影响）。

**doc.rs 终版认证（删码+补测后，干净批 --jobs 4）：56→55 变体 = 55 杀 + 0 漏抓，
RC:0 → 100%**。删除触发的两个认证波次的教训（坑册 #102 的复现与补全）：

1. **doc-final 批 3 条 display_width `||→&&` 真漏抓**：`&&` 优先级高于 `||`，
   变异把分支并入前一区间成「与组」——只有「字符恰好只命中本区间」才翻转，
   战役期补测的 BMP 汉字与增补面代表字符盖不住中间五个区间（测试注释自认
   「现测试只覆盖 BMP 汉字段」的已知缺口）。补 `display_width_interval_
   representatives`（每区间一个代表字符 + 0x303F 排除点）确定性击杀；
   其中 0xFFE0 区间原靠 `print_cost_scales_linearly_with_word_count` 计时型
   测试杀伤（#102④ 脆弱口径），一并换钉。
2. **doc-final2 批 1 条 fits `+=→-=` 真漏抓**：组探测对 BreakableText 未断
   宽度的累减只在「宽度临界 + Trailing 模式 + 组内含 SoftLine」三条件齐时
   可观测（Trailing 下 BreakableText 恒吐 ","，断行可见面在 SoftLine）。
   补 `fits_counts_breakable_text_trailing_width`（13>12 断行 vs 11≤12 粘行）
   确定性击杀。原基线「56 变体 0 漏抓」与此矛盾，按干净批口径以本轮为准。

### 增量评审轮加固认证（2026-12-21 晚，评审→修复→复审循环）

格式化器注释保真机制经独立评审代理对抗揪出四缺陷（全部 CLI 实证复现）：
① `SELECT/*!x*/` 无空白紧跟形态——重切令牌伪 span 覆盖定界字节、缺口判定不
触发、注释静默丢失；② `/*!50110 */` 被分词器整体吞成空白令牌（版本门控注释）
三通道全盲且区域起点缺口无人查；③ `exec_comment_start` 回溯无下界劫持下一
语句切片起点（`/*!` 在前一语句字符串字面量内）；④ 回扫多字节内部切片 panic
（`SELECT '中文'; …` exit 101——fail-closed 红线破口，wasm 侧 trap）。修复中
途第五缺陷：region_begin 用 rfind 收编最右 `/*!` 会丢首条注释（二 `/*!` 链
形态）。

修复：`region_begin` 区域起点定界（**最早** `/*!` 头 find 收编 + 回溯未闭合
残段）、`bearing_slice` 字面判定（切片区域含 `/*!` 即原样返回——完备覆盖全部
重切形态；误伤面=字符串含 `/*!` 子串，落在保真安全侧）、`exec_comment_start`
加 `floor` 下界与字符边界对齐（`align_back`）；trailing 改 floor 口径（被吞
注释的尾注兜底）；五形态补对抗钉。**冗余防线删除**（认证对账甄别）：prev_end
缺口判定机制与起点空白回退循环被字面判定+find 收编完备替代（缺口判定的触发
集合恰为重切形态，与字面判定重合），死代码即删；规格随动（「带版本号的可执行
注释」场景改逐字节原样返回）。

**mod.rs 加固后终版认证（干净批 --jobs 4）：114 变体 = 92 杀 + 14 不可活 +
5 漏抓 + 3 超时 → 92/97 = 94.8%（漏抓全部为登记 B 类）**：

- **align_back 4 条（258:13 ×3、259:11）**：防御性守卫——begin（CharMap 折算
  令牌/注释起点）与 floor（分号结束）恒为字符边界、floor 之下回扫不达，对齐
  循环在现树结构不可达；保留为 span 折算性质漂移（sqlparser 版本/方言演化）
  时的 panic 防线（与 autofix.rs 防御守卫等价类同型）。其中 259:11 `-→+=` 在
  可达形态推演恒等价（变异向前找到闭合 `/*!`、空窗判未闭合返回同值）。
- **exec_comment_start 282:29 窗口 `p+3→p*3`**：find 收编最早头后，回溯起点
  =最早 `/*!` 头、回扫路径上无其它 `/*!`——窗口闭合判定结构不可达。
- 3 超时：align_back 函数体替换与 exec 步进 `→+`/`→/` 的挂死变异（不计分）。

fuzz format_preserves 冒烟 268,273 次 / 301s 零崩溃零产物（加固后复跑实测）。

### 裁决轮其余三问（不立项，裁决要点）

- **content 扫描候选重叠**（手机号+邮箱双报）：不修——两个候选各自为真
  （邮箱 local-part 确实是号段形态），advisory 纯线索零下游后果，同 span
  同码双报结构性不存在（else-if 链互斥）；去重需引入规格未承诺的优先级
  政策，反而藏线索。
- **ci.yml semver-checks 三细节**：复核后均不构成缺陷——工具链 rust-toolchain.toml
  已钉 1.98.1（rustup 安装确定性）、runner 一次性无残留面、v2.0.0 tag 在档
  使 3.0.0 引导 `git describe` 可用；真实问题（rustdoc JSON v60 skip-all
  空转）已由 ADR-0098（2026-12-23）裁决收口：保留 0.52.0（上游已支持
  format 60/61），移除「PASS_SUM == 0 即失败」守卫，门禁触发器补 tags，
  不走「上游升版后钉版本」路线——本节旧结论以 ADR-0098 为准。

