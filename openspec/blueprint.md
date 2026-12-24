# 连弩（liannu）产品蓝图

> 这份蓝图回答四个问题：连弩是什么、做全之后长什么样、由哪些变更组成、别人五分钟能看到什么。
> 各项能力的细节在 `changes/` 里对应的变更；本文只管全景与它们之间的关系。
> 写于 2026-12-12。全部变更一次立项完毕，不分批次；变更之间只有依赖关系，没有先后批次。
>
> **2026-12-24 状态更新**：定位演进为「AI 应用数据访问分析内核」（SQL 是主干，多模型
> 已按独立契约落地），决策见 ADR-0087；多模型路线见第 15 节。实现快照：核心 14 方言、
> 多模型证据外壳（031，model-envelope/1）、MongoDB 契约（032，mongodb-analysis/1）、Elasticsearch 契约（033，elasticsearch-analysis/1）、Redis 契约（034，redis-analysis/1，官方 8.12 命令登记表）、Milvus 契约（035，milvus-analysis/1，向量首产品）、
> 217 条规则、十契约入口全部落地；018 查询计划分析（`query-plan-analysis/1`）与 019
> 工作负载分析（`workload-analysis/1`，SQL-only）已实现并在十入口逐字节回放；jvm/go 绑定
> 已实现（第 8 节表格中的交付形态与渠道仍按规划态阅读）。宿主采集默认关闭：原生采集由
> 外部适配层负责，核心零 IO 不变。原第 5 节 11 变更之外，018–021 与 020 路线为后续增补
> 立项（`changes/` 内按日期命名）。

## 1. 一句话

**连弩是 AI 时代的 SQL 关卡：模型生成的 SQL 在执行之前，由它做一次确定性的检查——放行、拦截，
还是看不懂；并且能顺手把行级权限、列级权限、行数与超时限制并进 SQL 里再交出去。**

名字取「一弩十矢俱发」：一条 SQL 只解析一次，同时射出十支箭（第 3 节）。

## 2. 为什么做全

这是一个求职与秀肌肉的作品项目，同时是隆中家族里孔明（PostgreSQL）与墨斗（MySQL）的真实
依赖。owner 在 2026-12-12 明确了取向：**一步到位，不分首发与后续，不局限最小形态；星数不是
目标，学习过程本身就是收益。** 所以本蓝图的范围判据不是「现在谁要用」，而是三问：

1. 这件事对一个「SQL 关卡」来说是不是该有的完整能力？
2. 做它能不能秀出真正的工程水平（而不只是把接口堆多）？
3. 做它能不能学到可以带走的东西？

三问里有两问答「是」就立项。反方证据（同类项目冷启动慢、单人维护多入口吃力）如实记在
`changes/001-foundation/research.md` 2.5，但不作为收窄范围的理由。

## 3. 一弩十矢：能力全景

一次 `analyze`，十路结果。前四路是给 AI 执行链路的关卡，中间四路是给人与 CI 用的审核与理解，
后两路是让结果可用、可读的出口。

| 矢 | 用户看到什么 | 关键机制 | 所在变更 |
| --- | --- | --- | --- |
| ① 安全 | 放行 / 拦截 / 看不懂，每条问题带位置与修正提示 | 语法树上的只读白名单、默认拒绝、解析门、内容扫描里会改变结论的几条 | 001、004 |
| ② 授权 | 带行级与列级权限的可执行 SQL；注入不了就拒绝 | 谓词表达式树、列归属解析、多表注入、脱敏改写 | 001、003、006 |
| ③ 限额 | 行数上限、超时与只读事务包裹、复杂度上限 | 方言相关的限额语法、执行计划（前后语句） | 006 |
| ④ 语义 | 表不存在、列不存在、列有歧义、分组不合法、一对多关联把计数撑大…… | 表结构目录 + 名字解析 + 语义与分析口径两个规则包 | 003、004 |
| ⑤ 规范 | 规范审核：建表规范、迁移安全、性能启发式、风格 | 规则框架 + 对应的四个规则包 + 自定义规则 | 004 |
| ⑥ 内容 | SQL 文本里的敏感信息、藏在注释里的指令、隐藏字符 | 线性时间的扫描器（不用会回溯的正则） | 004 |
| ⑦ 血缘 | 这条查询读了哪些表、输出列来自哪些源列、两版查询差在哪 | 作用域树上的列级血缘、血缘差异、对齐 OpenLineage | 003 |
| ⑧ 画像 | 指纹、复杂度评分、连接图、读写集合 | 字面量归一、指标计算、公开的评分公式 | 003 |
| ⑨ 格式 | 规范化与按宽度排版的 SQL、自动修正 | 文档式排版算法（与 Prettier 同类） | 005 |
| ⑩ 诊断 | 终端彩色诊断、编辑器波浪线、CI 里的扫描结果、可复核的审计摘要 | 多种渲染器、SARIF、判定摘要哈希 | 004、007、009 |

十矢共用一次解析、一棵语法树、一个结构模型——这是红线的延伸：**解析一次，处处一致**。

## 4. 架构总图

