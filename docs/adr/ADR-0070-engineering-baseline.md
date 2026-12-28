# ADR-0070 工程基线：门禁对齐、MSRV 与全量评审批次

> 本篇按域并入原 ADR-0070~0073 共 4 篇（2026-12-14 合并；原始分篇内容见 git 历史）。
> 状态：已接受　日期：2026-12-13

## ADR-0070 质量门禁对齐 longzhong 基线

状态：已接受　日期：2026-12-13

## 决策

按 `longzhong/QUALITY-BASELINE.md`（六仓实测基线）对齐 CI 与仓库卫生：

1. Actions 全量钉 commit SHA（六仓统一 SHA）：`actions/checkout` v7（运行时 node24，
   消除 Node 20 弃用告警）、`Swatinem/rust-cache` v2；自持凭据关闭
   （`persist-credentials: false`，工作流无推送需求）。
2. CI 工具链以 `rust-toolchain.toml` 为唯一版本来源（含组件），消除 gates 作业的
   stable 漂移——本地绿即 CI 绿；`dtolnay/rust-toolchain` 退出 CI。min-rust 作业用
   `cargo +1.96.0` 显式覆盖工具链文件，1.96 钉死不随依赖升级漂移。
3. 覆盖率门禁落地（兑现 ADR-0060 的口径）：cargo-llvm-cov 0.9.1 行覆盖，
   回归下限 71 = 实测 71.31%（2026-12-13）向下取整，只升不降；
   负向验收已做（`--fail-under-lines 100` 非零退出）。
4. cargo-machete 0.10.1 进门禁；扫描面限定 `crates/`（openspec 归档里的 probe 残件是
   冻结历史，不参与门禁）；据此移除两处真实未使用依赖（`liannu` 的 thiserror、
   `liannu-c` 的 serde_json）；CI 里安装的工具一律 `cargo install --locked --version` 钉死。
5. `.editorconfig` 入库（muniu 式：编辑器提示层，不在 CI 强制）。

## 影响

- ci.yml（新增 coverage 作业）、supply-chain.yml、rust-toolchain.toml、AGENTS.md
  （门禁命令与 CI 同源）、.editorconfig、crates/liannu 与 crates/liannu-c 的
  Cargo.toml（未使用依赖移除，随锁文件更新）。
- Dependabot 的 checkout v4→v7 与 dtolnay 1.96→1.120 两个 PR 被本变更取代
  （后者后经核实其 CI 红因是 1.120 并非真实发行版——见 ADR-0071，
  MSRV 已升至真实最新稳定版 1.98.1）。
- 测试仓库 liannu-ci-test 的组合动作与工作流同步钉版。

## ADR-0071 最低支持版本升级 1.96 → 1.98.1

状态：已接受　日期：2026-12-13

## 决策

owner 指令升级最低支持版本（针对 Dependabot 提的 dtolnay/rust-toolchain 1.96→1.120）。
核实结果：**1.120.0 不是真实发行版**——static.rust-lang.org 无该 channel 清单（404），
本地 stable 为 1.98.1（2026-09-01）；dtolnay 仓存在 1.120.0 分支（2026-12-10 创建），
Dependabot 据此开 PR，但工具链装不上，该 PR 的 min-rust 作业 4 秒即红。
ADR-0070「按门禁语义不合并」的判断有误（红因是版本不存在），已就地更正。

据此：最低支持版本升到**真实最新稳定版 1.98.1**（随尚未发布的首个主版本 2.0.0 走）。
落地面：

- 5 个 crate 的 `rust-version = "1.98.1"`；
- rust-toolchain.toml channel = 1.98.1——cargo 对 rust-version 高于当前工具链是硬错误，
  channel 不得低于 MSRV，构建工具链与 MSRV 由此同源；
- CI min-rust 作业 `cargo +1.98.1 check`（显式下限；现阶段与 gates 同版本，channel
  未来上漂时它仍是执法点）；
- AGENTS.md / README / project.md（宪法该条就地更新并保留历史过程）同步。

