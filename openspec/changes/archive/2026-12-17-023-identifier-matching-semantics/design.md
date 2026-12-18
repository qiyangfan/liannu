# Design

## Context

标识符比对口径目前分散在三个调用点，各自隐式假设：resolve 的 CTE 匹配（带引号即精确）、catalog 的 `find_table`（丢引号一律折叠）、profile 的 `is_cte`（无视引号一律折叠）。14 方言官方语义矩阵（见 research.md）显示真实语义空间是「折叠方向 × 引号轴 × 对象类」三维，且部分方言受部署参数影响。本变更把这套语义收敛为方言包事实 + 单一共享匹配函数。

## Goals / Non-Goals

**Goals:**

- 方言包声明每方言的标识符匹配语义（官方证据逐条留档），名称解析、目录表匹配、画像 CTE 判定三处共用同一匹配函数。
- 消除 resolve/profile 在带引号 CTE 上的内部矛盾；目录匹配获得引号感知。
- 既有冻结语料逐字节不变（无引号 ASCII 路径行为不变的机器证明）；新对抗语料覆盖引号×大小写矩阵并十入口回放。

**Non-Goals:**

- 不改 JSON 契约结构；不新增判定类别；不建模非 ASCII 折叠；不为部署参数（lctn、排序规则、会话开关）引入引擎配置——详见 proposal Non-goals。

## Decisions

### D1 事实形态：按对象类声明匹配模式

方言包新增事实 `identifier_matching`，含**表类**与**列类**两个 `MatchMode`；CTE 与别名跟随表类。`MatchMode = { unquoted: fold_lower | fold_upper | exact, quoted: fold | exact }`。

- 表/列分开的理由是官方证据明摆着的类内分裂：BigQuery 表精确而列折叠；MySQL 列永远折叠而表随部署。合并成单一模式必然错一半。
- CTE/别名跟随表类：CTE 名就是表引用名空间的成员；14 方言官方文档均未对 CTE 单列口径。
- 14 方言登记（映射见 research.md 证据表）：SQLite/DuckDB/Redshift/Hive/Spark/Databricks/Teradata = 表列均 `{unquoted: fold_lower, quoted: fold}`；PostgreSQL = `{fold_lower, exact}`；Oracle/Snowflake = `{fold_upper, exact}`；ClickHouse = 表列均 `{exact, exact}`；BigQuery = 表 `{exact, exact}` / 列 `{fold_lower, fold}`；MySQL = 列 `{fold_lower, fold}` / 表按部署（默认登记 `{fold_lower, fold}`，lctn=0 部署由策略覆盖——登记处注明部署事实）。
- 执行口径（实施期修正，逐侧归一）：每个名字先按其自身引号形态走对应轴（带引号走引号轴、未引号走未引号轴）归一，再以归一化结果精确比较——SHALL NOT 因任一侧带引号就把整个比较切到引号轴（真实引擎对未引号名在解析期先折叠存储，任一侧切换模型会在「带引号定义 × 未引号同拼写引用」「未引号定义 × 带引号同折叠拼写」两类组合上偏离真引擎）。目录登记名（schema/表/列）是数据库 canonical 名，定义侧按原文参与比较。

### D2 策略与事实的组合：取更严格者

目录既有的 `case_sensitive` 策略保留为调用方对目录对象匹配口径的声明（覆盖 MySQL lctn、SQL Server CS 排序规则、Snowflake 会话参数、BigQuery `is_case_insensitive` 等部署事实）。目录 schema、表、列查找时，方言事实与策略中任一方为 exact 即 exact（按轴合成）。CTE 与别名属于 SQL 内部名字，只使用方言事实，不读取目录策略；这也保持画像对目录与策略的独立性。引擎拿不到部署真相时，目录对象查找向精确收是保守方向——宁可判「引用在目录里找不到/跳过」，不误判存在。

### D3 单一共享匹配函数，签名携带引号标记