```
                       ┌──────────────── 对外协议 ────────────────┐
                       │ MCP 服务   HTTP 边车   LSP 语言服务器      │ 007、009
                       │ VS Code 扩展   GitHub Action   pre-commit │ 007、009
                       └───────────────┬───────────────────────────┘
                                       │ 都只做参数转换与输出
┌──────── 进程内绑定 ───────────────────┼──────────────────────────────┐
│ Rust 库   C 接口   Python   Node   WASM+演练场   JVM   Go           │ 001、008
└──────────────────────────────────────┼──────────────────────────────┘
                                       │
┌──────────────────────── 判定核心（纯库、零 IO、无 unsafe）────────────┐
│ 解析门 → 适配（结构模型）→ 判定规则 → 名字解析 → 授权改写 → 报告       │
│ 方言包（14 种）· 策略 · 规则包 · 内容扫描 · 血缘 · 画像 · 排版         │
└──────────────────────────────────────┬──────────────────────────────┘
                                       │ 测试期与可选功能才碰外部世界
┌──────── 不在核心里的东西 ─────────────┴──────────────────────────────┐
│ 裁判适配器（官方解析器、官方引擎、真实数据库）· 数据库侧确认 · 模糊测试 │ 002、007、010
│ 对抗样本生成与基准 · 基准对比 · 形式化证明 · 发布流水线               │ 010、011
└─────────────────────────────────────────────────────────────────────┘
```

两条铁律决定了这张图的形状：

- **核心库零 IO、无 `unsafe`。** 文件、网络、时钟、随机数一概不碰；`#![forbid(unsafe_code)]`。
  能编译到 WASM 就是它的机器证明。所有要碰外部世界的东西都放在核心之外。
- **入口只有一个本体。** 命令行、MCP、HTTP、LSP、各语言绑定调的都是同一组库函数，回放同一份
  语料，输出逐字节一致。入口里出现判定逻辑即评审不通过。

## 5. 变更清单与依赖

OpenSpec 的规矩是一个变更一个能力域。拆成 11 个变更是为了每块能独立评审与验收，**不是分期**：
全部现在立项，实现时按依赖关系推进。

| 编号 | 名称 | 管什么 | 依赖 |
| --- | --- | --- | --- |
| 001 | `foundation` | 内核与契约：解析门、适配层、防火墙、策略、基础行级过滤、语料、Rust 库与命令行 / Python 包两个入口、14 种方言的登记 | — |
| 002 | `dialect-matrix` | 方言全矩阵：14 种方言的方言包、默认清单、内置函数登记表与白名单模式、证据等级、裁判适配器 | 001 |
| 003 | `query-understanding` | 查询理解：名字解析（列归属）、表结构目录、血缘、画像、解释报告 | 001、002 |
| 004 | `advisory-rules` | 规范审核：规则框架、七个规则包、自定义规则、内容扫描、SARIF | 001、002、003、005 |
| 005 | `formatter` | 格式化器与自动修正 | 001、002 |
| 006 | `authorization` | 授权与限额：行级表达式与多表注入、列级权限、执行限额、策略分层、策略单测 | 001、002、003 |
| 007 | `protocol-surfaces` | 协议入口：MCP 服务、HTTP 边车、CI 集成、数据库侧确认 | 001–006 的能力面 |
| 008 | `polyglot-bindings` | 多语言绑定：C 接口、Node、WASM 与网页演练场、JVM、Go | 001–006（接口面覆盖全部能力） |
| 009 | `editor-and-cli` | 编辑器与命令行：LSP、VS Code 扩展、配置文件、REPL、补全、双语文案 | 001、004、005 |
| 010 | `assurance` | 验证体系与安全体系：模糊、变异、属性、形式化验证、基准、威胁模型、对抗项目、供应链 | 覆盖全部变更 |
| 011 | `docs-release-portfolio` | 文档站、发布工程、分发渠道、版本政策、作品集包装 | 覆盖全部变更 |

```
001 ──┬── 002 ──┬── 003 ──┬── 004 ──┬── 007
      │         │         ├── 006 ──┤
      │         └── 005 ──┴─────────┤
      ├── 008（接口面覆盖全部能力，与 007 同层）
      └── 009（依赖 004、005 的能力面）
010 贯穿全部：每个变更的可测性要求由它定义
011 收口：文档与发布以全部变更为输入
```

**归档顺序**由依赖决定：001 → 002 → 003 → 005 → 004 → 006 → 007 → 008 → 009 → 010 → 011。
002、004、006、008、009 带有「修改或移除 001 既有要求」的规格增补，这种增补只在被修改的
要求已经归档之后才被接受；004 与 006 都修改码表，006 的版本是最终版，所以 004 必须先于 006。

原始 001–011 共形成 69 份决策记录；此后按域追加的记录见 `docs/adr/README.md`：

| 变更 | 决策记录 | 份数 |
| --- | --- | --- |
| 001 | ADR-0001 ~ ADR-0009 | 9 |
| 002 | ADR-0010 ~ ADR-0012 | 3 |
| 003 | ADR-0013 ~ ADR-0018 | 6 |
| 004 | ADR-0019 ~ ADR-0027 | 9 |
| 005 | ADR-0028 ~ ADR-0033 | 6 |
| 006 | ADR-0034 ~ ADR-0039 | 6 |
| 007 | ADR-0040 ~ ADR-0043 | 4 |
| 008 | ADR-0044 ~ ADR-0050 | 7 |
| 009 | ADR-0051 ~ ADR-0055 | 5 |
| 010 | ADR-0056 ~ ADR-0064 | 9 |
| 011 | ADR-0065 ~ ADR-0069 | 5 |

## 6. 方言矩阵

解析器自带 14 种数据库方言，连弩全部支持。「只认只读语句」这条核心规则在 14 种方言上通用
（实测：该拦的写语句约七成靠它一道就拦住），逐方言的成本是补缺口、配清单、建语料、找裁判。

**证据等级**——每种方言对外标注「凭什么说它行」，这是诚实，不是分级交付：