## 影响

- 1.98.1 一直是本仓开发工具链，fmt / clippy / test / wasm 全绿（本轮复测）；
  覆盖率下限 71 不变。
- 变更日志尚不存在（发布未授权）：MSRV 理由已记录在本 ADR 与 docs/release-auth-log.md，
  变更日志条目随首次发布一并写出。
- Dependabot 的 dtolnay 1.96→1.120 PR（已关闭）指向不存在的版本，其诉求由本决策以
  真实版本落地。

## ADR-0072 架构门禁机器化与解析器映射归位

状态：已接受　日期：2026-12-13

## 决策

全量代码评审的两项结构性修复：

1. **「约定即测试」落地**：AGENTS.md 写明「规则、策略、报告、scope、方言目录里出现
   sqlparser 即违规（门禁脚本检查）」，但仓库中并不存在该脚本——宣称的机器门禁不存在。
   以集成测试落地：crates/liannu/tests/architecture.rs 扫描这五处源码（首个 `#[cfg(test)]`
   之前的实现段；测试块作为驱动用例允许构造 AST），出现引用即失败。cargo test 即执法。
2. **`Dialect::parser()` 归位 `parse::parser_for`**：方言目录的实现代码此前通过
   `Dialect::parser()` 引用 sqlparser 方言类型，违反上述明文边界。映射函数移入 parse/mod.rs，
   lib.rs 门面 `pub use parse::parser_for;` 单出口；调用点（catalog、parse/gate、format、
   tests/formatter、rules 同文件测试）同步改写。行为等价（纯函数搬移）。

## 影响

- 对外 Rust API 面：`Dialect::parser()` 移除，等价替代 `liannu::parser_for(dialect)`；
  版本 2.0.0 尚未发布，无已发布消费者，JSON Schema/CLI/HTTP/C/Python 契约面不受影响。
- 架构边界从此有机器执法；后续在违规对象清单内新增 sqlparser 引用会被测试拦下。

## ADR-0073 全量代码评审与缺陷修复批次

状态：已接受　日期：2026-12-13

## 决策

owner 指令对**全量代码**（压缩后的单提交工作区）执行评审迭代循环。五个只读评审代理
分模块逐行审（解析适配 / 规则方言 / 引擎分析 / 报告格式 / 入口周边），主代理逐条溯源
甄别后集中修复。修复的缺陷类：

1. **P0（4 项）**：CTE 遮蔽用语句级扁平清单（跨作用域同名 CTE 绕过保留表规则，
   A/B 代理独立复核同款绕过 SQL）；Snowflake `IDENTIFIER('…')` 动态对象名被静默丢弃
   成空表名（逃过保留表与 schema 规则；Strict 模式空函数路径还触发 expect panic）；
   C 接口 `liannu_check` 硬编码 Postgres 默认策略（MySQL 引擎漏拦 `LOAD_FILE`）；
   格式化词流门禁丢弃操作符/逗号/括号/占位符令牌（UPDATE 缺逗号、CTE 体缺括号的
   非法 SQL 被判「格式化成功」，`--write` 会写回）。
2. **P1**：FuncMatcher 整串精确匹配（三段以上限定名使点号禁令失效、前缀过度放行）；
   PolicyDoc 未知字段静默忽略（拼错键让清单失效，加 `deny_unknown_fields`）；
   authorization::render 不强制 validate 且 Decimal 可产 `--` 注释引导；
   resolve.rs 派生表双重访问（嵌套 N 层 2^N 遍）且来源不入表、CTE 定义体无独立
   作用域（归属错表）；Python 门面默认策略回退 postgres；Python 入口 clap 错误抛
   异常破坏 0/1/2 契约；`liannu_version` 未 NUL 结尾（C 侧越界读）；server 响应经
   Value 中转按键字母序重排（违反「逐字节一致」）；CLI stdin 路由缺
   analyze/lineage/explain/format/catalog。