方言包提供唯一匹配入口 `identifier_matches(def, def_quoted, name, name_quoted, mode) -> bool`，使方言差异由事实数据承载，而不是由解析、目录或画像模块各自实现。`resolve::cte_matches` 是该入口的薄封装；adapt 的 CTE 分类与相关子查询别名判断、catalog 的 `find_table`/schema 查找、profile 的 `is_cte` 都调用同一函数。各调用点使用匹配对象对应的模式：CTE、SQL 内部别名和画像用表类方言事实；目录 schema、表、列查找用合成后的匹配模式。adapt 保留表名、别名及引用的引号形态，避免在模型构建阶段提前转小写并丢失事实。

- `catalog::find_table` 签名增加引用侧 `quoted: bool` 参数（schema 参数同问一并处理）：**Rust API 破坏**，并入未发布 3.0.0 主版本线（017 批次口径），记 CHANGELOG 破坏清单 + versioning 迁移说明，ADR-0088 留档。不留旧签名并存变体（无调用方时死代码立即删）。
- profile 的 CTE 判定由此天然与血缘/resolve 同口径——分裂在结构上消失，而不是靠测试对齐；目录策略不改变 CTE 可见性或画像。

### D4 行为变化面与冻结语料

- 结论变化集中在「带引号 × 大小写不同」组合的输入上：方向一（SQLite 族带引号 CTE 从漏匹配变匹配）、方向二（PG 族带引号表引用从误匹配变不匹配）、方向三（resolve/profile 打架消失）；另含逐侧归一模型下的同向修正（评审期补）：带引号定义 × 未引号同拼写引用从误命中变不命中、未引号定义 × 带引号同折叠拼写从漏判变命中、canonical 目录名对大小写不同的未引号引用从误命中变不命中（均与真实引擎对齐）、CS 目录下 schema 限定段收紧为精确。
- 冻结语料（1979 案 + plans 31 + autofix 8 + workload 10）预期逐字节不变——它们不含触发组合，作为「无引号 ASCII 路径行为不变」的机器证明；新增对抗案单独入矩阵并全入口回放。
- 新对抗语料矩阵：每方言至少 2 案（带引号定义×大小写不同引用；带引号引用×目录匹配），覆盖三类分歧方向；产出后人工甄别再冻结。

### D5 折叠实现口径

沿用 KP-05 的 ASCII 折叠（`to_ascii_lowercase` / `eq_ignore_ascii_case`）；`fold_upper` 模式对 ASCII 字母折叠到大写比较。非 ASCII 一律精确（见 proposal Non-goals）。泛化/特设检查：本决策是「同一类实体的差异表达为方言配置」，新增/修正方言语义沿数据走，不在规则代码加分叉（红线：方言差异只进方言包）。

## Risks / Trade-offs

- 目录策略的既有用户把 `case_sensitive=false` 当「全折叠」理解 → 合成规则下带引号轴由方言事实接管，PG 类目录在引号引用上会从「误匹配」变「不匹配」，结论变严 → 在 CHANGELOG 与 versioning 迁移说明里列明这类输入的结论变化。
- ClickHouse 证据靠探针而非官方显式陈述 → research.md 已标注证据形态；官方文档后续明确时以官方为准更新登记。
- `find_table` 签名破坏影响家族消费方（孔明/墨斗未接入，仓内调用点全部同轮改） → 3.0.0 未发布窗口内收敛，迁移说明给一行式改法。

## Migration Plan

1. 方言包事实 + 14 方言登记（含证据注释指向 research.md）。
2. 共享匹配函数落地，三个调用点切换，`find_table` 签名变更。
3. 失败用例先行（三条分歧各一条红测）→ 实现转绿。
4. 对抗语料矩阵生成、人工甄别、冻结，十入口回放 + 既有语料不变证明。
5. 文档：ADR-0088、CHANGELOG 3.0.0（Rust API 破坏 + 结论变化清单）、versioning 迁移说明、docs/rules.md 如涉及（预计不涉）。
6. 全门禁 + wasm32 + MSRV 一轮收口。

不预设 SemVer 号：并入未发布 3.0.0 主版本线（政策见 docs/versioning.md）。