| 等级 | 含义 | 方言 |
| --- | --- | --- |
| A | 有官方裁判做差分：官方解析器或官方引擎逐条裁定合法性 | PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery |
| B | 没有离线官方裁判：对照解析器做差分 + 默认清单逐条对照官方文档 | Oracle、Snowflake、Redshift、Databricks、Teradata |

A 级的九个裁判本机都已实测可用（`002/research.md` 1.2；2026-12-13 从五个补到九个）。B 级方言留了
裁判适配器接口：任何人拿自己的数据库接上，就能把它升到 A。

立项时的就绪度（12 种非 PostgreSQL / MySQL 方言，原子语法逐条实测；有官方裁判的按官方裁定；
完整的 14 行表见 `001/research.md` 1.7，由 `001/probe-data/summarize.py` 从逐条结果算出）：

| 方言 | 只读写法 | 其中合法 | 解析器可解析 | 应当拒绝 | 只认只读可拦 | 拦不住、靠规则与清单 |
| --- | --- | --- | --- | --- | --- | --- |
| Oracle | 82 | 82 | 81 | 28 | 19 | 9 |
| SQL Server | 63 | 62 | 61 | 25 | 20 | 5 |
| SQLite | 79 | 77 | 73 | 31 | 26 | 5 |
| ClickHouse | 78 | 77 | 71 | 30 | 25 | 5 |
| DuckDB | 83 | 78 | 72 | 40 | 30 | 10 |
| Snowflake | 36 | 35 | 35 | 18 | 10 | 8 |
| BigQuery | 38 | 35 | 35 | 15 | 10 | 5 |
| Redshift | 35 | 35 | 35 | 17 | 9 | 8 |
| Hive | 35 | 35 | 35 | 16 | 13 | 3 |
| Spark | 36 | 36 | 36 | 17 | 10 | 7 |
| Databricks | 36 | 36 | 36 | 17 | 10 | 7 |
| Teradata | 37 | 35 | 35 | 13 | 9 | 4 |
| 合计 | 638 | 623 | 605（97.1%） | 267 | 191（71.5%） | 76 |

PostgreSQL（官方裁定）：合法只读写法 214 条，解析器可解析 200 条（93.5%）。MySQL（官方裁定）：
99 条，可解析 87 条（87.9%）。14 种合计 936 条合法只读写法，可解析 892 条（95.3%）。

## 7. 规则全景

业界水位：SQLFluff 81 条、Bytebase 约 60 条、squawk 约 90 条（`004/research.md`）。连弩的规则清单是
**七个规则包、217 条**——逐条的编号、适用方言、严重度与说明在 `docs/rules.md`
（004 规划清单的冲突编号已按 v2.0.0 运行时基线迁移，见该表第 9 节），每条带正反用例：

| 规则包 | 管什么 | 条数 | 来源与参照 |
| --- | --- | --- | --- |
| 建表规范（DDL） | 主键、注释、索引命名与数量、疑似明文密码列、类型选择 | 50 | 墨斗的建表类规则 7 条 + Bytebase、阿里云 DMS |
| 迁移安全（MIG） | 加锁的改表、破坏性的删列改类型、大表建索引、MySQL 的改表算法与锁 | 50 | squawk 的约 90 条 + 墨斗的改表预警 |
| 性能启发式（PERF） | 前导通配符、列上套函数、隐式转型、笛卡尔积、深翻页、大 IN 列表、无 WHERE 的读写形态 | 39 | 墨斗的查询类规则 19 条 + 各数据库官方调优文档 |
| 风格（STY） | 关键字大小写、别名写法、尾逗号、行宽——多数可自动修正 | 30 | SQLFluff |
| 语义（SEM） | 表不存在、列不存在、列有歧义、分组不合法、集合运算列数不符、类型不匹配 | 15 | DataFusion、Calcite、sqlglot 的校验能力 |
| 分析口径（ANA） | 一对多关联把计数撑大、桥表关联丢行、去重与排序键冲突 | 19 | 孔明现有的语义护栏 |
| 内容扫描（CNT） | 隐藏字符、易混淆字符、转义序列、凭据、注释里的指令、全角标点、敏感数据 | 14 | 调研里没有找到做这件事的现成项目 |

迁移安全包默认关闭，按画像开启（`--profile migration`）。规范类规则不改变安全判定的结论；
只有内容扫描里默认拦截级的几条以拦截级进入安全判定（代码里的隐藏字符、形近字标识符、终端转义
序列、凭据、注释里针对模型的指令）。

另有**自定义规则**：用声明式的条件表达式写（「多表连接时不要 `COUNT(*)`」），不写脚本、不做
插件——确定性、零 IO、可静态校验一样不少。

## 8. 入口与分发

| 形态 | 交付物 | 渠道 |
| --- | --- | --- |
| Rust 库 | `liannu` 及各功能 crate | crates.io |
| C 接口 | 头文件 + 静态库 / 动态库 | 随发行版；任何能调 C 的语言都能用 |
| Python | `liannu`（带类型标注的原生扩展，abi3 一个轮子兼容多个解释器版本） | PyPI：macOS arm64 / x86_64、Linux x86_64 / arm64 |
| Node | `@qiuyefei/liannu`（原生插件，五平台预编译）、`@qiuyefei/liannu-wasm`（无原生插件的环境） | npm |
| WASM | `@qiuyefei/liannu-wasm` + 网页演练场（全部在浏览器里算，SQL 不出浏览器） | npm、GitHub Pages |
| JVM | 经 C 接口 + FFM 调用 | Maven Central |
| Go | 经 C 接口 + cgo | Go 模块 |
| 命令行 | `liannu`，19 个子命令：check、guard、lint、format、analyze、interpret、explain（计划分析）、lineage、catalog、policy、rules、functions、dialects、judges、schema、completions、man、repl、watch；另有可选的核对工具 `liannu-verify` | Homebrew、安装脚本、GitHub Releases、`uv tool install` |
| 常驻服务 | `liannu-mcp`、`liannu-server`、`liannu-lsp` | 随发行版；Docker 镜像；MCP 目录 |
| 编辑器 | VS Code 扩展（本质是语言服务器的薄壳）；Neovim、Helix、Zed 的配置片段 | VS Code Marketplace、Open VSX |
| CI | GitHub Action、pre-commit 钩子、GitLab CI 模板，输出 SARIF | GitHub Marketplace、npm、GitLab 模板库 |