3. **P2/P3（择要）**：allowed_functions 通配校验缺失；content_scan 漏 Trojan Source
   的 U+2066–2069；ClickHouse `remote*`/`cluster*` 与 PostgreSQL query_to_xml 族默认
   清单补项；registry 同名重载取最严格；resolve 多语句作用域基址；semantic/resolved
   的 offset 假 0 回填；format 选项落地（keyword_case/comma_position）与打印器修复；
   显式 `--catalog` 失败静默；语料工具覆盖防护；pyo3 异常映射遗漏；死代码清理。

## 机器执法与语料

- 新增 `crates/liannu/tests/architecture.rs`：规则/策略/报告/scope/方言目录实现段
  的 sqlparser 引用扫描（AGENTS.md 宣称的门禁落地）；`Dialect::parser()` 归位
  `parse::parser_for`（ADR-0072）。
- 新码 `DYNAMIC_NAME`（拦截级，family 9）；对抗语料新增 adv_088~093 六条，
  对应上述安全修复。
- `expected.jsonl` 经官方生成器 `gen_corpus` 重生成：59 条差异**全部为 location
  补全**（CharMap 修复 token 终止于 EOF 的排他位置），verdict/code/message/params
  逐条核验零变化；总语料 1979 条。

## 登记（本轮不做，属持续项）

- C ABI 对归档规格的全量符合（16 函数、长度输入、16 MiB 上限、cbindgen 头、Miri）；
- formatter 的 `--check` 差异明细、逐语句 `--json`、`--range-*`、`--placeholder`、
  多文件 `--write`；HTTP 边车的规格全集端点；
- profile 的 join_graph 边收集（文档已标注初版恒空）；content-scan 的标签字符与
  控制字符全集；规则 findings 的语句归属（现硬编码 0）；
- Policy/Engine 方言不匹配的库层检测（入口已由 `Engine::dialect()` 消除）；
- gen_registry_pg 的逐字节再生测试与计数注入（需归档 pg_proc.dat）。

## 修订（同日二次评审）

提交 c0fb1ee 后按循环执行「再次评审」：专项代理核查修复本身，发现 9 项新问题并全部修复：

- **N1（P0）**：adapt 的 CTE 作用域栈把 `main_table` 的分类一并清空——guard 对 CTE 主表的
  DERIVED_TABLE 拒绝（对抗评审缺陷 2）全面失效，且曾被本文件的「59 条纯 location 补全」
  表述掩盖（第二轮 expected 重生成的 68 条 main_table 形态变化当时未逐字段甄别）。
  修复：main_table 改为遍历期内按「每层查询各自的首个 Table 因子」捕获（根查询槽保留到
  build_model 读取）；新增 engine_e2e 的 CTE 主表拒绝用例；expected 重生成改用逐字段
  甄别脚本核验（第二轮：76 条差异=68 条 main_table CTE 分类恢复 + 12 条 resolve 归属修正，
  verdict/code 零变化）。
- **N2/N3（P1）**：resolve 的「下一个 Query 即定义体」消费机制在多 CTE 与嵌套 WITH 上
  失效——resolve 与 adapt 均改为**节点指针精确匹配**（注册 with.cte_tables[i].query 的
  地址，遍历到达同址才消费），子查询永不误消费。
- **R1（残留）**：同 WITH 列表内「先定义可见、后定义不可见」——别名在各自定义体开始时
  才入栈（adapt 与 resolve 一致）。
- **R2（诚实修正）**：authorization::render 强制 validate、Decimal 禁 `--`、qualifier
  纯标识符校验、绑定侧 Decimal 同校验——第一轮声称已修实际未落地，本轮补齐
  （Subject 属性名为绑定查找键、永不进 SQL 文本，放宽为非空校验）。
- **N4–N9（P2/P3）**：policy show-default 文本路径重复行、format 语句终止符按令牌判定
  （注释以 `;` 结尾不再伪造分号）、FuncMatcher 放行侧恢复精确比对（后缀锚定只用于
  拒绝侧）、CharMap EOF 特判去字节/字符混用、profile CTE 过滤折叠、cte_scope_of 按
  祖先链可见性取定义。

