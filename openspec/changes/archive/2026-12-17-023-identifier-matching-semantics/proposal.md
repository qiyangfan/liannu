# Proposal

## Why

引擎内部「标识符怎么比对」分散在名称解析、目录查找、画像和 AST 结构适配中，各自隐含的比较口径不一致：resolve 的 CTE 匹配带引号走精确比对（PG 形）、catalog 的表匹配丢弃引号信息一律折叠、profile 的 CTE 判断无视引号一律折叠，adapt 的 CTE 与相关子查询别名判断也有独立比较逻辑。已核实的后果：同一条查询 `WITH "Foo" AS (…) SELECT * FROM foo`，resolve 把 `foo` 计为表读取而 profile 判它为 CTE 不计——血缘与画像在同一输入上自相矛盾；catalog 引号盲比对使 `SELECT * FROM "Foo"` 在 PostgreSQL 上误判表存在（真实引擎报关系不存在）；adapt 把 PostgreSQL 外层 `"Foo"` 与内层 `"foo"` 当作相同别名，给相关子查询规则造成误报。带引号的混大小写标识符是 ORM 生成 SQL 的常见形态，冻结语料未覆盖不等于用户碰不到。

十四种方言的官方语义各不相同（PostgreSQL 未引号折小写/带引号精确、Oracle 与 Snowflake 未引号折**大写**、SQLite/DuckDB/Redshift/Hive/Spark 连引号也折叠、ClickHouse 全精确、BigQuery 表名精确而列名不区分、MySQL 列名永远不区分而表名随 `lower_case_table_names`）——逐方言官方证据见本变更 research.md。目前这套语义没有方言事实承载，是分散在各调用点的隐式行为，无法按红线 11 逐方言给出证据与口径。

## What Changes

- 方言包新增「标识符匹配语义」事实：每方言声明表/列两类匹配口径（未引号：折小写 / 折大写 / 精确；带引号：折叠 / 精确），CTE 与别名跟随表类口径。14 种方言逐条附官方文档证据。
- 共享匹配函数由方言包提供；adapt、resolve、catalog 和 profile 都按对象类型调用它。CTE 与 SQL 内部别名使用方言事实，目录对象查找再合并调用方 `case_sensitive` 策略（取更严格方向，保守 fail-closed）。
- `catalog::find_table` 签名增加引用侧引号标记参数（**Rust API 破坏**，并入未发布的 3.0.0 主版本线，按 017 批次口径记入 CHANGELOG 破坏清单与 versioning 迁移说明；ADR-0088）。
- 新增对抗语料矩阵：每方言「带引号定义 × 带引号/非引号引用 × 大小写不同」的代表组合，并为 adapt 的相关子查询别名匹配补方言对抗测试；十契约入口回放；既有冻结语料（1979 案、plans、autofix、workload）预期字节不变，作为「ASCII 无引号路径行为不变」的机器证明。
- 诊断结论变化的输入面：带引号与大小写组合的标识符在语义「表/列不存在」、血缘读写集合、画像读写集合上的结论会变得更正确（与真实引擎对齐）；JSON 契约结构不变。

## Capabilities

### New Capabilities

（无——标识符匹配语义是既有 name-resolution 能力域的语义收敛，不是新能力面。）

### Modified Capabilities

- `name-resolution`：新增「标识符匹配语义是方言事实」要求（共享匹配函数按 SQL 内部名字与目录对象选择匹配模式）；修改「表引用归到五种来源之一」（补充带引号 CTE 与目录匹配的场景矩阵）。
- `query-profile`：修改「读写集合」——画像的 CTE 判定与血缘同用方言事实，不受目录策略影响（消除自相矛盾并保留画像独立性）。
- `performance-risk-audit`：补充 PERF.021 的反例，确认投影相关性检测按带引号别名的方言语义匹配，避免大小写不同的 PostgreSQL 引号别名误报。

## Non-goals

- **不改 JSON 契约结构**：报告/血缘/画像/目录契约不加字段（结论变化发生在既有字段的取值正确性上）。理由：匹配口径修正不引入新的输出形态；避免无谓的契约演进。
- **不新增判定类别、不改规则清单**：本变更只修名字比对的口径，不扩规则面；依据是实测分歧（代码行 + 四引擎探针 + 14 方言官方文档），不是新增检查需求。
- **不建模大小写折叠以外的 Unicode 归一化**（全角、变音、İ/K 类 Unicode 折叠仍按 KP-05 口径只折 ASCII）：真实引擎对非 ASCII 标识符的折叠各自依赖本地化设置，引擎零 IO 拿不到目标库 locale；折 ASCII 是已拍板的标准（KP-05 证据对）。
- **不为 MySQL 的 `lower_case_table_names` 与 BigQuery 的 `is_case_insensitive` 引入引擎配置项**：它们是目标库部署事实，引擎零 IO 不可知；调用方通过既有目录 `case_sensitive` 策略声明自家目录对象匹配口径，策略不改变 SQL 内部的 CTE 与别名匹配。理由：引擎侧引参数等于把部署探测责任错交给零 IO 核心。
- **不追目录/画像指纹的序列化变化**：目录摘要、画像指纹的规范化折叠口径保持不变（它们不是标识符匹配，动它们等于改冻结序列化契约）。
- **不动十矢的其他九路与任何入口协议**：MCP/HTTP/绑定只透传结论变化。