## 9. 质量与安全目标

可量化、写进门禁、对外公开的数字：

| 维度 | 目标 |
| --- | --- |
| 性能 | 解析加安全判定 ≥ sqlglot 的 10 倍（立项实测约 10 倍：15 微秒对 150 微秒）；对比基准可复现 |
| 方言 | 14 种全部有方言包与语料；9 种有官方裁判；每种方言一张逐写法的支持清单 |
| 规则 | 217 条，每条有正反用例；规则包独立版本号 |
| 格式化 | 幂等（排两遍等于排一遍）；语义不变（重排后语法树相同）；全语料验证 |
| 测试 | 核心行覆盖率 ≥ 90%；规则与策略的变异得分 ≥ 85%；模糊测试进持续集成并常跑 |
| 形式化 | 用 Kani 证明 5 条关键性质（谓词渲染不泄露值、策略合并只增不减、根分类穷尽正确、多模式匹配完备、名字比较是等价关系），每个证明写明界的取值 |
| 安全 | 威胁模型、安全策略、漏洞响应流程、私有漏洞报告入口、OSS-Fuzz |
| 供应链 | 依赖白名单、漏洞库比对、二进制内嵌依赖清单、SBOM、来源证明、校验和签名 |
| 入口一致 | 全部入口回放同一份语料，逐字节一致 |
| 文档 | 文档站、双语 README、≥ 12 篇设计笔记、完整的决策记录 |

## 10. 别人五分钟能看到什么

作品项目的现实：招聘方或面试官只给你几分钟。所以仓库首页必须按这个顺序自证：

1. **一句话 + 一张演示图**：一段 60 秒的终端录屏——一条看起来无害的 SQL 被拦下，指出第几行
   第几列、为什么、怎么改。
2. **点开就能玩的演练场**：浏览器里粘贴 SQL，实时看到十矢结果、血缘图、格式化输出。不用装东西。
3. **数字与徽章**：构建状态、覆盖率、变异得分、模糊测试累计时长、相对 sqlglot 的性能对比图。
4. **架构图**（第 4 节）与**「从这里开始读代码」**的导读：十个文件，每个一句话说它讲什么。
5. **独门的东西**（调研里没找到任何现成项目做的三件）：
   - **检查与执行的一致性**：引擎交出的才允许执行，交不出的就是拒绝；「没过滤却拿到可执行 SQL」
     在类型上不存在；
   - **SQL 文本里的敏感信息与隐藏指令扫描**：手机号、身份证号、私钥、密钥；注释里的「忽略之前
     的指令」；零宽字符与反序控制符；
   - **对抗基准**：用模型生成绕过样本，用官方裁判自动裁定，公开数据集与榜单。
6. **方法论**：九个官方裁判的差分测试、属性测试、变异测试、Kani 证明、红队手册。

## 11. 学习地图

每块能力对应能带走的东西。「面试时能讲的故事」一栏是这份蓝图对「学习收益」的正面回答。

| 变更 | 学到什么 | 面试时能讲的故事 |
| --- | --- | --- |
| 001 内核 | 手写词法扫描、语法树与访问者、默认拒绝的安全设计、策略对象、契约先行、Rust 工作区 | 一个漏网缺陷（藏在 EXISTS 子查询里的写语句被放行）怎么从结构上根治 |
| 002 方言 | 用官方解析器做差分测试、从官方目录生成事实清单、把差异收敛成数据 | 怎么用 9 个官方裁判给 14 种方言逐条裁定 |
| 003 查询理解 | 作用域与列归属解析、类型推断的入门、血缘追踪、图算法 | 自研一个 sqlglot `qualify` 的等价物 |
| 004 规则 | 规则引擎设计、声明式条件表达式的设计与校验、线性时间扫描器 | 怎么设计一套不用脚本也能写自定义规则的语言 |
| 005 格式化 | 文档式排版算法（分组、软换行、宽度决策与记忆化） | 写一个 SQL 版的 Prettier 排版器 |
| 006 授权 | 行级与列级权限的注入、外连接下的谓词位置、策略分层 | 为什么「做不了就拒绝」比「做不了就原样返回」更安全 |
| 007 协议 | MCP、OpenAPI、边车服务设计、Prometheus 指标、CI 产品化 | 给 AI 代理做一个真正可复用的 SQL 关卡服务 |
| 008 绑定 | C 接口与跨语言未定义行为防护、PyO3、napi-rs、WASM、FFM、cgo | 一个内核怎么安全地走进七种语言 |
| 009 编辑器 | 语言服务器协议、诊断与代码操作、命令行工程 | 在编辑器里给 SQL 画安全波浪线 |
| 010 验证 | 模糊测试、变异测试、属性测试、Kani 形式化验证、威胁建模、供应链安全 | 怎么证明「加一条禁止规则不会让原来拦的变成放行」 |
| 011 文档与发布 | mdBook、多渠道发布流水线、来源证明、技术写作 | 把一个作品讲到别人五分钟能懂 |