## 修订二（同日第三轮验证）

对第二轮修复 diff 的专项验证发现 2 项 P1 并修复：

- **缺陷 2（fail-open）**：main_table 语义漂移——「每层槽位」实现下，首因子为
  派生表/UNNEST/嵌套 JOIN 的查询，其后续普通表因子会把槽填上（`FROM (SELECT …) d
  JOIN t2` 的 main 从 None 变 t2），guard 的 DERIVED_TABLE 拒绝（对抗评审缺陷 2）
  重开。修复：主剥离链（spine）语义——链上首个因子定格（Table → 候选；派生表等
  → 锁定 None，后续因子不得顶替）；括号剥离追随有效查询体，CTE 定义体/集合分支
  不在链上。engine_e2e 的派生表拒绝矩阵覆盖；新增 adapt 回归测试。
- **缺陷 1（误拒方向）**：CTE 定义体的 pending 队列是全局 FIFO，注册顺序（列表序）
  与消费顺序（树的先序）相反——定义体内嵌 WITH 且同列表有后续兄弟时，内层别名
  永不注册（合法 CTE 引用被误判真表）。修复：定义体的注册插到队首（树的先序），
  adapt 与 resolve 一致；新增 adapt 回归测试。
- 预期重生成（第四轮）：24 条差异全部为 main_table（None 锁定 / CTE 恢复 / 真值
  归属），verdict/code 零变化。

## 修订三（同日第四轮验证）

对第三轮修复 diff 的专项验证发现 2 项并修复：

- **缺陷 1（fail-open，本批次最深的坑）**：主剥离链把「父在链上」误当「自己是父的有效
  查询体」——投影/EXISTS 位置的子查询先于根 FROM 被访问，抢占 main_table（14 条语料
  main 漂移，`SELECT EXISTS (SELECT 1 FROM u)` 的 main 从 None 变 u，guard 的
  ScopeNotApplied 拒绝被绕开；guard 产物 qualifier 也会用到漂移名）。修复：剥离链改为
  **指针交接**——on_spine 查询的有效查询体是内层 Query 时交接其节点指针，表达式位置的
  子查询不在交接清单里；根查询恒在链上。新增 adapt 回归测试两条。
- **缺陷 2（修复不完整 + ADR 失实）**：三次评审缺陷 1 只修了 adapt 的队首插入，
  resolve 未同步——修订二「adapt 与 resolve 一致」的表述失实。已同步；新增
  query_understanding 回归测试（嵌套 CTE 的归属：内层 x、外层 a）。
- 预期重生成（第五轮）：76 条差异全部为 main_table 恢复真值（含第四轮指认的
  sqlite_052、duckdb_051 两个漂移样本），verdict/code 零变化。
- 遗留注记：Decimal 校验拒绝 `.5`/`1.`（合法字面量）——fail-closed 过严方向，
  登记不改。

## 修订四（同日第五轮验证）

对第四轮修复 diff 的专项验证发现 2 项 P1 并修复，同时推翻修订三的部分表述：

- **缺陷 1（死代码）**：剥离链交接（spine_handoff）的 push 条件不可达——
  `effective_body` 是全递归剥离、永不返回 `SetExpr::Query`，交接链从未建立，
  括号包裹的有效查询体（`(SELECT * FROM goods)`、双层括号、`WITH + 括号体`）
  的 main_table 全部丢失（报告契约回归；guard 方向 fail-closed 不变）。
- **缺陷 2（语义漂移 + 修订三表述失实）**：根集合运算的 main_table 从锁定的
  None 变为「首分支首表」——62 条语料被钉上错误语义，修订三「76 条恢复真值」
  的说法不成立（仅 ~14 条是真值恢复）。verdict/code 确实零变化（逐条核验）。
