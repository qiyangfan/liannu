# Tasks

## 1. 方言事实与共享匹配函数

- [x] 1.1 先写失败用例：三条已知分歧各一条红测——①postgres 带引号 CTE 定义+大小写不同引用上血缘与画像结论不一致；②postgres 带引号表引用 `public."FOO"` 误匹配目录 `foo`；③sqlite 带引号 CTE 引用 `"FOO"` 漏匹配。验证：测试先失败，失败信息指向三个调用点的现行为。
- [x] 1.2 方言包新增 `identifier_matching` 事实（表类/列类两个 `MatchMode`：`unquoted: fold_lower|fold_upper|exact` + `quoted: fold|exact`），CTE/别名跟随表类；类型登记进契约生成口径。验证：类型单测覆盖三类模式枚举与非法组合拒绝；contracts_sync/ts_types_sync/java_types_sync/go_types_sync 全绿（如事实进对外 schema）。
- [x] 1.3 按 research.md 证据表登记 14 方言：SQLite/DuckDB/Redshift/Hive/Spark/Databricks/Teradata 全折叠；PostgreSQL 折小写+引号精确；Oracle/Snowflake 折大写+引号精确；ClickHouse 全精确；BigQuery 表精确/列折叠；MySQL 列折叠/表随部署（登记处注明 lctn 部署事实）。验证：每条登记附证据来源注释（指向本变更 research.md），14 方言覆盖计数测试全过。
- [x] 1.4 方言包提供共享匹配函数 `identifier_matches`（ASCII 折叠、方向按事实、引号轴按事实、策略取更严格者），`adapt` 与 `resolve` 的 CTE/别名判断、`catalog` 和 `profile` 改为调用它；`cte_matches` 保留为薄封装。验证：单测覆盖折叠方向、引号轴、策略合成三轴的正反用例，以及 PostgreSQL/SQLite 相关子查询别名的引号对抗；`cargo check -p liannu --target wasm32-unknown-unknown` 绿（纯函数零 IO）。
- [x] 1.5 catalog `find_table`/schema 查找增加引用侧引号标记并改走共享匹配（Rust API 签名破坏，见 ADR-0088）；仓内全部调用点同轮迁移。验证：catalog 单测（带引号精确/折叠两向、策略覆盖、分片合并路径）；既有 catalog 语料回放逐字节不变。
- [x] 1.6 profile `is_cte` 改走共享匹配（与血缘同口径）。验证：1.1 ①转绿；query-profile 既有语料与指纹快照逐字节不变。

## 2. 语义面与隔离

- [x] 2.1 语义校验接入新口径：表/列不存在的判定与目录匹配一致（BigQuery 表精确/列折叠的组合用例）。验证：单测覆盖 BigQuery 组合、MySQL 列折叠+策略收紧组合。
- [x] 2.2 验证安全判定与十矢隔离：匹配口径变化不改变 `report.verdict` 与安全 `findings`（语义/画像/血缘结论变化不进入安全判定）。验证：既有安全对抗语料全量回放逐字节不变。
- [x] 2.3 验证隐私与确定性：新口径不引入任何输入原文回显、时间或随机来源；同一输入重复分析逐字节相同。验证：确定性单测 + 新案重复分析断言。

## 3. 语料与入口

- [x] 3.1 生成对抗语料矩阵：每方言至少 2 案（带引号定义×大小写不同引用；带引号引用×目录匹配），覆盖三个分歧方向与两类折叠方向，产出后人工甄别再冻结进 `corpus/cases/`。验证：冻结清单经人工确认；`cargo test --locked -p liannu --test corpus_replay` 覆盖新案。
- [x] 3.2 既有冻结语料不变证明：1979 主案、plans 31、autofix 8、workload 10 全部逐字节不变。验证：四套回放测试全绿且期望文件零改动。
- [x] 3.3 十契约入口回放新案：Rust/CLI/C/Python/Node/WASM/JVM/Go/MCP/HTTP 对新语料逐字节一致；重建各绑定（release cdylib、napi、wasm-pack、maturin）。验证：各入口回放测试全绿。

## 4. 文档与政策

- [x] 4.1 ADR-0088 入 foundation 域篇（决策：方言事实形态、策略合成规则、共享匹配函数、find_table 签名破坏），ADR 索引补行。验证：ADR 索引可 grep 到 0088；决策含比较过的替代方案（现状登记 / 局部补丁 / 事实+共享函数）。
- [x] 4.2 CHANGELOG 3.0.0 段与 versioning 迁移说明：Rust API 破坏清单（find_table 签名）+ 结论变化清单（带引号×大小写输入在语义/血缘/画像上的方向变化）。验证：文档与实际行为一致；全文扫过无口径断链。
- [x] 4.3 方言证据等级与 docs/ 口径复核：ClickHouse 探针口径、MySQL 部署事实、各可配置默认语义的标注在方言包登记与文档一致。验证：grep 全文无与新口径冲突的旧表述。

## 5. 收口

- [x] 5.1 完成工作区门禁：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`cargo machete`、`cargo llvm-cov --workspace --summary-only --fail-under-lines 71`、`cargo deny check`、wasm32 双 check、MSRV 1.98.1 workspace check、LSP replay。验证：全部通过。
- [x] 5.2 openspec validate --strict 通过；改动范围不溢出（仅方言包/resolve/catalog/profile/semantic 相关与语料、文档）。