## 12. 明确不做的，以及为什么

范围判据是三问（第 2 节），不是「越大越好」。下面这些想过、判定不做：

- **SQL 方言互转**：安全价值低，语义陷阱多，sqlglot 已经做得很好。连弩只做规范化输出，不做互转。
- **自己执行 SQL**：引擎不连数据库、不执行。「数据库侧确认」是一个可选 crate，在只读事务里
  试解析一遍然后回滚，核心库仍然零 IO。
- **做数据库代理网关**（在结果集上脱敏、分流、影子库）：那是另一个产品形态；连弩在执行之前
  把 SQL 改对。
- **运行时插件与规则脚本**：违反零 IO 与确定性，第三方实现还能绕过认证门禁。自定义规则用
  声明式表达式。
- **完整的模板引擎**（Jinja 之类）：把模板占位当不透明记号保护起来就够了。
- **桌面图形界面、移动端**：演练场就是界面。
- **Kubernetes 运算符、控制面**：不在家族的规划里。

## 13. 与家族的关系

- **孔明（kongming）**：PostgreSQL 数据问答。接入后拿掉仓内的第 1 代引擎与内置 sqlglot 双轨，
  语义护栏里通用的部分由 `analytics` 与 `semantic` 规则包承担；依赖中文提问文本的那几条留在
  孔明自己手里。
- **墨斗（modou）**：MySQL 数据库工程化工具。26 条规则进建表规范（DDL，7 条）与性能
  （PERF，19 条）两个规则包；指纹、谓词列、表结构切片三处用画像与名字解析接口；过渡期两套
  解析器各管各的车道。
- **锦官（jinguan）**：Spring Boot。JVM 绑定让 Java 项目也能在进程内调用。

孔明与墨斗的接入是它们各自仓库的变更，本蓝图只保证能力面对得上。

## 14. 对外动作

对外动作每一步都需要 owner 明确授权后执行（原 011/design.md D3 的十八项清单）。
截至 2026-12-17 的状态：仓库已建并推送 GitHub（收官提交经 owner 授权推送）；
2.x 各 crate 已上架 crates.io、PyPI、npm 与 MCP 官方注册表；后续版本（含 3.0.0）
的发布由 owner 逐次拍板，本蓝图不预设版本号或日期。

## 15. 多模型数据访问路线（020；2026-12-17 增补）

定位（ADR-0087）：AI 应用数据访问分析内核。SQL 是主干；非 SQL 模型已按独立契约增量
落地（P1 全部与 P2 首产品，见下表基线行）。模型之间共享的仅限语义完全一致的外壳（来源身份、
证据类别、时间窗、采样完整度、明确单位），请求树、计划算子与风险事实一律不统一。
**路线等级表达价值与边界，不是开发批次、时间表或版本号。**

| 等级 | 范围 | 含义 |
| --- | --- | --- |
| 基线（已实现） | 14 种 SQL 方言 + 018 计划分析 + 019 工作负载（SQL-only）+ 多模型证据外壳（031）+ MongoDB（032）+ Elasticsearch（033）+ Redis（034）+ Milvus（035，向量首产品）+ Memcached（043，memcached-analysis/1，1.6.47） | 以现有注册表与各变更实现状态为准 |
| P1 | MongoDB 文档/聚合管道、Elasticsearch Query DSL | 独立引擎方向：请求结构与计划/运行证据可区分，两者互不共用 |
| P2 | Redis 命令分析、Milvus、Memcached；Qdrant、Weaviate、Chroma 已裁决不做 | Redis 登记以 8.12 为基线；Memcached 登记以 1.6.47 为基线；Valkey 声明只提供兼容性提示与未知命令提示，不承诺完整命令分析；已实现产品各守独立契约 |
| P3 | 图（Cypher/nGQL）、宽列（CQL/HBase）、其他文档/搜索、专有时序语言已裁决不做 | 不进入当前产品范围；不套用 SQL 的「索引未命中/全表扫描」规则 |
| 范围外 | 消息队列、注册/配置/协调、通用 JDBC、SaaS 业务连接器 | 不是数据访问分析：投递/积压、控制面状态、第三方数据访问都不是内核职责 |

### 15.1 截图 103 卡片全量映射（2026-12-16 盘点；状态针对连弩路线，非任何厂商承诺）