- **修复（结构性简化）**：放弃遍历期捕获的三套机制（first_table 槽位 / spine
  交接 / 根查询判定），恢复 fd8da71 的原始计算结构（first_from_factor +
  effective_body 剥离），CTE 命中改用**根 WITH 别名的专用快照**
  （root_cte_names，不随作用域栈截断——主 FROM 在根作用域，只看根层名字）。
  新增回归测试：括号根三种形态、集合运算根两种形态、原 CTE/派生表锁定各保留。
- 预期重生成（第六轮）：62 条差异全部为集合运算根 main_table 恢复 None，
  verdict/code 零变化。此轮同时证明：第二轮的 expected.jsonl 整包回填确实把
  集合运算的漂移值一并固化过，逐字段甄别脚本自此成为重生成的固定步骤。

## ADR-0089 归档长尾清单全量处置（调研裁决轮）

- 状态：已裁决（2026-12-18）。owner 指令「把这几项充分调研，值得落地的写 openspec，
  不落地的也明确销掉，不要挂在那里」「裁决项你自己判断」，授权代理按证据逐条拍板。
- 背景：归档件 001–025 的 tasks.md 共 194 条未勾项（`openspec list` active=0，
  全部在归档件）。处置前逐条核验四类证据：代码现状、主规格、运行时就绪史
  （auth-log #18 与 judges/README）、既有拍板（2026-12-15 拍板记录与 auth-log #15）。
  核验发现大量「持续项」注记已落后于现实（012/013/015/016/019/021 与 2026-12-18
  列级权限轮交付后未回写归档件）。
- 决策：194 条全量定处置，六类各有着落，不再保留隐形积压。

### 一、立项（21 条 → 4 个新 change，均 skip_specs 零 delta、实现既有主规格）

| 转入 | 来源条目 | 立项依据 |
| --- | --- | --- |
| 026-row-injection-closure | 006-2.1/2.2/2.3/2.4/2.5/2.8/2.10/6.4、010-3.3（9 条） | row-injection 主规格要求连接/子查询/CTE/派生表/集合分支全部注入，实现只支持单块基表、其余拒绝——规格漂移同型于 2026-12-18 列级权限裁决（=实现）；PR-06 对拍裁判运行时就绪 |
| 027-assurance-on-site-batch | 002-3.2/4.2、005-3.3/4.3/4.4、010-2.1/2.2/7.5（8 条） | 变异/裁判运行时全部就绪（auth-log #18、judges/README），七个被阻塞任务一次解锁；cargo-semver-checks 随七 crate 已上架补发布门禁 |
| 028-criterion-bench-framework | 005-2.4、010-5.1/5.4（3 条） | benchmarks 主规格「六组负载四对照」「回退门禁」未实现；性能声明需要统计化基准支撑 |
| 029-content-candidate-validators | 004-4.3（1 条） | content-scan 主规格「个人信息只报线索」四场景缺实现；数据保护主演示面的精确度瓶颈 |

另：006-4.1/4.2 已勾但注记留有「现场过裁判待执行」尾差，由 027 任务 2.4 承接。

### 二、销：已被后续交付实现（43 条，注记过期）

012 交付 Node/WASM 面（008-4.1/4.2/4.3/4.4、008-5.1）；013 交付演练场与 CSP
（008-5.5/5.6，auth-log #17 实测）；015 交付 LSP 协议核、七项能力与 VS Code 最小宿主
（009-1.0 桌面轨/1.1/1.2/1.4/1.5/1.6/1.7、009-2.1）；016 交付 MCP 骨架与工具面
（007-2.1/2.2）；019 交付 JVM/Go 绑定与十入口逐字节回放（008-6.1/6.2/6.4/6.5、
008-1.5）；021 交付 autofix 表示、`--fix`/`--unsafe`、复检回滚（004-5.1/5.2/5.3/5.4，
autofix.rs `apply_fixes`+`recheck_ok` 在码）；2026-12-18 列级权限轮交付 006-3.1~3.6
（tests/column_permissions.rs 20 场景）；003-3.4/3.8/5.2、004-6.7、005-1.1/4.1/4.2、
006-6.6、008-7.4、011-6.2 各有在档证据（后者本轮实核：ADR 1–88 无缺号无重号）。

### 三、销：拍板不做（16 条）

文档站全线（011-1.1~1.6、004-7.2、002-5.5、007-6.1 文档站半边）——2026-12-15 拍板
「文档站不做，GitHub Pages 已上线」；REPL/watch（009-5.1/5.3）、WASI 组件与体积预算
（008-5.3/5.4）、容器镜像（007-3.7）、持续模糊服务（010-1.6）、公开对抗基准（010-6.6）
——2026-12-15 拍板记录与 auth-log #15 在案。主规格文本保留为设计意图记录，不再立项。

### 四、销：被 020 定位覆盖（9 条）

007-5.1~5.7（liannu-verify / catalog pull / 真实库执行验证全族）与 006-4.5（plan/1
执行计划契约）、006-6.2（执行计划 JSON 与 --explain 尾差）——020 路线图裁决「连弩
不执行查询、不成为数据库客户端」；放行产物以 `Guarded::Execute { sql, params }`
交给调用方，执行器与计划序列化无消费者。

### 五、销：外部依赖与 owner 域（8 条）

003-4.7、004-2.9、004-7.3 需孔明/墨斗的真实资产（120 条查询集、测试向量、接入方
确认）；011-5.1/5.2/5.3/5.5/5.6 是作品集写作与真人排练/简历——素材（ADR 88 篇、
docs/）已齐，成稿需 owner 主导叙事，代理可按需起草单篇，不属工程立项。

### 六、销：长尾（96 条，两类理由）

- **无消费者压力的功能面**：自定义规则（004-3.1~3.3 及其前提 004-1.1/1.2）、SARIF
  与工作流命令（004-6.2/6.3）、基线文件（004-6.4）、lint/schema/补全/双语文案子命令
  （004-6.6、009-4.3/4.4/4.5）、策略分层与 policy test（006-5.1~5.4）、示例策略
  （006-5.5）、Streamable HTTP 与 MCP 资源（007-2.5/2.6/2.7）、utoipa/Prometheus
  （007-3.4/3.5）、按名登记（007-1.2）、GitLab/钩子（007-4.2/4.3）、AI 代理指南
  （007-6.3）、cbindgen 与 asan/Miri（008-2.2/2.3）、Python 面扩展（008-3.1~3.3）、
  多平台轮子（008-3.5，随发布流水线）、VS Code 四命令/保存格式化/安装包/网页版
  （009-2.2~2.5，超「最小宿主」拍板范围）、fuzz 长尾（010-1.2~1.4）、PR-07/08
  （010-3.4）、对抗语料三来源与沙箱裁定器（010-6.2~6.4）、cargo-auditable/SBOM/
  可复现构建/无后门检查（010-7.2/7.3/7.4/7.7）、cargo-dist/发布流水线/release-plz
  （011-2.2/2.3/2.4/2.5）、契约差异门禁（011-4.2，contracts_sync+semver-checks 已覆盖
  主体）、不透明区间扫描器与占比统计（005-1.2/1.3）、注释锚定/占位符/改动区间
  （005-3.4/3.5/3.6/4.5）、排版样例集（005-6.1）、类型声明生成器/向量集
  （008-1.2/1.3）、入门示例与交叉编译说明（008-6.6/7.2）、.NET 说明（008-7.3，无
  验证渠道；c-abi 规格已公开可依）、新手文档与编辑器说明（009-6.2/6.3）、示例同源
  （008-5.7）。
- **数据扩量面**（初版/种子已入库，扩量随误报数据与真实使用）：规则包全量与正反例
  门禁（004-2.2~2.8）、函数登记表全量（002-2.4/2.5）、四类语料与七薄方言事实与默认
  清单来源（002-1.2/1.3/5.2）、方言语义事实逐格回放（003-1.6/1.9）、SEM 长尾
  （003-3.5/3.6/3.7/3.9）、血缘长尾（003-4.2/4.3）、连接图等值列对（003-5.4）、
  文案目录（003-6.3）、目录角色标签（004-1.8）。