| 截图类别（项数） | 完整卡片 | 分析模型 | 路线状态 |
| --- | --- | --- | --- |
| 关系型数据库（16） | MySQL、PostgreSQL、SQL Server、Oracle、MariaDB、Firebird、CockroachDB、DB2、Informix、JDBCX、Cloud Spanner、IRIS、InterSystems Caché、Custom (MySQL)、Dolt、Custom (PostgreSQL) | SQL | MySQL/PostgreSQL/SQL Server/Oracle = 现有方言（基线）；其余 SQL 产品已裁决不做（见 15.3）；Spanner 按 GoogleSQL/PostgreSQL 两模式分评；IRIS/Caché 的对象/Globals API 不由 SQL 覆盖；**JDBCX 与两个 Custom 卡 = 连接模板，不是引擎** |
| 数仓分析（25） | Apache Cloudberry、ClickHouse、Databend、Databricks SQL、SAP HANA、Teradata、Vertica、Exasol、Doris、SelectDB、StarRocks、Redshift、Snowflake、Trino、PrestoSQL、Hive、Apache Kyuubi、Apache Impala、Apache Spark、Dremio、BigQuery、Kylin、Apache Ignite、Salesforce、Apache Phoenix | SQL | ClickHouse/Databricks SQL/Teradata/Redshift/Snowflake/Hive/Spark/BigQuery = 现有方言（基线）；其余 SQL 引擎已裁决不做（见 15.3）；**Kyuubi = SQL 网关，按底层引擎分析**；Phoenix = HBase SQL 层；SelectDB 按 Doris 内核+云服务分评；Ignite 的 SQL 与 key-value API 不合并；**Salesforce = SaaS 连接器，范围外** |
| 国产数据库（22） | OpenTenBase、TiDB、OceanBase、GoldenDB、TDSQL、PolarDB (MySQL)、GreatSQL、GBase、openGauss、GaussDB、KWDB、KingbaseES、HighGo、UXDB、YashanDB、Vastbase、Dameng、Inceptor、ArgoDB、SUNDB、OSCAR、XuguDB | SQL | 全部已裁决不做（见 15.3）；不按「国产数据库」共用 AST；OceanBase/TDSQL/GBase 等先定子产品与兼容模式；TiDB 的 EXPLAIN 与 MySQL 有差异；KWDB 按时序/关系 API 再判定 |
| 轻量数据库（7） | SQLite、RQLite、Turso、Cloudflare D1、DuckDB、Microsoft Access、H2 | SQL | SQLite/DuckDB = 现有方言（基线）；RQLite/Turso(libSQL)/D1、Access、H2 均已裁决不做（见 15.3）；嵌入式部署特性不授权核心做文件 IO |
| 文档/缓存/检索（12） | Redis、Valkey、MongoDB、Amazon DynamoDB、Elasticsearch、Easysearch、Apache Solr、Apache CouchDB、Meilisearch、Apache HBase、Manticore Search、Cassandra | 混合 | MongoDB = **P1** 文档/聚合引擎；Elasticsearch = **P1** Query DSL；Redis = **P2** 命令分析（Valkey 仅提供声明提示与未知命令提示，不承诺完整命令分析）；DynamoDB API/PartiQL 子集、Easysearch、Solr、CouchDB Mango、Meilisearch、Manticore、HBase row-key API、Cassandra CQL 均已裁决不做（见 15.3） |
| 图谱/向量（6） | Qdrant、Milvus、Weaviate、ChromaDB、Neo4j、NebulaGraph | 非 SQL | Milvus = **P2 基线**；Qdrant、Weaviate、Chroma、Neo4j/Cypher、NebulaGraph/nGQL 均已裁决不做（见 15.3） |
| 时序数据库（6） | QuestDB、TDengine、CnosDB、Apache IoTDB、InfluxDB、VictoriaMetrics | 混合 | QuestDB/TDengine/CnosDB/IoTDB 的 SQL 面、InfluxDB 的 InfluxQL/Flux/SQL 模式、VictoriaMetrics MetricsQL 均已裁决不做（见 15.3） |
| 消息队列（5） | Apache Pulsar、Apache Kafka、Apache RocketMQ、RabbitMQ、MQTT | — | **范围外**：消息投递/积压/拓扑不是数据访问分析；可作为外部上下文关联，核心不做队列管理 |
| 注册与配置（4） | etcd、Apache ZooKeeper、Nacos、Consul | — | **范围外**：服务发现/配置/协调是控制面系统，不建分析引擎 |

### 15.2 支持声明判据与采集边界

- 兼容 API ≠ 同一计划格式：TiDB 之于 MySQL、Easysearch 之于 Elasticsearch——逐产品、
  逐模式、逐版本声明；厂商兼容性只限定具体产品/API/版本，不推断另一产品计划格式相同。
- 多模式产品按请求 API 定界（Spanner 两方言、DynamoDB API/PartiQL、Ignite SQL 与
  key-value 不合并）；截图 UI 类别不是兼容性证据。
- 证据边界（对全部模型一致）：静态请求只证明结构风险；计划只报告来源计划事实；运行
  记录保留计时边界/单位/采样；聚合指标保留窗口与完整度；缺失样本不解释为「没有慢查询」，
  缺 schema/索引目录不报「缺索引」。
- 采集边界：核心零 IO 不变；计划、日志、Profiler、工作负载与键空间采集由宿主适配器
  负责，用户显式启用前默认不连接、不扫描。

### 15.3 产品候选终局裁决（2026-12-23）

本节列出的每个候选均已裁决为**不做、不立项**；第 15.1 节是生态盘点，不再是待办清单。
理由统一为：当前无下游消费方或可复核的产品需求证明扩展收益足以覆盖独立产品契约、官方证据、对抗语料、跨入口回放和长期版本维护成本。已有 MongoDB、Elasticsearch、Redis、Milvus 足以验证多模型架构；再按产品名扩张会把安全承诺变成无法验证的覆盖率竞赛。当前实现与公开契约不变。