### 理由与备选

理由：194 条在「随做随销」惯例下只增不减，成为不可管理的隐形积压；本轮以证据逐条
定处置，把「挂着的」变成「已裁决的」。立项四件均满足：规格已在主规格、运行时就绪、
范围有界、服务产品核心叙事（放行闭环、保障可证、基准可信、数据保护演示面）。
备选：逐条回写归档 tasks.md——弃（改写归档件违反归档不变惯例）；删除未实现的
主规格 SHALL——弃（规格文本是设计意图记录，动 75 项规格基线收益不成比例）；
处置以本 ADR 与四个新 change 为准。015-7.3（真实编辑器人工验收）不属本轮处置，
保留在 HANDOFF 待 owner 裁决清单。

## ADR-0098 cargo-semver-checks 0.52.0 发布门禁修正

状态：已接受　日期：2026-12-23

## 决策

保留 `cargo-semver-checks` 0.52.0 与 Rust 1.98.1。上游 0.52.0 已支持 rustdoc JSON format 60 和 61；移除 `PASS_SUM == 0` 即失败的守卫，因为主版本上调后所有低档检查被版本提升覆盖、零 pass 是合法结果。保留 `set -o pipefail`，并给 `on.push` 增加 `tags: ['v*']`，使 tag-only 发布门禁可达。不得因零 pass 单独判为工具未运行。

## 理由

官方 0.52.0 源码与发布记录列有 rustdoc adapter v60/v61 支持，现有格式兼容说法不是等待上游的理由。当前真正缺陷是 tag 事件没有被 workflow 订阅，以及零 pass 守卫把合法 major bump 当作格式失败；改触发器和判据即可恢复门禁，无需升级工具、降 Rust 版本或改变发布比较策略。运行失败仍由 cargo 的非零退出码和 `pipefail` 传递。

参考：[`cargo-semver-checks v0.52.0` 源码](https://github.com/obi1kenobi/cargo-semver-checks/tree/v0.52.0)。

## 备选方案

- 等待新的上游版本再改 pin 和 tag 触发器：拒绝，当前 pin 已兼容工具链输出，等待会继续让发布门禁不可达。
- 保留 `PASS_SUM == 0` 失败条件：拒绝，它无法区分格式不兼容与合法的全跳过 major bump。
- 常驻检查 main 分支：拒绝，发布前主分支允许有意的大版本破坏；门禁仍只在版本 tag 或手动触发时运行。


## ADR-0099 CTE 可见性单源化与比较语义统一

状态：已接受　日期：2026-12-27

## 决策

CTE 可见性判定为引擎单一事实：adapt 层的作用域产物是唯一权威，resolve / profile
按需消费其超集，不再各贴一份同构实现。名字比较语义全仓单源 `identifier_matches`
（方言感知）：CTE 名判定、简写补记、主表来源、血缘回填等所有「名字是否指同一
CTE」的位置一律走它，禁止出现 text/quoted 逐字比较或无条件 ASCII 折叠的第三种
口径。本轮已修复简写补记路径的逐字比较（`UNION TABLE FOO` 在 Postgres 未加引号
折叠下被归成基表，对抗用例入库 adapt.rs）；resolve / profile / cte_projection_text
的比较点按同口径逐步收敛，随对 corpus 回放的逐字节甄别推进。

## 理由

五轮评审（N2/N3 → 三次缺陷 → 四次缺陷 → 五次缺陷）全部打在 CTE 可见性一个机制
上，根因是同一概念多套并行实现与三种比较语义并存——注释声称对齐而实现不齐。
收敛到单一事实源与单一比较函数后，新增方言只需方言包数据，机制回归面从「六处
同步」缩为「一处」。

## 备选方案

- 为 CTE 可见性建 trait 抽象层：拒绝——问题不是缺抽象而是事实多源，间接层只会
  掩盖第二份实现。
- 全部位置立即改为同构调用：分步——resolve 需更细语义（歧义状态）保留其超集，
  比较函数先单源；结构性归并待对应域的下次迭代顺手完成，避免一次大改动碰
  冻结语料。

## ADR-0100 lineage 登记为第六个树消费边界模块

状态：已接受　日期：2026-12-27

## 决策

`lineage.rs` 正式列入 ADR-0072 的「树消费边界模块」白名单（engine / format /
catalog / profile / resolve / lineage 六模块），AGENTS.md、ADR 与
architecture.rs 门禁注释三处同步登记。选登记而非归位：lineage 沿作用域树做
列级追踪，与 resolve/profile 同属消费 AST 的边界职责，把 AST 触点搬进 parse/
只会把血缘逻辑劈成两半；登记同时把「新树消费模块必须三处同步」写进门禁注释。

## 理由

e90b9c8 把 lineage_stage 从 engine.rs 挪入独立文件时，AGENTS.md、ADR-0072 与
门禁扫描注释三处都没跟上——文档口径与机器门禁脱节，下一个新模块照抄先例会让
白名单静默膨胀。登记是把事实显式化，归位是把逻辑劈开；前者成本一行、后者引入
新的耦合。

## 备选方案

- 把 lineage 的 AST 触点归位 parse/：拒绝——血缘按作用域树追踪列级来源，与
  parse/ 的「适配与词法」职责不同域，劈开会破坏「一次解析处处一致」的十矢复用。
- 维持现状不改文档：拒绝——三份清单与代码不一致本身就是违纪，机器门禁的
  豁免边界必须可审计。

## ADR-0101 PyPI 发布工作流落地与门禁清单单源化

状态：已接受　日期：2026-12-28

## 决策

release-engineering 规格的「Python 轮子」一项落地为 `.github/workflows/release.yml`：
推 v* tag 触发，maturin-action（v1.51.0）六路轮子矩阵（linux x86_64/aarch64 glibc、
musl 同两架构、macOS universal2 一只轮子覆盖双架构、windows x86_64）+ sdist 并行构建，
装轮子烟测（全量 pytest 门禁）后经 PyPI trusted publishing（OIDC，无长期令牌，PEP 740
attestation 自动附带）上传；上传作业挂需人工批准的 environment `pypi`，且钉在版本 tag
上（非 tag 触发一律不上传）。同时把 ci.yml 的四个门禁作业（gates/coverage/min-rust/
semver-checks）原样抽为可复用工作流 gates.yml，ci.yml 与 release.yml 都调用它——
门禁清单只此一份。semver-checks 的 tag 触发语义不变（ADR-0098 的「tag-only 发布门禁
可达」改由 release.yml 的调用继承 github.ref 承接），ci.yml 不再订阅 tags 事件以免
同一 tag 把门禁跑两遍。

## 理由

ci 与 release 各抄一份门禁清单必然漂移（e90b9c8 三份清单没跟上是同族前科）；抽成
workflow_call 后两处行为由同一定义保证。macOS 不用双作业而是 universal2：x86_64
原生运行器在公共仓的供给不稳，universal2 单轮子双架构同时满足规格的 arm64+x86_64
矩阵且省一路构建。musl 轮子只构建不烟测：musllinux 轮子装不进 glibc 运行器，而烟测
环境再造一套 Alpine 容器的波动面大于收益，方向仍是 fail-closed（烟测覆盖四路主流）。

## 备选方案

- ci/release 各自维护门禁清单：拒绝——同族漂移前科在案，两份清单的长期维护成本高于
  一次性抽取。
- release.yml 经 API 轮询等 ci.yml 跑完再上传（不抽可复用工作流）：拒绝——轮询有
  竞态（run 未注册时查不到），且规格要求的是发布流水线自身先跑门禁，不是等另一条
  流水线。
- main 分支保护的必过检查名从 `gates/coverage/min-rust/semver-checks` 变为
  `gates / gates` 等调用方前缀形态：与本次提交同步改保护规则，属迁移成本而非缺陷；
  enforce_admins 关闭，owner 可随时兜底。