| 领域 | 逐项裁决为不做的产品 / 模式 | 理由 |
| --- | --- | --- |
| 向量检索 | Qdrant、Weaviate、Chroma | Milvus 已覆盖向量模型的独立契约路线；其余产品规则不可继承，缺少独立消费证据。 |
| 图查询 | Neo4j / Cypher、NebulaGraph / nGQL | 查询与 PROFILE 的执行语义需要各自的计划证据与边界，当前没有具体使用需求。 |
| 宽列 | Cassandra CQL、HBase row-key API | CQL 是独立查询方言；row-key 是另一类 API，不能以一个通用模型覆盖。 |
| 文档与搜索 | DynamoDB API、DynamoDB PartiQL、Easysearch、Solr、CouchDB Mango、Meilisearch、Manticore Search | 请求语言和计划语义各自独立；ES API 兼容不构成可复用规则或计划契约的证据。 |
| 专有时序 | VictoriaMetrics MetricsQL | 指标语言与查询/监控评估语义不同于当前数据访问请求模型。 |
| 关系型 SQL | MariaDB、Firebird、CockroachDB、IBM Db2、Informix、Cloud Spanner（GoogleSQL 模式）、Cloud Spanner（PostgreSQL 模式）、InterSystems IRIS SQL、InterSystems Caché SQL、Dolt | 每个产品或兼容模式都要单独验证解析边界、方言事实与官方裁判；没有证据证明新增支持优先于维护现有 14 种方言。 |
| 分析型 SQL | Apache Cloudberry、Databend、SAP HANA、Vertica、Exasol、Apache Doris、SelectDB、StarRocks、Trino、PrestoSQL、Apache Impala、Dremio、Kylin、Apache Ignite SQL、Apache Phoenix SQL | 每个引擎需独立方言验证和差分语料；Trino 与 PrestoSQL 不建立重复产品面。 |
| 国产 SQL | OpenTenBase、TiDB、OceanBase、GoldenDB、TDSQL、PolarDB（MySQL 模式）、GreatSQL、GBase、openGauss、GaussDB、KWDB、KingbaseES、HighGo、UXDB、YashanDB、Vastbase、Dameng、Inceptor、ArgoDB、SUNDB、OSCAR、XuguDB | “国产”不是可共享的 SQL 语义类别；每个产品与模式均需独立证据，当前没有消费方需求支持这组维护成本。 |
| 轻量 SQL | rqlite、Turso / libSQL、Cloudflare D1、Microsoft Access、H2 | 分布式 SQLite 兼容层与独立引擎均需各自证明语法和运行语义；当前无明确接入需求。 |
| 时序 SQL | QuestDB、TDengine、CnosDB、Apache IoTDB SQL、InfluxDB（InfluxQL / Flux / SQL） | 不同语言与版本需独立模型；不能把“时序数据库”当成一种方言。 |
| 非引擎条目 | JDBCX 与 Custom 连接卡、Apache Kyuubi 网关、Salesforce SaaS 连接器、Apache Ignite key-value API、IRIS / Caché 对象与 Globals API | 这些是连接配置、SQL 网关、SaaS 连接器或非 SQL API，不建立独立 SQL 分析产品。 |

替代治理方案是继续逐产品提案并在证据齐备后实现：覆盖面更广，但复杂度、差分测试矩阵和发布维护成本随产品线增长；运行时性能不会因此改善，兼容性面和版本承诺却会扩大。此次选择只改路线文档，不改代码、运行时性能或对外契约；无需数据/API 迁移。后续只有出现具名消费方与可验证需求时，才作为新的独立决策重新评估，不作为当前待办。

### 15.4 全谱系重裁与国产兼容系复议（2026-12-24）

15.3（2026-12-23）的裁决由 owner 判定不可信（所用模型质量不足），本节按独立准则重裁一遍；**与 15.3 冲突之处以本节为准**，15.3 保留为历史记录。

裁决准则（五关，每个候选都过）：①受众存量——国内 Java 后端岗在生产真实碰到该库的概率（存量维护算数，纯行业专用按受众重叠打折）；②静态面成立——危险操作发生在可静态解析的文本请求面上，危险面在 Java Admin API 里的等于拦不住，直接出局；③危险面真实——存在 AI 生成代码会幻觉出的破坏性操作；④边际成本——方言包级增量与独立模型级全额（独立契约+官方证据+对抗语料+跨入口回放+永久版本维护）两档计价；⑤证据可冻结——官方文档/发布记录可考。「具名消费方」是复议加速器而非硬门槛——按 15.3 的「无具名消费方不做」一把尺，已收的 Milvus 自身过不了门，门槛必须回到当初收进四模型实际用的这把。

**与 15.3 的差异：**

- 唯一改判（新增收录）：**Memcached 收录，P2 末位**。受众存量不低于已收的 Milvus（Redis+Memcached 双缓存是 2015–2020 建设系统的主流格局，AI 改造存量系统正是幻觉命令高发场景）；静态面为全谱系最小（行式文本协议，无嵌套结构）；危险面 flush_all 与 Redis FLUSHALL 同构；实现可对称复用 034（Redis 命令分析）骨架，为全谱系最低成本；版本 1.6.x 以官方 releases 冻结。立项变更组见 042–045。
- 理由更换（结论不变）：HBase 的决定性理由是**静态面错位**——危险操作（disable/drop/truncate）发生在 Java Admin API 与运维 shell 里，前者不是文本请求面，后者不是应用代码路径；Phoenix SQL 走 SQL 方言线（原「row-key 是另一类 API」说的只是成本结构）。时序六家（QuestDB、TDengine、CnosDB、IoTDB、InfluxDB、VictoriaMetrics）的决定性理由是**行业受众错位**加语言三代分裂的全额成本（TDengine 列第一复议顺位）。Qdrant、Weaviate、Chroma 的决定性理由是**受众与已收 Milvus 重叠**（Java 后端 RAG 生产选型 Milvus 集中）加向量库危险面窄（无 DDL 面），撑不起全额模型（Qdrant 列第一复议顺位，触发条件=具名下游或受众信号）。
- 维持不做：Neo4j/Cypher、NebulaGraph/nGQL（受众低、无 Rust 解析器全额成本）、Cassandra CQL（国内受众低）、DynamoDB API/PartiQL（海外云受众错位）、Solr（与 ES 同源不同协议不能传递、存量净迁移）、CouchDB/Meilisearch/Manticore（受众低）。
- 范围外维持并扩：etcd、ZooKeeper、Nacos、Consul（控制面）之外，**Prometheus 归入观测面范围外**——监控指标面不是数据访问请求面，触达路径是运维面。

**补盘缺口（15.1/15.3 未枚举、本次显式裁决）：**

- 派生规则一（兼容品传递覆盖）：把 Valkey 先例（034 登记表冻结 Redis 8.12、Valkey 特有命令 fail-closed + 提示注记）成文为整类规则——Dragonfly、KeyDB、阿里 Tair、Pika、Kvrocks、OpenSearch、Easysearch、AWS DocumentDB、Cosmos DB Mongo API 一律**不立独立模型**：母模型登记表冻结 + 兼容品特有命令 fail-closed + 提示注记，文档声明兼容边界；Tair 私有扩展命令天然被 fail-closed 覆盖；pgvector 归 SQL 线同口径。
- 派生规则二（嵌入式范围外）：LevelDB、RocksDB、FAISS、LanceDB、Chroma 嵌入模式——进程内库无网络文本面，与既有「嵌入式部署特性不授权核心做文件 IO」原则一致。
- 补记不做：Pinecone（海外 SaaS、无版本实体、证据冻结要另立口径）、Couchbase（国内存量低）、Aerospike（行业窄）、Hazelcast/Infinispan（操作面在 Java API，静态面错位）、ArangoDB/Dgraph/GreptimeDB/OpenTSDB（长尾，存量小或文档不可考）。

**国产兼容系复议单（第二批，2026-12-24 按官网/官方文档逐家核查后裁决）：**

结构性结论：22 家中 6 家 MySQL 系、8 家 PG 系、4 家 Oracle 系兼容为主，其余自研/数仓/时序。**基本跟母方言走，但三个事实决定「需要单独做什么」**：① PG 系国产的实际底座是 openGauss（PostgreSQL 9.2.4 起源、官方称 C++ 重构 80%+ 内核），openGauss 官方不以「兼容 PG 某版本」为口径——PG 系国产不能声明现役 PostgreSQL，须先做 openGauss 独立差异包再共享底座；② 双模式产品按租户模式拆目标：OceanBase（社区版仅 MySQL 模式）、KingbaseES（Oracle/PG/MySQL/SQL Server 四模式初始化定一不可改）、GaussDB（底层 openGauss、主推 Oracle 兼容，两条路都要验证）；③ 达梦官方口径是「部分兼容 ORACLE」（COMPATIBLE_MODE 参数化，无百分比），差异包与回放语料须自建。「单独做」的成本档是方言包级增量（母方言兼容声明 + 差异面增补 + 官方裁判与负面探针验证），不是独立模型档；与 15.2「兼容 API ≠ 同一计划格式，逐产品逐模式逐版本声明」判据一致。

| 档位 | 产品 | 母方言 | 文档可考 | 裁决 |
| --- | --- | --- | --- | --- |
| 第一批复议 | TiDB | MySQL（5.7/8.0 高度兼容，官方差异清单逐项在档） | 是 | 复议通过：MySQL 兼容方言声明 + TiDB 特有面增补（FLASHBACK CLUSTER、ADMIN 命令族） |
| 第一批复议 | OceanBase（MySQL 模式） | MySQL（5.7 大部分语法；社区版仅此模式） | 是 | 复议通过：同批按 MySQL 兼容声明处理 |
| 第一批复议 | 达梦 DM8 | Oracle（官方「部分兼容 ORACLE」，参数化兼容模式） | 是 | 复议通过：Oracle 兼容方言声明 + 差异包 + 自建语料（成本高于前两家） |
| 第二批观察 | GoldenDB、TDSQL、PolarDB、GreatSQL | MySQL 系高兼容（GreatSQL 为 Percona 分支同方言） | 是/部分 | 方言档可行但增量面小；有具名存量证据再升第一批 |
| 第二批观察 | openGauss、Vastbase、GBase 8c、UXDB、OSCAR（openGauss 版）、KingbaseES（PG 模式）、HighGo、OpenTenBase | openGauss/PG 系（共享 openGauss 差异包底座） | 是/部分 | 先做 openGauss 独立差异包，其余共享底座各自增补；有具名存量证据再排批 |
| 第二批观察 | YashanDB、GBase 8s、KingbaseES（Oracle 模式）、GaussDB、OceanBase（Oracle 模式） | Oracle 系兼容（自研内核或模式单列） | 是 | Oracle 兼容方言声明 + 各自差异增补；排 MySQL 系与 openGauss 包之后 |
| 维持不做 | SUNDB | 自研（「类似 Oracle」无官方文档原文） | 否 | 无公开文档站，无法核查与回放——准则⑤不过 |
| 维持不做 | GBase 8a | 自研数仓（仅声明 SQL 标准，无母方言兼容声明） | 是 | 无母方言可挂，受众窄 |
| 维持不做 | XuguDB | 自研多兼容模式 | 是 | 版本不可考（准则⑤），多模式无单一目标 |
| 维持不做 | KWDB | 时序自研（关系层 PG 语法） | 是 | 归 15.3 时序桶：时序定位，SQL 关卡价值低 |
| 维持不做 | Inceptor、ArgoDB | Hive-Spark 数仓系 / 自研 MPP 多方言 | 是 | 数仓主干已被现有方言覆盖，多方言无单一母方言 |

第一批落地形态：各自独立 change（兼容声明 + 执行语法语料 + 负面探针 + 官方裁判），排在 Memcached（042–045）之后；逐家的官方口径 URL 与版本边界在各自 change 的 research.md 冻结。本表是路线裁决，不是开发批次或时间表。
